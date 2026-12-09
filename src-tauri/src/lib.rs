//! Tauri shell for Tabstage.
//!
//! Thin on purpose: it builds the [`AppService`] with the real system
//! adapters and exposes it to the UI as IPC commands, plus the global
//! shortcut. There is no menu bar (tray) icon: on macOS closing the window
//! hides it and the Dock brings it back; on Linux closing it quits.
//! Behavior lives in `tabstage-app`.

mod commands;
#[cfg(target_os = "macos")]
mod menu;
mod pty;
mod window;

use std::sync::Mutex;

use tabstage_app::AppService;
use tabstage_app::config::{load_config, resolve_data_path};
use tabstage_browsers::Platform;
use tabstage_browsers::system::System;
use tabstage_store::FileStore;
use tauri::{Manager, WindowEvent};
use tauri_plugin_global_shortcut::{Shortcut, ShortcutState};
use tracing_subscriber::EnvFilter;

/// The service shared by every command.
pub(crate) type Service = Mutex<AppService<System>>;

/// Set `TABSTAGE_WEB_UI=1` to load the React UI instead of the terminal.
const WEB_UI_ENV: &str = "TABSTAGE_WEB_UI";

/// Which UI the window shows, decided once at launch.
pub(crate) struct UiMode {
    pub(crate) web: bool,
}

/// Opens the quick search from any app; the extension used the same keys.
const PALETTE_SHORTCUT: &str = "Alt+Shift+KeyK";

/// Opens the data file for the React UI. In terminal mode the TUI owns it.
fn start_service(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let config_path = app.path().app_config_dir()?.join("config.json");
    let config = load_config(&config_path);
    let data_path = resolve_data_path(&config, &app.path().app_data_dir()?);
    tracing::info!(path = %data_path.display(), "loading workspace");
    let service = AppService::start(
        System,
        FileStore::new(data_path),
        config_path,
        Platform::current(),
    )?;
    app.manage::<Service>(Mutex::new(service));
    Ok(())
}

/// Starts the app.
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let web = std::env::var(WEB_UI_ENV).is_ok_and(|v| v == "1");

    let result = tauri::Builder::default()
        // Must be first: a second launch focuses the running app instead.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            window::show_main(app);
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _: &Shortcut, event| {
                    if event.state == ShortcutState::Pressed {
                        window::open_palette(app, app.state::<UiMode>().web);
                    }
                })
                .build(),
        )
        .setup(move |app| {
            app.manage(UiMode { web });
            app.manage(pty::PtyState::default());
            if web {
                start_service(app)?;
            }

            #[cfg(target_os = "macos")]
            app.set_menu(menu::build(app.handle(), web)?)?;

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
            commands::ui_mode,
            pty::pty_start,
            pty::pty_write,
            pty::pty_resize,
            commands::snapshot,
            commands::apply,
            commands::reload,
            commands::force_save,
            commands::has_external_change,
            commands::refresh_browsers,
            commands::open_ticket,
            commands::open_ticket_all,
            commands::open_url,
            commands::preview_import,
            commands::import_legacy,
            commands::dismiss_import,
            commands::choose_data_file,
            commands::inspect_data_folder,
            commands::relocate,
            commands::reveal_data_file,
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
