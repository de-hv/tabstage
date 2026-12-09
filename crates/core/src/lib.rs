//! Pure domain model for Tabstage.
//!
//! This crate does no IO. It holds the workspace model: statuses, tags, and
//! profiles that hold tickets and notes.

pub mod browser;
pub mod icon;
pub mod ids;
pub mod profile;
pub mod url;
pub mod workspace;

pub use browser::{BrowserId, BrowserIdError};
pub use icon::{Icon, IconError, MAX_TEXT_ICON};
pub use ids::{NoteId, ProfileId, StatusId, TabId, TagId, TicketId};
pub use profile::{DEFAULT_PROFILE_NAME, PROFILE_COLORS, Profile, ProfileColor, ProfileColorError};
pub use url::{TabUrl, TabUrlError};
pub use workspace::{
    MAX_KEY_LEN, MAX_NOTE_LEN, MergeReport, Note, Status, Tag, Target, TextOwner, Ticket,
    TicketKind, TicketPlace, TicketRef, Workspace, WorkspaceError, clean_detail,
};
