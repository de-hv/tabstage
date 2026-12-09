//! The Settings panel: one test per action of `settings.test.tsx`.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use tabstage_app::Command;
use tabstage_browsers::BrowserKind;
use tabstage_core::{ProfileColor, TagId};

use super::*;
use crate::popup::{List, Popup, Prompt};
use crate::reveal::Reveal;
use crate::settings::{Dialog, Pending, Scope, Section, Settings, all_tickets, plural};
use crate::theme::THEMES;

const OLD_FILE: &str = r#"{"app":"tabstage-desktop","version":4,"settings":{},"workspace":{"profiles":[
  {"id":"00000000-0000-0000-0000-0000000000c1","name":"Arrive","color":3,"items":[
    {"type":"group","id":"g1","name":"In STG","color":5,"children":[
      {"type":"tab","id":"t1","url":"https://jira.dev/CAR-6100","title":"CSUI GQL to REST","ticketId":"CAR-6100"}]}]}]}}"#;

fn browser(id: &str, name: &str, kind: BrowserKind) -> BrowserInfo {
    BrowserInfo {
        id: BrowserId::parse(id).expect("id"),
        name: name.to_owned(),
        kind,
        launch: tabstage_browsers::Launch::MacBundle,
    }
}

fn browsers() -> Vec<BrowserInfo> {
    vec![
        browser("com.google.Chrome", "Google Chrome", BrowserKind::Chromium),
        browser("org.mozilla.firefox", "Firefox", BrowserKind::Firefox),
        browser("com.apple.Safari", "Safari", BrowserKind::Safari),
    ]
}

#[derive(Debug, Default)]
struct Shown(Rc<RefCell<Vec<PathBuf>>>);

impl Reveal for Shown {
    fn reveal(&self, path: &Path) -> bool {
        self.0.borrow_mut().push(path.to_path_buf());
        true
    }
}

impl Fixture {
    fn settings(&self) -> &Settings {
        self.app.settings.as_ref().expect("settings are open")
    }

    fn open_settings(&mut self) {
        self.press(KeyCode::Char(','));
        assert!(self.app.settings.is_some());
    }

    /// Opens the panel and goes into a section, as typing its number does.
    fn open_section(&mut self, number: char) {
        self.open_settings();
        self.press(KeyCode::Char(number));
    }

    fn dialog(&self) -> &Dialog {
        self.settings().dialog.as_ref().expect("a dialog is open")
    }

    fn dialog_list(&self) -> &List {
        match &self.dialog().popup {
            Popup::List(list) => list,
            other => panic!("expected a list, found {other:?}"),
        }
    }

    fn dialog_prompt(&self) -> &Prompt {
        match &self.dialog().popup {
            Popup::Prompt(prompt) => prompt,
            other => panic!("expected a prompt, found {other:?}"),
        }
    }

    fn dialog_labels(&self) -> Vec<String> {
        self.dialog_list()
            .items
            .iter()
            .map(|item| item.label.clone())
            .collect()
    }

    fn at(&self) -> usize {
        self.settings().at()
    }

    fn statuses(&self) -> Vec<String> {
        self.service
            .snapshot()
            .workspace
            .statuses()
            .iter()
            .map(|status| status.name.clone())
            .collect()
    }

    pub(super) fn profile_names(&self) -> Vec<String> {
        self.service
            .snapshot()
            .workspace
            .profiles()
            .iter()
            .map(|profile| profile.name.clone())
            .collect()
    }

    fn footer(&self) -> String {
        self.screen()
            .lines()
            .find(|line| line.contains("j/k move") && line.contains("help"))
            .expect("the footer of the panel")
            .to_owned()
    }

    fn line_with(&self, text: &str) -> String {
        self.screen()
            .lines()
            .find(|line| line.contains(text))
            .unwrap_or_else(|| panic!("no line with {text:?}"))
            .to_owned()
    }

    /// Like `line_with`, from the bottom: the profiles pane shows the same names above the panel.
    fn last_line_with(&self, text: &str) -> String {
        self.screen()
            .lines()
            .rfind(|line| line.contains(text))
            .unwrap_or_else(|| panic!("no line with {text:?}"))
            .to_owned()
    }

    fn run(&mut self, command: Command) {
        let snapshot = self.service.apply(command).expect("command");
        self.app.refresh(snapshot);
    }
}

// ---- navigation -------------------------------------------------------------------

#[test]
fn opens_on_the_sections_numbered_with_the_theme_selected() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_settings();
    for line in [
        " 1 Theme",
        " 2 Statuses",
        " 3 Tags",
        " 4 Profiles",
        " 5 Data file",
        " 6 Import",
    ] {
        assert!(fixture.screen().contains(line), "{line}");
    }
    assert_eq!(fixture.settings().section, Section::Theme);
    assert!(!fixture.settings().in_content);
}

#[test]
fn moves_with_j_k_or_arrows_goes_in_with_l_or_enter_and_back_with_h_or_esc() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_settings();
    fixture.press(KeyCode::Char('j'));
    assert_eq!(fixture.settings().section, Section::Statuses);
    fixture.press(KeyCode::Down);
    assert_eq!(fixture.settings().section, Section::Tags);
    fixture.press(KeyCode::Char('k'));
    assert_eq!(fixture.settings().section, Section::Statuses);

    fixture.press(KeyCode::Char('l'));
    assert!(fixture.settings().in_content);
    fixture.press(KeyCode::Char('j'));
    assert_eq!(fixture.at(), 1);
    fixture.press(KeyCode::Up);
    assert_eq!(fixture.at(), 0);
    fixture.press(KeyCode::Char('h'));
    assert!(!fixture.settings().in_content);

    fixture.press(KeyCode::Enter);
    assert!(fixture.settings().in_content);
    fixture.press(KeyCode::Esc);
    assert!(!fixture.settings().in_content);
    assert!(fixture.app.settings.is_some());
    fixture.press(KeyCode::Right);
    assert!(fixture.settings().in_content);
    fixture.press(KeyCode::Left);
    assert!(!fixture.settings().in_content);
}

#[test]
fn g_and_capital_g_go_to_the_first_and_last_row_in_both_panes() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_settings();
    fixture.press(KeyCode::Char('G'));
    assert_eq!(fixture.settings().section, Section::Import);
    fixture.press(KeyCode::Char('g'));
    assert_eq!(fixture.settings().section, Section::Theme);
    fixture.type_text("2l");
    fixture.press(KeyCode::Char('G'));
    assert_eq!(fixture.at(), 6);
    fixture.press(KeyCode::Char('g'));
    assert_eq!(fixture.at(), 0);
}

#[test]
fn digits_jump_to_a_section_and_focus_its_content() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_settings();
    fixture.press(KeyCode::Char('3'));
    assert_eq!(fixture.settings().section, Section::Tags);
    assert!(fixture.settings().in_content);
    fixture.press(KeyCode::Char('5'));
    assert_eq!(fixture.settings().section, Section::Data);
    fixture.press(KeyCode::Char('1'));
    assert_eq!(fixture.settings().section, Section::Theme);
    assert!(fixture.settings().in_content);
}

#[test]
fn each_section_keeps_its_selected_row() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_settings();
    fixture.type_text("2jh");
    fixture.type_text("jkl");
    assert_eq!(fixture.at(), 1);
}

#[test]
fn esc_from_the_sections_closes() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_settings();
    fixture.press(KeyCode::Esc);
    assert!(fixture.app.settings.is_none());
}

#[test]
fn tab_does_nothing_not_even_in_a_prompt() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_settings();
    fixture.press(KeyCode::Tab);
    fixture.press(KeyCode::BackTab);
    assert_eq!(fixture.settings().section, Section::Theme);
    assert!(!fixture.settings().in_content);

    fixture.type_text("2r");
    fixture.press(KeyCode::Tab);
    assert_eq!(fixture.dialog_prompt().editor.text(), "To Do");
    fixture.type_text("x");
    assert_eq!(fixture.dialog_prompt().editor.text(), "To Dox");
}

#[test]
fn the_main_keys_sleep_while_it_is_open_and_wake_after() {
    let mut fixture = Fixture::new(120, 30);
    let focus = fixture.app.focus;
    fixture.open_settings();
    for c in "a/2:".chars() {
        fixture.press(KeyCode::Char(c));
    }
    assert!(fixture.app.popup.is_none());
    assert!(!fixture.app.filtering);
    assert_eq!(fixture.app.focus, focus);
    fixture.press(KeyCode::Esc);
    fixture.press(KeyCode::Esc);
    assert!(fixture.app.settings.is_none());
    fixture.press(KeyCode::Char('?'));
    assert!(fixture.app.help_open);
}

#[test]
fn question_mark_shows_the_keys_of_settings_not_the_main_ones() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_settings();
    fixture.press(KeyCode::Char('?'));
    let screen = fixture.screen();
    assert!(screen.contains("settings keys"));
    assert!(screen.contains("Jump to a section"));
    assert!(!fixture.app.help_open);
    fixture.press(KeyCode::Esc);
    assert!(!fixture.settings().help);
    assert!(fixture.app.settings.is_some());
}

#[test]
fn the_footer_changes_with_the_pane_and_the_section() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_settings();
    let footer = fixture.footer();
    for hint in ["j/k move", "1–6 section", "⏎/l open", "Esc close", "help"] {
        assert!(footer.contains(hint), "{hint}: {footer}");
    }
    let expect = |fixture: &Fixture, has: &[&str], hasnt: &[&str]| {
        let footer = fixture.footer();
        for hint in has {
            assert!(footer.contains(hint), "{hint}: {footer}");
        }
        for hint in hasnt {
            assert!(!footer.contains(hint), "{hint}: {footer}");
        }
    };
    fixture.press(KeyCode::Char('1'));
    expect(&fixture, &["⏎ apply", "h/Esc back"], &["rename"]);
    fixture.press(KeyCode::Char('2'));
    expect(&fixture, &["⏎/r rename", "J/K reorder"], &["browser"]);
    fixture.press(KeyCode::Char('3'));
    expect(&fixture, &["d delete"], &["reorder"]);
    fixture.press(KeyCode::Char('4'));
    expect(&fixture, &["b browser", "J/K reorder"], &[]);
    fixture.press(KeyCode::Char('5'));
    expect(&fixture, &["o show", "m move"], &[]);
    fixture.press(KeyCode::Char('6'));
    expect(&fixture, &["⏎ choose file"], &[]);
    fixture.press(KeyCode::Char('h'));
    expect(&fixture, &["⏎/l open"], &[]);
}

// ---- theme ------------------------------------------------------------------------

#[test]
fn a_theme_is_applied_with_enter_or_space_and_remembered() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_section('1');
    assert_eq!(fixture.app.theme, Theme::PHOSPHOR);
    assert!(fixture.line_with("Phosphor night").contains('●'));

    fixture.press(KeyCode::Char('j'));
    assert_eq!(fixture.app.theme, Theme::PHOSPHOR, "moving does not apply");
    fixture.press(KeyCode::Enter);
    assert_eq!(fixture.app.theme, Theme::TOKYO);
    assert!(fixture.line_with("Tokyo ink").contains('●'));
    let saved = Store::load(fixture.dir.path().join("tui.json"));
    assert_eq!(saved.prefs.theme.as_deref(), Some("tokyo"));

    fixture.type_text("j ");
    assert_eq!(fixture.app.theme, Theme::PAPER);
    let saved = Store::load(fixture.dir.path().join("tui.json"));
    assert_eq!(saved.prefs.theme.as_deref(), Some("paper"));
}

#[test]
fn the_theme_row_is_the_current_theme_when_it_opens() {
    let mut fixture = Fixture::new(120, 30);
    fixture.app.theme = Theme::TOKYO;
    fixture.open_settings();
    assert_eq!(fixture.settings().cursor[0], 1);
    assert_eq!(THEMES[1].0, "tokyo");
}

#[test]
fn an_unknown_saved_theme_falls_back_to_phosphor() {
    assert_eq!(Theme::by_name("neon"), None);
    assert_eq!(Theme::default(), Theme::PHOSPHOR);
}

// ---- statuses -----------------------------------------------------------------------

#[test]
fn statuses_are_listed_with_how_many_tickets_have_each() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_section('2');
    let workspace = &fixture.app.snapshot.workspace;
    let tickets = all_tickets(workspace);
    for status in workspace.statuses() {
        let used = tickets
            .iter()
            .filter(|t| t.status == Some(status.id))
            .count();
        let line = fixture.line_with(&format!("● {}", status.name));
        assert!(line.contains(&plural(used, "ticket", "tickets")), "{line}");
    }
}

#[test]
fn enter_or_r_renames_the_selected_status() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_section('2');
    fixture.press(KeyCode::Enter);
    assert_eq!(fixture.dialog_prompt().title, "rename status");
    assert_eq!(fixture.dialog_prompt().editor.text(), "To Do");
    fixture.ctrl('u');
    fixture.type_text("Backlog");
    fixture.press(KeyCode::Enter);
    assert!(fixture.settings().dialog.is_none());
    assert_eq!(fixture.statuses()[0], "Backlog");

    fixture.type_text("jr");
    fixture.press(KeyCode::Esc);
    assert_eq!(fixture.statuses()[1], "In Progress");
}

#[test]
fn renaming_to_the_same_name_changes_nothing() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_section('2');
    fixture.press(KeyCode::Char('r'));
    fixture.press(KeyCode::Enter);
    assert!(fixture.settings().dialog.is_none());
    fixture.press(KeyCode::Char('u'));
    assert!(fixture.app.settings.is_some());
}

#[test]
fn a_status_is_added_after_the_selected_row() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_section('2');
    fixture.press(KeyCode::Char('a'));
    assert_eq!(fixture.dialog_prompt().title, "new status");
    fixture.type_text("Blocked");
    fixture.press(KeyCode::Enter);
    let statuses = fixture.statuses();
    assert_eq!(statuses[..3], ["To Do", "Blocked", "In Progress"]);
    assert_eq!(fixture.at(), 1);
    assert!(fixture.settings().dialog.is_none());
}

#[test]
fn a_status_added_at_the_end_stays_at_the_end() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_section('2');
    fixture.press(KeyCode::Char('G'));
    fixture.press(KeyCode::Char('a'));
    fixture.type_text("Archived");
    fixture.press(KeyCode::Enter);
    assert_eq!(
        fixture.statuses().last().map(String::as_str),
        Some("Archived")
    );
    assert_eq!(fixture.at(), 7);
}

#[test]
fn a_refused_name_shows_its_message_in_the_prompt() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_section('2');
    fixture.press(KeyCode::Char('a'));
    fixture.type_text("in progress");
    fixture.press(KeyCode::Enter);
    assert!(fixture.dialog_prompt().error.contains("already exists"));
    assert!(fixture.screen().contains("already exists"));
    assert_eq!(fixture.statuses().len(), 7);
}

#[test]
fn deleting_a_status_asks_first_and_says_its_tickets_get_no_status() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_section('2');
    fixture.press(KeyCode::Char('j'));
    fixture.press(KeyCode::Char('d'));
    let Popup::Confirm(confirm) = &fixture.dialog().popup else {
        panic!("expected a question");
    };
    assert!(confirm.message.contains("“In Progress” status"));
    assert!(confirm.message.contains("tickets have it"));
    assert!(confirm.message.contains("They stay, with no status"));
    fixture.press(KeyCode::Char('n'));
    assert_eq!(fixture.statuses().len(), 7);

    fixture.press(KeyCode::Char('d'));
    fixture.press(KeyCode::Char('y'));
    assert!(!fixture.statuses().contains(&"In Progress".to_owned()));
    assert!(fixture.settings().dialog.is_none());
}

#[test]
fn j_and_k_capitals_reorder_and_the_selection_follows() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_section('2');
    fixture.press(KeyCode::Char('J'));
    assert_eq!(fixture.at(), 1);
    assert_eq!(fixture.statuses()[..2], ["In Progress", "To Do"]);
    fixture.press(KeyCode::Char('K'));
    fixture.press(KeyCode::Char('K'));
    assert_eq!(fixture.at(), 0);
    assert_eq!(fixture.statuses()[..2], ["To Do", "In Progress"]);
}

#[test]
fn reordering_stops_at_the_ends() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_section('2');
    let before = fixture.statuses();
    fixture.press(KeyCode::Char('K'));
    fixture.press(KeyCode::Char('G'));
    fixture.press(KeyCode::Char('J'));
    assert_eq!(fixture.statuses(), before);
}

#[test]
fn colors_come_from_a_list_of_names_or_a_custom_hex() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_section('2');
    fixture.press(KeyCode::Char('c'));
    assert_eq!(fixture.dialog_list().title, "color of To Do");
    let labels = fixture.dialog_labels();
    assert!(labels.contains(&"Rose".to_owned()));
    assert_eq!(labels.last().map(String::as_str), Some("Custom color…"));
    fixture.press(KeyCode::Char('5'));
    let color =
        |fixture: &Fixture, at: usize| fixture.service.snapshot().workspace.statuses()[at].color;
    assert_eq!(color(&fixture, 0), ProfileColor::Palette(4));

    fixture.type_text("jc#");
    assert_eq!(fixture.dialog_prompt().title, "custom color");
    fixture.type_text("nope");
    fixture.press(KeyCode::Enter);
    assert!(fixture.dialog_prompt().error.contains("#ff6a3d"));
    fixture.ctrl('u');
    fixture.type_text("FF6A3D");
    fixture.press(KeyCode::Enter);
    assert_eq!(color(&fixture, 1), ProfileColor::Custom([0xff, 0x6a, 0x3d]));
    assert!(fixture.settings().dialog.is_none());
}

#[test]
fn a_short_hex_is_accepted() {
    assert_eq!(
        crate::settings::parse_hex("#f63"),
        Some(ProfileColor::Custom([0xff, 0x66, 0x33]))
    );
    assert_eq!(crate::settings::parse_hex("zzzzzz"), None);
    assert_eq!(crate::settings::parse_hex("12345"), None);
}

// ---- tags ---------------------------------------------------------------------------

#[test]
fn tags_are_listed_alphabetically_with_their_tickets() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_section('3');
    let screen = fixture.screen();
    let order: Vec<usize> = [
        "backend",
        "blocked",
        "data",
        "frontend",
        "mobile",
        "needs design",
        "tech debt",
        "urgent",
    ]
    .iter()
    .map(|name| {
        screen
            .find(&format!("● {name}"))
            .unwrap_or_else(|| panic!("{name}"))
    })
    .collect();
    assert!(order.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(fixture.line_with("● urgent").contains("ticket"));
}

#[test]
fn a_tag_is_added_renamed_and_recolored() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_section('3');
    fixture.press(KeyCode::Char('a'));
    fixture.type_text("Aardvark");
    fixture.press(KeyCode::Enter);
    let tags = |fixture: &Fixture| {
        let snapshot = fixture.service.snapshot();
        crate::settings::sorted_tags(&snapshot.workspace)
            .iter()
            .map(|tag| (tag.name.clone(), tag.color))
            .collect::<Vec<_>>()
    };
    assert_eq!(tags(&fixture)[0].0, "Aardvark");
    assert_eq!(fixture.at(), 0, "the new tag is selected where it sorts");

    fixture.press(KeyCode::Char('r'));
    fixture.ctrl('u');
    fixture.type_text("Zebra");
    fixture.press(KeyCode::Enter);
    assert_eq!(tags(&fixture).last().expect("tags").0, "Zebra");

    fixture.press(KeyCode::Char('c'));
    assert_eq!(fixture.dialog_list().title, "color of backend");
}

#[test]
fn tags_have_no_reordering() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_section('3');
    let before: Vec<_> = fixture.app.snapshot.workspace.tags().to_vec();
    fixture.type_text("JK");
    assert_eq!(fixture.app.snapshot.workspace.tags(), before);
}

#[test]
fn deleting_a_tag_asks_first_and_says_how_many_tickets_use_it() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_section('3');
    fixture.press(KeyCode::Char('G'));
    fixture.press(KeyCode::Char('d'));
    let Popup::Confirm(confirm) = &fixture.dialog().popup else {
        panic!("expected a question");
    };
    assert!(confirm.message.contains("“urgent” tag"));
    assert!(confirm.message.contains("have it") || confirm.message.contains("has it"));
    fixture.press(KeyCode::Char('y'));
    assert!(
        fixture
            .service
            .snapshot()
            .workspace
            .tags()
            .iter()
            .all(|tag| tag.name != "urgent")
    );
}

#[test]
fn with_no_tags_it_says_what_is_missing_and_a_adds_one() {
    let mut fixture = Fixture::new(120, 30);
    let tags: Vec<TagId> = fixture
        .app
        .snapshot
        .workspace
        .tags()
        .iter()
        .map(|t| t.id)
        .collect();
    for tag in tags {
        fixture.run(Command::RemoveTag { tag });
    }
    fixture.open_section('3');
    assert!(fixture.screen().contains("No tags yet · a adds one"));
    fixture.press(KeyCode::Char('a'));
    assert_eq!(fixture.dialog_prompt().title, "new tag");
}

// ---- profiles ---------------------------------------------------------------------------

#[test]
fn profiles_are_listed_with_their_browser() {
    let mut fixture = Fixture::with_browsers(120, 30, browsers());
    let profile = fixture.app.snapshot.workspace.profiles()[0].id;
    fixture.run(Command::BindProfile {
        profile,
        browser: Some(BrowserId::parse("com.google.Chrome").expect("id")),
    });
    fixture.open_section('4');
    assert!(
        fixture
            .last_line_with("● Trabajo")
            .contains("· Google Chrome")
    );
    assert!(
        fixture
            .last_line_with("● Personal")
            .contains("· System browser")
    );
}

#[test]
fn b_chooses_the_browser_of_a_profile_or_the_system_one() {
    let mut fixture = Fixture::with_browsers(120, 30, browsers());
    fixture.open_section('4');
    fixture.type_text("jj");
    fixture.press(KeyCode::Char('b'));
    assert_eq!(fixture.dialog_list().title, "browser for Personal");
    assert!(
        fixture
            .dialog_labels()
            .contains(&"System browser (Google Chrome)".to_owned())
    );
    fixture.press(KeyCode::Char('3'));
    let bound = |fixture: &Fixture, at: usize| {
        let snapshot = fixture.service.snapshot();
        let profile = snapshot.workspace.profiles()[at].id;
        crate::settings::bound_browser(&snapshot, profile)
    };
    assert_eq!(
        bound(&fixture, 2).map(|id| id.to_string()),
        Some("com.apple.Safari".to_owned())
    );

    fixture.type_text("kkb");
    assert_eq!(fixture.dialog_list().title, "browser for Trabajo");
    fixture.press(KeyCode::Char('1'));
    assert!(bound(&fixture, 0).is_some());
    fixture.press(KeyCode::Char('b'));
    fixture.press(KeyCode::Char('0'));
    assert_eq!(bound(&fixture, 0), None);
}

#[test]
fn the_browser_in_use_is_marked_in_the_list() {
    let mut fixture = Fixture::with_browsers(120, 30, browsers());
    let profile = fixture.app.snapshot.workspace.profiles()[0].id;
    fixture.run(Command::BindProfile {
        profile,
        browser: Some(BrowserId::parse("org.mozilla.firefox").expect("id")),
    });
    fixture.open_section('4');
    fixture.press(KeyCode::Char('b'));
    let list = fixture.dialog_list();
    let current: Vec<&str> = list
        .items
        .iter()
        .filter(|item| item.current)
        .map(|item| item.label.as_str())
        .collect();
    assert_eq!(current, ["Firefox"]);
    assert_eq!(list.index, 2, "the list opens on it");
}

#[test]
fn profiles_are_added_renamed_recolored_and_reordered() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_section('4');
    fixture.press(KeyCode::Char('a'));
    fixture.type_text("Client X");
    fixture.press(KeyCode::Enter);
    assert_eq!(
        fixture.profile_names(),
        ["Trabajo", "Client X", "Cliente Acme", "Personal"]
    );
    assert_eq!(fixture.at(), 1);

    fixture.press(KeyCode::Char('r'));
    fixture.ctrl('u');
    fixture.type_text("Work");
    fixture.press(KeyCode::Enter);
    assert_eq!(fixture.profile_names()[1], "Work");

    fixture.press(KeyCode::Char('c'));
    assert_eq!(fixture.dialog_list().title, "color of Work");
    fixture.press(KeyCode::Char('2'));
    assert_eq!(
        fixture.service.snapshot().workspace.profiles()[1].color,
        ProfileColor::Palette(1)
    );
    fixture.press(KeyCode::Char('J'));
    assert_eq!(
        fixture.profile_names(),
        ["Trabajo", "Cliente Acme", "Work", "Personal"]
    );
    assert_eq!(fixture.at(), 2);
}

#[test]
fn deleting_a_profile_asks_which_one_takes_its_items() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_section('4');
    fixture.press(KeyCode::Char('d'));
    assert_eq!(
        fixture.dialog_list().title,
        "Delete “Trabajo”: move its items to"
    );
    assert_eq!(fixture.dialog_labels(), ["Cliente Acme", "Personal"]);
    let acme_tickets_before: usize = fixture.app.snapshot.workspace.profiles()[1].tickets.len();
    let moved: usize = fixture.app.snapshot.workspace.profiles()[0].tickets.len();
    fixture.press(KeyCode::Char('2'));
    assert_eq!(fixture.profile_names(), ["Cliente Acme", "Personal"]);
    let personal = fixture.service.snapshot().workspace.profiles()[1]
        .tickets
        .len();
    assert!(personal >= moved);
    assert!(acme_tickets_before > 0);
}

#[test]
fn esc_cancels_a_profile_delete() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_section('4');
    fixture.press(KeyCode::Char('d'));
    fixture.press(KeyCode::Esc);
    assert_eq!(fixture.profile_names().len(), 3);
    assert!(fixture.app.settings.is_some());
    assert!(fixture.settings().dialog.is_none());
}

#[test]
fn the_last_profile_cannot_be_deleted() {
    let mut fixture = Fixture::new(120, 30);
    for _ in 0..2 {
        let profile = fixture.app.snapshot.workspace.profiles()[0].id;
        let to = fixture.app.snapshot.workspace.profiles()[1].id;
        fixture.run(Command::RemoveProfile {
            profile,
            move_items_to: to,
        });
    }
    fixture.open_section('4');
    fixture.press(KeyCode::Char('d'));
    assert_eq!(
        fixture.app.notice.as_deref(),
        Some("Keep at least one profile")
    );
    assert!(fixture.settings().dialog.is_none());
}

#[test]
fn a_custom_profile_color_comes_from_its_hex() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_section('4');
    fixture.type_text("jc#");
    fixture.type_text("FF6A3D");
    fixture.press(KeyCode::Enter);
    assert_eq!(
        fixture.service.snapshot().workspace.profiles()[1].color,
        ProfileColor::Custom([0xff, 0x6a, 0x3d])
    );
}

// ---- data file ----------------------------------------------------------------------------

fn folder_with(workspace: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("folder");
    if !workspace.is_empty() {
        std::fs::write(dir.path().join("workspace.json"), workspace).expect("file");
    }
    dir
}

#[test]
fn the_data_section_says_where_the_file_is_and_offers_two_actions() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_section('5');
    let screen = fixture.screen();
    assert!(screen.contains("A local file. Changes save instantly."));
    assert!(screen.contains("In a folder you chose") || screen.contains("On this"));
    assert!(screen.contains("Move to another folder…"));
    assert!(screen.contains("Show in"));
}

#[test]
fn o_and_enter_show_the_data_file_in_its_folder() {
    let mut fixture = Fixture::new(120, 30);
    let shown = Shown::default();
    let record = Rc::clone(&shown.0);
    fixture.app.reveal = Box::new(shown);
    fixture.open_section('5');
    fixture.press(KeyCode::Char('o'));
    fixture.press(KeyCode::Enter);
    let paths = record.borrow();
    assert_eq!(paths.len(), 2);
    assert_eq!(paths[0], fixture.service.data_path());
}

#[test]
fn moving_to_a_folder_without_data_relocates_right_away() {
    let mut fixture = Fixture::new(120, 30);
    let target = folder_with("");
    fixture.open_section('5');
    fixture.press(KeyCode::Char('m'));
    assert_eq!(fixture.dialog_prompt().title, "move data to");
    fixture.type_text(&target.path().display().to_string());
    fixture.press(KeyCode::Enter);
    assert!(fixture.settings().dialog.is_none());
    assert_eq!(
        fixture.service.data_path(),
        target.path().join("workspace.json")
    );
    assert!(target.path().join("workspace.json").exists());
    assert_eq!(fixture.app.notice.as_deref(), Some("Data file moved"));
}

#[test]
fn a_folder_with_data_asks_what_to_do_by_key() {
    let mut fixture = Fixture::new(120, 30);
    let target = folder_with(include_str!("../fixtures/workspace.json"));
    fixture.open_section('5');
    fixture.press(KeyCode::Char('m'));
    fixture.type_text(&target.path().display().to_string());
    fixture.press(KeyCode::Enter);
    assert_eq!(
        fixture.dialog_list().title,
        "That folder already has Tabstage data"
    );
    let labels = fixture.dialog_labels();
    assert!(labels[0].starts_with("Use that data · "), "{labels:?}");
    assert!(labels[0].contains("tickets"));
    assert_eq!(labels[1], "Replace with my current data");
    assert_eq!(labels[2], "Cancel");
    let before = fixture.service.data_path().to_path_buf();

    fixture.press(KeyCode::Char('2'));
    assert_ne!(fixture.service.data_path(), before);
    assert_eq!(
        fixture.service.data_path(),
        target.path().join("workspace.json")
    );
    assert!(fixture.settings().dialog.is_none());
}

#[test]
fn use_that_data_loads_the_other_file() {
    let mut fixture = Fixture::new(120, 30);
    let other = include_str!("../fixtures/workspace.json").replace("Checkout v2", "Other machine");
    let target = folder_with(&other);
    fixture.open_section('5');
    fixture.press(KeyCode::Char('m'));
    fixture.type_text(&target.path().display().to_string());
    fixture.press(KeyCode::Enter);
    fixture.press(KeyCode::Enter);
    let titles = all_tickets(&fixture.app.snapshot.workspace)
        .iter()
        .map(|ticket| ticket.title.clone())
        .collect::<Vec<_>>();
    assert!(titles.contains(&"Other machine".to_owned()));
}

#[test]
fn esc_and_the_cancel_item_leave_the_data_where_it_is() {
    let mut fixture = Fixture::new(120, 30);
    let target = folder_with(include_str!("../fixtures/workspace.json"));
    let before = fixture.service.data_path().to_path_buf();
    fixture.open_section('5');
    for key in [KeyCode::Esc, KeyCode::Char('3')] {
        fixture.press(KeyCode::Char('m'));
        fixture.type_text(&target.path().display().to_string());
        fixture.press(KeyCode::Enter);
        fixture.press(key);
        assert!(fixture.settings().dialog.is_none());
    }
    assert_eq!(fixture.service.data_path(), before);
}

#[test]
fn a_path_that_is_not_a_folder_is_refused_in_the_prompt() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_section('5');
    fixture.press(KeyCode::Char('m'));
    fixture.type_text("/definitely/not/here");
    fixture.press(KeyCode::Enter);
    assert!(fixture.dialog_prompt().error.contains("is not a folder"));
}

#[test]
fn the_home_folder_stands_for_the_tilde() {
    let home = dirs::home_dir().expect("home");
    assert_eq!(crate::settings::expand_home("~"), home);
    assert_eq!(
        crate::settings::expand_home(" ~/Documents "),
        home.join("Documents")
    );
    assert_eq!(
        crate::settings::expand_home("/tmp/x"),
        PathBuf::from("/tmp/x")
    );
    assert_eq!(
        crate::settings::expand_home("~other"),
        PathBuf::from("~other")
    );
}

// ---- import -------------------------------------------------------------------------------

#[test]
fn import_asks_for_a_file_previews_it_and_imports_on_y() {
    let mut fixture = Fixture::new(120, 30);
    let old = folder_with("");
    let file = old.path().join("workspace.v4-backup.json");
    std::fs::write(&file, OLD_FILE).expect("old file");
    fixture.open_section('6');
    assert!(fixture.screen().contains("Bring in a Tabstage data file"));
    fixture.press(KeyCode::Enter);
    assert_eq!(fixture.dialog_prompt().title, "import data file");
    fixture.type_text(&file.display().to_string());
    fixture.press(KeyCode::Enter);
    let Popup::Confirm(confirm) = &fixture.dialog().popup else {
        panic!("expected the summary");
    };
    assert!(confirm.message.contains("1 status"), "{}", confirm.message);
    assert!(confirm.message.contains("1 ticket"));
    assert!(matches!(
        fixture.dialog().pending,
        Pending::ImportConfirm(_)
    ));
    let before = all_tickets(&fixture.app.snapshot.workspace).len();

    fixture.press(KeyCode::Char('y'));
    assert!(fixture.app.settings.is_none(), "the panel makes way");
    assert_eq!(fixture.app.notice.as_deref(), Some("Imported"));
    assert_eq!(
        all_tickets(&fixture.app.snapshot.workspace).len(),
        before + 1
    );
}

#[test]
fn n_cancels_the_import() {
    let mut fixture = Fixture::new(120, 30);
    let old = folder_with("");
    let file = old.path().join("old.json");
    std::fs::write(&file, OLD_FILE).expect("old file");
    fixture.open_section('6');
    fixture.press(KeyCode::Enter);
    fixture.type_text(&file.display().to_string());
    fixture.press(KeyCode::Enter);
    let before = all_tickets(&fixture.app.snapshot.workspace).len();
    fixture.press(KeyCode::Char('n'));
    assert!(fixture.app.settings.is_some());
    assert_eq!(all_tickets(&fixture.app.snapshot.workspace).len(), before);
}

#[test]
fn the_data_file_in_use_is_refused_as_an_import() {
    let mut fixture = Fixture::new(120, 30);
    let current = fixture.dir.path().join("workspace.json");
    fixture.open_section('6');
    fixture.press(KeyCode::Enter);
    fixture.type_text(&current.display().to_string());
    fixture.press(KeyCode::Enter);
    assert_eq!(
        fixture.dialog_prompt().error,
        "That is the data file Tabstage is already using"
    );
}

#[test]
fn a_missing_import_file_is_refused_in_the_prompt() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_section('6');
    fixture.press(KeyCode::Enter);
    fixture.type_text("/no/such/file.json");
    fixture.press(KeyCode::Enter);
    assert!(!fixture.dialog_prompt().error.is_empty());
    fixture.press(KeyCode::Esc);
    assert!(fixture.app.settings.is_some());
}

#[test]
fn pasting_goes_to_the_prompt_of_settings() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_section('6');
    fixture.press(KeyCode::Enter);
    fixture.app.handle_paste("/tmp/a\nb");
    assert_eq!(fixture.dialog_prompt().editor.text(), "/tmp/a b");
}

#[test]
fn settings_scope_follows_the_pane() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_settings();
    assert_eq!(fixture.settings().scope(), Scope::Sections);
    fixture.press(KeyCode::Char('4'));
    assert_eq!(fixture.settings().scope(), Scope::In(Section::Profiles));
}

// ---- importing a data file with tickets ---------------------------------------------------

const SAMPLE_V7: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../samples/workspace-v7.json"
);

/// A copy of the v7 sample in a folder of its own, and the folder.
fn v7_copy(name: &str) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().expect("folder");
    let file = dir.path().join(name);
    std::fs::copy(SAMPLE_V7, &file).expect("copy");
    (dir, file)
}

impl Fixture {
    /// Types the path of a file in the import prompt of Settings → 6.
    fn offer_import(&mut self, file: &Path) {
        self.open_section('6');
        self.press(KeyCode::Enter);
        self.type_text(&file.display().to_string());
        self.press(KeyCode::Enter);
    }
}

fn ticket_count(workspace: &tabstage_core::Workspace) -> usize {
    all_tickets(workspace).len()
}

#[test]
fn a_data_file_with_tickets_offers_merge_open_or_cancel() {
    let mut fixture = Fixture::new(120, 30);
    let (_dir, file) = v7_copy("real.json");

    fixture.offer_import(&file);

    let list = fixture.dialog_list();
    assert!(
        list.title.starts_with("Format 7 · 3 profiles · "),
        "{}",
        list.title
    );
    assert!(list.title.ends_with(" · 7 statuses · 8 tags"));
    assert_eq!(
        fixture.dialog_labels(),
        ["Merge into my data", "Open this file instead", "Cancel"]
    );
    insta::assert_snapshot!(fixture.screen());
    let before = fixture.app.snapshot.workspace.clone();
    fixture.press(KeyCode::Char('3'));
    assert!(fixture.app.settings.is_some());
    assert_eq!(fixture.app.snapshot.workspace, before);
}

#[test]
fn merging_adds_the_file_as_one_undo_step_and_leaves_it_alone() {
    let mut fixture = Fixture::new(120, 30);
    let (_dir, file) = v7_copy("real.json");
    let original = std::fs::read(&file).expect("read");
    let before = fixture.app.snapshot.workspace.clone();

    fixture.offer_import(&file);
    fixture.press(KeyCode::Char('1'));

    assert!(fixture.app.settings.is_none(), "the panel makes way");
    let notice = fixture.app.notice.clone().expect("notice");
    assert!(notice.starts_with("Imported "), "{notice}");
    assert!(notice.contains("into 3 profiles (skipped "), "{notice}");
    let merged = fixture.app.snapshot.workspace.clone();
    assert!(ticket_count(&merged) > ticket_count(&before));
    assert_eq!(std::fs::read(&file).expect("read"), original);
    let saved = FileStore::new(fixture.dir.path().join("workspace.json"))
        .load()
        .expect("load")
        .expect("document");
    assert_eq!(saved.workspace, merged);

    fixture.press(KeyCode::Char('u'));
    assert_eq!(fixture.app.snapshot.workspace, before);
}

#[test]
fn merging_the_same_file_again_adds_nothing() {
    let mut fixture = Fixture::new(120, 30);
    let dir = tempfile::tempdir().expect("folder");
    let file = dir.path().join("other.json");
    let mut source = tabstage_core::Workspace::new();
    let profile = source.profiles()[0].id;
    source
        .rename_profile(profile, "Side project")
        .expect("rename");
    let status = source
        .add_status("Brand new", ProfileColor::default())
        .expect("status");
    source
        .add_ticket(
            tabstage_core::TicketPlace::Profile(profile),
            "Only there",
            Some(status),
        )
        .expect("ticket");
    source.add_note(profile, "A note").expect("note");
    let document = tabstage_store::Document {
        workspace: source,
        ..Default::default()
    };
    std::fs::write(&file, tabstage_store::to_json(&document)).expect("write");

    fixture.offer_import(&file);
    fixture.press(KeyCode::Char('1'));
    assert_eq!(
        fixture.app.notice.as_deref(),
        Some(
            "Imported 1 ticket, 1 note, 1 status, 0 tags into 1 profile (skipped 0 already present)"
        )
    );
    let first = fixture.app.snapshot.workspace.clone();

    fixture.offer_import(&file);
    fixture.press(KeyCode::Char('1'));

    assert_eq!(fixture.app.snapshot.workspace, first);
    assert_eq!(
        fixture.app.notice.as_deref(),
        Some(
            "Imported 0 tickets, 0 notes, 0 statuses, 0 tags into 1 profile (skipped 2 already present)"
        )
    );
}

#[test]
fn opening_the_file_instead_asks_first_then_upgrades_it_keeping_a_copy() {
    let mut fixture = Fixture::new(120, 30);
    let (dir, file) = v7_copy("real.json");
    let original = std::fs::read(&file).expect("read");
    let mine = fixture.dir.path().join("workspace.json");

    fixture.offer_import(&file);
    fixture.press(KeyCode::Char('2'));
    let Popup::Confirm(confirm) = &fixture.dialog().popup else {
        panic!("expected the question");
    };
    assert_eq!(
        confirm.message,
        "Tabstage will use this file from now on and upgrade it to format 8 when it saves; a copy of the original is kept as real.v7-backup.json."
    );
    fixture.press(KeyCode::Char('n'));
    assert_eq!(fixture.service.data_path(), mine);

    fixture.offer_import(&file);
    fixture.press(KeyCode::Char('2'));
    fixture.press(KeyCode::Char('y'));

    assert_eq!(fixture.service.data_path(), file);
    assert!(fixture.app.settings.is_none());
    assert_eq!(fixture.app.notice.as_deref(), Some("Now using real.json"));
    assert_eq!(
        std::fs::read(&file).expect("read"),
        original,
        "opening writes nothing"
    );
    fixture
        .service
        .apply(Command::AddStatus {
            name: "Parked".to_owned(),
            color: ProfileColor::default(),
        })
        .expect("save");
    assert_eq!(
        std::fs::read(dir.path().join("real.v7-backup.json")).expect("backup"),
        original
    );
    let text = std::fs::read_to_string(&file).expect("read");
    assert!(text.contains(r#""version": 8"#));
    assert!(text.contains("Parked"));
}

#[test]
fn a_file_that_is_not_tabstage_or_is_too_new_gets_a_plain_message() {
    let mut fixture = Fixture::new(120, 30);
    let dir = tempfile::tempdir().expect("folder");
    let junk = dir.path().join("junk.json");
    std::fs::write(&junk, "{{ nope").expect("write");
    fixture.offer_import(&junk);
    assert_eq!(
        fixture.dialog_prompt().error,
        "file is not a Tabstage data file"
    );
    fixture.press(KeyCode::Esc);

    let newer = dir.path().join("newer.json");
    std::fs::write(&newer, r#"{"app":"tabstage","version":99,"workspace":{}}"#).expect("write");
    fixture.offer_import(&newer);
    let error = fixture.dialog_prompt().error.clone();
    assert!(
        error.starts_with("data file version 99 is newer than this app supports"),
        "{error}"
    );
}

#[test]
fn the_palette_imports_a_data_file_without_changing_the_profile() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('j'));
    let profile = fixture.app.profile;
    fixture.press(KeyCode::Char(':'));
    fixture.type_text("import data");
    fixture.press(KeyCode::Enter);
    assert_eq!(fixture.dialog_prompt().title, "import data file");
    fixture.press(KeyCode::Esc);
    assert!(fixture.app.settings.is_none());
    assert_eq!(fixture.app.profile, profile);
}

// ---- frames --------------------------------------------------------------------------------

/// The screen with the line that holds the temp path replaced, so the
/// snapshot does not depend on where the test ran.
fn stable(screen: &str) -> String {
    screen
        .lines()
        .map(|line| {
            if line.contains("workspace.json") || line.contains('…') && line.contains("tmp") {
                "<path line>".to_owned()
            } else {
                line.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn settings_theme_frame_120x30() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_settings();
    insta::assert_snapshot!(fixture.screen());
}

#[test]
fn settings_statuses_frame_120x30() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_section('2');
    fixture.press(KeyCode::Char('j'));
    insta::assert_snapshot!(fixture.screen());
}

#[test]
fn settings_profiles_frame_120x30() {
    let mut fixture = Fixture::with_browsers(120, 30, browsers());
    fixture.open_section('4');
    insta::assert_snapshot!(fixture.screen());
}

#[test]
fn settings_data_frame_120x30() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_section('5');
    insta::assert_snapshot!(stable(&fixture.screen()));
}

#[test]
fn settings_color_list_frame_120x30() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_section('2');
    fixture.press(KeyCode::Char('c'));
    insta::assert_snapshot!(fixture.screen());
}

#[test]
fn settings_help_frame_120x30() {
    let mut fixture = Fixture::new(120, 30);
    fixture.open_settings();
    fixture.press(KeyCode::Char('?'));
    insta::assert_snapshot!(fixture.screen());
}
