//! What the tickets pane lists: status lanes of nested tickets, then notes.

use std::collections::BTreeMap;

use tabstage_core::{Note, NoteId, Profile, Status, StatusId, Target, Ticket, TicketId, Workspace};

/// Longest status column, in cells.
pub const STATUS_MAX_WIDTH: usize = 14;

/// Identity of a selectable row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowId {
    /// A status lane header, by its fold key.
    Lane(String),
    Ticket(TicketId),
    Note(NoteId),
}

/// A row of the tickets pane.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Row {
    Lane {
        id: String,
        /// `None` for "No status".
        status: Option<StatusId>,
        /// Top-level tickets in the lane.
        count: usize,
        expanded: bool,
    },
    Ticket {
        id: TicketId,
        parent: Option<TicketId>,
        depth: usize,
        has_children: bool,
        expanded: bool,
        /// The lane the ticket is in, at any depth.
        lane: String,
        /// The lane says the status of top-level tickets, so only a
        /// sub-ticket with another status than its parent shows it.
        show_status: bool,
    },
    /// The `── notes` rule; not selectable.
    Separator,
    Note {
        id: NoteId,
    },
}

impl Row {
    /// The identity of a selectable row.
    pub fn row_id(&self) -> Option<RowId> {
        match self {
            Self::Lane { id, .. } => Some(RowId::Lane(id.clone())),
            Self::Ticket { id, .. } => Some(RowId::Ticket(*id)),
            Self::Note { id } => Some(RowId::Note(*id)),
            Self::Separator => None,
        }
    }
}

/// Fold state by key; whatever is missing is expanded.
pub type Folds = BTreeMap<String, bool>;

/// The fold key of a profile's lane for a status (`None`: no status).
pub fn lane_id(profile: &Profile, status: Option<StatusId>) -> String {
    format!(
        "lane:{}:{}",
        profile.id,
        status.map_or_else(|| "none".to_owned(), |status| status.to_string())
    )
}

/// A status lane of a profile: its top-level tickets with that status.
pub struct Lane<'a> {
    pub status: Option<&'a Status>,
    pub tickets: Vec<&'a Ticket>,
}

/// A profile's tickets by status, in workflow order, with "No status" last.
/// A ticket whose status no longer exists counts as having none.
pub fn lanes<'a>(workspace: &'a Workspace, profile: &'a Profile) -> Vec<Lane<'a>> {
    let mut result: Vec<Lane> = workspace
        .statuses()
        .iter()
        .map(|status| Lane {
            status: Some(status),
            tickets: profile
                .tickets
                .iter()
                .filter(|ticket| ticket.status == Some(status.id))
                .collect(),
        })
        .collect();
    result.push(Lane {
        status: None,
        tickets: profile
            .tickets
            .iter()
            .filter(|ticket| {
                ticket
                    .status
                    .is_none_or(|status| workspace.status(status).is_none())
            })
            .collect(),
    });
    result
}

fn matches(workspace: &Workspace, ticket: &Ticket, needle: &str) -> bool {
    ticket.title.to_lowercase().contains(needle)
        || ticket
            .key
            .as_ref()
            .is_some_and(|key| key.to_lowercase().contains(needle))
        || ticket.tags.iter().any(|tag| {
            workspace
                .tag(*tag)
                .is_some_and(|tag| tag.name.to_lowercase().contains(needle))
        })
}

/// Whether the ticket or something under it matches: ancestors of a match stay.
fn keeps(workspace: &Workspace, ticket: &Ticket, needle: &str) -> bool {
    matches(workspace, ticket, needle)
        || ticket
            .children
            .iter()
            .any(|child| keeps(workspace, child, needle))
}

struct Walk<'a> {
    workspace: &'a Workspace,
    folds: &'a Folds,
    needle: &'a str,
    rows: Vec<Row>,
}

impl Walk<'_> {
    fn tickets<'t>(
        &mut self,
        tickets: impl IntoIterator<Item = &'t Ticket>,
        parent: Option<&Ticket>,
        depth: usize,
        lane: &str,
    ) {
        for ticket in tickets {
            if !self.needle.is_empty() && !keeps(self.workspace, ticket, self.needle) {
                continue;
            }
            let shown: Vec<&Ticket> = ticket
                .children
                .iter()
                .filter(|child| self.needle.is_empty() || keeps(self.workspace, child, self.needle))
                .collect();
            let expanded = if self.needle.is_empty() {
                is_expanded(self.folds, &ticket.id.to_string())
            } else {
                !shown.is_empty()
            };
            self.rows.push(Row::Ticket {
                id: ticket.id,
                parent: parent.map(|parent| parent.id),
                depth,
                has_children: !ticket.children.is_empty(),
                expanded,
                lane: lane.to_owned(),
                show_status: parent.is_some_and(|parent| parent.status != ticket.status),
            });
            if expanded {
                self.tickets(shown, Some(ticket), depth + 1, lane);
            }
        }
    }
}

/// Whether a fold key is expanded.
pub fn is_expanded(folds: &Folds, key: &str) -> bool {
    folds.get(key).copied().unwrap_or(true)
}

/// What the tickets pane lists for a profile. A non-empty `filter` keeps
/// lanes and the ancestors of matches, expanded so the match is seen in place.
pub fn build_rows(
    workspace: &Workspace,
    profile: &Profile,
    folds: &Folds,
    filter: &str,
) -> Vec<Row> {
    let needle = filter.trim().to_lowercase();
    let mut walk = Walk {
        workspace,
        folds,
        needle: &needle,
        rows: Vec::new(),
    };
    for lane in lanes(workspace, profile) {
        let shown: Vec<&Ticket> = lane
            .tickets
            .into_iter()
            .filter(|ticket| needle.is_empty() || keeps(workspace, ticket, &needle))
            .collect();
        if shown.is_empty() {
            continue;
        }
        let id = lane_id(profile, lane.status.map(|status| status.id));
        let expanded = needle.is_empty() && is_expanded(folds, &id) || !needle.is_empty();
        walk.rows.push(Row::Lane {
            id: id.clone(),
            status: lane.status.map(|status| status.id),
            count: shown.len(),
            expanded,
        });
        if expanded {
            walk.tickets(shown, None, 1, &id);
        }
    }
    let mut rows = walk.rows;
    let notes: Vec<&Note> = profile
        .notes
        .iter()
        .filter(|note| needle.is_empty() || note.title.to_lowercase().contains(&needle))
        .collect();
    if !notes.is_empty() {
        rows.push(Row::Separator);
        rows.extend(notes.into_iter().map(|note| Row::Note { id: note.id }));
    }
    rows
}

/// Rows that can be selected.
pub fn item_rows(rows: &[Row]) -> Vec<&Row> {
    rows.iter()
        .filter(|row| !matches!(row, Row::Separator))
        .collect()
}

/// The ids of a ticket's ancestors, nearest last, or `None` when the ticket
/// is not in the profile.
pub fn ancestors_of(profile: &Profile, id: TicketId) -> Option<Vec<TicketId>> {
    fn walk(tickets: &[Ticket], id: TicketId, path: &mut Vec<TicketId>) -> bool {
        for ticket in tickets {
            if ticket.id == id {
                return true;
            }
            path.push(ticket.id);
            if walk(&ticket.children, id, path) {
                return true;
            }
            path.pop();
        }
        false
    }
    let mut path = Vec::new();
    walk(&profile.tickets, id, &mut path).then_some(path)
}

/// Tickets and sub-tickets at any depth.
pub fn count_all(tickets: &[Ticket]) -> usize {
    tickets
        .iter()
        .map(|ticket| 1 + count_all(&ticket.children))
        .sum()
}

/// How many direct sub-tickets are done: those in the last status of the workflow.
pub fn done_count(workspace: &Workspace, ticket: &Ticket) -> usize {
    workspace.statuses().last().map_or(0, |done| {
        ticket
            .children
            .iter()
            .filter(|child| child.status == Some(done.id))
            .count()
    })
}

/// Cells for a list's status column: the longest status name shown in it, so
/// its rows line up and the titles keep the rest.
pub fn status_width<'a>(statuses: impl IntoIterator<Item = Option<&'a Status>>) -> usize {
    statuses
        .into_iter()
        .flatten()
        .map(|status| status.name.chars().count())
        .max()
        .unwrap_or(0)
        .min(STATUS_MAX_WIDTH)
}

/// A pinned item that still exists, with what the sidebar shows of it.
pub enum Pinned<'a> {
    Ticket {
        ticket: &'a Ticket,
        status: Option<&'a Status>,
    },
    Note(&'a Note),
}

/// The pinned items that still exist, in order.
pub fn pinned_items(workspace: &Workspace) -> Vec<(Target, Pinned<'_>)> {
    workspace
        .pinned()
        .iter()
        .filter_map(|target| match *target {
            Target::Ticket(id) => workspace.ticket(id).map(|found| {
                (
                    *target,
                    Pinned::Ticket {
                        ticket: found.ticket,
                        status: found
                            .ticket
                            .status
                            .and_then(|status| workspace.status(status)),
                    },
                )
            }),
            Target::Note(id) => workspace
                .note(id)
                .map(|(_, note)| (*target, Pinned::Note(note))),
        })
        .collect()
}

/// The notes that mention a ticket's key, in any profile.
pub fn mentions_of<'a>(workspace: &'a Workspace, key: Option<&str>) -> Vec<&'a Note> {
    let Some(key) = key.filter(|key| !key.is_empty()) else {
        return Vec::new();
    };
    workspace
        .profiles()
        .iter()
        .flat_map(|profile| &profile.notes)
        .filter(|note| note.body.as_deref().is_some_and(|body| mentions(body, key)))
        .collect()
}

/// Whether `text` has `key` as a whole word: not glued to letters, digits or dashes.
fn mentions(text: &str, key: &str) -> bool {
    let text = text.to_lowercase();
    let key = key.to_lowercase();
    let word = |c: char| c.is_ascii_alphanumeric() || c == '-';
    text.match_indices(&key).any(|(at, found)| {
        let before = text[..at].chars().next_back();
        let after = text[at + found.len()..].chars().next();
        !before.is_some_and(word) && !after.is_some_and(word)
    })
}
