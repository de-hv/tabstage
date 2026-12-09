//! Preferences of this terminal UI: theme, fold state and the pinned pane.
//!
//! They live in `tui.json` next to `config.json` instead of inside it:
//! `AppService` owns that file and rewrites it from its own copy, so extra
//! fields written by the TUI would be lost on its next save.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// File name, next to `config.json`.
const FILE_NAME: &str = "tui.json";

/// What is remembered between runs.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Prefs {
    /// Name of the theme; `None` means the default one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme: Option<String>,
    /// The user swapped the pinned pane from its default for the width.
    pub pins_toggled: bool,
    /// Fold state of lanes (`lane:<profile>:<status>`) and tickets, by id.
    /// Anything missing is expanded.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub folds: BTreeMap<String, bool>,
}

/// Prefs stored in a file.
#[derive(Debug, Clone)]
pub struct Store {
    path: PathBuf,
    pub prefs: Prefs,
}

/// The prefs file that goes with a config file.
pub fn path_beside(config_path: &Path) -> PathBuf {
    config_path.with_file_name(FILE_NAME)
}

impl Store {
    /// Reads the file; a missing or broken one gives the defaults.
    pub fn load(path: PathBuf) -> Self {
        let prefs = fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        Self { path, prefs }
    }

    /// Writes the prefs; failing to save them must not break the UI.
    pub fn save(&self) {
        let _ = write(&self.path, &self.prefs);
    }
}

fn write(path: &Path, prefs: &Prefs) -> io::Result<()> {
    if let Some(dir) = path.parent().filter(|dir| !dir.as_os_str().is_empty()) {
        fs::create_dir_all(dir)?;
    }
    fs::write(
        path,
        serde_json::to_string_pretty(prefs).map_err(io::Error::other)?,
    )
}
