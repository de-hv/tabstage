//! Saves and loads the Tabstage workspace as one JSON file.
//!
//! The file lives in a local folder. Writes are atomic (temp file + rename),
//! and [`FileStore`] refuses to overwrite a file that something else changed
//! since it was last read, so no work is silently lost.

mod legacy;
mod migrate;

pub use legacy::{
    ImportSummary, LegacyItem, LegacyKind, LegacyProfile, LegacyTree, Role, import_legacy,
    read_legacy,
};
pub use migrate::MigratedBinding;

use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tabstage_core::{Workspace, WorkspaceError};
use thiserror::Error;

/// Value of the `app` field this build writes.
pub const APP: &str = "tabstage";

/// Value of the `app` field in files written before the app was renamed.
/// They still open, and the next save writes [`APP`].
pub const LEGACY_APP: &str = "tabstage-desktop";

/// Whether a file's header marks it as a Tabstage data file.
///
/// The browser extension's board exports also use `"app": "tabstage"`, but
/// they have no `workspace`, so a file with the current name must have one.
fn is_tabstage_file(app: Option<&str>, has_workspace: bool) -> bool {
    match app {
        Some(LEGACY_APP) => true,
        Some(APP) => has_workspace,
        _ => false,
    }
}

/// Version of the file format this build writes.
pub const FORMAT_VERSION: u32 = 8;

/// First version with tickets. Older files are imported, not opened; newer
/// ones up to [`FORMAT_VERSION`] are upgraded when they are opened.
pub const TICKETS_VERSION: u32 = 5;

/// App-wide settings shared by every machine. Empty for now: browser
/// choices are machine-local since format 2.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {}

/// Everything saved in the data file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Document {
    /// App settings.
    pub settings: Settings,
    /// Statuses, and profiles with their tickets and notes.
    pub workspace: Workspace,
}

/// Errors from reading or writing the data file.
#[derive(Debug, Error)]
pub enum StoreError {
    /// The file system refused a read or write.
    #[error("could not access {path}")]
    Io {
        /// File or folder involved.
        path: PathBuf,
        /// Underlying error.
        #[source]
        source: io::Error,
    },
    /// The file is not valid JSON or does not match the format.
    #[error("data file is not valid")]
    Parse(#[source] serde_json::Error),
    /// The JSON file was not written by Tabstage.
    #[error("file is not a Tabstage data file")]
    NotTabstage,
    /// The file was written by a newer version of the app.
    #[error("data file version {0} is newer than this app supports: update Tabstage to open it")]
    UnsupportedVersion(u32),
    /// The file has a Tabstage header but its content cannot be read.
    #[error("file looks like a Tabstage data file but its content is damaged")]
    Damaged,
    /// The file is already in a current format: it is opened, not imported.
    #[error("data file version {0} is a current data file and opens instead of being imported")]
    CurrentFormat(u32),
    /// The file is from before tickets (version 1 to 4): it is imported, not
    /// opened (see [`read_legacy`]).
    #[error("data file version {0} is from before tickets and needs to be imported")]
    Legacy(u32),
    /// The file breaks a workspace rule, such as an id used twice.
    #[error("data file has invalid content")]
    Invalid(#[from] WorkspaceError),
    /// The file changed on disk (for example from another device) since it
    /// was last loaded or saved here.
    #[error("data file changed on disk since it was last loaded")]
    Conflict,
}

/// Result type for store operations.
pub type Result<T> = std::result::Result<T, StoreError>;

/// Serializes a document to the pretty JSON written to disk.
#[must_use]
pub fn to_json(document: &Document) -> String {
    let file = FileRef {
        app: APP,
        version: FORMAT_VERSION,
        settings: &document.settings,
        workspace: &document.workspace,
    };
    let mut text = serde_json::to_string_pretty(&file)
        .expect("document serialization cannot fail: no maps with non-string keys");
    text.push('\n');
    text
}

/// Parses and validates a data file.
///
/// # Errors
///
/// [`StoreError::Parse`], [`StoreError::NotTabstage`],
/// [`StoreError::UnsupportedVersion`], [`StoreError::Legacy`] or
/// [`StoreError::Invalid`].
pub fn from_json(text: &str) -> Result<Document> {
    from_json_versioned(text).map(|upgraded| upgraded.document)
}

/// A data file read into the current format, and the format it was in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Upgraded {
    /// Format version of the file as it was.
    pub version: u32,
    /// Its content, in the shape this build works with.
    pub document: Document,
}

/// Reads any Tabstage data file with tickets (formats
/// [`TICKETS_VERSION`] to [`FORMAT_VERSION`]) into the current format, in
/// memory. Nothing is written and the file is not changed in any way.
///
/// A file from before tickets is [`StoreError::Legacy`]: use
/// [`read_legacy`] for it.
///
/// # Errors
///
/// [`StoreError::Io`] when it cannot be read, [`StoreError::NotTabstage`]
/// when it is not JSON or was not written by Tabstage,
/// [`StoreError::UnsupportedVersion`], [`StoreError::Legacy`],
/// [`StoreError::Damaged`] or [`StoreError::Invalid`].
pub fn read_upgraded(path: &Path) -> Result<Upgraded> {
    let bytes = fs::read(path).map_err(|source| StoreError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    upgrade_text(&String::from_utf8_lossy(&bytes))
}

/// [`read_upgraded`] for text already read.
///
/// # Errors
///
/// As [`read_upgraded`], except [`StoreError::Io`].
pub fn upgrade_text(text: &str) -> Result<Upgraded> {
    from_json_versioned(text).map_err(|error| match error {
        StoreError::Parse(_) => match serde_json::from_str::<Header>(text) {
            Ok(_) => StoreError::Damaged,
            Err(_) => StoreError::NotTabstage,
        },
        other => other,
    })
}

fn from_json_versioned(text: &str) -> Result<Upgraded> {
    let header: Header = serde_json::from_str(text).map_err(StoreError::Parse)?;
    if !is_tabstage_file(header.app.as_deref(), header.workspace.is_some()) {
        return Err(StoreError::NotTabstage);
    }
    if header.version > FORMAT_VERSION {
        return Err(StoreError::UnsupportedVersion(header.version));
    }
    if header.version < TICKETS_VERSION {
        return Err(StoreError::Legacy(header.version));
    }
    let file: FileOwned = if header.version < FORMAT_VERSION {
        // Version 6 differs from 7 by optional tags only; every older
        // version still holds the `ticket` kind that version 8 renamed.
        let mut value: serde_json::Value = serde_json::from_str(text).map_err(StoreError::Parse)?;
        if header.version == TICKETS_VERSION {
            migrate::upgrade_v5(&mut value);
        }
        migrate::upgrade_v7(&mut value);
        serde_json::from_value(value).map_err(StoreError::Parse)?
    } else {
        serde_json::from_str(text).map_err(StoreError::Parse)?
    };
    file.workspace.validate()?;
    Ok(Upgraded {
        version: header.version,
        document: Document {
            settings: file.settings,
            workspace: file.workspace,
        },
    })
}

/// The fields read first, to reject foreign or newer files before parsing
/// the rest.
#[derive(Deserialize)]
struct Header {
    app: Option<String>,
    #[serde(default)]
    version: u32,
    #[serde(default)]
    workspace: Option<serde::de::IgnoredAny>,
}

#[derive(Serialize)]
struct FileRef<'a> {
    app: &'a str,
    version: u32,
    settings: &'a Settings,
    workspace: &'a Workspace,
}

#[derive(Deserialize)]
struct FileOwned {
    #[serde(default)]
    settings: Settings,
    workspace: Workspace,
}

/// What this store last saw on disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Seen {
    Missing,
    Content(u64),
}

/// The data file at one path.
#[derive(Debug)]
pub struct FileStore {
    path: PathBuf,
    last_seen: Option<Seen>,
}

impl FileStore {
    /// A store for the file at `path`. Nothing is read until [`Self::load`].
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            last_seen: None,
        }
    }

    /// Path of the data file.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Reads the file. Returns `None` when it does not exist yet.
    ///
    /// # Errors
    ///
    /// [`StoreError::Io`] or any error from [`from_json`].
    pub fn load(&mut self) -> Result<Option<Document>> {
        let Some(bytes) = self.read()? else {
            self.last_seen = Some(Seen::Missing);
            return Ok(None);
        };
        let text = String::from_utf8_lossy(&bytes);
        let document = from_json(&text)?;
        self.last_seen = Some(Seen::Content(fingerprint(&bytes)));
        Ok(Some(document))
    }

    /// Writes the document atomically.
    ///
    /// # Errors
    ///
    /// [`StoreError::Conflict`] when the file changed on disk since the last
    /// load or save (or exists and was never loaded), and [`StoreError::Io`]
    /// when writing fails.
    pub fn save(&mut self, document: &Document) -> Result<()> {
        if self.last_seen != Some(self.on_disk()?) {
            return Err(StoreError::Conflict);
        }
        self.force_save(document)
    }

    /// Writes the document even if the file changed on disk.
    ///
    /// # Errors
    ///
    /// [`StoreError::Io`] when writing fails.
    pub fn force_save(&mut self, document: &Document) -> Result<()> {
        let text = to_json(document);
        self.back_up_older_version()?;
        self.write_atomic(text.as_bytes())?;
        self.last_seen = Some(Seen::Content(fingerprint(text.as_bytes())));
        Ok(())
    }

    /// Whether the file on disk differs from what this store last saw.
    ///
    /// # Errors
    ///
    /// [`StoreError::Io`] when the file cannot be read.
    pub fn has_external_change(&self) -> Result<bool> {
        Ok(self.last_seen != Some(self.on_disk()?))
    }

    fn on_disk(&self) -> Result<Seen> {
        Ok(match self.read()? {
            Some(bytes) => Seen::Content(fingerprint(&bytes)),
            None => Seen::Missing,
        })
    }

    fn read(&self) -> Result<Option<Vec<u8>>> {
        match fs::read(&self.path) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(source) => Err(self.io_error(source)),
        }
    }

    /// Writes to a temp file in the same folder, flushes it to disk and
    /// renames it over the data file, so readers never see half a file.
    fn write_atomic(&self, bytes: &[u8]) -> Result<()> {
        let dir = match self.path.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => parent,
            _ => Path::new("."),
        };
        fs::create_dir_all(dir).map_err(|source| StoreError::Io {
            path: dir.to_path_buf(),
            source,
        })?;
        let mut temp = tempfile::Builder::new()
            .prefix(".workspace-")
            .suffix(".tmp")
            .tempfile_in(dir)
            .map_err(|source| self.io_error(source))?;
        temp.write_all(bytes)
            .and_then(|()| temp.as_file().sync_all())
            .map_err(|source| self.io_error(source))?;
        temp.persist(&self.path)
            .map_err(|err| self.io_error(err.error))?;
        Ok(())
    }

    /// Before an older Tabstage file is replaced, copies its exact bytes to
    /// `{stem}.v{version}-backup.json` beside it (`-backup-2`, `-backup-3`...
    /// when that name holds different bytes; a backup with identical bytes is
    /// reused). Decided from the bytes on disk now, so it holds no state.
    /// Missing, foreign, unparseable and same-or-newer files are skipped.
    fn back_up_older_version(&self) -> Result<()> {
        let Some(bytes) = self.read()? else {
            return Ok(());
        };
        let Ok(header) = serde_json::from_slice::<Header>(&bytes) else {
            return Ok(());
        };
        if !is_tabstage_file(header.app.as_deref(), header.workspace.is_some())
            || header.version >= FORMAT_VERSION
        {
            return Ok(());
        }
        let dir = match self.path.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => parent,
            _ => Path::new("."),
        };
        let stem = self.path.file_stem().map_or_else(
            || "workspace".to_owned(),
            |stem| stem.to_string_lossy().into_owned(),
        );
        let version = header.version;
        let mut copy = 1;
        loop {
            let name = if copy == 1 {
                format!("{stem}.v{version}-backup.json")
            } else {
                format!("{stem}.v{version}-backup-{copy}.json")
            };
            let backup = dir.join(name);
            let io = |source| StoreError::Io {
                path: backup.clone(),
                source,
            };
            match fs::read(&backup) {
                Ok(existing) if existing == bytes => return Ok(()),
                Ok(_) => {}
                Err(err) if err.kind() == io::ErrorKind::NotFound => {
                    let mut temp = tempfile::Builder::new()
                        .prefix(".backup-")
                        .suffix(".tmp")
                        .tempfile_in(dir)
                        .map_err(io)?;
                    temp.write_all(&bytes)
                        .and_then(|()| temp.as_file().sync_all())
                        .map_err(io)?;
                    match temp.persist_noclobber(&backup) {
                        Ok(_) => {
                            // Best effort: make the new directory entry durable.
                            if let Ok(folder) = fs::File::open(dir) {
                                let _ = folder.sync_all();
                            }
                            return Ok(());
                        }
                        // Someone created it meanwhile: look at it again.
                        Err(err) if err.error.kind() == io::ErrorKind::AlreadyExists => continue,
                        Err(err) => return Err(io(err.error)),
                    }
                }
                Err(source) => return Err(io(source)),
            }
            copy += 1;
        }
    }

    fn io_error(&self, source: io::Error) -> StoreError {
        StoreError::Io {
            path: self.path.clone(),
            source,
        }
    }
}

/// Cheap content hash, only compared within one run of the app.
fn fingerprint(bytes: &[u8]) -> u64 {
    let mut hasher = DefaultHasher::new();
    bytes.hash(&mut hasher);
    hasher.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tabstage_core::{Icon, ProfileColor, Target, TextOwner, TicketKind, TicketPlace};

    fn sample() -> Document {
        let mut workspace = Workspace::new();
        let work = workspace.add_profile("Trabajo").expect("profile");
        let status = workspace
            .add_status("In TEST", ProfileColor::new(3).expect("color"))
            .expect("status");
        let ticket = workspace
            .add_ticket(
                TicketPlace::Profile(work),
                "Carrier Commissions",
                Some(status),
            )
            .expect("ticket");
        workspace.set_ticket_key(ticket, "CAR-5899").expect("key");
        let child = workspace
            .add_ticket(TicketPlace::Ticket(ticket), "Money card", None)
            .expect("child");
        workspace
            .set_ticket_kind(child, TicketKind::Task)
            .expect("kind");
        workspace
            .set_icon(
                Target::Ticket(ticket),
                Some(Icon::text("142").expect("icon")),
            )
            .expect("icon");
        workspace
            .set_profile_color(work, ProfileColor::from_hex("#ff6a3d").expect("hex"))
            .expect("color");
        let note = workspace.add_note(work, "Standup").expect("note");
        workspace
            .set_text(TextOwner::Note(note), "Talk about CAR-5899")
            .expect("body");
        Document {
            settings: Settings::default(),
            workspace,
        }
    }

    fn store_in(dir: &tempfile::TempDir) -> FileStore {
        FileStore::new(dir.path().join("workspace.json"))
    }

    #[test]
    fn load_missing_file_returns_none() {
        let dir = tempfile::tempdir().expect("tempdir");
        assert!(store_in(&dir).load().expect("load").is_none());
    }

    #[test]
    fn saved_document_loads_back_in_a_new_store() {
        let dir = tempfile::tempdir().expect("tempdir");
        let document = sample();
        let mut first = store_in(&dir);
        first.load().expect("load");

        first.save(&document).expect("save");

        assert_eq!(store_in(&dir).load().expect("load"), Some(document));
    }

    #[test]
    fn save_creates_missing_folders_and_leaves_no_temp_files() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut store = FileStore::new(dir.path().join("sync/Tabstage/workspace.json"));
        store.load().expect("load");

        store.save(&sample()).expect("save");

        let names: Vec<_> = fs::read_dir(dir.path().join("sync/Tabstage"))
            .expect("read dir")
            .map(|entry| entry.expect("entry").file_name())
            .collect();
        assert_eq!(names, ["workspace.json"]);
    }

    #[test]
    fn json_round_trip_keeps_the_document() {
        let document = sample();
        assert_eq!(from_json(&to_json(&document)).expect("parse"), document);
    }

    #[test]
    fn from_json_rejects_other_apps_files() {
        let result = from_json(r#"{"app":"tabstage","version":1,"statuses":[],"board":{}}"#);
        assert!(matches!(result, Err(StoreError::NotTabstage)));
    }

    #[test]
    fn files_saved_before_the_rename_still_open() {
        let document = sample();
        let text = to_json(&document).replace(
            &format!(r#""app": "{APP}""#),
            &format!(r#""app": "{LEGACY_APP}""#),
        );
        assert!(text.contains(LEGACY_APP));

        assert_eq!(from_json(&text).expect("open"), document);
    }

    #[test]
    fn from_json_rejects_newer_versions() {
        let result = from_json(r#"{"app":"tabstage","version":99,"workspace":{}}"#);
        assert!(matches!(result, Err(StoreError::UnsupportedVersion(99))));
    }

    #[test]
    fn files_from_before_tickets_are_reported_as_legacy() {
        for version in 1..=4 {
            let text =
                format!(r#"{{"app":"tabstage-desktop","version":{version},"workspace":{{}}}}"#);
            assert!(matches!(from_json(&text), Err(StoreError::Legacy(v)) if v == version));
        }
    }

    #[test]
    fn version_5_files_open_with_their_links_moved_into_notes() {
        let text = r#"{"app":"tabstage-desktop","version":5,"workspace":{"profiles":[
            {"id":"0b8f4a52-0d43-4f4e-9d70-1f4f3f0e9a11","name":"Work","color":2,
             "tickets":[{"id":"6a2e9f3c-6c4c-4b8e-9a51-2b7d3c1e8f22","title":"T",
               "links":[{"id":"9c1d2e3f-4a5b-4c6d-8e7f-0a1b2c3d4e55","url":"https://a.dev/","title":"PR"}]}]}
        ]}}"#;

        let document = from_json(text).expect("open");

        let ticket = &document.workspace.profiles()[0].tickets[0];
        assert_eq!(ticket.note.as_deref(), Some("- [PR](<https://a.dev/>)"));
    }

    #[test]
    fn version_6_files_open_unchanged() {
        let text = r#"{"app":"tabstage","version":6,"workspace":{"profiles":[
            {"id":"0b8f4a52-0d43-4f4e-9d70-1f4f3f0e9a11","name":"Work","color":2,
             "tickets":[{"id":"6a2e9f3c-6c4c-4b8e-9a51-2b7d3c1e8f22","title":"T","note":"- [PR](<https://a.dev/>)"}]}
        ]}}"#;

        let document = from_json(text).expect("open");

        let ticket = &document.workspace.profiles()[0].tickets[0];
        assert_eq!(ticket.note.as_deref(), Some("- [PR](<https://a.dev/>)"));
        assert!(ticket.tags.is_empty() && document.workspace.tags().is_empty());
    }

    #[test]
    fn version_7_round_trip_keeps_tags_and_files_without_tags_have_no_fields() {
        let mut document = sample();
        let plain = to_json(&document);
        assert!(!plain.contains("\"tags\""), "{plain}");

        let tag = document
            .workspace
            .add_tag("urgent", ProfileColor::new(2).expect("color"))
            .expect("tag");
        let ticket = document.workspace.profiles()[1].tickets[0].id;
        let child = document.workspace.profiles()[1].tickets[0].children[0].id;
        for id in [ticket, child] {
            document
                .workspace
                .set_ticket_tag(id, tag, true)
                .expect("assign");
        }

        let text = to_json(&document);

        assert!(text.contains(&format!(r#""version": {FORMAT_VERSION}"#)));
        assert_eq!(from_json(&text).expect("parse"), document);
    }

    #[test]
    fn version_7_kinds_are_mapped_and_sub_tickets_a_story_cannot_hold_become_tasks() {
        let text = r#"{"app":"tabstage","version":7,"workspace":{"profiles":[
            {"id":"0b8f4a52-0d43-4f4e-9d70-1f4f3f0e9a11","name":"Work","color":2,
             "tickets":[
              {"id":"6a2e9f3c-6c4c-4b8e-9a51-2b7d3c1e8f22","title":"No kind",
               "children":[
                {"id":"6a2e9f3c-6c4c-4b8e-9a51-2b7d3c1e8f23","title":"Bug","kind":"bug"},
                {"id":"6a2e9f3c-6c4c-4b8e-9a51-2b7d3c1e8f24","title":"Spike","kind":"spike"},
                {"id":"6a2e9f3c-6c4c-4b8e-9a51-2b7d3c1e8f25","title":"Old","kind":"ticket"}]},
              {"id":"6a2e9f3c-6c4c-4b8e-9a51-2b7d3c1e8f26","title":"Explicit","kind":"ticket"},
              {"id":"6a2e9f3c-6c4c-4b8e-9a51-2b7d3c1e8f27","title":"Task with child","kind":"task",
               "children":[{"id":"6a2e9f3c-6c4c-4b8e-9a51-2b7d3c1e8f28","title":"Task","kind":"task"}]}
             ]}
        ]}}"#;

        let document = from_json(text).expect("open");

        let tickets = &document.workspace.profiles()[0].tickets;
        let kinds = |ticket: &tabstage_core::Ticket| {
            ticket
                .children
                .iter()
                .map(|child| child.kind)
                .collect::<Vec<_>>()
        };
        assert_eq!(tickets[0].kind, TicketKind::Story);
        assert_eq!(
            kinds(&tickets[0]),
            [TicketKind::Bug, TicketKind::Spike, TicketKind::Task]
        );
        assert_eq!(tickets[1].kind, TicketKind::Story);
        assert_eq!(tickets[2].kind, TicketKind::Story);
        assert_eq!(kinds(&tickets[2]), [TicketKind::Task]);
    }

    #[test]
    fn files_from_a_future_version_are_refused_rather_than_losing_tags() {
        let text = format!(
            r#"{{"app":"tabstage","version":{},"workspace":{{"profiles":[]}}}}"#,
            FORMAT_VERSION + 1
        );
        assert!(matches!(
            from_json(&text),
            Err(StoreError::UnsupportedVersion(v)) if v == FORMAT_VERSION + 1
        ));
        assert_eq!(FORMAT_VERSION, 8);
    }

    #[test]
    fn from_json_rejects_malformed_json() {
        assert!(matches!(from_json("{nope"), Err(StoreError::Parse(_))));
    }

    #[test]
    fn from_json_rejects_invalid_workspace() {
        let text = r#"{"app":"tabstage","version":7,"workspace":{"profiles":[]}}"#;
        assert!(matches!(
            from_json(text),
            Err(StoreError::Invalid(WorkspaceError::NoProfiles))
        ));
    }

    #[test]
    fn save_refuses_to_overwrite_a_change_from_another_device() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut store = store_in(&dir);
        store.load().expect("load");
        store.save(&sample()).expect("first save");
        fs::write(store.path(), to_json(&Document::default())).expect("external write");

        assert!(matches!(store.save(&sample()), Err(StoreError::Conflict)));
        assert!(store.has_external_change().expect("check"));
    }

    #[test]
    fn force_save_overwrites_and_clears_the_conflict() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut store = store_in(&dir);
        store.load().expect("load");
        store.save(&sample()).expect("first save");
        fs::write(store.path(), to_json(&Document::default())).expect("external write");

        store.force_save(&sample()).expect("force");

        assert!(!store.has_external_change().expect("check"));
        store.save(&sample()).expect("save after force");
    }

    #[test]
    fn save_without_loading_an_existing_file_is_a_conflict() {
        let dir = tempfile::tempdir().expect("tempdir");
        fs::write(dir.path().join("workspace.json"), to_json(&sample())).expect("write");
        assert!(matches!(
            store_in(&dir).save(&sample()),
            Err(StoreError::Conflict)
        ));
    }

    #[test]
    fn file_format_snapshot() {
        insta::assert_snapshot!(to_json_redacted(&sample()));
    }

    fn to_json_redacted(document: &Document) -> String {
        let mut value: serde_json::Value = serde_json::from_str(&to_json(document)).expect("json");
        redact_ids(&mut value);
        serde_json::to_string_pretty(&value).expect("json")
    }

    /// Replaces random UUIDs so the snapshot is stable.
    fn redact_ids(value: &mut serde_json::Value) {
        match value {
            serde_json::Value::Object(map) => {
                for (key, inner) in map.iter_mut() {
                    if (key == "id" || key == "status") && inner.is_string() {
                        *inner = serde_json::Value::from("[uuid]");
                    } else {
                        redact_ids(inner);
                    }
                }
            }
            serde_json::Value::Array(items) => items.iter_mut().for_each(redact_ids),
            _ => {}
        }
    }

    fn old_file(version: u32, doc: &Document) -> String {
        let mut value: serde_json::Value = serde_json::from_str(&to_json(doc)).expect("json");
        value["version"] = version.into();
        serde_json::to_string_pretty(&value).expect("json")
    }

    fn backups(dir: &tempfile::TempDir) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir.path())
            .expect("dir")
            .map(|entry| {
                entry
                    .expect("entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .filter(|name| name.contains("-backup"))
            .collect();
        names.sort();
        names
    }

    fn upgrade_keeps_everything(version: u32) {
        let dir = tempfile::tempdir().expect("dir");
        let doc = sample();
        let original = old_file(version, &doc);
        let path = dir.path().join("workspace.json");
        fs::write(&path, &original).expect("write");
        let mut store = FileStore::new(&path);
        let loaded = store.load().expect("load").expect("document");
        assert!(backups(&dir).is_empty(), "loading must not write");
        assert_eq!(fs::read_to_string(&path).expect("read"), original);

        store.save(&loaded).expect("save");
        let name = format!("workspace.v{version}-backup.json");
        assert_eq!(backups(&dir), vec![name.clone()]);
        assert_eq!(
            fs::read(dir.path().join(name)).expect("backup"),
            original.as_bytes()
        );
        let upgraded = FileStore::new(&path)
            .load()
            .expect("load")
            .expect("document");
        assert_eq!(upgraded, loaded);
        assert_eq!(upgraded, doc);
        assert!(
            fs::read_to_string(&path)
                .expect("read")
                .contains(&format!(r#""version": {FORMAT_VERSION}"#))
        );

        store.save(&loaded).expect("second save");
        assert_eq!(backups(&dir).len(), 1);
    }

    #[test]
    fn first_save_of_a_v7_file_leaves_an_exact_backup() {
        upgrade_keeps_everything(7);
    }

    #[test]
    fn first_save_of_a_v6_file_leaves_an_exact_backup() {
        upgrade_keeps_everything(6);
    }

    #[test]
    fn first_save_of_a_v5_file_leaves_an_exact_backup() {
        upgrade_keeps_everything(5);
    }

    #[test]
    fn a_different_existing_backup_is_never_overwritten() {
        let dir = tempfile::tempdir().expect("dir");
        let original = old_file(6, &sample());
        let path = dir.path().join("workspace.json");
        fs::write(&path, &original).expect("write");
        let first = dir.path().join("workspace.v6-backup.json");
        fs::write(&first, "something else").expect("write");
        let mut store = FileStore::new(&path);
        let loaded = store.load().expect("load").expect("document");
        store.save(&loaded).expect("save");
        assert_eq!(fs::read_to_string(&first).expect("read"), "something else");
        let second = dir.path().join("workspace.v6-backup-2.json");
        assert_eq!(fs::read(second).expect("backup"), original.as_bytes());
        assert_eq!(backups(&dir).len(), 2);
    }

    #[test]
    fn an_identical_existing_backup_is_reused() {
        let dir = tempfile::tempdir().expect("dir");
        let original = old_file(6, &sample());
        let path = dir.path().join("workspace.json");
        fs::write(&path, &original).expect("write");
        fs::write(dir.path().join("workspace.v6-backup.json"), &original).expect("write");
        fs::write(dir.path().join("workspace.v6-backup-2.json"), "other").expect("write");
        let mut store = FileStore::new(&path);
        let loaded = store.load().expect("load").expect("document");
        store.save(&loaded).expect("save");
        assert_eq!(backups(&dir).len(), 2);
    }

    #[test]
    fn saving_a_current_file_makes_no_backup() {
        let dir = tempfile::tempdir().expect("dir");
        let mut store = store_in(&dir);
        assert!(store.load().expect("load").is_none());
        store.save(&sample()).expect("save");
        store.save(&sample()).expect("save");
        assert!(backups(&dir).is_empty());
    }

    #[test]
    fn force_save_backs_up_an_older_file_too() {
        let dir = tempfile::tempdir().expect("dir");
        let original = old_file(6, &sample());
        let path = dir.path().join("workspace.json");
        fs::write(&path, &original).expect("write");
        let mut store = FileStore::new(&path);
        store.force_save(&sample()).expect("force save");
        let backup = dir.path().join("workspace.v6-backup.json");
        assert_eq!(fs::read(backup).expect("backup"), original.as_bytes());
    }

    #[test]
    fn foreign_files_get_no_backup() {
        let dir = tempfile::tempdir().expect("dir");
        let path = dir.path().join("workspace.json");
        for text in [
            "{nope",
            r#"{"app":"other","version":1}"#,
            r#"{"app":"tabstage","version":2}"#,
        ] {
            fs::write(&path, text).expect("write");
            FileStore::new(&path).force_save(&sample()).expect("save");
        }
        assert!(backups(&dir).is_empty());
    }

    #[test]
    fn a_failed_backup_leaves_the_original_untouched() {
        let dir = tempfile::tempdir().expect("dir");
        let original = old_file(6, &sample());
        let path = dir.path().join("workspace.json");
        fs::write(&path, &original).expect("write");
        // A directory squats on the backup name, so it cannot be read or reused.
        fs::create_dir(dir.path().join("workspace.v6-backup.json")).expect("dir");
        let mut store = FileStore::new(&path);
        let loaded = store.load().expect("load").expect("document");
        assert!(matches!(store.save(&loaded), Err(StoreError::Io { .. })));
        assert!(matches!(
            store.force_save(&loaded),
            Err(StoreError::Io { .. })
        ));
        assert_eq!(fs::read_to_string(&path).expect("read"), original);
    }

    #[cfg(unix)]
    #[test]
    fn an_unwritable_folder_fails_before_the_original_changes() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().expect("dir");
        let original = old_file(6, &sample());
        let path = dir.path().join("workspace.json");
        fs::write(&path, &original).expect("write");
        let mut store = FileStore::new(&path);
        let loaded = store.load().expect("load").expect("document");
        fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o555)).expect("chmod");
        let result = store.save(&loaded);
        let can_write = fs::File::create(dir.path().join("probe")).is_ok();
        fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o755)).expect("chmod");
        if !can_write {
            assert!(matches!(result, Err(StoreError::Io { .. })));
        }
        assert_eq!(fs::read_to_string(&path).expect("read"), original);
        assert!(backups(&dir).is_empty());
    }

    #[test]
    fn reading_an_old_file_upgrades_it_in_memory_and_never_writes() {
        for version in [5, 6, 7] {
            let dir = tempfile::tempdir().expect("dir");
            let doc = sample();
            let original = old_file(version, &doc);
            let path = dir.path().join("copy.json");
            fs::write(&path, &original).expect("write");

            let read = read_upgraded(&path).expect("read");

            assert_eq!(read.version, version);
            assert_eq!(read.document, doc);
            assert_eq!(fs::read(&path).expect("read"), original.as_bytes());
            assert!(backups(&dir).is_empty());
            assert_eq!(fs::read_dir(dir.path()).expect("dir").count(), 1);
        }
    }

    #[test]
    fn the_v7_sample_is_read_unchanged_on_disk() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/workspace-v7.json");
        let before = fs::read(&path).expect("sample");

        let read = read_upgraded(&path).expect("read");

        assert_eq!(read.version, 7);
        assert!(!read.document.workspace.profiles().is_empty());
        assert_eq!(fs::read(&path).expect("sample"), before);
    }

    #[test]
    fn reading_a_current_file_reports_its_version() {
        let dir = tempfile::tempdir().expect("dir");
        let path = dir.path().join("a.json");
        fs::write(&path, to_json(&sample())).expect("write");

        assert_eq!(read_upgraded(&path).expect("read").version, FORMAT_VERSION);
    }

    #[test]
    fn reading_has_clear_errors() {
        let dir = tempfile::tempdir().expect("dir");
        let path = dir.path().join("a.json");
        let newer = old_file(FORMAT_VERSION + 1, &sample());
        fs::write(&path, &newer).expect("write");
        let error = read_upgraded(&path).expect_err("newer");
        assert!(matches!(error, StoreError::UnsupportedVersion(v) if v == FORMAT_VERSION + 1));
        assert!(error.to_string().contains("newer"));

        fs::write(&path, "this is not json").expect("write");
        assert!(matches!(read_upgraded(&path), Err(StoreError::NotTabstage)));
        fs::write(&path, r#"{"hello": 1}"#).expect("write");
        assert!(matches!(read_upgraded(&path), Err(StoreError::NotTabstage)));
        fs::write(
            &path,
            r#"{"app":"tabstage","version":7,"workspace":{"x":1}}"#,
        )
        .expect("write");
        assert!(matches!(read_upgraded(&path), Err(StoreError::Damaged)));
        fs::write(&path, r#"{"app":"tabstage","version":3,"workspace":{}}"#).expect("write");
        assert!(matches!(read_upgraded(&path), Err(StoreError::Legacy(3))));
        assert!(matches!(
            read_upgraded(&dir.path().join("missing.json")),
            Err(StoreError::Io { .. })
        ));
    }
}
