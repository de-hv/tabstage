//! Snapshots of the screen, drawn on a `TestBackend` from a temp workspace.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use tabstage_app::AppService;
use tabstage_browsers::{BrowserInfo, Catalog, Focus, Launcher, Platform, TabFocuser};
use tabstage_core::{BrowserId, TabUrl, TicketId};
use tabstage_store::FileStore;

use crate::app::{App, Flow, Pane};
use crate::keymap::{self, Ctx};
use crate::popup::Popup;
use crate::prefs::Store;
use crate::theme::Theme;
use crate::tree::{Row, RowId};
use crate::ui;

/// The browsers a test machine has; none by default.
struct NoBrowsers(Vec<BrowserInfo>);

impl Catalog for NoBrowsers {
    fn installed(&self) -> tabstage_browsers::Result<Vec<BrowserInfo>> {
        Ok(self.0.clone())
    }

    fn system_default(&self) -> tabstage_browsers::Result<Option<BrowserId>> {
        Ok(self.0.first().map(|browser| browser.id.clone()))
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

/// A copy of part of `samples/workspace.json` in a temp folder, with the app
/// and the service on it.
struct Fixture {
    dir: tempfile::TempDir,
    service: AppService<NoBrowsers>,
    app: App,
}

impl Fixture {
    fn new(width: u16, height: u16) -> Self {
        Self::with_browsers(width, height, Vec::new())
    }

    fn with_browsers(width: u16, height: u16, browsers: Vec<BrowserInfo>) -> Self {
        let dir = tempfile::tempdir().expect("dir");
        std::fs::write(
            dir.path().join("workspace.json"),
            include_str!("fixtures/workspace.json"),
        )
        .expect("fixture");
        let service = AppService::start(
            NoBrowsers(browsers),
            FileStore::new(dir.path().join("workspace.json")),
            dir.path().join("config.json"),
            Platform::Linux,
        )
        .expect("start");
        let mut app = App::new(
            service.snapshot(),
            Theme::default(),
            Store::load(dir.path().join("tui.json")),
        );
        app.set_size(width, height);
        Self { dir, service, app }
    }

    fn press(&mut self, code: KeyCode) -> Flow {
        self.app.handle_key(KeyEvent::from(code), &mut self.service)
    }

    fn type_text(&mut self, text: &str) {
        for c in text.chars() {
            self.press(KeyCode::Char(c));
        }
    }

    fn click(&mut self, column: u16, row: u16) {
        self.app.handle_mouse(
            MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column,
                row,
                modifiers: KeyModifiers::NONE,
            },
            &mut self.service,
        );
    }

    fn wheel(&mut self, down: bool, column: u16, row: u16) {
        let kind = if down {
            MouseEventKind::ScrollDown
        } else {
            MouseEventKind::ScrollUp
        };
        self.app.handle_mouse(
            MouseEvent {
                kind,
                column,
                row,
                modifiers: KeyModifiers::NONE,
            },
            &mut self.service,
        );
    }

    fn screen(&self) -> String {
        draw(&self.app, self.app.size.width, self.app.size.height)
    }

    /// The titles of the rows of the tickets pane, as drawn.
    fn selected_title(&self) -> String {
        match self.app.current() {
            Some(crate::app::Current::Ticket(found)) => found.ticket.title.clone(),
            Some(crate::app::Current::Note { note, .. }) => note.title.clone(),
            None => String::new(),
        }
    }

    fn ticket(&self, key: &str) -> TicketId {
        self.find(|ticket| ticket.key.as_deref() == Some(key))
    }

    fn find(&self, matches: impl Fn(&tabstage_core::Ticket) -> bool) -> TicketId {
        fn walk(
            tickets: &[tabstage_core::Ticket],
            matches: &impl Fn(&tabstage_core::Ticket) -> bool,
        ) -> Option<TicketId> {
            tickets.iter().find_map(|ticket| {
                if matches(ticket) {
                    Some(ticket.id)
                } else {
                    walk(&ticket.children, matches)
                }
            })
        }
        self.app
            .snapshot
            .workspace
            .profiles()
            .iter()
            .find_map(|profile| walk(&profile.tickets, &matches))
            .expect("ticket in the fixture")
    }

    fn select_title(&mut self, title: &str) {
        let id = self.find(|ticket| ticket.title == title);
        self.app.select(RowId::Ticket(id));
    }

    fn select(&mut self, key: &str) {
        let id = self.ticket(key);
        self.app.select(RowId::Ticket(id));
    }

    /// Drawn row (y) of a row in the tickets pane.
    fn row_y(&self, id: &RowId) -> u16 {
        let rows = self.app.rows();
        let at = rows
            .iter()
            .position(|row| row.row_id().as_ref() == Some(id))
            .expect("row");
        let area = self.app.areas().tickets.expect("tickets pane");
        crate::layout::inner(area).y + (at - self.app.tickets_offset.get()) as u16
    }
}

fn draw(app: &App, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("terminal");
    terminal.draw(|frame| ui::render(frame, app)).expect("draw");
    let buffer = terminal.backend().buffer();
    (0..height)
        .map(|y| {
            let mut skip = 0;
            (0..width)
                .filter_map(|x| {
                    // The cell after a wide glyph is covered by it.
                    if skip > 0 {
                        skip -= 1;
                        return None;
                    }
                    let symbol = buffer[(x, y)].symbol();
                    skip = unicode_width::UnicodeWidthStr::width(symbol).saturating_sub(1);
                    Some(symbol)
                })
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn lane_names(fixture: &Fixture) -> Vec<String> {
    let workspace = &fixture.app.snapshot.workspace;
    fixture
        .app
        .rows()
        .iter()
        .filter_map(|row| match row {
            Row::Lane { status, count, .. } => {
                let name = status
                    .and_then(|status| workspace.status(status))
                    .map_or("No status", |status| status.name.as_str());
                Some(format!("{name} · {count}"))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn frame_120x30() {
    let fixture = Fixture::new(120, 30);
    insta::assert_snapshot!(fixture.screen());
}

#[test]
fn frame_90x30_hides_the_profiles_column() {
    let fixture = Fixture::new(90, 30);
    insta::assert_snapshot!(fixture.screen());
}

#[test]
fn frame_70x20_is_a_single_pane() {
    let fixture = Fixture::new(70, 20);
    insta::assert_snapshot!(fixture.screen());
}

#[test]
fn frame_with_an_epic_selected_and_the_second_profile() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-200");
    insta::assert_snapshot!("epic_detail_120x30", fixture.screen());
    fixture.press(KeyCode::Char(']'));
    insta::assert_snapshot!("second_profile_120x30", fixture.screen());
}

#[test]
fn frame_with_a_note_and_mentions() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('G'));
    insta::assert_snapshot!("note_selected_120x30", fixture.screen());
    fixture.select("PAY-210");
    insta::assert_snapshot!("subtickets_and_mentions_120x30", fixture.screen());
}

#[test]
fn frame_with_help() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('?'));
    insta::assert_snapshot!("help_120x30", fixture.screen());
}

#[test]
fn frame_on_a_lane_header_and_filtering() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('g'));
    insta::assert_snapshot!("lane_selected_120x30", fixture.screen());
    fixture.press(KeyCode::Char('/'));
    fixture.type_text("pay-21");
    insta::assert_snapshot!("filtering_120x30", fixture.screen());
}

#[test]
fn first_ticket_is_selected_at_start_not_a_header() {
    let fixture = Fixture::new(120, 30);
    assert_eq!(fixture.selected_title(), "Evaluate Sentry replay");
    assert!(!fixture.app.on_lane());
}

#[test]
fn lanes_follow_the_workflow_and_empty_ones_are_hidden() {
    let mut fixture = Fixture::new(120, 30);
    assert_eq!(
        lane_names(&fixture),
        [
            "To Do · 1",
            "In Progress · 2",
            "In Dev · 2",
            "Ready to STG · 1",
        ]
    );
    fixture.press(KeyCode::Char(']'));
    fixture.press(KeyCode::Char(']'));
    assert_eq!(
        lane_names(&fixture),
        [
            "To Do · 1",
            "In Progress · 1",
            "In Dev · 1",
            "No status · 1"
        ]
    );
}

#[test]
fn sub_tickets_show_their_status_only_when_it_differs_from_the_parent() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-210");
    let workspace = &fixture.app.snapshot.workspace;
    let shown: Vec<(String, bool)> = fixture
        .app
        .rows()
        .iter()
        .filter_map(|row| match row {
            Row::Ticket {
                id,
                show_status,
                depth,
                ..
            } if *depth >= 2 => workspace
                .ticket(*id)
                .map(|found| (found.ticket.key.clone().unwrap_or_default(), *show_status)),
            _ => None,
        })
        .collect();
    assert!(shown.contains(&("PAY-210".to_owned(), true)));
    assert!(shown.iter().any(|(_, show)| !show));
}

#[test]
fn j_k_g_and_capital_g_move_through_the_rows() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('g'));
    assert!(fixture.app.on_lane());
    fixture.press(KeyCode::Char('j'));
    assert_eq!(fixture.selected_title(), "Evaluate Sentry replay");
    fixture.press(KeyCode::Down);
    assert!(fixture.app.on_lane());
    fixture.press(KeyCode::Char('k'));
    assert_eq!(fixture.selected_title(), "Evaluate Sentry replay");
    fixture.press(KeyCode::Char('G'));
    assert_eq!(fixture.selected_title(), "Retro ideas");
    fixture.press(KeyCode::Char('j'));
    assert_eq!(fixture.selected_title(), "Retro ideas");
}

#[test]
fn h_and_l_fold_and_walk_the_tree() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-200");
    let rows_before = fixture.app.rows().len();
    fixture.press(KeyCode::Char('h'));
    assert!(fixture.app.rows().len() < rows_before);
    fixture.press(KeyCode::Char('l'));
    assert_eq!(fixture.app.rows().len(), rows_before);
    fixture.press(KeyCode::Char('l'));
    assert_eq!(fixture.selected_title(), "Saved cards");

    let with_children = fixture.app.rows().len();
    fixture.press(KeyCode::Char('h'));
    assert!(fixture.app.rows().len() < with_children);
    assert_eq!(fixture.selected_title(), "Saved cards");
    fixture.press(KeyCode::Char('h'));
    assert_eq!(fixture.selected_title(), "Checkout v2");
    fixture.press(KeyCode::Char('h'));
    fixture.press(KeyCode::Char('h'));
    assert!(fixture.app.on_lane());
    assert!(lane_names(&fixture).contains(&"In Dev · 2".to_owned()));
}

#[test]
fn enter_on_a_lane_header_folds_it() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('g'));
    let rows = fixture.app.rows().len();
    fixture.press(KeyCode::Enter);
    assert_eq!(fixture.app.rows().len(), rows - 1);
    assert_eq!(fixture.app.focus, Pane::Tickets);
    fixture.press(KeyCode::Enter);
    assert_eq!(fixture.app.rows().len(), rows);
}

#[test]
fn fold_state_is_saved_per_lane_and_ticket_and_restored() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-200");
    fixture.press(KeyCode::Char('h'));
    fixture.press(KeyCode::Char('g'));
    fixture.press(KeyCode::Enter);
    let folded = fixture.app.rows();

    let app = App::new(
        fixture.service.snapshot(),
        Theme::default(),
        Store::load(fixture.dir.path().join("tui.json")),
    );
    assert_eq!(app.rows(), folded);
    assert_eq!(app.prefs.prefs.folds.len(), 2);

    // The other profile is not affected by the lane that was folded.
    let mut fixture_two = fixture;
    fixture_two.press(KeyCode::Char(']'));
    assert!(fixture_two.app.rows().iter().all(|row| match row {
        Row::Lane { expanded, .. } => *expanded,
        _ => true,
    }));
}

#[test]
fn old_or_missing_prefs_files_give_defaults() {
    let dir = tempfile::tempdir().expect("dir");
    let path = dir.path().join("tui.json");
    assert_eq!(Store::load(path.clone()).prefs, Default::default());
    std::fs::write(&path, "{ not json").expect("write");
    assert_eq!(Store::load(path.clone()).prefs, Default::default());
    std::fs::write(&path, r#"{"theme":"paper","somethingNew":1}"#).expect("write");
    assert_eq!(Store::load(path).prefs.theme.as_deref(), Some("paper"));
}

#[test]
fn filter_keeps_lanes_and_ancestors_of_matches() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('/'));
    assert!(fixture.app.filtering);
    fixture.type_text("tokenize");
    fixture.press(KeyCode::Enter);
    assert!(!fixture.app.filtering);
    let workspace = &fixture.app.snapshot.workspace;
    let titles: Vec<String> = fixture
        .app
        .rows()
        .iter()
        .filter_map(|row| match row {
            Row::Ticket { id, .. } => workspace.ticket(*id).map(|f| f.ticket.title.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(
        titles,
        ["Checkout v2", "Saved cards", "Tokenize card on save"]
    );
    assert_eq!(lane_names(&fixture), ["In Dev · 1"]);

    fixture.press(KeyCode::Esc);
    assert!(fixture.app.filter.is_empty());
    assert!(fixture.app.rows().len() > 10);
}

#[test]
fn filter_matches_keys_tags_and_notes_and_esc_while_typing_clears() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('/'));
    fixture.type_text("retro");
    assert_eq!(fixture.app.rows().len(), 2);
    fixture.press(KeyCode::Backspace);
    fixture.press(KeyCode::Backspace);
    fixture.press(KeyCode::Backspace);
    fixture.press(KeyCode::Backspace);
    fixture.press(KeyCode::Backspace);
    fixture.type_text("urgent");
    assert!(fixture.app.rows().len() > 2);
    fixture.press(KeyCode::Esc);
    assert!(fixture.app.filter.is_empty());
    assert!(!fixture.app.filtering);
}

#[test]
fn profile_switch_remembers_the_selection_of_each_profile() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-211");
    fixture.press(KeyCode::Char(']'));
    assert_eq!(fixture.app.profile, 1);
    assert_eq!(fixture.selected_title(), "New pricing page");
    fixture.press(KeyCode::Char('['));
    assert_eq!(fixture.selected_title(), "Tokenize card on save");
    fixture.press(KeyCode::Char('['));
    assert_eq!(fixture.app.profile, 2);
}

#[test]
fn focus_keys_and_tab_follow_the_visible_panes() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('1'));
    assert_eq!(fixture.app.focus, Pane::Profiles);
    fixture.press(KeyCode::Tab);
    assert_eq!(fixture.app.focus, Pane::Tickets);
    fixture.press(KeyCode::Tab);
    assert_eq!(fixture.app.focus, Pane::Detail);
    fixture.press(KeyCode::Tab);
    assert_eq!(fixture.app.focus, Pane::Profiles);
    fixture.press(KeyCode::Char('3'));
    fixture.press(KeyCode::Esc);
    assert_eq!(fixture.app.focus, Pane::Tickets);

    let mut medium = Fixture::new(90, 30);
    medium.press(KeyCode::Tab);
    assert_eq!(medium.app.focus, Pane::Detail);
    medium.press(KeyCode::Tab);
    assert_eq!(medium.app.focus, Pane::Tickets);
}

// ---- profiles pane --------------------------------------------------------

#[test]
fn the_profiles_pane_lists_each_profile_with_its_ticket_count() {
    let fixture = Fixture::new(120, 30);
    let screen = fixture.screen();
    assert!(screen.contains("[1] profiles"));
    assert!(screen.contains("● Trabajo"));
    assert!(screen.contains("● Cliente Acme"));
    assert!(screen.contains("● Personal"));
    let line = screen
        .lines()
        .find(|line| line.contains("● Personal"))
        .expect("row");
    assert!(line.contains("6 │"), "count is right-aligned: {line}");
}

#[test]
fn j_and_k_in_the_profiles_pane_switch_the_profile_live() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('1'));
    fixture.press(KeyCode::Char('j'));
    assert_eq!(fixture.app.profile, 1);
    assert_eq!(fixture.app.focus, Pane::Profiles);
    assert!(fixture.screen().contains("[2] Cliente Acme · "));
    assert_eq!(fixture.selected_title(), "New pricing page");
    fixture.press(KeyCode::Char('G'));
    assert_eq!(fixture.app.profile, 2);
    fixture.press(KeyCode::Char('j'));
    assert_eq!(fixture.app.profile, 2);
    fixture.press(KeyCode::Char('g'));
    assert_eq!(fixture.app.profile, 0);
}

#[test]
fn enter_and_l_in_the_profiles_pane_focus_the_tree() {
    for key in [KeyCode::Enter, KeyCode::Char('l'), KeyCode::Right] {
        let mut fixture = Fixture::new(120, 30);
        fixture.press(KeyCode::Char('1'));
        fixture.press(key);
        assert_eq!(fixture.app.focus, Pane::Tickets);
    }
}

#[test]
fn clicking_a_profile_selects_it() {
    let mut fixture = Fixture::new(120, 30);
    let area = fixture.app.areas().profiles.expect("profiles pane");
    let inner = crate::layout::inner(area);
    fixture.click(inner.x + 2, inner.y + 1);
    assert_eq!(fixture.app.profile, 1);
    assert_eq!(fixture.app.focus, Pane::Profiles);
}

#[test]
fn the_header_has_no_profile_tabs() {
    let fixture = Fixture::new(120, 30);
    let header = fixture.screen().lines().next().expect("header").to_owned();
    assert!(header.starts_with(" tabstage"));
    assert!(header.ends_with("workspace.json · saved"));
    assert!(!header.contains("Trabajo"));
    assert!(!header.contains("[ ]"));
}

#[test]
fn the_layout_is_responsive_at_100_90_and_70_columns() {
    let wide = Fixture::new(100, 30);
    let areas = wide.app.areas();
    assert_eq!(areas.profiles.map(|area| area.width), Some(22));
    assert!(areas.tickets.is_some() && areas.detail.is_some());

    let medium = Fixture::new(99, 30);
    let areas = medium.app.areas();
    assert!(areas.profiles.is_none());
    assert!(areas.tickets.is_some() && areas.detail.is_some());
    assert!(!medium.screen().contains("[1]"));

    let mut narrow = Fixture::new(70, 20);
    assert!(narrow.app.areas().profiles.is_none());
    assert!(narrow.app.areas().detail.is_none());
    narrow.press(KeyCode::Char('1'));
    assert_eq!(narrow.app.focus, Pane::Profiles);
    let areas = narrow.app.areas();
    assert!(areas.profiles.is_some() && areas.tickets.is_none());
    assert!(narrow.screen().contains("● Trabajo"));
    narrow.press(KeyCode::Char('j'));
    assert_eq!(narrow.app.profile, 1);
    narrow.press(KeyCode::Esc);
    assert_eq!(narrow.app.focus, Pane::Tickets);
}

#[test]
fn one_lists_the_profiles_in_a_popup_while_the_column_is_hidden() {
    let mut fixture = Fixture::new(90, 30);
    fixture.press(KeyCode::Char('1'));
    assert_eq!(fixture.app.focus, Pane::Tickets);
    let Some(Popup::List(list)) = &fixture.app.popup else {
        panic!("expected the profiles list");
    };
    assert_eq!(list.title, "profiles");
    assert_eq!(list.items.len(), 3);
    fixture.press(KeyCode::Char('3'));
    assert!(fixture.app.popup.is_none());
    assert_eq!(fixture.app.profile, 2);
    assert!(fixture.screen().contains("[2] Personal · "));
}

#[test]
fn the_detail_title_is_the_key_of_the_ticket() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-200");
    assert!(fixture.screen().contains("[3] PAY-200"));
    fixture.press(KeyCode::Char('2'));
    fixture.press(KeyCode::Char(']'));
    fixture.press(KeyCode::Char(']'));
    fixture.select_title("Learn ratatui");
    assert!(fixture.screen().contains("[3] detail"));
}

#[test]
fn a_ctrl_backslash_does_nothing_now() {
    let mut fixture = Fixture::new(120, 30);
    let ctrl = KeyEvent::new(KeyCode::Char('\\'), KeyModifiers::CONTROL);
    fixture.app.handle_key(ctrl, &mut fixture.service);
    assert!(fixture.app.areas().profiles.is_some());
}

#[test]
fn single_pane_enter_opens_the_detail_and_esc_returns() {
    let mut fixture = Fixture::new(70, 20);
    assert!(fixture.screen().contains("[2] Trabajo"));
    fixture.press(KeyCode::Enter);
    assert_eq!(fixture.app.focus, Pane::Detail);
    let screen = fixture.screen();
    assert!(screen.contains("[3] OPS-43"));
    assert!(!screen.contains("[2]"));
    assert!(screen.contains("Evaluate Sentry replay"));
    fixture.press(KeyCode::Esc);
    assert_eq!(fixture.app.focus, Pane::Tickets);
    assert!(fixture.screen().contains("[2] Trabajo"));
}

#[test]
fn footer_hints_follow_the_pane_and_the_lane_header() {
    let hints = |pane, lane| -> Vec<String> {
        keymap::footer_for(pane, lane)
            .into_iter()
            .map(|hint| format!("{} {}", hint.keys, hint.label))
            .collect()
    };
    assert_eq!(
        hints(Ctx::Tickets, false),
        [
            "j/k move",
            "h/l fold",
            "⏎ open",
            "o open link",
            "s status",
            "m move to",
            "a add",
            "A sub-ticket",
            "/ filter",
            "? help"
        ]
    );
    assert_eq!(
        hints(Ctx::Tickets, true),
        ["⏎/h/l fold", "a add here", "? help"]
    );
    assert_eq!(
        hints(Ctx::Detail, false),
        [
            "j/k move",
            "⏎ open",
            "Esc back",
            "o open link",
            "s status",
            "t tags",
            "e edit note",
            "L link",
            "y copy",
            "? help"
        ]
    );
    assert_eq!(
        hints(Ctx::Profiles, false),
        [
            "j/k move",
            "⏎ open",
            "a new",
            "r rename",
            "d delete",
            "c color",
            "b browser",
            "J/K reorder",
            "? help"
        ]
    );
}

#[test]
fn narrow_footer_drops_low_priority_hints_and_keeps_help() {
    let all = keymap::footer_for(Ctx::Tickets, false);
    let fitted = keymap::fit_hints(all.clone(), 30);
    let ids: Vec<&str> = fitted.iter().map(|hint| hint.id).collect();
    assert_eq!(ids, ["enter", "add", "help"]);
    assert_eq!(keymap::fit_hints(all.clone(), 0).len(), 1);
    assert_eq!(keymap::fit_hints(all.clone(), 500), all);
}

#[test]
fn every_action_of_the_original_keymap_is_in_the_table() {
    let ids: Vec<&str> = keymap::KEYMAP.iter().map(|entry| entry.id).collect();
    for id in [
        "down",
        "up",
        "expand",
        "collapse",
        "first",
        "last",
        "nextPane",
        "pane1",
        "pane2",
        "pane3",
        "enter",
        "escape",
        "open",
        "status",
        "statusPrev",
        "statusNext",
        "tags",
        "kind",
        "icon",
        "editNote",
        "rename",
        "link",
        "key",
        "copy",
        "copyLink",
        "profileNew",
        "profileRename",
        "profileDelete",
        "profileColor",
        "profileBrowser",
        "profileUp",
        "profileDown",
        "reorderUp",
        "reorderDown",
        "move",
        "delete",
        "add",
        "addChild",
        "newStatus",
        "newNote",
        "undo",
        "filter",
        "palette",
        "prevProfile",
        "nextProfile",
        "settings",
        "help",
    ] {
        assert!(ids.contains(&id), "{id} is missing");
    }
}

#[test]
fn every_action_of_the_keymap_is_implemented() {
    let missing: Vec<&str> = keymap::KEYMAP
        .iter()
        .filter(|entry| !entry.implemented)
        .map(|entry| entry.id)
        .collect();
    assert!(missing.is_empty(), "not implemented: {missing:?}");
}

#[test]
fn help_lists_the_keys_and_closes_with_question_mark_or_esc() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('?'));
    assert!(fixture.app.help_open);
    fixture.press(KeyCode::Char('j'));
    fixture.press(KeyCode::Char('?'));
    assert!(!fixture.app.help_open);
    fixture.press(KeyCode::Char('?'));
    fixture.press(KeyCode::Esc);
    assert!(!fixture.app.help_open);
}

#[test]
fn clicking_a_row_selects_it_and_focuses_the_pane() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('3'));
    let id = RowId::Ticket(fixture.ticket("OPS-40"));
    let y = fixture.row_y(&id);
    let x = fixture.app.areas().tickets.expect("pane").x + 8;
    fixture.click(x, y);
    assert_eq!(fixture.app.focus, Pane::Tickets);
    assert_eq!(fixture.selected_title(), "Migrate CI to new runners");
}

#[test]
fn clicking_a_header_or_a_twisty_toggles_it() {
    let mut fixture = Fixture::new(120, 30);
    let rows = fixture.app.rows().len();
    let lane = fixture.app.rows()[0].row_id().expect("lane");
    let area = fixture.app.areas().tickets.expect("pane");
    fixture.click(area.x + 6, fixture.row_y(&lane));
    assert_eq!(fixture.app.rows().len(), rows - 1);
    assert!(fixture.app.on_lane());
    fixture.click(area.x + 6, fixture.row_y(&lane));
    assert_eq!(fixture.app.rows().len(), rows);

    let epic = RowId::Ticket(fixture.ticket("PAY-200"));
    let y = fixture.row_y(&epic);
    fixture.click(area.x + 1 + 1 + 2, y);
    assert!(fixture.app.rows().len() < rows);
}

#[test]
fn clicking_a_footer_hint_runs_it() {
    let mut fixture = Fixture::new(120, 30);
    let height = fixture.app.size.height;
    let (_, x) = ui::footer::plan(&fixture.app, 120)
        .into_iter()
        .find(|(hint, _)| hint.id == "help")
        .expect("help hint");
    fixture.click(x + 1, height - 1);
    assert!(fixture.app.help_open);
}

#[test]
fn double_click_on_a_ticket_goes_through_the_service() {
    let mut fixture = Fixture::new(120, 30);
    let id = RowId::Ticket(fixture.ticket("OPS-40"));
    let y = fixture.row_y(&id);
    let x = fixture.app.areas().tickets.expect("pane").x + 8;
    fixture.click(x, y);
    fixture.click(x, y);
    // The fixture's browser catalog is empty, so opening fails with a message.
    assert_eq!(
        fixture.app.notice.as_deref(),
        Some("no browser is installed")
    );

    fixture.press(KeyCode::Char('['));
    let passport = fixture.find(|ticket| ticket.title == "Renew passport");
    let y = fixture.row_y(&RowId::Ticket(passport));
    fixture.click(x, y);
    fixture.click(x, y);
    assert_eq!(fixture.app.notice.as_deref(), Some("No link · L adds one"));
}

#[test]
fn the_wheel_moves_the_list_under_the_pointer() {
    let mut fixture = Fixture::new(120, 30);
    let area = fixture.app.areas().tickets.expect("pane");
    fixture.wheel(true, area.x + 5, area.y + 3);
    assert!(fixture.app.on_lane());
    fixture.wheel(false, area.x + 5, area.y + 3);
    assert_eq!(fixture.selected_title(), "Evaluate Sentry replay");
    assert_eq!(fixture.app.focus, Pane::Tickets);
}

#[test]
fn the_selection_stays_visible_in_a_short_pane() {
    let mut fixture = Fixture::new(120, 12);
    fixture.press(KeyCode::Char('G'));
    assert!(fixture.screen().contains("Retro ideas"));
    fixture.press(KeyCode::Char('g'));
    assert!(fixture.screen().contains("To Do · 1"));
}

#[test]
fn ctrl_c_and_q_quit() {
    let mut fixture = Fixture::new(120, 30);
    let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert_eq!(
        fixture.app.handle_key(ctrl_c, &mut fixture.service),
        Flow::Quit
    );
    assert_eq!(fixture.press(KeyCode::Char('q')), Flow::Quit);
}

#[test]
fn every_line_has_the_same_display_width_even_with_emoji_icons() {
    use unicode_width::UnicodeWidthStr;
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-231");
    let screen = fixture.screen();
    let emoji_row = screen
        .lines()
        .find(|line| line.contains("PAY-231 ") && line.contains('🔥') && line.contains("In STG"))
        .expect("emoji row in the tickets pane");
    assert!(emoji_row.contains("🔥 PAY-231"));
    let widths: Vec<usize> = screen
        .lines()
        .filter(|line| line.contains('│') || line.contains('┌'))
        .map(|line| line.width())
        .collect();
    assert!(widths.iter().all(|w| *w == 120), "{widths:?}");
    let border = |line: &str| line.rfind('│').map(|at| line[..at].width());
    assert_eq!(border(emoji_row), Some(119));
}

mod edit;
mod layout;
mod notes;
mod settings;

#[test]
fn a_key_means_one_action_in_each_pane() {
    for pane in [Ctx::Profiles, Ctx::Tickets, Ctx::Detail] {
        let mut seen = std::collections::BTreeMap::new();
        for entry in keymap::KEYMAP {
            let applies = entry
                .contexts
                .iter()
                .any(|ctx| *ctx == pane || *ctx == Ctx::Global);
            if !applies {
                continue;
            }
            for key in entry.keys {
                if let Some(other) = seen.insert(*key, entry.id) {
                    panic!("{key} is both {other} and {} in {pane:?}", entry.id);
                }
            }
        }
    }
}

use crate::{folder_of, resolve_paths};
use std::path::{Path, PathBuf};

// ---- --data ---------------------------------------------------------------------------------

#[test]
fn data_takes_a_folder_or_a_json_file() {
    let dir = tempfile::tempdir().expect("dir");
    let file = dir.path().join("copy.json");
    std::fs::write(&file, "{}").expect("file");

    let by_file = resolve_paths(Some(file.clone())).expect("file");
    assert_eq!(by_file.data_path, file);
    assert_eq!(by_file.config_path, dir.path().join("config.json"));

    let missing = dir.path().join("new.json");
    let by_name = resolve_paths(Some(missing.clone())).expect("name");
    assert_eq!(by_name.data_path, missing);

    let by_folder = resolve_paths(Some(dir.path().to_path_buf())).expect("folder");
    assert_eq!(by_folder.data_path, dir.path().join("workspace.json"));
    assert_eq!(by_folder.config_path, dir.path().join("config.json"));
}

#[test]
fn a_data_file_wins_over_the_location_its_folder_remembers() {
    let dir = tempfile::tempdir().expect("dir");
    let file = dir.path().join("copy.json");
    std::fs::write(
        dir.path().join("config.json"),
        r#"{"dataPath": "/elsewhere/workspace.json"}"#,
    )
    .expect("config");

    assert_eq!(
        resolve_paths(Some(file.clone())).expect("file").data_path,
        file
    );
}

#[test]
fn a_bare_file_name_keeps_its_files_in_the_current_folder() {
    assert_eq!(folder_of(Path::new("copy.json")), PathBuf::from("."));
    assert_eq!(folder_of(Path::new("a/copy.json")), PathBuf::from("a"));
}

#[test]
fn the_tui_opens_a_v7_file_given_with_data_and_leaves_it_unchanged_until_a_save() {
    let dir = tempfile::tempdir().expect("dir");
    let file = dir.path().join("real.json");
    std::fs::copy(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../samples/workspace-v7.json"
        ),
        &file,
    )
    .expect("copy");
    let original = std::fs::read(&file).expect("read");
    let paths = resolve_paths(Some(file.clone())).expect("paths");

    let service = AppService::start(
        NoBrowsers(Vec::new()),
        FileStore::new(paths.data_path),
        paths.config_path,
        Platform::Linux,
    )
    .expect("start");

    assert_eq!(service.snapshot().workspace.profiles().len(), 3);
    assert_eq!(std::fs::read(&file).expect("read"), original);
}
