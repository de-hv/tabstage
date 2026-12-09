//! One key test per editing action, against a service on a temp file.

use std::cell::RefCell;
use std::rc::Rc;

use tabstage_core::{Icon, Ticket, TicketKind, Workspace};

use super::*;
use crate::app::delete_ticket_question;
use crate::clipboard::Clipboard;
use crate::popup::{Choice, Confirm, List, Popup, Prompt};

impl Fixture {
    /// What the service has saved.
    pub(super) fn saved(&self) -> Workspace {
        self.service.snapshot().workspace
    }

    pub(super) fn data(&self, key: &str) -> Ticket {
        let id = self.ticket(key);
        self.saved().ticket(id).expect("ticket").ticket.clone()
    }

    pub(super) fn status_name(&self, key: &str) -> Option<String> {
        let saved = self.saved();
        self.data(key)
            .status
            .and_then(|status| saved.status(status))
            .map(|status| status.name.clone())
    }

    pub(super) fn by_title(&self, title: &str) -> TicketId {
        self.find(|ticket| ticket.title == title)
    }

    pub(super) fn ctrl(&mut self, c: char) {
        let key = KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL);
        self.app.handle_key(key, &mut self.service);
    }

    pub(super) fn list(&self) -> &List {
        match &self.app.popup {
            Some(Popup::List(list)) => list,
            other => panic!("expected a list, found {other:?}"),
        }
    }

    pub(super) fn form(&self) -> &crate::form::TicketForm {
        match &self.app.popup {
            Some(Popup::Form(form)) => form,
            other => panic!("expected the new ticket form, found {other:?}"),
        }
    }

    pub(super) fn prompt(&self) -> &Prompt {
        match &self.app.popup {
            Some(Popup::Prompt(prompt)) => prompt,
            other => panic!("expected a prompt, found {other:?}"),
        }
    }

    pub(super) fn labels(&self) -> Vec<String> {
        self.list()
            .items
            .iter()
            .map(|item| item.label.clone())
            .collect()
    }

    /// Moves to the item with this label and picks it with Enter.
    pub(super) fn choose_label(&mut self, label: &str) {
        if self.list().filter.is_some() {
            self.type_text(label);
            self.press(KeyCode::Enter);
            return;
        }
        let at = self
            .list()
            .items
            .iter()
            .position(|item| item.label.starts_with(label))
            .unwrap_or_else(|| panic!("no item {label}"));
        while self.list().index < at {
            self.press(KeyCode::Char('j'));
        }
        self.press(KeyCode::Enter);
    }

    pub(super) fn submit(&mut self, text: &str) {
        self.type_text(text);
        self.press(KeyCode::Enter);
    }

    pub(super) fn profile_name_of(&self, id: TicketId) -> String {
        let saved = self.saved();
        saved.ticket(id).expect("ticket").profile.name.clone()
    }
}

#[derive(Debug, Clone, Default)]
struct Recorder {
    copied: Rc<RefCell<Vec<String>>>,
    works: bool,
}

impl Clipboard for Recorder {
    fn copy(&mut self, text: &str) -> bool {
        self.copied.borrow_mut().push(text.to_owned());
        self.works
    }
}

// ---- status ---------------------------------------------------------------

#[test]
fn s_opens_the_status_list_and_a_number_sets_it() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('s'));
    let labels = fixture.labels();
    assert_eq!(labels.first().map(String::as_str), Some("To Do"));
    assert_eq!(labels[labels.len() - 2], "none");
    assert_eq!(labels.last().map(String::as_str), Some("+ new status…"));
    assert_eq!(fixture.list().index, 0, "starts on the current status");

    fixture.press(KeyCode::Char('3'));
    assert!(fixture.app.popup.is_none());
    assert_eq!(fixture.status_name("PAY-230").as_deref(), Some("In Dev"));
    assert_eq!(fixture.selected_title(), "Load test checkout");
}

#[test]
fn zero_clears_the_status_and_j_enter_picks_the_next() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-231");
    fixture.press(KeyCode::Char('s'));
    assert_eq!(fixture.list().index, 5, "In STG is the sixth status");
    fixture.press(KeyCode::Char('j'));
    fixture.press(KeyCode::Enter);
    assert_eq!(
        fixture.status_name("PAY-231").as_deref(),
        Some("Ready to PROD")
    );

    fixture.press(KeyCode::Char('s'));
    fixture.press(KeyCode::Char('0'));
    assert_eq!(fixture.status_name("PAY-231"), None);
    assert_eq!(fixture.selected_title(), "Double charge on retry");
}

#[test]
fn esc_closes_the_status_list_without_changes() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    let before = fixture.saved();
    fixture.press(KeyCode::Char('s'));
    fixture.press(KeyCode::Esc);
    assert!(fixture.app.popup.is_none());
    assert_eq!(fixture.saved(), before);
}

#[test]
fn angle_brackets_step_the_status_with_notices_at_the_edges() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-231");
    fixture.press(KeyCode::Char('>'));
    assert_eq!(
        fixture.status_name("PAY-231").as_deref(),
        Some("Ready to PROD")
    );
    fixture.press(KeyCode::Char('>'));
    assert_eq!(
        fixture.app.notice.as_deref(),
        Some("Already at the last status")
    );
    fixture.press(KeyCode::Char('<'));
    assert_eq!(fixture.status_name("PAY-231").as_deref(), Some("In STG"));

    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('<'));
    assert_eq!(fixture.status_name("PAY-230"), None);
    fixture.press(KeyCode::Char('<'));
    assert_eq!(fixture.app.notice.as_deref(), Some("No status yet"));
    fixture.press(KeyCode::Char('>'));
    assert_eq!(fixture.status_name("PAY-230").as_deref(), Some("To Do"));
}

#[test]
fn n_in_the_status_list_creates_a_status_and_sets_it() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('s'));
    fixture.press(KeyCode::Char('n'));
    assert_eq!(fixture.prompt().title, "new status");
    fixture.submit("QA");
    assert!(fixture.app.popup.is_none());
    assert_eq!(fixture.saved().statuses().len(), 8);
    assert_eq!(fixture.status_name("PAY-230").as_deref(), Some("QA"));
}

#[test]
fn capital_s_creates_a_status_and_a_duplicate_is_refused() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('S'));
    fixture.submit("Blocked");
    assert_eq!(fixture.status_name("PAY-230").as_deref(), Some("Blocked"));

    fixture.press(KeyCode::Char('S'));
    fixture.submit("blocked");
    assert!(fixture.prompt().error.contains("already exists"));
    assert_eq!(fixture.saved().statuses().len(), 8);
    fixture.press(KeyCode::Char('x'));
    assert!(fixture.prompt().error.is_empty(), "typing clears the error");
}

#[test]
fn status_keys_on_a_note_or_a_lane_say_why() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('G'));
    fixture.press(KeyCode::Char('s'));
    assert_eq!(fixture.app.notice.as_deref(), Some("Notes have no status"));
    fixture.press(KeyCode::Char('g'));
    fixture.press(KeyCode::Char('s'));
    assert_eq!(fixture.app.notice.as_deref(), Some("Select a ticket first"));
}

// ---- tags -----------------------------------------------------------------

#[test]
fn tags_toggle_with_numbers_and_space_and_enter_closes() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-232");
    fixture.press(KeyCode::Char('t'));
    assert_eq!(fixture.labels()[0], "#backend");
    assert_eq!(
        fixture.labels().last().map(String::as_str),
        Some("new tag…")
    );
    fixture.press(KeyCode::Char('2'));
    assert!(fixture.app.popup.is_some(), "the list stays open");
    assert_eq!(fixture.data("PAY-232").tags.len(), 1);
    fixture.press(KeyCode::Char('j'));
    fixture.press(KeyCode::Char('j'));
    fixture.press(KeyCode::Char(' '));
    assert_eq!(fixture.data("PAY-232").tags.len(), 2);
    assert_eq!(fixture.list().index, 2);
    fixture.press(KeyCode::Char(' '));
    assert_eq!(fixture.data("PAY-232").tags.len(), 1);
    fixture.press(KeyCode::Enter);
    assert!(fixture.app.popup.is_none());
    let saved = fixture.saved();
    let tag = saved.tag(fixture.data("PAY-232").tags[0]).expect("tag");
    assert_eq!(tag.name, "blocked");
}

#[test]
fn n_in_the_tags_list_creates_a_tag_on_the_ticket_and_comes_back() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-232");
    fixture.press(KeyCode::Char('t'));
    fixture.press(KeyCode::Char('n'));
    fixture.submit("perf");
    assert_eq!(fixture.list().title, "tags");
    let saved = fixture.saved();
    let names: Vec<&str> = fixture
        .data("PAY-232")
        .tags
        .iter()
        .filter_map(|tag| saved.tag(*tag))
        .map(|tag| tag.name.as_str())
        .collect();
    assert_eq!(names, ["perf"]);

    fixture.press(KeyCode::Char('n'));
    fixture.submit("PERF");
    assert!(fixture.prompt().error.contains("already exists"));
}

// ---- kind -----------------------------------------------------------------

fn kinds_offered(fixture: &mut Fixture, key: &str) -> Vec<String> {
    fixture.select(key);
    fixture.press(KeyCode::Char('T'));
    let labels = fixture.labels();
    fixture.press(KeyCode::Esc);
    labels
}

#[test]
fn the_type_list_only_has_kinds_that_fit_the_parent_and_the_children() {
    let mut fixture = Fixture::new(120, 30);
    // An epic whose children are stories can only stay an epic.
    assert_eq!(kinds_offered(&mut fixture, "PAY-200"), ["epic"]);
    // A story under an epic, holding tasks and bugs.
    assert_eq!(kinds_offered(&mut fixture, "PAY-210"), ["story"]);
    // A leaf under a story: what a story holds.
    assert_eq!(
        kinds_offered(&mut fixture, "PAY-211"),
        ["task", "bug", "spike"]
    );
    // A leaf under an epic.
    assert_eq!(
        kinds_offered(&mut fixture, "PAY-230"),
        ["story", "task", "bug", "spike"]
    );
    // A top-level leaf can be anything.
    assert_eq!(
        kinds_offered(&mut fixture, "DATA-7"),
        ["epic", "story", "task", "bug", "spike"]
    );
}

#[test]
fn picking_a_type_changes_it_and_starts_on_the_current_one() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-211");
    fixture.press(KeyCode::Char('T'));
    assert_eq!(fixture.list().index, 0);
    fixture.press(KeyCode::Char('2'));
    assert!(fixture.app.popup.is_none());
    assert_eq!(fixture.data("PAY-211").kind, TicketKind::Bug);
    fixture.press(KeyCode::Char('T'));
    assert_eq!(fixture.list().index, 1);
}

// ---- icon -----------------------------------------------------------------

#[test]
fn the_icon_list_sets_an_emoji_text_or_goes_back_to_the_default() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('i'));
    fixture.press(KeyCode::Char('1'));
    assert_eq!(fixture.data("PAY-230").icon, Icon::emoji("🚀").ok());

    fixture.press(KeyCode::Char('i'));
    fixture.press(KeyCode::Char('t'));
    fixture.submit("toolong");
    assert!(!fixture.prompt().error.is_empty());
    fixture.ctrl('u');
    fixture.submit("ab");
    assert_eq!(fixture.data("PAY-230").icon, Icon::text("ab").ok());

    fixture.press(KeyCode::Char('i'));
    fixture.press(KeyCode::Char('0'));
    assert_eq!(fixture.data("PAY-230").icon, None);
}

#[test]
fn the_icon_of_a_note_can_be_changed_too() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('G'));
    fixture.press(KeyCode::Char('i'));
    fixture.press(KeyCode::Char('2'));
    let Some(crate::app::Current::Note { note, .. }) = fixture.app.current() else {
        panic!("a note is selected");
    };
    assert_eq!(note.icon, Icon::emoji("🐛").ok());
}

// ---- rename, key, link ----------------------------------------------------

#[test]
fn r_renames_with_the_current_title_as_the_start() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('r'));
    assert_eq!(fixture.prompt().editor.text(), "Load test checkout");
    fixture.press(KeyCode::Enter);
    fixture.press(KeyCode::Char('r'));
    fixture.ctrl('u');
    fixture.press(KeyCode::Enter);
    assert!(fixture.app.popup.is_some(), "an empty name is not saved");
    fixture.submit("Stress test");
    assert!(fixture.app.popup.is_none());
    assert_eq!(fixture.data("PAY-230").title, "Stress test");
}

#[test]
fn r_renames_a_note() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('G'));
    fixture.press(KeyCode::Char('r'));
    fixture.ctrl('u');
    fixture.submit("Books");
    assert_eq!(fixture.selected_title(), "Books");
}

#[test]
fn hash_sets_and_clears_the_key() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('#'));
    assert_eq!(fixture.prompt().editor.text(), "PAY-230");
    fixture.ctrl('u');
    fixture.submit("PAY-999");
    assert_eq!(fixture.data("PAY-999").title, "Load test checkout");

    fixture.press(KeyCode::Char('#'));
    fixture.ctrl('u');
    fixture.press(KeyCode::Enter);
    assert!(fixture.app.popup.is_none());
    let ticket = fixture
        .saved()
        .ticket(fixture.by_title("Load test checkout"))
        .expect("ticket")
        .ticket
        .key
        .clone();
    assert_eq!(ticket, None);
}

#[test]
fn capital_l_sets_the_link_and_refuses_a_bad_address() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    let before = fixture.data("PAY-230").url;
    fixture.press(KeyCode::Char('L'));
    fixture.ctrl('u');
    fixture.submit("not a link");
    assert_eq!(
        fixture.prompt().error,
        "Enter an address that starts with http:// or https://"
    );
    assert_eq!(fixture.data("PAY-230").url, before);

    fixture.ctrl('u');
    fixture.submit("https://example.com/x");
    assert!(fixture.app.popup.is_none());
    let url = fixture.data("PAY-230").url.expect("link");
    assert_eq!(url.as_str(), "https://example.com/x");

    fixture.press(KeyCode::Char('L'));
    fixture.ctrl('u');
    fixture.press(KeyCode::Enter);
    assert_eq!(fixture.data("PAY-230").url, None);
}

// ---- delete ---------------------------------------------------------------

#[test]
fn d_asks_first_and_only_y_deletes_with_the_sub_tickets() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-210");
    fixture.press(KeyCode::Char('d'));
    let Some(Popup::Confirm(confirm)) = &fixture.app.popup else {
        panic!("a question");
    };
    assert_eq!(confirm.message, "Delete PAY-210 Saved cards?");
    assert_eq!(
        confirm.lines[0].text,
        "Its 3 sub-tickets are deleted with it:"
    );
    fixture.press(KeyCode::Char('x'));
    assert!(fixture.app.popup.is_some(), "other keys do not answer");
    fixture.press(KeyCode::Char('N'));
    assert!(fixture.app.popup.is_none());
    assert!(fixture.saved().ticket(fixture.ticket("PAY-210")).is_some());

    for key in [KeyCode::Enter, KeyCode::Char('n'), KeyCode::Esc] {
        fixture.press(KeyCode::Char('d'));
        fixture.press(key);
        assert!(fixture.app.popup.is_none());
        assert!(fixture.saved().ticket(fixture.ticket("PAY-210")).is_some());
    }

    let id = fixture.ticket("PAY-210");
    let child = fixture.ticket("PAY-211");
    fixture.press(KeyCode::Char('d'));
    fixture.press(KeyCode::Char('y'));
    assert!(fixture.saved().ticket(id).is_none());
    assert!(fixture.saved().ticket(child).is_none());
    assert_eq!(fixture.app.notice.as_deref(), Some("Deleted · u to undo"));
    assert_eq!(fixture.selected_title(), "Apple Pay");

    fixture.press(KeyCode::Char('u'));
    assert!(fixture.saved().ticket(id).is_some());
    assert!(fixture.saved().ticket(child).is_some());
}

#[test]
fn the_delete_and_backspace_keys_open_the_question_too() {
    for key in [KeyCode::Delete, KeyCode::Backspace] {
        let mut fixture = Fixture::new(120, 30);
        fixture.select("PAY-230");
        fixture.press(key);
        assert!(matches!(fixture.app.popup, Some(Popup::Confirm(_))));
    }
}

#[test]
fn clicking_outside_the_question_keeps_the_ticket() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('d'));
    fixture.click(0, 0);
    assert!(fixture.app.popup.is_none());
    assert!(fixture.saved().ticket(fixture.ticket("PAY-230")).is_some());
}

fn question_with_children(more: usize) -> Confirm {
    let fixture = Fixture::new(120, 30);
    let mut epic = fixture
        .saved()
        .ticket(fixture.ticket("PAY-200"))
        .expect("epic")
        .ticket
        .clone();
    let extra = epic.children[0].clone();
    epic.children.truncate(1);
    for _ in 0..more {
        epic.children.push(extra.clone());
    }
    delete_ticket_question(&epic)
}

#[test]
fn the_question_lists_up_to_four_children_and_counts_the_rest() {
    let few = question_with_children(2);
    assert_eq!(few.lines.len(), 1 + 3);
    let many = question_with_children(5);
    assert_eq!(many.lines.len(), 1 + 4);
    assert_eq!(many.lines[4].text, "… and 3 more");
}

#[test]
fn frame_confirm_popup_with_many_children() {
    let mut fixture = Fixture::new(120, 30);
    let question = question_with_children(5);
    fixture.app.popup = Some(Popup::Confirm(question));
    insta::assert_snapshot!(fixture.screen());
}

#[test]
fn frame_confirm_popup_without_children() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('d'));
    insta::assert_snapshot!(fixture.screen());
}

#[test]
fn frame_confirm_popup_for_a_note() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('G'));
    fixture.press(KeyCode::Char('d'));
    insta::assert_snapshot!(fixture.screen());
}

#[test]
fn d_on_a_note_and_a_leaf_words_the_question_plainly() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('d'));
    let Some(Popup::Confirm(confirm)) = &fixture.app.popup else {
        panic!("a question");
    };
    assert_eq!(confirm.message, "Delete PAY-230 Load test checkout?");
    assert!(confirm.lines.is_empty());
    fixture.press(KeyCode::Esc);
    fixture.press(KeyCode::Char('G'));
    fixture.press(KeyCode::Char('d'));
    fixture.press(KeyCode::Char('y'));
    let notes: usize = fixture
        .saved()
        .profiles()
        .iter()
        .map(|profile| profile.notes.len())
        .sum();
    assert_eq!(notes, 3);
}

// ---- move -----------------------------------------------------------------

#[test]
fn m_moves_a_ticket_to_another_profile() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('m'));
    fixture.choose_label("Cliente Acme");
    let id = fixture.ticket("PAY-230");
    assert_eq!(fixture.profile_name_of(id), "Cliente Acme");
    assert_eq!(
        fixture.app.profile_ref().map(|p| p.name.as_str()),
        Some("Cliente Acme")
    );
    assert_eq!(fixture.selected_title(), "Load test checkout");
    assert_eq!(fixture.app.notice.as_deref(), Some("Moved"));
}

#[test]
fn m_moves_a_ticket_under_a_parent_that_can_hold_it() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('m'));
    let labels = fixture.labels();
    assert!(
        labels
            .iter()
            .any(|label| label.starts_with("↳ PAY-220 Apple Pay"))
    );
    assert!(
        !labels.iter().any(|label| label.contains("PAY-231")),
        "a task cannot hold a task"
    );
    fixture.choose_label("↳ PAY-220");
    let saved = fixture.saved();
    let parent = saved.ticket(fixture.ticket("PAY-220")).expect("parent");
    assert!(
        parent
            .ticket
            .children
            .iter()
            .any(|child| child.key.as_deref() == Some("PAY-230"))
    );
    assert_eq!(fixture.selected_title(), "Load test checkout");
}

#[test]
fn m_on_a_note_lists_only_profiles() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('G'));
    fixture.press(KeyCode::Char('m'));
    assert_eq!(fixture.labels(), ["Trabajo", "Cliente Acme", "Personal"]);
    fixture.choose_label("Trabajo");
    assert_eq!(
        fixture.app.profile_ref().map(|p| p.name.as_str()),
        Some("Trabajo")
    );
    assert_eq!(fixture.selected_title(), "Retro ideas");
}

// ---- add ------------------------------------------------------------------

#[test]
fn a_on_a_lane_header_adds_a_ticket_with_that_status() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('g'));
    assert!(fixture.app.on_lane());
    fixture.press(KeyCode::Char('a'));
    assert_eq!(fixture.form().heading, "new ticket in Trabajo");
    fixture.submit("Something new");
    let id = fixture.by_title("Something new");
    let saved = fixture.saved();
    let found = saved.ticket(id).expect("ticket");
    assert!(found.parent.is_none());
    assert_eq!(found.ticket.kind, TicketKind::Story);
    assert_eq!(
        found
            .ticket
            .status
            .and_then(|s| saved.status(s))
            .map(|s| s.name.as_str()),
        Some("To Do")
    );
    assert_eq!(fixture.selected_title(), "Something new");
}

#[test]
fn a_on_a_ticket_inherits_the_lane_status_and_parses_the_key() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("OPS-40");
    fixture.press(KeyCode::Char('a'));
    fixture.submit("ops-99: Rotate keys");
    let created = fixture.data("OPS-99");
    assert_eq!(created.title, "Rotate keys");
    assert_eq!(fixture.status_name("OPS-99").as_deref(), Some("In Dev"));
    assert_eq!(fixture.selected_title(), "Rotate keys");
}

#[test]
fn a_on_a_sub_ticket_adds_a_sibling_without_status() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-211");
    fixture.press(KeyCode::Char('a'));
    fixture.submit("Another task");
    let id = fixture.by_title("Another task");
    let saved = fixture.saved();
    let found = saved.ticket(id).expect("ticket");
    assert_eq!(found.parent.map(|p| p.id), Some(fixture.ticket("PAY-210")));
    assert_eq!(found.ticket.status, None);
    assert_eq!(found.ticket.kind, TicketKind::Task);
}

#[test]
fn creating_unfolds_the_lane_so_the_new_ticket_is_selected() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('g'));
    fixture.press(KeyCode::Char('h'));
    fixture.press(KeyCode::Char('a'));
    fixture.submit("Hidden no more");
    assert_eq!(fixture.selected_title(), "Hidden no more");
    let id = RowId::Ticket(fixture.by_title("Hidden no more"));
    assert!(
        fixture
            .app
            .rows()
            .iter()
            .any(|row| row.row_id().as_ref() == Some(&id))
    );
}

#[test]
fn a_in_a_note_adds_a_note_and_a_blank_title_is_not_saved() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('G'));
    fixture.press(KeyCode::Char('a'));
    assert_eq!(fixture.prompt().title, "new note");
    fixture.press(KeyCode::Enter);
    assert!(fixture.app.popup.is_some());
    fixture.submit("Ideas");
    assert_eq!(fixture.selected_title(), "Ideas");
}

#[test]
fn capital_a_adds_the_default_kind_of_the_parent() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-200");
    fixture.press(KeyCode::Char('A'));
    assert_eq!(fixture.form().heading, "new sub-ticket in PAY-200");
    fixture.submit("A story");
    assert_eq!(
        fixture.data("PAY-200").children.last().map(|c| c.kind),
        Some(TicketKind::Story)
    );

    fixture.select("PAY-210");
    fixture.press(KeyCode::Char('A'));
    fixture.submit("A task");
    assert_eq!(
        fixture.data("PAY-210").children.last().map(|c| c.kind),
        Some(TicketKind::Task)
    );
    assert_eq!(fixture.selected_title(), "A task");
}

#[test]
fn capital_a_on_a_leaf_or_a_lane_says_why() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('A'));
    assert_eq!(
        fixture.app.notice.as_deref(),
        Some("A task can't hold sub-tickets")
    );
    assert!(fixture.app.popup.is_none());
    fixture.press(KeyCode::Char('g'));
    fixture.press(KeyCode::Char('A'));
    assert_eq!(
        fixture.app.notice.as_deref(),
        Some("Select a ticket to add a sub-ticket")
    );
}

#[test]
fn n_adds_a_note_to_the_current_profile() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('n'));
    fixture.submit("Quick note");
    assert_eq!(fixture.selected_title(), "Quick note");
    assert_eq!(
        fixture.app.profile_ref().map(|profile| profile.notes.len()),
        Some(3)
    );
}

// ---- copy, open ------------------------------------------------------

fn recording(fixture: &mut Fixture) -> Recorder {
    let recorder = Recorder {
        works: true,
        ..Recorder::default()
    };
    fixture.app.clipboard = Box::new(recorder.clone());
    recorder
}

#[test]
fn y_lists_what_can_be_copied_and_hides_what_is_missing() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('y'));
    let labels = fixture.labels();
    assert_eq!(
        &labels[..5],
        ["title", "key", "link", "KEY Title", "Markdown link"]
    );
    assert!(fixture.list().items[0].preview.as_deref() == Some("Load test checkout"));
    insta::assert_snapshot!(fixture.screen());
    fixture.press(KeyCode::Esc);

    fixture.press(KeyCode::Char('['));
    let passport = fixture.by_title("Renew passport");
    fixture.app.select(RowId::Ticket(passport));
    fixture.press(KeyCode::Char('y'));
    assert_eq!(fixture.labels(), ["title"]);
}

#[test]
fn every_copy_choice_puts_its_text_on_the_clipboard() {
    let expected = [
        ('1', "Load test checkout", "Copied title"),
        ('2', "PAY-230", "Copied key"),
        ('4', "PAY-230 Load test checkout", "Copied key and title"),
    ];
    for (digit, text, notice) in expected {
        let mut fixture = Fixture::new(120, 30);
        let recorder = recording(&mut fixture);
        fixture.select("PAY-230");
        fixture.press(KeyCode::Char('y'));
        fixture.press(KeyCode::Char(digit));
        assert_eq!(recorder.copied.borrow().as_slice(), [text]);
        assert_eq!(fixture.app.notice.as_deref(), Some(notice));
        assert!(fixture.app.popup.is_none());
    }

    let mut fixture = Fixture::new(120, 30);
    let recorder = recording(&mut fixture);
    fixture.select("PAY-230");
    let url = fixture
        .data("PAY-230")
        .url
        .expect("link")
        .as_str()
        .to_owned();
    fixture.press(KeyCode::Char('y'));
    fixture.press(KeyCode::Char('3'));
    assert_eq!(fixture.app.notice.as_deref(), Some("Copied link"));
    fixture.press(KeyCode::Char('y'));
    fixture.press(KeyCode::Char('5'));
    assert_eq!(fixture.app.notice.as_deref(), Some("Copied Markdown link"));
    let copied = recorder.copied.borrow();
    assert_eq!(copied[0], url);
    assert_eq!(copied[1], format!("[PAY-230 Load test checkout]({url})"));
}

#[test]
fn copying_the_note_of_a_ticket_and_the_body_of_a_note() {
    let mut fixture = Fixture::new(120, 30);
    let recorder = recording(&mut fixture);
    fixture.select("PAY-200");
    let note = fixture.data("PAY-200").note;
    fixture.press(KeyCode::Char('y'));
    if let Some(note) = note {
        fixture.press(KeyCode::Char('6'));
        assert_eq!(recorder.copied.borrow()[0], note);
    }
    fixture.press(KeyCode::Esc);
    fixture.press(KeyCode::Char('G'));
    fixture.press(KeyCode::Char('y'));
    assert_eq!(fixture.labels()[0], "title");
    fixture.press(KeyCode::Enter);
    assert_eq!(fixture.app.notice.as_deref(), Some("Copied title"));
}

#[test]
fn capital_y_copies_the_link_or_says_it_could_not() {
    let mut fixture = Fixture::new(120, 30);
    let recorder = recording(&mut fixture);
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('Y'));
    assert_eq!(fixture.app.notice.as_deref(), Some("Copied link"));
    assert_eq!(recorder.copied.borrow().len(), 1);

    fixture.app.clipboard = Box::new(Recorder::default());
    fixture.press(KeyCode::Char('Y'));
    assert_eq!(
        fixture.app.notice.as_deref(),
        Some("Couldn't copy the link")
    );

    fixture.press(KeyCode::Char('['));
    let passport = fixture.by_title("Renew passport");
    fixture.app.select(RowId::Ticket(passport));
    fixture.press(KeyCode::Char('Y'));
    assert_eq!(fixture.app.notice.as_deref(), Some("No link · L adds one"));
}

#[test]
fn o_opens_the_link_through_the_service() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('o'));
    assert_eq!(
        fixture.app.notice.as_deref(),
        Some("no browser is installed")
    );
    fixture.press(KeyCode::Char('G'));
    fixture.press(KeyCode::Char('o'));
    assert_eq!(fixture.app.notice.as_deref(), Some("Notes have no link"));
}

// ---- undo -----------------------------------------------------------------

#[test]
fn u_takes_back_each_change_in_turn() {
    let mut fixture = Fixture::new(120, 30);
    let original = fixture.saved();
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('s'));
    fixture.press(KeyCode::Char('3'));
    fixture.press(KeyCode::Char('r'));
    fixture.ctrl('u');
    fixture.submit("Renamed");
    assert_eq!(fixture.data("PAY-230").title, "Renamed");

    fixture.press(KeyCode::Char('u'));
    assert_eq!(fixture.app.notice.as_deref(), Some("Undone"));
    assert_eq!(fixture.data("PAY-230").title, "Load test checkout");
    assert_eq!(fixture.status_name("PAY-230").as_deref(), Some("In Dev"));
    fixture.press(KeyCode::Char('u'));
    assert_eq!(fixture.saved(), original);
    fixture.press(KeyCode::Char('u'));
    assert_eq!(fixture.app.notice.as_deref(), Some("Nothing to undo"));
}

#[test]
fn undo_remembers_at_most_fifty_changes() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    for step in 0..52 {
        fixture.press(KeyCode::Char(if step % 2 == 0 { 'J' } else { 'K' }));
    }
    for _ in 0..50 {
        fixture.press(KeyCode::Char('u'));
        assert_eq!(fixture.app.notice.as_deref(), Some("Undone"));
    }
    fixture.press(KeyCode::Char('u'));
    assert_eq!(fixture.app.notice.as_deref(), Some("Nothing to undo"));
}

#[test]
fn undo_brings_back_a_deleted_ticket() {
    let mut fixture = Fixture::new(120, 30);
    let original = fixture.saved();
    fixture.select("PAY-210");
    fixture.press(KeyCode::Char('d'));
    fixture.press(KeyCode::Char('y'));
    fixture.press(KeyCode::Char('u'));
    assert_eq!(fixture.saved(), original);
}

// ---- prompt ---------------------------------------------------------------

#[test]
fn the_prompt_edits_with_arrows_home_end_and_ctrl_keys() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('r'));
    let text = |fixture: &Fixture| fixture.prompt().editor.text().to_owned();
    fixture.press(KeyCode::Home);
    fixture.press(KeyCode::Delete);
    assert_eq!(text(&fixture), "oad test checkout");
    fixture.press(KeyCode::End);
    fixture.press(KeyCode::Backspace);
    assert_eq!(text(&fixture), "oad test checkou");
    fixture.ctrl('w');
    assert_eq!(text(&fixture), "oad test ");
    fixture.ctrl('u');
    assert_eq!(text(&fixture), "");
    fixture.type_text("ab");
    fixture.press(KeyCode::Left);
    fixture.press(KeyCode::Char('X'));
    assert_eq!(text(&fixture), "aXb");
    fixture.ctrl('a');
    fixture.press(KeyCode::Char('_'));
    fixture.ctrl('e');
    fixture.press(KeyCode::Char('!'));
    assert_eq!(text(&fixture), "_aXb!");
    fixture.press(KeyCode::Enter);
    assert_eq!(fixture.data("PAY-230").title, "_aXb!");
}

#[test]
fn esc_cancels_a_prompt_and_paste_goes_into_it() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('r'));
    fixture.press(KeyCode::Esc);
    assert!(fixture.app.popup.is_none());
    assert_eq!(fixture.data("PAY-230").title, "Load test checkout");

    fixture.press(KeyCode::Char('r'));
    fixture.ctrl('u');
    fixture.app.handle_paste("Pasted\nlines");
    assert_eq!(fixture.prompt().editor.text(), "Pasted lines");
    fixture.press(KeyCode::Enter);
    assert_eq!(fixture.data("PAY-230").title, "Pasted lines");
}

#[test]
fn paste_also_goes_into_the_filter() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('/'));
    fixture.app.handle_paste("pay-2\n");
    assert_eq!(fixture.app.filter, "pay-2");
}

// ---- external changes -----------------------------------------------------

fn touch_file(fixture: &Fixture) {
    let path = fixture.dir.path().join("workspace.json");
    let text = std::fs::read_to_string(&path).expect("read");
    std::fs::write(path, format!("{text}\n")).expect("write");
}

#[test]
fn a_change_on_disk_asks_before_saving_and_load_drops_the_edit() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    touch_file(&fixture);
    fixture.press(KeyCode::Char('s'));
    fixture.press(KeyCode::Char('3'));
    assert!(matches!(fixture.app.popup, Some(Popup::Conflict { .. })));
    assert_eq!(fixture.status_name("PAY-230").as_deref(), Some("To Do"));

    fixture.press(KeyCode::Char('x'));
    assert!(fixture.app.popup.is_some(), "other keys do not answer");
    fixture.press(KeyCode::Char('l'));
    assert!(fixture.app.popup.is_none());
    assert_eq!(fixture.status_name("PAY-230").as_deref(), Some("To Do"));
    assert!(!fixture.service.has_external_change().expect("check"));
    fixture.press(KeyCode::Char('u'));
    assert_eq!(fixture.app.notice.as_deref(), Some("Nothing to undo"));
}

#[test]
fn keep_mine_overwrites_the_file_and_saves_the_edit() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    touch_file(&fixture);
    fixture.press(KeyCode::Char('r'));
    fixture.ctrl('u');
    fixture.submit("Mine");
    assert!(matches!(fixture.app.popup, Some(Popup::Conflict { .. })));
    fixture.press(KeyCode::Char('k'));
    assert!(fixture.app.popup.is_none());
    assert_eq!(fixture.data("PAY-230").title, "Mine");
    assert!(!fixture.service.has_external_change().expect("check"));
}

#[test]
fn esc_leaves_the_conflict_without_saving() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    let before = fixture.status_name("PAY-230");
    touch_file(&fixture);
    fixture.press(KeyCode::Char('>'));
    fixture.press(KeyCode::Esc);
    assert!(fixture.app.popup.is_none());
    assert_eq!(fixture.status_name("PAY-230"), before);
}

// ---- mouse ----------------------------------------------------------------

fn popup_area(fixture: &Fixture) -> ratatui::layout::Rect {
    ui::popup::area(fixture.app.popup.as_ref().expect("popup"), fixture.app.size)
}

#[test]
fn clicking_a_row_of_the_status_list_applies_it_and_outside_closes() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('s'));
    let area = popup_area(&fixture);
    fixture.screen();
    fixture.click(area.x + 4, area.y + 1 + 3);
    assert!(fixture.app.popup.is_none());
    assert_eq!(fixture.status_name("PAY-230").as_deref(), Some("In TEST"));

    fixture.press(KeyCode::Char('s'));
    fixture.click(0, 0);
    assert!(fixture.app.popup.is_none());
    assert_eq!(fixture.status_name("PAY-230").as_deref(), Some("In TEST"));
}

#[test]
fn clicking_a_tag_toggles_it_and_the_wheel_moves_the_cursor() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-232");
    fixture.press(KeyCode::Char('t'));
    let area = popup_area(&fixture);
    fixture.click(area.x + 4, area.y + 1);
    assert_eq!(fixture.data("PAY-232").tags.len(), 1);
    assert!(fixture.app.popup.is_some());
    fixture.wheel(true, area.x + 4, area.y + 1);
    assert_eq!(fixture.list().index, 1);
}

#[test]
fn clicking_the_yes_of_a_question_confirms_it() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('d'));
    let area = popup_area(&fixture);
    fixture.click(area.x + 2, area.y + 1);
    assert!(fixture.app.popup.is_some(), "only the [y] delete answers");
    fixture.click(area.right() - 4, area.bottom() - 2);
    assert!(fixture.app.popup.is_some(), "[N] keep is not the answer");
    fixture.click(area.right() - 21 + 1, area.bottom() - 2);
    assert!(fixture.saved().ticket(fixture.ticket("PAY-210")).is_some());
    assert!(fixture.app.popup.is_none());
    assert!(
        fixture
            .saved()
            .profiles()
            .iter()
            .all(|profile| crate::tree::count_all(&profile.tickets) > 0)
    );
    assert_eq!(fixture.app.notice.as_deref(), Some("Deleted · u to undo"));
}

#[test]
fn clicking_the_status_and_tags_of_the_detail_opens_their_lists() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    let detail = crate::layout::inner(fixture.app.areas().detail.expect("detail"));
    fixture.click(detail.x + 3, detail.y + 3);
    assert_eq!(fixture.list().title, "status");
    fixture.press(KeyCode::Esc);
    fixture.select("PAY-230");
    fixture.click(detail.x + 3, detail.y + 4);
    assert_eq!(fixture.list().title, "tags");
    assert!(matches!(fixture.list().items[0].choice, Choice::Tag(_)));
}

// ---- snapshots ------------------------------------------------------------

#[test]
fn frame_status_popup() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-231");
    fixture.press(KeyCode::Char('s'));
    insta::assert_snapshot!(fixture.screen());
}

#[test]
fn frame_tags_popup() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-222");
    fixture.press(KeyCode::Char('t'));
    insta::assert_snapshot!(fixture.screen());
}

#[test]
fn frame_type_popup() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-211");
    fixture.press(KeyCode::Char('T'));
    insta::assert_snapshot!(fixture.screen());
}

#[test]
fn frame_confirm_popup() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-210");
    fixture.press(KeyCode::Char('d'));
    insta::assert_snapshot!(fixture.screen());
}

#[test]
fn frame_prompt_with_an_error() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('L'));
    fixture.ctrl('u');
    fixture.submit("nope");
    insta::assert_snapshot!(fixture.screen());
}

#[test]
fn frame_new_ticket_form() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('g'));
    fixture.press(KeyCode::Char('a'));
    fixture.type_text("PAY-300 Checkout v3");
    insta::assert_snapshot!(fixture.screen());
}

#[test]
fn frame_new_sub_ticket_form() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-200");
    fixture.press(KeyCode::Char('A'));
    insta::assert_snapshot!(fixture.screen());
}

// ---- the new ticket form ----------------------------------------------------

use crate::form::{Field, Over};

fn status_name(fixture: &Fixture) -> Option<String> {
    let form = fixture.form();
    let saved = fixture.saved();
    form.status_value()
        .and_then(|id| saved.status(id))
        .map(|status| status.name.clone())
}

#[test]
fn the_form_starts_with_the_kind_and_status_a_and_capital_a_default_to() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-200");
    fixture.press(KeyCode::Char('a'));
    assert_eq!(fixture.form().kind_value(), TicketKind::Story);
    assert_eq!(fixture.form().kinds.len(), 5, "any kind at the top level");
    assert_eq!(status_name(&fixture).as_deref(), Some("In Dev"));
    fixture.press(KeyCode::Esc);

    fixture.press(KeyCode::Char('g'));
    fixture.press(KeyCode::Char('a'));
    assert_eq!(status_name(&fixture).as_deref(), Some("To Do"));
    fixture.press(KeyCode::Esc);

    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('a'));
    assert_eq!(fixture.form().heading, "new sub-ticket in PAY-200");
    assert_eq!(fixture.form().kinds.len(), 4, "siblings fit the parent");
    assert_eq!(status_name(&fixture), None);
    fixture.press(KeyCode::Esc);

    fixture.select("PAY-200");
    fixture.press(KeyCode::Char('A'));
    assert_eq!(fixture.form().kind_value(), TicketKind::Story);
    assert_eq!(
        fixture.form().kinds,
        [
            TicketKind::Story,
            TicketKind::Task,
            TicketKind::Bug,
            TicketKind::Spike
        ]
    );
    assert_eq!(status_name(&fixture), None, "sub-tickets start with none");
    fixture.press(KeyCode::Esc);

    fixture.select("PAY-210");
    fixture.press(KeyCode::Char('A'));
    assert_eq!(fixture.form().kind_value(), TicketKind::Task);
    assert_eq!(
        fixture.form().kinds,
        [TicketKind::Task, TicketKind::Bug, TicketKind::Spike]
    );
}

#[test]
fn arrows_move_between_fields_and_cycle_choices_and_tab_does_nothing() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-200");
    fixture.press(KeyCode::Char('A'));
    assert_eq!(fixture.form().field, Field::Title);
    fixture.press(KeyCode::Up);
    assert_eq!(fixture.form().field, Field::Link, "wraps to the last");
    fixture.press(KeyCode::Down);
    fixture.press(KeyCode::Tab);
    assert_eq!(fixture.form().field, Field::Title);
    fixture.press(KeyCode::Down);
    assert_eq!(fixture.form().field, Field::Kind);
    fixture.press(KeyCode::Right);
    assert_eq!(fixture.form().kind_value(), TicketKind::Task);
    fixture.press(KeyCode::Left);
    fixture.press(KeyCode::Left);
    assert_eq!(fixture.form().kind_value(), TicketKind::Spike, "wraps");
    fixture.press(KeyCode::Down);
    fixture.press(KeyCode::Right);
    assert_eq!(status_name(&fixture).as_deref(), Some("To Do"));
    fixture.press(KeyCode::Left);
    assert_eq!(status_name(&fixture), None, "none comes last");
    fixture.press(KeyCode::Up);
    fixture.press(KeyCode::Up);
    fixture.type_text("ab");
    fixture.press(KeyCode::Left);
    fixture.type_text("X");
    assert_eq!(
        fixture.form().title.text(),
        "aXb",
        "arrows move the cursor in text"
    );
}

#[test]
fn enter_creates_with_every_field_as_one_undo_step() {
    let mut fixture = Fixture::new(120, 30);
    let original = fixture.saved();
    fixture.select("PAY-200");
    fixture.press(KeyCode::Char('A'));
    fixture.type_text("PAY-300 Checkout v3");
    fixture.press(KeyCode::Down);
    fixture.press(KeyCode::Right);
    fixture.press(KeyCode::Down);
    fixture.press(KeyCode::Right);
    fixture.press(KeyCode::Down);
    fixture.press(KeyCode::Char(' '));
    assert!(matches!(fixture.form().over, Some(Over::Tags(_))));
    fixture.press(KeyCode::Char('1'));
    fixture.press(KeyCode::Enter);
    assert!(fixture.form().over.is_none());
    fixture.press(KeyCode::Down);
    fixture.type_text("https://example.com/x");
    fixture.press(KeyCode::Enter);
    assert!(fixture.app.popup.is_none());

    let ticket = fixture.data("PAY-300");
    assert_eq!(ticket.title, "Checkout v3");
    assert_eq!(ticket.kind, TicketKind::Task);
    assert_eq!(ticket.tags.len(), 1);
    assert_eq!(
        ticket.url.as_ref().map(|url| url.as_str()),
        Some("https://example.com/x")
    );
    assert!(ticket.status.is_some());
    assert_eq!(fixture.selected_title(), "Checkout v3");

    fixture.press(KeyCode::Char('u'));
    assert_eq!(fixture.saved(), original);
}

#[test]
fn a_new_tag_is_created_from_the_form_and_chosen() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('a'));
    fixture.type_text("Tagged");
    for _ in 0..3 {
        fixture.press(KeyCode::Down);
    }
    fixture.press(KeyCode::Enter);
    fixture.press(KeyCode::Char('n'));
    fixture.type_text("fresh");
    fixture.press(KeyCode::Enter);
    fixture.press(KeyCode::Esc);
    assert_eq!(fixture.form().tags.len(), 1);
    for _ in 0..3 {
        fixture.press(KeyCode::Up);
    }
    fixture.press(KeyCode::Enter);
    let saved = fixture.saved();
    let ticket = saved
        .ticket(fixture.by_title("Tagged"))
        .expect("ticket")
        .ticket
        .clone();
    let names: Vec<_> = ticket
        .tags
        .iter()
        .filter_map(|id| saved.tag(*id))
        .map(|tag| tag.name.as_str())
        .collect();
    assert_eq!(names, ["fresh"]);
}

#[test]
fn an_invalid_link_keeps_the_form_open_with_the_error() {
    let mut fixture = Fixture::new(120, 30);
    let original = fixture.saved();
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('a'));
    fixture.type_text("With link");
    fixture.press(KeyCode::Up);
    fixture.type_text("nope");
    fixture.press(KeyCode::Enter);
    assert_eq!(fixture.form().field, Field::Link);
    assert_eq!(
        fixture.form().error,
        "Enter an address that starts with http:// or https://"
    );
    assert_eq!(fixture.saved(), original, "nothing was created");
    insta::assert_snapshot!(fixture.screen());
    fixture.ctrl('u');
    fixture.type_text("https://example.com");
    fixture.press(KeyCode::Enter);
    assert!(fixture.app.popup.is_none());
    assert!(fixture.data("PAY-230").url.is_some());
}

#[test]
fn an_empty_title_is_not_created_and_esc_cancels() {
    let mut fixture = Fixture::new(120, 30);
    let original = fixture.saved();
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('a'));
    fixture.press(KeyCode::Enter);
    assert_eq!(fixture.form().error, "Give it a title");
    fixture.type_text("typed");
    fixture.press(KeyCode::Esc);
    assert!(fixture.app.popup.is_none());
    assert_eq!(fixture.saved(), original);
}

#[test]
fn clicking_a_type_picks_it_and_a_field_focuses_it() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('a'));
    let area = ui::form::area(fixture.app.size);
    let spans = ui::form::kind_spans(fixture.form());
    let bug = fixture
        .form()
        .kinds
        .iter()
        .position(|kind| *kind == TicketKind::Bug)
        .expect("bug");
    let column = area.x + 1 + u16::try_from(spans[bug].0 + 1).expect("fits");
    fixture.click(column, area.y + 2);
    assert_eq!(fixture.form().kind_value(), TicketKind::Bug);
    assert_eq!(fixture.form().field, Field::Kind);
    fixture.click(area.x + 5, area.y + 5);
    assert_eq!(fixture.form().field, Field::Link);
}

#[test]
fn ctrl_s_creates_from_any_field() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-230");
    fixture.press(KeyCode::Char('a'));
    fixture.type_text("Quick");
    fixture.press(KeyCode::Down);
    fixture.ctrl('s');
    assert!(fixture.app.popup.is_none());
    assert_eq!(fixture.selected_title(), "Quick");
}
