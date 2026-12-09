//! The workspace: profiles that hold tickets and notes, the statuses
//! tickets move through, and the tags that label them.
//!
//! A profile holds tickets and notes. A ticket holds sub-tickets as its kind
//! allows (see [`TicketKind::allowed_children`]): an epic holds stories,
//! tasks, bugs and spikes, a story holds tasks, bugs and spikes, and the rest
//! hold none, so tickets nest three levels deep at most. Statuses and tags are
//! shared by every profile. Order is the position in each `Vec`, so there
//! are no order fields that can get out of sync. Every change goes through a
//! [`Workspace`] method that checks its references and returns a
//! [`WorkspaceError`] instead of panicking.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::icon::Icon;
use crate::ids::{NoteId, ProfileId, StatusId, TagId, TicketId};
use crate::profile::{DEFAULT_PROFILE_NAME, Profile, ProfileColor};
use crate::url::TabUrl;

mod merge;

pub use merge::MergeReport;

/// A piece of work, such as a Jira issue, with its sub-tickets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ticket {
    /// Stable id.
    pub id: TicketId,
    /// Title shown in the UI.
    pub title: String,
    /// Key in Jira or a similar tracker, such as `PROJ-123`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// The ticket's own address, such as its page in the tracker.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<TabUrl>,
    /// Where it is in the workflow; none until one is chosen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<StatusId>,
    /// What kind of work it is, such as a task or a bug.
    #[serde(default, skip_serializing_if = "TicketKind::is_default")]
    pub kind: TicketKind,
    /// Labels on the ticket, in the order they were added.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<TagId>,
    /// Custom icon; the UI shows the icon of its kind without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    /// Free-form note in Markdown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Sub-tickets, of the kinds this ticket's kind allows.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Ticket>,
}

/// Something that is not a ticket, such as standup notes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    /// Stable id.
    pub id: NoteId,
    /// Title shown in the UI.
    pub title: String,
    /// Custom icon; the UI shows the default note icon without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    /// The note itself, in Markdown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
}

/// What kind of work a ticket is. It decides which kinds can go under it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TicketKind {
    /// A large body of work that groups stories.
    Epic,
    /// A deliverable piece of work.
    #[default]
    Story,
    /// A piece of a story's work.
    Task,
    /// Something broken.
    Bug,
    /// Research or an experiment.
    Spike,
}

impl TicketKind {
    /// Whether this is the default kind, which is not saved.
    #[must_use]
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// The kinds that can go directly under a ticket of this kind.
    #[must_use]
    pub fn allowed_children(self) -> &'static [TicketKind] {
        match self {
            Self::Epic => &[Self::Story, Self::Task, Self::Bug, Self::Spike],
            Self::Story => &[Self::Task, Self::Bug, Self::Spike],
            Self::Task | Self::Bug | Self::Spike => &[],
        }
    }

    /// The kind a sub-ticket gets when none is chosen.
    #[must_use]
    pub fn default_child(self) -> Option<TicketKind> {
        self.allowed_children().first().copied()
    }

    /// Whether a ticket of this kind can go directly under one of `parent`.
    #[must_use]
    pub fn fits_under(self, parent: TicketKind) -> bool {
        parent.allowed_children().contains(&self)
    }
}

impl std::fmt::Display for TicketKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Epic => "epic",
            Self::Story => "story",
            Self::Task => "task",
            Self::Bug => "bug",
            Self::Spike => "spike",
        })
    }
}

/// A step of the workflow, such as "In review", shared by every profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Status {
    /// Stable id.
    pub id: StatusId,
    /// Name shown in the UI.
    pub name: String,
    /// Color of its tickets' rows.
    pub color: ProfileColor,
}

/// A label that can be put on any number of tickets, shared by every profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tag {
    /// Stable id.
    pub id: TagId,
    /// Name shown in the UI; unique ignoring case.
    pub name: String,
    /// Color of its chip.
    pub color: ProfileColor,
}

/// Where a ticket goes: directly in a profile, or under a ticket as a
/// sub-ticket.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TicketPlace {
    /// Directly in a profile.
    Profile(ProfileId),
    /// Under a ticket, as a sub-ticket.
    Ticket(TicketId),
}

/// What holds Markdown text: a ticket (or sub-ticket) or a note.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TextOwner {
    /// A ticket or sub-ticket.
    Ticket(TicketId),
    /// A note.
    Note(NoteId),
}

/// A ticket or note, for changes that apply to either.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Target {
    /// A ticket or sub-ticket.
    Ticket(TicketId),
    /// A note.
    Note(NoteId),
}

/// A ticket together with what contains it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TicketRef<'a> {
    /// The profile it belongs to.
    pub profile: &'a Profile,
    /// Its parent, for a sub-ticket.
    pub parent: Option<&'a Ticket>,
    /// The ticket.
    pub ticket: &'a Ticket,
}

/// Errors returned by [`Workspace`] changes.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum WorkspaceError {
    /// No profile has this id.
    #[error("profile {0} not found")]
    ProfileNotFound(ProfileId),
    /// No ticket has this id.
    #[error("ticket {0} not found")]
    TicketNotFound(TicketId),
    /// No note has this id.
    #[error("note {0} not found")]
    NoteNotFound(NoteId),
    /// No status has this id.
    #[error("status {0} not found")]
    StatusNotFound(StatusId),
    /// No tag has this id.
    #[error("tag {0} not found")]
    TagNotFound(TagId),
    /// Another tag already has this name, ignoring case.
    #[error("a tag named {0:?} already exists")]
    DuplicateTagName(String),
    /// A name was empty or only whitespace.
    #[error("name is empty")]
    EmptyName,
    /// The parent's kind does not allow the child's kind.
    #[error("a {parent} cannot hold a {child}")]
    KindCannotHold {
        /// The kind of the would-be parent.
        parent: TicketKind,
        /// The kind of the would-be child.
        child: TicketKind,
    },
    /// Two items share the same id.
    #[error("id {0} is used more than once")]
    DuplicateId(String),
    /// A profile cannot take over its own items when it is removed.
    #[error("a profile cannot be replaced by itself")]
    SameProfile,
    /// A workspace must have at least one profile.
    #[error("the workspace has no profiles")]
    NoProfiles,
    /// The ticket has no address of its own.
    #[error("the ticket has no address")]
    NoTicketLink,
}

/// Result type for workspace changes.
pub type Result<T> = std::result::Result<T, WorkspaceError>;

/// Everything a user keeps: statuses, tags, profiles and what they hold.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Workspace {
    /// The workflow, in order.
    #[serde(default)]
    statuses: Vec<Status>,
    /// Labels tickets can carry.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    tags: Vec<Tag>,
    profiles: Vec<Profile>,
    /// Items shown in the sidebar's "Pinned" section, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pinned: Vec<Target>,
}

impl Default for Workspace {
    fn default() -> Self {
        Self::new()
    }
}

impl Workspace {
    /// A workspace with one empty profile, no statuses and no tags.
    #[must_use]
    pub fn new() -> Self {
        Self {
            statuses: Vec::new(),
            tags: Vec::new(),
            profiles: vec![Profile {
                id: ProfileId::new(),
                name: DEFAULT_PROFILE_NAME.to_owned(),
                color: ProfileColor::default(),
                tickets: Vec::new(),
                notes: Vec::new(),
            }],
            pinned: Vec::new(),
        }
    }

    /// A workspace with these statuses and profiles, and no tags. Call
    /// [`Workspace::validate`] before trusting it.
    #[must_use]
    pub fn from_parts(statuses: Vec<Status>, profiles: Vec<Profile>) -> Self {
        Self {
            statuses,
            tags: Vec::new(),
            profiles,
            pinned: Vec::new(),
        }
    }

    // ---- profiles -------------------------------------------------------

    /// Profiles in display order. There is always at least one.
    #[must_use]
    pub fn profiles(&self) -> &[Profile] {
        &self.profiles
    }

    /// The profile with this id.
    #[must_use]
    pub fn profile(&self, id: ProfileId) -> Option<&Profile> {
        self.profiles.iter().find(|profile| profile.id == id)
    }

    /// Adds an empty profile at the end, with a color no other profile uses
    /// when one is left.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::EmptyName`] when `name` is blank.
    pub fn add_profile(&mut self, name: &str) -> Result<ProfileId> {
        let name = clean_name(name)?;
        let id = ProfileId::new();
        let color = ProfileColor::next_after(self.profiles.iter().map(|profile| profile.color));
        self.profiles.push(Profile {
            id,
            name,
            color,
            tickets: Vec::new(),
            notes: Vec::new(),
        });
        Ok(id)
    }

    /// Adds a profile as it is, such as one imported from an older file.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::DuplicateId`] when its id is taken.
    pub fn insert_profile(&mut self, profile: Profile) -> Result<()> {
        if self.profile(profile.id).is_some() {
            return Err(WorkspaceError::DuplicateId(profile.id.to_string()));
        }
        self.profiles.push(profile);
        Ok(())
    }

    /// Changes the color of a profile's dot.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::ProfileNotFound`].
    pub fn set_profile_color(&mut self, id: ProfileId, color: ProfileColor) -> Result<()> {
        self.profile_mut(id)?.color = color;
        Ok(())
    }

    /// Renames a profile.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::EmptyName`] or [`WorkspaceError::ProfileNotFound`].
    pub fn rename_profile(&mut self, id: ProfileId, name: &str) -> Result<()> {
        let name = clean_name(name)?;
        self.profile_mut(id)?.name = name;
        Ok(())
    }

    /// Moves a profile to `index`, clamped to the end.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::ProfileNotFound`].
    pub fn move_profile(&mut self, id: ProfileId, index: usize) -> Result<()> {
        let from = self.profile_index(id)?;
        let profile = self.profiles.remove(from);
        let to = index.min(self.profiles.len());
        self.profiles.insert(to, profile);
        Ok(())
    }

    /// Removes a profile and appends its tickets and notes to `move_items_to`.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::ProfileNotFound`] for either id, or
    /// [`WorkspaceError::SameProfile`] when both ids are equal. Together
    /// these keep at least one profile.
    pub fn remove_profile(&mut self, id: ProfileId, move_items_to: ProfileId) -> Result<Profile> {
        let index = self.profile_index(id)?;
        if id == move_items_to {
            return Err(WorkspaceError::SameProfile);
        }
        self.profile_index(move_items_to)?;
        let mut removed = self.profiles.remove(index);
        let tickets = std::mem::take(&mut removed.tickets);
        let notes = std::mem::take(&mut removed.notes);
        let target = self.profile_mut(move_items_to)?;
        target.tickets.extend(tickets);
        target.notes.extend(notes);
        Ok(removed)
    }

    // ---- statuses -------------------------------------------------------

    /// Statuses in workflow order.
    #[must_use]
    pub fn statuses(&self) -> &[Status] {
        &self.statuses
    }

    /// The status with this id.
    #[must_use]
    pub fn status(&self, id: StatusId) -> Option<&Status> {
        self.statuses.iter().find(|status| status.id == id)
    }

    /// Adds a status at the end of the workflow.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::EmptyName`].
    pub fn add_status(&mut self, name: &str, color: ProfileColor) -> Result<StatusId> {
        let name = clean_name(name)?;
        let id = StatusId::new();
        self.statuses.push(Status { id, name, color });
        Ok(id)
    }

    /// Renames a status.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::EmptyName`] or [`WorkspaceError::StatusNotFound`].
    pub fn rename_status(&mut self, id: StatusId, name: &str) -> Result<()> {
        let name = clean_name(name)?;
        self.status_mut(id)?.name = name;
        Ok(())
    }

    /// Changes a status's color.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::StatusNotFound`].
    pub fn set_status_color(&mut self, id: StatusId, color: ProfileColor) -> Result<()> {
        self.status_mut(id)?.color = color;
        Ok(())
    }

    /// Moves a status to `index` of the workflow, clamped to the end.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::StatusNotFound`].
    pub fn move_status(&mut self, id: StatusId, index: usize) -> Result<()> {
        let from = self
            .statuses
            .iter()
            .position(|status| status.id == id)
            .ok_or(WorkspaceError::StatusNotFound(id))?;
        let status = self.statuses.remove(from);
        let to = index.min(self.statuses.len());
        self.statuses.insert(to, status);
        Ok(())
    }

    /// Removes a status; its tickets are left without one.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::StatusNotFound`].
    pub fn remove_status(&mut self, id: StatusId) -> Result<Status> {
        let index = self
            .statuses
            .iter()
            .position(|status| status.id == id)
            .ok_or(WorkspaceError::StatusNotFound(id))?;
        let clear = |ticket: &mut Ticket| {
            if ticket.status == Some(id) {
                ticket.status = None;
            }
        };
        for ticket in self
            .profiles
            .iter_mut()
            .flat_map(|profile| &mut profile.tickets)
        {
            visit_mut(ticket, &clear);
        }
        Ok(self.statuses.remove(index))
    }

    // ---- tags -----------------------------------------------------------

    /// Tags in the order they were created.
    #[must_use]
    pub fn tags(&self) -> &[Tag] {
        &self.tags
    }

    /// The tag with this id.
    #[must_use]
    pub fn tag(&self, id: TagId) -> Option<&Tag> {
        self.tags.iter().find(|tag| tag.id == id)
    }

    /// Adds a tag at the end.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::EmptyName`] or [`WorkspaceError::DuplicateTagName`].
    pub fn add_tag(&mut self, name: &str, color: ProfileColor) -> Result<TagId> {
        self.add_tag_as(TagId::new(), name, color)
    }

    /// Adds a tag with an id chosen by the caller, so the UI can show it
    /// right away.
    ///
    /// # Errors
    ///
    /// As [`Workspace::add_tag`], or [`WorkspaceError::DuplicateId`] when the
    /// id is taken.
    pub fn add_tag_as(&mut self, id: TagId, name: &str, color: ProfileColor) -> Result<TagId> {
        let name = clean_name(name)?;
        self.ensure_tag_name_free(&name, None)?;
        if self.tag(id).is_some() {
            return Err(WorkspaceError::DuplicateId(id.to_string()));
        }
        self.tags.push(Tag { id, name, color });
        Ok(id)
    }

    /// Renames a tag. Changing only its case is fine.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::EmptyName`], [`WorkspaceError::TagNotFound`] or
    /// [`WorkspaceError::DuplicateTagName`].
    pub fn rename_tag(&mut self, id: TagId, name: &str) -> Result<()> {
        let name = clean_name(name)?;
        self.ensure_tag(id)?;
        self.ensure_tag_name_free(&name, Some(id))?;
        self.tag_mut(id)?.name = name;
        Ok(())
    }

    /// Changes a tag's color.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::TagNotFound`].
    pub fn set_tag_color(&mut self, id: TagId, color: ProfileColor) -> Result<()> {
        self.tag_mut(id)?.color = color;
        Ok(())
    }

    /// Removes a tag, taking it off every ticket and sub-ticket.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::TagNotFound`].
    pub fn remove_tag(&mut self, id: TagId) -> Result<Tag> {
        let index = self
            .tags
            .iter()
            .position(|tag| tag.id == id)
            .ok_or(WorkspaceError::TagNotFound(id))?;
        let strip = |ticket: &mut Ticket| ticket.tags.retain(|tag| *tag != id);
        for ticket in self
            .profiles
            .iter_mut()
            .flat_map(|profile| &mut profile.tickets)
        {
            visit_mut(ticket, &strip);
        }
        Ok(self.tags.remove(index))
    }

    /// Puts a tag on a ticket or sub-ticket, or takes it off. Doing what is
    /// already done changes nothing; new tags go at the end.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::TicketNotFound`] or [`WorkspaceError::TagNotFound`].
    pub fn set_ticket_tag(&mut self, ticket: TicketId, tag: TagId, on: bool) -> Result<()> {
        self.ensure_tag(tag)?;
        let ticket = self.ticket_mut(ticket)?;
        if !on {
            ticket.tags.retain(|existing| *existing != tag);
        } else if !ticket.tags.contains(&tag) {
            ticket.tags.push(tag);
        }
        Ok(())
    }

    // ---- tickets --------------------------------------------------------

    /// Finds a ticket or sub-ticket with its profile and parent.
    #[must_use]
    pub fn ticket(&self, id: TicketId) -> Option<TicketRef<'_>> {
        self.profiles.iter().find_map(|profile| {
            find_in(&profile.tickets, None, id).map(|(parent, ticket)| TicketRef {
                profile,
                parent,
                ticket,
            })
        })
    }

    /// Adds a ticket at the end of `place`.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::EmptyName`], [`WorkspaceError::KindCannotHold`] when
    /// the ticket under which it goes cannot hold anything, or the not-found
    /// error of `place` or `status`.
    pub fn add_ticket(
        &mut self,
        place: TicketPlace,
        title: &str,
        status: Option<StatusId>,
    ) -> Result<TicketId> {
        self.add_ticket_as(TicketId::new(), place, title, status)
    }

    /// Adds a ticket with an id chosen by the caller, so the UI can show it
    /// right away. In a profile it is a story; under a ticket it has that
    /// ticket's [`TicketKind::default_child`].
    ///
    /// # Errors
    ///
    /// As [`Workspace::add_ticket`], or [`WorkspaceError::DuplicateId`] when
    /// the id is taken.
    pub fn add_ticket_as(
        &mut self,
        id: TicketId,
        place: TicketPlace,
        title: &str,
        status: Option<StatusId>,
    ) -> Result<TicketId> {
        let title = clean_name(title)?;
        if let Some(status) = status {
            self.ensure_status(status)?;
        }
        if self.ticket(id).is_some() {
            return Err(WorkspaceError::DuplicateId(id.to_string()));
        }
        let kind = match place {
            TicketPlace::Profile(_) => TicketKind::default(),
            TicketPlace::Ticket(parent) => {
                let parent = self
                    .ticket(parent)
                    .ok_or(WorkspaceError::TicketNotFound(parent))?
                    .ticket
                    .kind;
                parent
                    .default_child()
                    .ok_or(WorkspaceError::KindCannotHold {
                        parent,
                        child: TicketKind::default(),
                    })?
            }
        };
        let ticket = Ticket {
            id,
            title,
            key: None,
            url: None,
            status,
            kind,
            tags: Vec::new(),
            icon: None,
            note: None,
            children: Vec::new(),
        };
        self.insert_ticket(place, usize::MAX, ticket)?;
        Ok(id)
    }

    /// Adds a ticket as it is, such as one imported from an older file.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::KindCannotHold`] or the not-found error of `place`.
    pub fn insert_ticket(
        &mut self,
        place: TicketPlace,
        index: usize,
        ticket: Ticket,
    ) -> Result<()> {
        let list = match place {
            TicketPlace::Profile(id) => &mut self.profile_mut(id)?.tickets,
            TicketPlace::Ticket(id) => {
                let parent = self.ticket_mut(id)?;
                ensure_holds(parent.kind, ticket.kind)?;
                &mut parent.children
            }
        };
        list.insert(index.min(list.len()), ticket);
        Ok(())
    }

    /// Sets the key of a ticket, such as `PROJ-123`; blank clears it.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::TicketNotFound`].
    pub fn set_ticket_key(&mut self, id: TicketId, key: &str) -> Result<()> {
        self.ticket_mut(id)?.key = clean_detail(key, MAX_KEY_LEN);
        Ok(())
    }

    /// Sets or clears a ticket's own address.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::TicketNotFound`].
    pub fn set_ticket_address(&mut self, id: TicketId, url: Option<TabUrl>) -> Result<()> {
        self.ticket_mut(id)?.url = url;
        Ok(())
    }

    /// Sets what kind of work a ticket is.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::TicketNotFound`], or
    /// [`WorkspaceError::KindCannotHold`] when its parent cannot hold the new
    /// kind or the new kind cannot hold its sub-tickets.
    pub fn set_ticket_kind(&mut self, id: TicketId, kind: TicketKind) -> Result<()> {
        let found = self.ticket(id).ok_or(WorkspaceError::TicketNotFound(id))?;
        if let Some(parent) = found.parent {
            ensure_holds(parent.kind, kind)?;
        }
        for child in &found.ticket.children {
            ensure_holds(kind, child.kind)?;
        }
        self.ticket_mut(id)?.kind = kind;
        Ok(())
    }

    /// Sets or clears a ticket's status.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::TicketNotFound`] or [`WorkspaceError::StatusNotFound`].
    pub fn set_ticket_status(&mut self, id: TicketId, status: Option<StatusId>) -> Result<()> {
        if let Some(status) = status {
            self.ensure_status(status)?;
        }
        self.ticket_mut(id)?.status = status;
        Ok(())
    }

    /// Moves a ticket to `index` of `place`, clamped to the end: within its
    /// profile, to another profile, or under a ticket as a sub-ticket.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::KindCannotHold`] when the new parent cannot hold the
    /// ticket's kind, or the not-found error of the ticket or `place`. Its
    /// sub-tickets move with it.
    pub fn move_ticket(&mut self, id: TicketId, place: TicketPlace, index: usize) -> Result<()> {
        let moving = self.ticket(id).ok_or(WorkspaceError::TicketNotFound(id))?;
        if let TicketPlace::Ticket(parent) = place {
            let target = self
                .ticket(parent)
                .ok_or(WorkspaceError::TicketNotFound(parent))?;
            ensure_holds(target.ticket.kind, moving.ticket.kind)?;
        } else if let TicketPlace::Profile(profile) = place {
            self.profile_index(profile)?;
        }
        let ticket = self.take_ticket(id)?;
        self.insert_ticket(place, index, ticket)
    }

    /// Removes a ticket with its sub-tickets.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::TicketNotFound`].
    pub fn remove_ticket(&mut self, id: TicketId) -> Result<Ticket> {
        let ticket = self.take_ticket(id)?;
        self.prune_pinned();
        Ok(ticket)
    }

    /// The address that opens a ticket: its own.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::TicketNotFound`] or [`WorkspaceError::NoTicketLink`].
    pub fn ticket_address(&self, id: TicketId) -> Result<&TabUrl> {
        let found = self.ticket(id).ok_or(WorkspaceError::TicketNotFound(id))?;
        found
            .ticket
            .url
            .as_ref()
            .ok_or(WorkspaceError::NoTicketLink)
    }

    // ---- notes ----------------------------------------------------------

    /// Finds a note with its profile.
    #[must_use]
    pub fn note(&self, id: NoteId) -> Option<(&Profile, &Note)> {
        self.profiles.iter().find_map(|profile| {
            profile
                .notes
                .iter()
                .find(|note| note.id == id)
                .map(|note| (profile, note))
        })
    }

    /// Adds an empty note at the end of a profile's notes.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::EmptyName`] or [`WorkspaceError::ProfileNotFound`].
    pub fn add_note(&mut self, profile: ProfileId, title: &str) -> Result<NoteId> {
        self.add_note_as(NoteId::new(), profile, title)
    }

    /// Adds a note with an id chosen by the caller.
    ///
    /// # Errors
    ///
    /// As [`Workspace::add_note`], or [`WorkspaceError::DuplicateId`] when
    /// the id is taken.
    pub fn add_note_as(&mut self, id: NoteId, profile: ProfileId, title: &str) -> Result<NoteId> {
        let title = clean_name(title)?;
        if self.note(id).is_some() {
            return Err(WorkspaceError::DuplicateId(id.to_string()));
        }
        self.profile_mut(profile)?.notes.push(Note {
            id,
            title,
            icon: None,
            body: None,
        });
        Ok(id)
    }

    /// Adds a note as it is, such as one imported from an older file.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::ProfileNotFound`].
    pub fn insert_note(&mut self, profile: ProfileId, note: Note) -> Result<()> {
        self.profile_mut(profile)?.notes.push(note);
        Ok(())
    }

    /// Moves a note to `index` of a profile's notes, clamped to the end.
    ///
    /// # Errors
    ///
    /// The not-found error of the note or the profile.
    pub fn move_note(&mut self, id: NoteId, profile: ProfileId, index: usize) -> Result<()> {
        self.profile_index(profile)?;
        let note = self.take_note(id)?;
        let notes = &mut self.profile_mut(profile)?.notes;
        notes.insert(index.min(notes.len()), note);
        Ok(())
    }

    /// Removes a note.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::NoteNotFound`].
    pub fn remove_note(&mut self, id: NoteId) -> Result<Note> {
        let note = self.take_note(id)?;
        self.prune_pinned();
        Ok(note)
    }

    // ---- any item -------------------------------------------------------

    /// Renames a ticket or note.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::EmptyName`], or the not-found error of `target`.
    pub fn rename(&mut self, target: Target, name: &str) -> Result<()> {
        match target {
            Target::Ticket(id) => {
                let name = clean_name(name)?;
                self.ticket_mut(id)?.title = name;
            }
            Target::Note(id) => {
                let name = clean_name(name)?;
                self.note_mut(id)?.title = name;
            }
        }
        Ok(())
    }

    /// Sets or clears the custom icon of a ticket or note.
    ///
    /// # Errors
    ///
    /// The not-found error of `target`.
    pub fn set_icon(&mut self, target: Target, icon: Option<Icon>) -> Result<()> {
        match target {
            Target::Ticket(id) => self.ticket_mut(id)?.icon = icon,
            Target::Note(id) => self.note_mut(id)?.icon = icon,
        }
        Ok(())
    }

    /// Sets the Markdown text of a ticket (its note) or a note (its body),
    /// trimmed; blank clears it.
    ///
    /// # Errors
    ///
    /// The not-found error of `owner`.
    pub fn set_text(&mut self, owner: TextOwner, text: &str) -> Result<()> {
        let text = clean_detail(text, MAX_NOTE_LEN);
        match owner {
            TextOwner::Ticket(id) => self.ticket_mut(id)?.note = text,
            TextOwner::Note(id) => self.note_mut(id)?.body = text,
        }
        Ok(())
    }

    /// The profile a ticket or note belongs to.
    #[must_use]
    pub fn target_profile(&self, target: Target) -> Option<&Profile> {
        match target {
            Target::Ticket(id) => self.ticket(id).map(|found| found.profile),
            Target::Note(id) => self.note(id).map(|(profile, _)| profile),
        }
    }

    // ---- pinned ---------------------------------------------------------

    /// Items pinned to the top of the sidebar, in order.
    #[must_use]
    pub fn pinned(&self) -> &[Target] {
        &self.pinned
    }

    /// Pins an item at the end; pinning it again changes nothing.
    ///
    /// # Errors
    ///
    /// The not-found error of `target`.
    pub fn pin(&mut self, target: Target) -> Result<()> {
        if !self.exists(target) {
            return Err(not_found(target));
        }
        if !self.pinned.contains(&target) {
            self.pinned.push(target);
        }
        Ok(())
    }

    /// Unpins an item; unpinning one that is not pinned changes nothing.
    pub fn unpin(&mut self, target: Target) {
        self.pinned.retain(|pinned| *pinned != target);
    }

    /// Moves a pinned item to `index`, clamped to the end.
    ///
    /// # Errors
    ///
    /// The not-found error of `target` when it is not pinned.
    pub fn move_pinned(&mut self, target: Target, index: usize) -> Result<()> {
        let Some(from) = self.pinned.iter().position(|pinned| *pinned == target) else {
            return Err(not_found(target));
        };
        self.pinned.remove(from);
        self.pinned.insert(index.min(self.pinned.len()), target);
        Ok(())
    }

    /// Checks the invariants a deserialized workspace must hold: at least
    /// one profile, unique ids, sub-tickets of kinds their parent can hold at
    /// any depth, known statuses and tags, and unique tag names.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::NoProfiles`], the first
    /// [`WorkspaceError::DuplicateId`], [`WorkspaceError::KindCannotHold`] or
    /// [`WorkspaceError::StatusNotFound`], [`WorkspaceError::TagNotFound`] or
    /// [`WorkspaceError::DuplicateTagName`]. A tag repeated on one ticket is a
    /// [`WorkspaceError::DuplicateId`].
    pub fn validate(&self) -> Result<()> {
        if self.profiles.is_empty() {
            return Err(WorkspaceError::NoProfiles);
        }
        let mut ids = HashSet::new();
        let mut unique = |id: String| {
            if ids.insert(id.clone()) {
                Ok(())
            } else {
                Err(WorkspaceError::DuplicateId(id))
            }
        };
        for status in &self.statuses {
            unique(status.id.to_string())?;
        }
        let mut names = HashSet::new();
        for tag in &self.tags {
            unique(tag.id.to_string())?;
            if !names.insert(tag.name.to_lowercase()) {
                return Err(WorkspaceError::DuplicateTagName(tag.name.clone()));
            }
        }
        for profile in &self.profiles {
            unique(profile.id.to_string())?;
            for ticket in &profile.tickets {
                self.check_ticket(ticket, &mut unique)?;
            }
            for note in &profile.notes {
                unique(note.id.to_string())?;
            }
        }
        Ok(())
    }

    // ---- internals ------------------------------------------------------

    fn check_ticket(
        &self,
        ticket: &Ticket,
        unique: &mut dyn FnMut(String) -> Result<()>,
    ) -> Result<()> {
        unique(ticket.id.to_string())?;
        if let Some(status) = ticket.status {
            self.ensure_status(status)?;
        }
        let mut seen = HashSet::new();
        for tag in &ticket.tags {
            self.ensure_tag(*tag)?;
            if !seen.insert(*tag) {
                return Err(WorkspaceError::DuplicateId(tag.to_string()));
            }
        }
        for child in &ticket.children {
            ensure_holds(ticket.kind, child.kind)?;
            self.check_ticket(child, unique)?;
        }
        Ok(())
    }

    fn profile_index(&self, id: ProfileId) -> Result<usize> {
        self.profiles
            .iter()
            .position(|profile| profile.id == id)
            .ok_or(WorkspaceError::ProfileNotFound(id))
    }

    fn profile_mut(&mut self, id: ProfileId) -> Result<&mut Profile> {
        self.profiles
            .iter_mut()
            .find(|profile| profile.id == id)
            .ok_or(WorkspaceError::ProfileNotFound(id))
    }

    fn ensure_status(&self, id: StatusId) -> Result<()> {
        self.status(id)
            .map(drop)
            .ok_or(WorkspaceError::StatusNotFound(id))
    }

    fn status_mut(&mut self, id: StatusId) -> Result<&mut Status> {
        self.statuses
            .iter_mut()
            .find(|status| status.id == id)
            .ok_or(WorkspaceError::StatusNotFound(id))
    }

    fn ensure_tag(&self, id: TagId) -> Result<()> {
        self.tag(id)
            .map(drop)
            .ok_or(WorkspaceError::TagNotFound(id))
    }

    /// Fails when another tag (not `except`) has this name, ignoring case.
    fn ensure_tag_name_free(&self, name: &str, except: Option<TagId>) -> Result<()> {
        let lower = name.to_lowercase();
        if self
            .tags
            .iter()
            .any(|tag| Some(tag.id) != except && tag.name.to_lowercase() == lower)
        {
            return Err(WorkspaceError::DuplicateTagName(name.to_owned()));
        }
        Ok(())
    }

    fn tag_mut(&mut self, id: TagId) -> Result<&mut Tag> {
        self.tags
            .iter_mut()
            .find(|tag| tag.id == id)
            .ok_or(WorkspaceError::TagNotFound(id))
    }

    fn ticket_mut(&mut self, id: TicketId) -> Result<&mut Ticket> {
        self.profiles
            .iter_mut()
            .find_map(|profile| find_in_mut(&mut profile.tickets, id))
            .ok_or(WorkspaceError::TicketNotFound(id))
    }

    fn note_mut(&mut self, id: NoteId) -> Result<&mut Note> {
        self.profiles
            .iter_mut()
            .flat_map(|profile| &mut profile.notes)
            .find(|note| note.id == id)
            .ok_or(WorkspaceError::NoteNotFound(id))
    }

    fn take_ticket(&mut self, id: TicketId) -> Result<Ticket> {
        self.profiles
            .iter_mut()
            .find_map(|profile| take_from(&mut profile.tickets, id))
            .ok_or(WorkspaceError::TicketNotFound(id))
    }

    fn take_note(&mut self, id: NoteId) -> Result<Note> {
        for profile in &mut self.profiles {
            if let Some(index) = profile.notes.iter().position(|note| note.id == id) {
                return Ok(profile.notes.remove(index));
            }
        }
        Err(WorkspaceError::NoteNotFound(id))
    }

    fn exists(&self, target: Target) -> bool {
        match target {
            Target::Ticket(id) => self.ticket(id).is_some(),
            Target::Note(id) => self.note(id).is_some(),
        }
    }

    /// Drops pinned items that no longer exist, after a removal.
    fn prune_pinned(&mut self) {
        let pinned = std::mem::take(&mut self.pinned);
        self.pinned = pinned
            .into_iter()
            .filter(|target| self.exists(*target))
            .collect();
    }
}

/// Fails when a ticket of kind `parent` cannot hold one of kind `child`.
fn ensure_holds(parent: TicketKind, child: TicketKind) -> Result<()> {
    if child.fits_under(parent) {
        Ok(())
    } else {
        Err(WorkspaceError::KindCannotHold { parent, child })
    }
}

/// Finds a ticket at any depth in `tickets`, with its parent.
fn find_in<'a>(
    tickets: &'a [Ticket],
    parent: Option<&'a Ticket>,
    id: TicketId,
) -> Option<(Option<&'a Ticket>, &'a Ticket)> {
    tickets.iter().find_map(|ticket| {
        if ticket.id == id {
            Some((parent, ticket))
        } else {
            find_in(&ticket.children, Some(ticket), id)
        }
    })
}

fn find_in_mut(tickets: &mut [Ticket], id: TicketId) -> Option<&mut Ticket> {
    tickets.iter_mut().find_map(|ticket| {
        if ticket.id == id {
            Some(ticket)
        } else {
            find_in_mut(&mut ticket.children, id)
        }
    })
}

/// Removes a ticket at any depth in `tickets` and returns it.
fn take_from(tickets: &mut Vec<Ticket>, id: TicketId) -> Option<Ticket> {
    if let Some(index) = tickets.iter().position(|ticket| ticket.id == id) {
        return Some(tickets.remove(index));
    }
    tickets
        .iter_mut()
        .find_map(|ticket| take_from(&mut ticket.children, id))
}

/// Applies `change` to a ticket and every ticket under it.
fn visit_mut(ticket: &mut Ticket, change: &dyn Fn(&mut Ticket)) {
    change(ticket);
    for child in &mut ticket.children {
        visit_mut(child, change);
    }
}

/// The not-found error of a target.
fn not_found(target: Target) -> WorkspaceError {
    match target {
        Target::Ticket(id) => WorkspaceError::TicketNotFound(id),
        Target::Note(id) => WorkspaceError::NoteNotFound(id),
    }
}

/// Longest ticket key kept, in characters.
pub const MAX_KEY_LEN: usize = 64;
/// Longest note kept, in characters.
pub const MAX_NOTE_LEN: usize = 20_000;

/// Trims a key or note and caps its length; `None` when blank.
#[must_use]
pub fn clean_detail(raw: &str, max: usize) -> Option<String> {
    let trimmed = raw.trim();
    (!trimmed.is_empty()).then(|| trimmed.chars().take(max).collect())
}

/// Trims a name and rejects it when blank.
fn clean_name(raw: &str) -> Result<String> {
    match raw.trim() {
        "" => Err(WorkspaceError::EmptyName),
        trimmed => Ok(trimmed.to_owned()),
    }
}

#[cfg(test)]
mod tests;
