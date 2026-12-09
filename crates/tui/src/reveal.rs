//! Showing the data file in the file manager.

use std::path::Path;
use std::process::{Command, Stdio};

/// What shows a file in its folder; a double in the tests.
pub trait Reveal: std::fmt::Debug {
    /// Whether the file manager was asked to show `path`.
    fn reveal(&self, path: &Path) -> bool;
}

/// `open -R` on macOS; elsewhere `xdg-open` on the folder.
#[derive(Debug, Default)]
pub struct System;

impl Reveal for System {
    fn reveal(&self, path: &Path) -> bool {
        let mut command = if cfg!(target_os = "macos") {
            let mut command = Command::new("open");
            command.arg("-R").arg(path);
            command
        } else {
            let mut command = Command::new("xdg-open");
            command.arg(path.parent().unwrap_or(path));
            command
        };
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .is_ok()
    }
}
