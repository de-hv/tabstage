//! The profiles pane actions, J/K reordering, tags in rows and the move list.

use tabstage_core::{ProfileColor, TicketPlace};

use super::*;
use crate::popup::Popup;
use crate::settings::Dialog;

impl Fixture {
    fn saved_workspace(&self) -> tabstage_core::Workspace {
        self.service.snapshot().workspace
    }

    /// The popup a profile action opened, which lives in the overlay panel.
    fn dialog_popup(&self) -> &Popup {
        match &self.app.settings {
            Some(settings) if settings.overlay => match &settings.dialog {
                Some(Dialog { popup, .. }) => popup,
                None => panic!("no dialog"),
            },
            _ => panic!("no profile dialog is open"),
        }
    }

    /// Titles of the top-level tickets of the active profile, in file order.
    fn top_titles(&self) -> Vec<String> {
        self.app
            .profile_ref()
            .expect("profile")
            .tickets
            .iter()
            .map(|ticket| ticket.title.clone())
            .collect()
    }
}

fn tree_line(fixture: &Fixture, needle: &str) -> String {
    fixture
        .screen()
        .lines()
        .find(|line| line.contains(needle))
        .unwrap_or_else(|| panic!("no line with {needle}"))
        .to_owned()
}

// ---- profiles pane actions ----------------------------------------------

#[test]
fn a_in_the_profiles_pane_creates_a_profile_and_selects_it() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('1'));
    fixture.press(KeyCode::Char('a'));
    assert!(matches!(fixture.dialog_popup(), Popup::Prompt(_)));
    fixture.type_text("QA");
    fixture.press(KeyCode::Enter);
    assert!(fixture.app.settings.is_none());
    assert_eq!(fixture.profile_names().len(), 4);
    let new = fixture
        .saved_workspace()
        .profiles()
        .iter()
        .find(|profile| profile.name == "QA")
        .expect("QA")
        .clone();
    assert_eq!(fixture.app.profile_ref().map(|p| p.id), Some(new.id));
    assert_ne!(new.color, ProfileColor::Palette(7));
    assert!(fixture.screen().contains("● QA"));
    assert_eq!(fixture.app.focus, Pane::Profiles);
}

#[test]
fn r_in_the_profiles_pane_renames_the_active_profile() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('1'));
    fixture.press(KeyCode::Char('j'));
    fixture.press(KeyCode::Char('r'));
    let Popup::Prompt(prompt) = fixture.dialog_popup() else {
        panic!("expected a prompt");
    };
    assert_eq!(prompt.editor.text(), "Cliente Acme");
    fixture.ctrl('u');
    fixture.type_text("Acme Inc");
    fixture.press(KeyCode::Enter);
    assert_eq!(fixture.profile_names()[1], "Acme Inc");
    assert_eq!(fixture.app.profile, 1);
}

#[test]
fn d_in_the_profiles_pane_asks_who_takes_the_tickets_and_u_undoes() {
    let mut fixture = Fixture::new(120, 30);
    let before = fixture.saved_workspace();
    fixture.press(KeyCode::Char('1'));
    fixture.press(KeyCode::Char('d'));
    let Popup::List(list) = fixture.dialog_popup() else {
        panic!("expected the heir list");
    };
    assert_eq!(list.items.len(), 2);
    fixture.press(KeyCode::Char('1'));
    assert!(fixture.app.settings.is_none());
    assert_eq!(fixture.profile_names(), ["Cliente Acme", "Personal"]);
    assert_eq!(fixture.app.profile, 0);
    let inherited = fixture.app.profile_ref().expect("profile").tickets.len();
    assert!(inherited > 3, "the heir got the tickets of Trabajo");
    fixture.press(KeyCode::Char('u'));
    assert_eq!(fixture.saved_workspace(), before);
}

#[test]
fn the_last_profile_cannot_be_deleted() {
    let mut fixture = Fixture::new(120, 30);
    for _ in 0..2 {
        let profile = fixture.app.profile_ref().expect("profile").id;
        let to = fixture.saved_workspace().profiles()[1].id;
        fixture
            .service
            .apply(tabstage_app::Command::RemoveProfile {
                profile,
                move_items_to: to,
            })
            .expect("remove");
        fixture.app.refresh(fixture.service.snapshot());
    }
    fixture.press(KeyCode::Char('1'));
    fixture.press(KeyCode::Char('d'));
    assert_eq!(
        fixture.app.notice.as_deref(),
        Some("Keep at least one profile")
    );
    assert!(fixture.app.settings.is_none());
}

#[test]
fn capital_j_and_k_in_the_profiles_pane_reorder_them_as_one_undo_step_each() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('1'));
    fixture.press(KeyCode::Char('J'));
    assert_eq!(
        fixture.profile_names(),
        ["Cliente Acme", "Trabajo", "Personal"]
    );
    assert_eq!(fixture.app.profile, 1);
    fixture.press(KeyCode::Char('J'));
    fixture.press(KeyCode::Char('J'));
    assert_eq!(
        fixture.app.notice.as_deref(),
        Some("Already the last profile")
    );
    assert_eq!(
        fixture.profile_names(),
        ["Cliente Acme", "Personal", "Trabajo"]
    );
    fixture.press(KeyCode::Char('u'));
    assert_eq!(
        fixture.profile_names(),
        ["Cliente Acme", "Trabajo", "Personal"]
    );
    fixture.press(KeyCode::Char('K'));
    fixture.press(KeyCode::Char('K'));
    assert_eq!(
        fixture.app.notice.as_deref(),
        Some("Already the first profile")
    );
    assert_eq!(fixture.profile_names()[0], "Trabajo");
}

#[test]
fn c_in_the_profiles_pane_sets_a_palette_or_a_custom_color() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('1'));
    fixture.press(KeyCode::Char('c'));
    let Popup::List(list) = fixture.dialog_popup() else {
        panic!("expected the colors");
    };
    assert!(list.items.iter().any(|item| item.label == "Custom color…"));
    fixture.press(KeyCode::Char('2'));
    assert_eq!(
        fixture.saved_workspace().profiles()[0].color,
        ProfileColor::Palette(1)
    );
    fixture.press(KeyCode::Char('c'));
    fixture.press(KeyCode::Char('#'));
    fixture.type_text("FF6A3D");
    fixture.press(KeyCode::Enter);
    assert_eq!(
        fixture.saved_workspace().profiles()[0].color,
        ProfileColor::Custom([0xff, 0x6a, 0x3d])
    );
}

#[test]
fn b_in_the_profiles_pane_lists_the_browsers() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('1'));
    fixture.press(KeyCode::Char('b'));
    let Popup::List(list) = fixture.dialog_popup() else {
        panic!("expected the browsers");
    };
    assert!(list.title.starts_with("browser for Trabajo"));
    fixture.press(KeyCode::Esc);
    assert!(fixture.app.settings.is_none());
}

#[test]
fn the_profile_actions_are_in_the_palette_and_work_from_the_tree() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char(':'));
    fixture.type_text("new profile");
    fixture.press(KeyCode::Enter);
    assert!(matches!(fixture.dialog_popup(), Popup::Prompt(_)));
}

// ---- tags in rows ---------------------------------------------------------

#[test]
fn tags_follow_the_title_in_their_own_color_name() {
    let fixture = Fixture::new(120, 30);
    let line = tree_line(&fixture, "PAY-210 Saved cards");
    assert!(line.contains("Saved cards #backend"), "{line}");
}

#[test]
fn tags_are_dropped_from_the_end_into_a_plus_n_before_the_title_is_cut() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-200");
    let line = tree_line(&fixture, "v2 PAY-200 ");
    assert!(line.contains("Checkout v2 #backend #frontend"), "{line}");

    let tight = Fixture::new(100, 30);
    let line = tree_line(&tight, "v2 PAY-200 ");
    assert!(line.contains("Checkout v2 +2"), "{line}");
}

#[test]
fn the_title_keeps_eight_chars_before_the_tags_go() {
    use ratatui::style::Style;
    let theme = crate::theme::Theme::default();
    let tags = vec![
        ("#frontend".to_owned(), Style::new()),
        ("#backend".to_owned(), Style::new()),
    ];
    let text = |room: usize| -> String {
        {
            let spans = crate::ui::list::title_with_tags(
                &theme,
                "Checkout of the new flow",
                Style::new(),
                &tags,
                room,
            );
            spans.iter().map(|span| span.content.as_ref()).collect()
        }
    };
    // Everything fits.
    assert_eq!(
        text(60).trim_end(),
        "Checkout of the new flow #frontend #backend"
    );
    // Last tag goes first.
    assert_eq!(text(40).trim_end(), "Checkout of the new flow #frontend +1");
    // Then all of them, with +N.
    assert_eq!(text(30).trim_end(), "Checkout of the new flow +2");
    // Then the title is cut, still with +N while 8 chars are kept.
    assert_eq!(text(20).trim_end(), "Checkout of the … +2");
    assert_eq!(text(11).trim_end(), "Checkou… +2");
    // Below that the tags are gone.
    assert_eq!(text(10).trim_end(), "Checkout …");
}

// ---- J/K in the tree --------------------------------------------------------

#[test]
fn j_moves_a_ticket_down_its_lane_past_tickets_of_other_statuses() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-200");
    let before = fixture.top_titles();
    // WEB-100 (another status) sits between PAY-200 and OPS-40 in the file.
    assert_eq!(
        &before[..3],
        [
            "Checkout v2",
            "Onboarding revamp",
            "Migrate CI to new runners"
        ]
    );
    fixture.press(KeyCode::Char('J'));
    let after = fixture.top_titles();
    assert_eq!(
        &after[..3],
        [
            "Onboarding revamp",
            "Migrate CI to new runners",
            "Checkout v2"
        ]
    );
    assert_eq!(fixture.selected_title(), "Checkout v2");
    // Back before OPS-40, but after WEB-100, which is in another lane.
    fixture.press(KeyCode::Char('K'));
    let back = fixture.top_titles();
    assert_eq!(
        &back[..3],
        [
            "Onboarding revamp",
            "Checkout v2",
            "Migrate CI to new runners"
        ]
    );
    assert_eq!(fixture.selected_title(), "Checkout v2");
}

#[test]
fn each_reorder_is_one_undo_step() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-200");
    let before = fixture.top_titles();
    fixture.press(KeyCode::Char('J'));
    fixture.press(KeyCode::Char('u'));
    assert_eq!(fixture.top_titles(), before);
    assert_eq!(fixture.app.notice.as_deref(), Some("Undone"));
}

#[test]
fn the_edges_of_a_lane_say_so_and_change_nothing() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-200");
    let before = fixture.saved_workspace();
    fixture.press(KeyCode::Char('K'));
    assert_eq!(
        fixture.app.notice.as_deref(),
        Some("Already first in In Dev")
    );
    fixture.press(KeyCode::Char('J'));
    fixture.press(KeyCode::Char('J'));
    assert_eq!(
        fixture.app.notice.as_deref(),
        Some("Already last in In Dev")
    );
    fixture.press(KeyCode::Char('u'));
    fixture.press(KeyCode::Char('u'));
    assert_eq!(fixture.saved_workspace(), before);
}

#[test]
fn a_sub_ticket_moves_among_its_siblings() {
    let mut fixture = Fixture::new(120, 30);
    let parent = fixture.ticket("PAY-200");
    let children = |fixture: &Fixture| -> Vec<String> {
        fixture
            .saved_workspace()
            .ticket(parent)
            .expect("parent")
            .ticket
            .children
            .iter()
            .map(|child| child.title.clone())
            .collect()
    };
    let before = children(&fixture);
    assert!(before.len() >= 2);
    fixture.app.select(RowId::Ticket(
        fixture.find(|ticket| ticket.title == before[0]),
    ));
    fixture.press(KeyCode::Char('K'));
    assert_eq!(fixture.app.notice.as_deref(), Some("Already first"));
    fixture.press(KeyCode::Char('J'));
    let after = children(&fixture);
    assert_eq!(after[1], before[0]);
    assert_eq!(after[0], before[1]);
    assert_eq!(fixture.selected_title(), before[0]);
}

#[test]
fn notes_move_among_notes_and_lanes_do_not_move() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('G'));
    assert_eq!(fixture.selected_title(), "Retro ideas");
    fixture.press(KeyCode::Char('J'));
    assert_eq!(fixture.app.notice.as_deref(), Some("Already last in notes"));
    fixture.press(KeyCode::Char('K'));
    let notes: Vec<String> = fixture
        .app
        .profile_ref()
        .expect("profile")
        .notes
        .iter()
        .map(|note| note.title.clone())
        .collect();
    assert_eq!(notes, ["Retro ideas", "Standup notes"]);
    assert_eq!(fixture.selected_title(), "Retro ideas");
    fixture.press(KeyCode::Char('K'));
    assert_eq!(
        fixture.app.notice.as_deref(),
        Some("Already first in notes")
    );

    fixture.press(KeyCode::Char('g'));
    assert!(fixture.app.on_lane());
    let before = fixture.saved_workspace();
    fixture.press(KeyCode::Char('J'));
    assert!(fixture.app.notice.is_some());
    assert_eq!(fixture.saved_workspace(), before);
}

// ---- move to ---------------------------------------------------------------

#[test]
fn the_move_list_offers_profiles_and_valid_parents_only() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('m'));
    let labels = fixture.labels();
    for profile in ["Trabajo", "Cliente Acme", "Personal"] {
        assert!(
            labels.iter().any(|label| label.starts_with(profile)),
            "{profile}"
        );
    }
    assert!(
        labels
            .iter()
            .any(|label| label.starts_with("↳ PAY-220 Apple Pay"))
    );
    // Not itself, not a task (tasks hold nothing), not a descendant.
    assert!(!labels.iter().any(|label| label.contains("PAY-230")));
    assert!(!labels.iter().any(|label| label.contains("PAY-231")));
    // Grouped by profile: a profile row comes before its tickets.
    let work = labels
        .iter()
        .position(|label| label == "Trabajo")
        .expect("row");
    let acme = labels
        .iter()
        .position(|label| label == "Cliente Acme")
        .expect("row");
    let epic = labels
        .iter()
        .position(|label| label.starts_with("↳ PAY-200"))
        .expect("row");
    assert!(work < epic && epic < acme);
}

#[test]
fn a_long_move_list_filters_as_you_type() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('m'));
    let all = fixture.labels().len();
    assert!(all > 9);
    fixture.type_text("apple");
    assert_eq!(fixture.labels().len(), 1);
    assert!(fixture.list().title.contains("apple"));
    fixture.press(KeyCode::Backspace);
    fixture.press(KeyCode::Backspace);
    fixture.press(KeyCode::Backspace);
    fixture.press(KeyCode::Backspace);
    fixture.press(KeyCode::Backspace);
    assert_eq!(fixture.labels().len(), all);
    fixture.type_text("zzz");
    assert!(fixture.labels().is_empty());
    fixture.press(KeyCode::Esc);
    assert_eq!(fixture.labels().len(), all);
    fixture.type_text("apple pay");
    fixture.press(KeyCode::Enter);
    assert!(fixture.app.popup.is_none());
    let saved = fixture.saved_workspace();
    let parent = saved.ticket(fixture.ticket("PAY-220")).expect("parent");
    assert!(
        parent
            .ticket
            .children
            .iter()
            .any(|c| c.key.as_deref() == Some("PAY-230"))
    );
}

#[test]
fn a_short_move_list_keeps_digits() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('G'));
    fixture.press(KeyCode::Char('m'));
    assert!(fixture.list().filter.is_none());
    let _ = TicketPlace::Profile;
}

#[test]
fn m_is_in_the_footer_and_the_help_says_what_it_does() {
    let fixture = Fixture::new(120, 30);
    assert!(fixture.screen().contains("m move to"));
    let entry = keymap::find_entry("move").expect("entry");
    assert_eq!(entry.label, "Move to another parent or profile");
}
