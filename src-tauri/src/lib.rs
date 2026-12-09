//! Tauri shell for Tabstage.
//!
//! Thin on purpose: a window that runs the `tabstage-tui` sidecar in a PTY and
//! shows it with xterm.js, plus the global shortcut. It never touches the data
//! file: the TUI owns it. There is no menu bar (tray) icon: on macOS closing
//! the window hides it and the Dock brings it back; on Linux closing it quits.

#[cfg(target_os = "macos")]
mod menu;
mod pty;
mod window;

use tauri::{Manager, WindowEvent};
use tauri_plugin_global_shortcut::{Shortcut, ShortcutState};
use tracing_subscriber::EnvFilter;

/// Opens the quick search from any app; the extension used the same keys.
const PALETTE_SHORTCUT: &str = "Alt+Shift+KeyK";

/// Starts the app.
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let result = tauri::Builder::default()
        // Must be first: a second launch focuses the running app instead.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            window::show_main(app);
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _: &Shortcut, event| {
                    if event.state == ShortcutState::Pressed {
                        window::open_palette(app);
                    }
                })
                .build(),
        )
        .setup(|app| {
            app.manage(pty::PtyState::default());

            #[cfg(target_os = "macos")]
            app.set_menu(menu::build(app.handle())?)?;

            use tauri_plugin_global_shortcut::GlobalShortcutExt;
            if let Err(error) = app.global_shortcut().register(PALETTE_SHORTCUT) {
                // Another app may own the keys; ⌘K still works in the window.
                tracing::warn!(
                    error = &error as &dyn std::error::Error,
                    "could not register the global shortcut"
                );
            }
            Ok(())
        })
        .on_menu_event(|app, event| {
            #[cfg(target_os = "macos")]
            menu::handle(app, &event);
            #[cfg(not(target_os = "macos"))]
            let _ = (app, event);
        })
        .on_window_event(|window, event| {
            // macOS apps stay open without windows; the Dock icon, the global
            // shortcut or launching again shows the window. Elsewhere there is
            // nothing to bring it back from, so closing quits.
            if cfg!(target_os = "macos")
                && let WindowEvent::CloseRequested { api, .. } = event
                && window.label() == window::MAIN
            {
                api.prevent_close();
                if let Err(error) = window.hide() {
                    tracing::warn!(
                        error = &error as &dyn std::error::Error,
                        "could not hide the window"
                    );
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            pty::pty_start,
            pty::pty_write,
            pty::pty_resize,
        ])
        .build(tauri::generate_context!());

    let app = match result {
        Ok(app) => app,
        Err(error) => {
            tracing::error!(error = &error as &dyn std::error::Error, "tabstage stopped");
            std::process::exit(1);
        }
    };
    app.run(|app, event| {
        if let tauri::RunEvent::Exit = event {
            app.state::<pty::PtyState>().kill();
        }
        // A click on the Dock icon while the window is hidden.
        #[cfg(target_os = "macos")]
        if let tauri::RunEvent::Reopen { .. } = event {
            window::show_main(app);
        }
        #[cfg(not(target_os = "macos"))]
        let _ = (app, event);
    });
}
