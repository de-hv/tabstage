//! Main window helpers shared by the Dock, the global shortcut and the
//! single-instance handler.

use tauri::{AppHandle, Emitter, Manager};

use crate::pty;

/// Label of the main window in tauri.conf.json.
pub const MAIN: &str = "main";

/// Event the UI listens to for opening the quick search.
pub const OPEN_PALETTE: &str = "open-palette";

/// Brings the main window to the front, restoring it if hidden.
pub fn show_main(app: &AppHandle) {
    let Some(window) = app.get_webview_window(MAIN) else {
        tracing::warn!("main window is missing");
        return;
    };
    let shown = window
        .show()
        .and_then(|()| window.unminimize())
        .and_then(|()| window.set_focus());
    if let Err(error) = shown {
        tracing::warn!(
            error = &error as &dyn std::error::Error,
            "could not show the main window"
        );
    }
}

/// Shows the main window with the quick search open: the React UI listens
/// for an event, the TUI gets its Ctrl+K.
pub fn open_palette(app: &AppHandle, web: bool) {
    show_main(app);
    let opened = if web {
        app.emit_to(MAIN, OPEN_PALETTE, ())
            .map_err(|e| e.to_string())
    } else {
        pty::write(&app.state::<pty::PtyState>(), b"\x0b")
    };
    if let Err(error) = opened {
        tracing::warn!(%error, "could not open the quick search");
    }
}
