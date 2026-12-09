//! Copying to the system clipboard.

use std::fmt::Debug;

/// Where `y` copies a link to.
pub trait Clipboard: Debug {
    /// Whether the text was copied.
    fn copy(&mut self, text: &str) -> bool;
}

/// The system clipboard, opened the first time it is used and kept open:
/// on X11 the text is gone once the program that set it lets go.
#[derive(Default)]
pub struct System(Option<arboard::Clipboard>);

impl Debug for System {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("System clipboard")
    }
}

impl Clipboard for System {
    fn copy(&mut self, text: &str) -> bool {
        if self.0.is_none() {
            self.0 = arboard::Clipboard::new().ok();
        }
        self.0
            .as_mut()
            .is_some_and(|clipboard| clipboard.set_text(text).is_ok())
    }
}
