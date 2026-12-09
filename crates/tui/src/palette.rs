//! The palette: one fuzzy search over commands, tickets and notes.

use std::cell::Cell;
use std::cmp::Reverse;

use nucleo_matcher::pattern::{CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher, Utf32Str};
use tabstage_core::{
    Icon, NoteId, ProfileColor, ProfileId, Target, Ticket, TicketId, TicketKind, Workspace,
};

use crate::editor::LineEditor;
use crate::keymap::{self, Entry, KEYMAP};

/// Results shown at once; the rest scroll.
pub const ROWS: usize = 9;

/// A command is worth this much more when its label starts with the query.
const PREFIX_BONUS: u32 = 10_000;

/// What is typed and which result is selected.
#[derive(Debug, Default)]
pub struct Palette {
    pub query: LineEditor,
    pub index: usize,
    /// First result drawn, kept so the selection stays in view.
    pub offset: Cell<usize>,
}

/// What a result is, with what its row shows.
#[derive(Debug, Clone)]
pub enum Hit {
    Command(&'static Entry),
    Ticket {
        id: TicketId,
        kind: TicketKind,
        icon: Option<Icon>,
        key: Option<String>,
        title: String,
        status: Option<(String, ProfileColor)>,
        profile: String,
    },
    Note {
        id: NoteId,
        icon: Option<Icon>,
        title: String,
        profile: String,
    },
}

impl Hit {
    /// The item a result jumps to; none for a command.
    pub const fn target(&self) -> Option<Target> {
        match self {
            Self::Command(_) => None,
            Self::Ticket { id, .. } => Some(Target::Ticket(*id)),
            Self::Note { id, .. } => Some(Target::Note(*id)),
        }
    }
}

/// A result and the text the search matches.
struct Candidate {
    hit: Hit,
    text: String,
    /// Pinned items first, then the profile on screen, then the others.
    rank: usize,
}

fn candidates(workspace: &Workspace, profile: Option<ProfileId>) -> Vec<Candidate> {
    let pinned = workspace.pinned();
    let rank = |target: Target, owner: ProfileId| {
        pinned
            .iter()
            .position(|item| *item == target)
            .unwrap_or(if Some(owner) == profile {
                pinned.len()
            } else {
                pinned.len() + 1
            })
    };
    let mut items = Vec::new();
    for owner in workspace.profiles() {
        let mut stack: Vec<(&Ticket, Option<&Ticket>)> = owner
            .tickets
            .iter()
            .rev()
            .map(|ticket| (ticket, None))
            .collect();
        while let Some((ticket, parent)) = stack.pop() {
            stack.extend(
                ticket
                    .children
                    .iter()
                    .rev()
                    .map(|child| (child, Some(ticket))),
            );
            let status = ticket
                .status
                .and_then(|status| workspace.status(status))
                .map(|status| (status.name.clone(), status.color));
            let tags: Vec<&str> = ticket
                .tags
                .iter()
                .filter_map(|tag| workspace.tag(*tag))
                .map(|tag| tag.name.as_str())
                .collect();
            let text = [
                ticket.key.as_deref(),
                Some(ticket.title.as_str()),
                status.as_ref().map(|(name, _)| name.as_str()),
                Some(tags.join(" ").as_str()),
                parent.map(|parent| parent.title.as_str()),
                Some(owner.name.as_str()),
            ]
            .into_iter()
            .flatten()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
            items.push(Candidate {
                rank: rank(Target::Ticket(ticket.id), owner.id),
                hit: Hit::Ticket {
                    id: ticket.id,
                    kind: ticket.kind,
                    icon: ticket.icon.clone(),
                    key: ticket.key.clone(),
                    title: ticket.title.clone(),
                    status,
                    profile: owner.name.clone(),
                },
                text,
            });
        }
    }
    for owner in workspace.profiles() {
        for note in &owner.notes {
            items.push(Candidate {
                rank: rank(Target::Note(note.id), owner.id),
                hit: Hit::Note {
                    id: note.id,
                    icon: note.icon.clone(),
                    title: note.title.clone(),
                    profile: owner.name.clone(),
                },
                text: format!("{} {}", note.title, owner.name),
            });
        }
    }
    items.sort_by_key(|item| item.rank);
    items.extend(
        KEYMAP
            .iter()
            .filter(|entry| entry.palette)
            .map(|entry| Candidate {
                hit: Hit::Command(entry),
                text: format!("{} {}", entry.label, entry.group),
                rank: usize::MAX,
            }),
    );
    items
}

/// The results for `query`, best first; with nothing typed, everything in
/// the order of the tree followed by the commands.
pub fn results(workspace: &Workspace, profile: Option<ProfileId>, query: &str) -> Vec<Hit> {
    let all = candidates(workspace, profile);
    let query = query.trim();
    if query.is_empty() {
        return all.into_iter().map(|item| item.hit).collect();
    }
    let mut matcher = Matcher::new(Config::DEFAULT);
    let pattern = Pattern::parse(query, CaseMatching::Ignore, Normalization::Smart);
    let needle = query.to_lowercase();
    let mut buffer = Vec::new();
    let mut scored: Vec<(usize, u32, Hit)> = all
        .into_iter()
        .enumerate()
        .filter_map(|(at, item)| {
            let score = pattern.score(Utf32Str::new(&item.text, &mut buffer), &mut matcher)?;
            let bonus = match &item.hit {
                Hit::Command(entry) if entry.label.to_lowercase().starts_with(&needle) => {
                    PREFIX_BONUS
                }
                _ => 0,
            };
            Some((at, score + bonus, item.hit))
        })
        .collect();
    scored.sort_by_key(|(at, score, _)| (Reverse(*score), *at));
    scored.into_iter().map(|(_, _, hit)| hit).collect()
}

/// The keys of a command as the palette shows them.
pub fn command_keys(entry: &Entry) -> String {
    keymap::show_keys(entry)
}
