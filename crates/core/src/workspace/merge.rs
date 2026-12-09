//! Merging another workspace into this one, such as a data file from another
//! computer, without losing anything on either side.

use std::collections::{HashMap, HashSet};
use std::fmt;

use super::{Status, Tag, Ticket, TicketPlace, Workspace};
use crate::ids::{ProfileId, StatusId, TagId};
use crate::profile::Profile;

/// What a merge added.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MergeReport {
    /// Profiles of the merged workspace, whether new or already here.
    pub profiles: usize,
    /// Profiles that did not exist here and were added.
    pub profiles_created: usize,
    /// Statuses added; the ones with a name already here are reused.
    pub statuses: usize,
    /// Tags added; the ones with a name already here are reused.
    pub tags: usize,
    /// Tickets added, sub-tickets included.
    pub tickets: usize,
    /// Notes added.
    pub notes: usize,
    /// Tickets (sub-tickets included) and notes that were here already with
    /// the same content.
    pub skipped: usize,
}

fn plural(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

impl fmt::Display for MergeReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Imported {}, {}, {}, {} into {} (skipped {} already present)",
            plural(self.tickets, "ticket", "tickets"),
            plural(self.notes, "note", "notes"),
            plural(self.statuses, "status", "statuses"),
            plural(self.tags, "tag", "tags"),
            plural(self.profiles, "profile", "profiles"),
            self.skipped,
        )
    }
}

fn same_name(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

fn collect_ticket_ids(ticket: &Ticket, ids: &mut HashSet<String>) {
    ids.insert(ticket.id.to_string());
    for child in &ticket.children {
        collect_ticket_ids(child, ids);
    }
}

/// Points a ticket's status and tags at the ids of the merged workspace.
fn remap(
    ticket: &mut Ticket,
    statuses: &HashMap<StatusId, StatusId>,
    tags: &HashMap<TagId, TagId>,
) {
    ticket.status = ticket
        .status
        .and_then(|status| statuses.get(&status).copied());
    let mut seen = HashSet::new();
    ticket.tags = ticket
        .tags
        .iter()
        .filter_map(|tag| tags.get(tag).copied())
        .filter(|tag| seen.insert(*tag))
        .collect();
    for child in &mut ticket.children {
        remap(child, statuses, tags);
    }
}

impl Workspace {
    /// Adds everything of `source` that is not here yet.
    ///
    /// Statuses and tags are matched by name ignoring case: the ones here
    /// are reused and the missing ones are added with their colors. Profiles
    /// are matched by name too; the tickets and notes of a matching profile
    /// go after its own. Items keep their ids, and an id is the item: a
    /// ticket or note whose id is here already is skipped and the current
    /// version stays, so merging the same file twice, or an older copy of
    /// this data, changes nothing. The sub-tickets of a skipped ticket that
    /// are not here yet are added under it; one whose kind the parent cannot
    /// hold gets the parent's default child kind, or goes to the parent's
    /// profile when the parent holds nothing. Pinned items of `source` are
    /// pinned here unless they already are.
    ///
    /// The result is valid whenever both workspaces are.
    pub fn merge(&mut self, source: &Workspace) -> MergeReport {
        let mut report = MergeReport {
            profiles: source.profiles.len(),
            ..MergeReport::default()
        };
        let mut used = self.all_ids();

        let mut statuses = HashMap::new();
        for status in &source.statuses {
            let id = match self
                .statuses
                .iter()
                .find(|own| same_name(&own.name, &status.name))
            {
                Some(own) => own.id,
                None => {
                    let id = free_id(&mut used, status.id.to_string(), StatusId::new, status.id);
                    self.statuses.push(Status {
                        id,
                        name: status.name.clone(),
                        color: status.color,
                    });
                    report.statuses += 1;
                    id
                }
            };
            statuses.insert(status.id, id);
        }

        let mut tags = HashMap::new();
        for tag in &source.tags {
            let id = match self.tags.iter().find(|own| same_name(&own.name, &tag.name)) {
                Some(own) => own.id,
                None => {
                    let id = free_id(&mut used, tag.id.to_string(), TagId::new, tag.id);
                    self.tags.push(Tag {
                        id,
                        name: tag.name.clone(),
                        color: tag.color,
                    });
                    report.tags += 1;
                    id
                }
            };
            tags.insert(tag.id, id);
        }

        for profile in &source.profiles {
            let at = match self
                .profiles
                .iter()
                .position(|own| same_name(&own.name, &profile.name))
            {
                Some(at) => at,
                None => {
                    let id = free_id(
                        &mut used,
                        profile.id.to_string(),
                        ProfileId::new,
                        profile.id,
                    );
                    self.profiles.push(Profile {
                        id,
                        name: profile.name.clone(),
                        color: profile.color,
                        tickets: Vec::new(),
                        notes: Vec::new(),
                    });
                    report.profiles_created += 1;
                    self.profiles.len() - 1
                }
            };
            let place = TicketPlace::Profile(self.profiles[at].id);
            for original in &profile.tickets {
                let mut ticket = original.clone();
                remap(&mut ticket, &statuses, &tags);
                self.merge_ticket(ticket, place, &mut report);
            }
            for note in &profile.notes {
                if self.note(note.id).is_some() {
                    report.skipped += 1;
                } else {
                    self.profiles[at].notes.push(note.clone());
                    report.notes += 1;
                }
            }
        }

        for target in &source.pinned {
            // A pinned item that did not come along is simply not pinned.
            let _ = self.pin(*target);
        }
        report
    }

    /// Adds a ticket (remapped) at `place` unless its id is here, then does
    /// the same for each of its sub-tickets under it.
    fn merge_ticket(
        &mut self,
        mut ticket: Ticket,
        mut place: TicketPlace,
        report: &mut MergeReport,
    ) {
        let children = std::mem::take(&mut ticket.children);
        let id = ticket.id;
        if self.ticket(id).is_some() {
            report.skipped += 1;
        } else {
            if let TicketPlace::Ticket(parent) = place
                && let Some(found) = self.ticket(parent)
                && !ticket.kind.fits_under(found.ticket.kind)
            {
                match found.ticket.kind.default_child() {
                    Some(kind) => ticket.kind = kind,
                    None => place = TicketPlace::Profile(found.profile.id),
                }
            }
            if self.insert_ticket(place, usize::MAX, ticket).is_err() {
                return;
            }
            report.tickets += 1;
        }
        for child in children {
            self.merge_ticket(child, TicketPlace::Ticket(id), report);
        }
    }

    fn all_ids(&self) -> HashSet<String> {
        let mut ids = HashSet::new();
        ids.extend(self.statuses.iter().map(|status| status.id.to_string()));
        ids.extend(self.tags.iter().map(|tag| tag.id.to_string()));
        for profile in &self.profiles {
            ids.insert(profile.id.to_string());
            for ticket in &profile.tickets {
                collect_ticket_ids(ticket, &mut ids);
            }
            ids.extend(profile.notes.iter().map(|note| note.id.to_string()));
        }
        ids
    }
}

/// `wanted` when nothing uses it, otherwise a new id; either way it is taken
/// afterwards.
fn free_id<T: fmt::Display>(
    used: &mut HashSet<String>,
    key: String,
    fresh: impl FnOnce() -> T,
    wanted: T,
) -> T {
    let id = if used.contains(&key) { fresh() } else { wanted };
    used.insert(id.to_string());
    id
}
