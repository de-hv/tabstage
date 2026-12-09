//! The form that creates a ticket: title, type, status, tags and link.
//! Drawing is in `ui/form.rs`, the keys in `app/form.rs`.

use tabstage_core::{StatusId, TagId, TicketKind, TicketPlace, Workspace};

use crate::editor::LineEditor;
use crate::popup::{List, parse_ticket_line};
use crate::theme::KINDS;

/// The rows of the form, top to bottom.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Title,
    Kind,
    Status,
    Tags,
    Link,
}

pub const FIELDS: [Field; 5] = [
    Field::Title,
    Field::Kind,
    Field::Status,
    Field::Tags,
    Field::Link,
];

impl Field {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Title => "title",
            Self::Kind => "type",
            Self::Status => "status",
            Self::Tags => "tags",
            Self::Link => "link",
        }
    }

    pub fn row(self) -> usize {
        FIELDS.iter().position(|field| *field == self).unwrap_or(0)
    }
}

/// A popup over the form: the tags to toggle, or the name of a new tag.
#[derive(Debug)]
pub enum Over {
    Tags(List),
    NewTag(crate::popup::Prompt),
}

#[derive(Debug)]
pub struct TicketForm {
    pub place: TicketPlace,
    /// "new ticket in Trabajo", "new sub-ticket in PAY-200".
    pub heading: String,
    pub field: Field,
    pub title: LineEditor,
    pub link: LineEditor,
    /// The kinds that can go in `place`.
    pub kinds: Vec<TicketKind>,
    pub kind: usize,
    /// Every status, then none.
    pub statuses: Vec<Option<StatusId>>,
    pub status: usize,
    pub tags: Vec<TagId>,
    /// Why the last attempt to create failed; cleared by the next edit.
    pub error: String,
    pub over: Option<Over>,
}

impl TicketForm {
    /// The form for a new ticket in `place`, or none when the place is gone
    /// or cannot hold tickets. `status` is the one the new ticket starts in.
    pub fn new(
        workspace: &Workspace,
        place: TicketPlace,
        status: Option<StatusId>,
    ) -> Option<Self> {
        let (heading, kinds, default) = match place {
            TicketPlace::Profile(id) => {
                let profile = workspace.profile(id)?;
                (
                    format!("new ticket in {}", profile.name),
                    KINDS.to_vec(),
                    TicketKind::default(),
                )
            }
            TicketPlace::Ticket(id) => {
                let parent = workspace.ticket(id)?.ticket;
                let name = parent.key.as_deref().filter(|key| !key.is_empty());
                (
                    format!("new sub-ticket in {}", name.unwrap_or(&parent.title)),
                    parent.kind.allowed_children().to_vec(),
                    parent.kind.default_child()?,
                )
            }
        };
        let kind = kinds.iter().position(|kind| *kind == default).unwrap_or(0);
        let mut statuses: Vec<Option<StatusId>> = workspace
            .statuses()
            .iter()
            .map(|status| Some(status.id))
            .collect();
        statuses.push(None);
        let status = statuses
            .iter()
            .position(|candidate| *candidate == status)
            .unwrap_or(statuses.len() - 1);
        Some(Self {
            place,
            heading,
            field: Field::Title,
            title: LineEditor::new(""),
            link: LineEditor::new(""),
            kinds,
            kind,
            statuses,
            status,
            tags: Vec::new(),
            error: String::new(),
            over: None,
        })
    }

    pub fn kind_value(&self) -> TicketKind {
        self.kinds[self.kind]
    }

    pub fn status_value(&self) -> Option<StatusId> {
        self.statuses[self.status]
    }

    /// The key and title the title field holds.
    pub fn parsed(&self) -> (Option<String>, String) {
        parse_ticket_line(self.title.text())
    }

    /// Moves to the next field, or the previous one; the ends wrap.
    pub fn move_field(&mut self, delta: isize) {
        let at = isize::try_from(self.field.row()).unwrap_or(0);
        let count = isize::try_from(FIELDS.len()).unwrap_or(1);
        let next = (at + delta).rem_euclid(count);
        self.field = FIELDS[usize::try_from(next).unwrap_or(0)];
    }

    /// Cycles the focused type or status; the ends wrap.
    pub fn cycle(&mut self, delta: isize) {
        let step = |at: usize, len: usize| {
            let len = isize::try_from(len).unwrap_or(1);
            usize::try_from((isize::try_from(at).unwrap_or(0) + delta).rem_euclid(len)).unwrap_or(0)
        };
        match self.field {
            Field::Kind => self.kind = step(self.kind, self.kinds.len()),
            Field::Status => self.status = step(self.status, self.statuses.len()),
            _ => {}
        }
    }
}
