//! Snapshots of the screen, drawn on a `TestBackend` from a temp workspace.

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use tabstage_app::{AppService, Command};
use tabstage_browsers::{BrowserInfo, Catalog, Focus, Launcher, Platform, TabFocuser};
use tabstage_core::{BrowserId, TabUrl, TicketPlace};
use tabstage_store::FileStore;

use crate::app::{App, Flow, Pane};
use crate::theme::Theme;
use crate::ui;

struct NoBrowsers;

impl Catalog for NoBrowsers {
    fn installed(&self) -> tabstage_browsers::Result<Vec<BrowserInfo>> {
        Ok(Vec::new())
    }

    fn system_default(&self) -> tabstage_browsers::Result<Option<BrowserId>> {
        Ok(None)
    }
}

impl Launcher for NoBrowsers {
    fn open(&self, _: &BrowserInfo, _: &TabUrl) -> tabstage_browsers::Result<()> {
        Ok(())
    }
}

impl TabFocuser for NoBrowsers {
    fn focus(&self, _: &BrowserInfo, _: &TabUrl) -> tabstage_browsers::Result<Focus> {
        Ok(Focus::NotFound)
    }
}

fn apply(service: &mut AppService<NoBrowsers>, command: Command) -> tabstage_app::Snapshot {
    service.apply(command).expect("command")
}

fn fixture_app(dir: &tempfile::TempDir) -> App {
    let mut service = AppService::start(
        NoBrowsers,
        FileStore::new(dir.path().join("workspace.json")),
        dir.path().join("config.json"),
        Platform::Linux,
    )
    .expect("start");
    let first = service.snapshot().workspace.profiles()[0].id;
    apply(
        &mut service,
        Command::RenameProfile {
            profile: first,
            name: "work".to_owned(),
        },
    );
    apply(
        &mut service,
        Command::AddProfile {
            name: "personal".to_owned(),
        },
    );
    for title in ["Ship the release", "Fix login"] {
        apply(
            &mut service,
            Command::AddTicket {
                id: None,
                place: TicketPlace::Profile(first),
                title: title.to_owned(),
                key: None,
                status: None,
                kind: None,
            },
        );
    }
    App::new(service.snapshot(), Theme::default())
}

fn draw(app: &App, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("terminal");
    terminal.draw(|frame| ui::render(frame, app)).expect("draw");
    let buffer = terminal.backend().buffer();
    (0..height)
        .map(|y| {
            (0..width)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn key(code: crossterm::event::KeyCode) -> crossterm::event::KeyEvent {
    crossterm::event::KeyEvent::from(code)
}

#[test]
fn initial_frame_120x30() {
    let dir = tempfile::tempdir().expect("dir");
    insta::assert_snapshot!(draw(&fixture_app(&dir), 120, 30));
}

#[test]
fn initial_frame_70x20() {
    let dir = tempfile::tempdir().expect("dir");
    insta::assert_snapshot!(draw(&fixture_app(&dir), 70, 20));
}

#[test]
fn keys_switch_profile_and_focus() {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    let dir = tempfile::tempdir().expect("dir");
    let mut app = fixture_app(&dir);

    app.handle_key(key(KeyCode::Char(']')));
    assert_eq!(app.profile, 1);
    app.handle_key(key(KeyCode::Char(']')));
    assert_eq!(app.profile, 0);
    app.handle_key(key(KeyCode::Char('[')));
    assert_eq!(app.profile, 1);

    app.handle_key(key(KeyCode::Char('3')));
    assert_eq!(app.focus, Pane::Detail);
    app.handle_key(key(KeyCode::Char('1')));
    assert_eq!(app.focus, Pane::Pinned);

    assert_eq!(app.handle_key(key(KeyCode::Char('q'))), Flow::Quit);
    let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert_eq!(app.handle_key(ctrl_c), Flow::Quit);
}
