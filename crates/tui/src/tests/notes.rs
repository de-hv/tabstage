//! The note editor, the Markdown view, following links and the palette.

use tabstage_core::{NoteId, Target};

use super::*;
use crate::keymap::Ctx;
use crate::markdown::{self, HitKind, Link};
use crate::popup::{Choice, Popup};
use crate::theme::Theme;

fn alt(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::ALT)
}

impl Fixture {
    fn note_id(&self, title: &str) -> NoteId {
        self.app
            .snapshot
            .workspace
            .profiles()
            .iter()
            .flat_map(|profile| &profile.notes)
            .find(|note| note.title == title)
            .map(|note| note.id)
            .expect("note in the fixture")
    }

    fn select_note(&mut self, title: &str) {
        let id = self.note_id(title);
        self.app.select(RowId::Note(id));
    }

    fn body(&self, title: &str) -> String {
        let id = self.note_id(title);
        self.service
            .snapshot()
            .workspace
            .note(id)
            .and_then(|(_, note)| note.body.clone())
            .unwrap_or_default()
    }

    fn note_of(&self, key: &str) -> Option<String> {
        let id = self.ticket(key);
        self.service
            .snapshot()
            .workspace
            .ticket(id)
            .and_then(|found| found.ticket.note.clone())
    }

    fn press_with(&mut self, key: KeyEvent) {
        self.app.handle_key(key, &mut self.service);
    }

    fn ctrl_key(&mut self, c: char) {
        self.press_with(KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL));
    }

    fn paste(&mut self, text: &str) {
        self.app.handle_paste(text);
    }
}

// ---- editing ------------------------------------------------------------------

#[test]
fn e_opens_the_editor_in_the_detail_and_ctrl_s_saves() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select_note("Standup notes");
    fixture.press(KeyCode::Char('e'));
    assert!(fixture.app.editing.is_some());
    assert_eq!(fixture.app.pane(), Pane::Detail);

    fixture.type_text("\n- Shipped WEB-103");
    fixture.ctrl_key('s');

    assert!(fixture.app.editing.is_none());
    assert!(
        fixture
            .body("Standup notes")
            .ends_with("\n- Shipped WEB-103")
    );
    assert_eq!(fixture.app.notice.as_deref(), Some("Saved"));
}

#[test]
fn esc_and_alt_enter_save_too_and_ctrl_g_discards() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select_note("Standup notes");
    let before = fixture.body("Standup notes");

    fixture.press(KeyCode::Char('e'));
    fixture.type_text(" one");
    fixture.press(KeyCode::Esc);
    assert_eq!(fixture.body("Standup notes"), format!("{before} one"));

    fixture.press(KeyCode::Char('e'));
    fixture.type_text(" two");
    fixture.press_with(alt(KeyCode::Enter));
    assert_eq!(fixture.body("Standup notes"), format!("{before} one two"));

    fixture.press(KeyCode::Char('e'));
    fixture.type_text(" lost");
    fixture.ctrl_key('g');
    assert!(fixture.app.editing.is_none());
    assert_eq!(fixture.body("Standup notes"), format!("{before} one two"));
    assert_eq!(fixture.app.notice.as_deref(), Some("Discarded"));
}

#[test]
fn leaving_without_changes_saves_nothing_and_leaves_no_undo_step() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select_note("Standup notes");
    fixture.press(KeyCode::Char('e'));
    fixture.press(KeyCode::Esc);
    assert_eq!(fixture.app.notice, None);
    fixture.press(KeyCode::Char('u'));
    assert_eq!(fixture.app.notice.as_deref(), Some("Nothing to undo"));
}

#[test]
fn a_saved_note_can_be_undone_with_u() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select_note("Standup notes");
    let before = fixture.body("Standup notes");
    fixture.press(KeyCode::Char('e'));
    fixture.type_text("!");
    fixture.press(KeyCode::Esc);
    fixture.press(KeyCode::Char('u'));
    assert_eq!(fixture.body("Standup notes"), before);
}

#[test]
fn enter_in_the_detail_edits_a_ticket_note() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-231");
    fixture.press(KeyCode::Char('3'));
    fixture.press(KeyCode::Enter);
    assert!(fixture.app.editing.is_some());
    fixture.type_text("X");
    fixture.ctrl_key('s');
    assert!(fixture.note_of("PAY-231").expect("note").ends_with('X'));
}

#[test]
fn a_ticket_without_a_note_says_so_and_gets_one_from_the_editor() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-211");
    assert!(fixture.screen().contains("No note · e writes one"));
    fixture.press(KeyCode::Char('e'));
    fixture.type_text("# Plan\nFirst step");
    fixture.ctrl_key('s');
    assert_eq!(
        fixture.note_of("PAY-211").as_deref(),
        Some("# Plan\nFirst step")
    );
}

#[test]
fn emptying_a_note_clears_it() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-231");
    fixture.press(KeyCode::Char('e'));
    fixture.ctrl_key('u');
    for _ in 0..200 {
        fixture.press(KeyCode::Backspace);
    }
    fixture.ctrl_key('s');
    assert_eq!(fixture.note_of("PAY-231"), None);
    assert!(fixture.screen().contains("No note · e writes one"));
}

#[test]
fn e_on_a_lane_header_asks_for_a_ticket() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char('g'));
    fixture.press(KeyCode::Char('e'));
    assert!(fixture.app.editing.is_none());
    assert_eq!(fixture.app.notice.as_deref(), Some("Select a ticket first"));
}

#[test]
fn the_editor_keeps_the_keys_of_the_app_to_itself() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select_note("Standup notes");
    fixture.press(KeyCode::Char('e'));
    for c in "q:,?/".chars() {
        fixture.press(KeyCode::Char(c));
    }
    assert!(fixture.app.popup.is_none());
    assert!(fixture.app.settings.is_none());
    assert!(!fixture.app.help_open);
    assert!(fixture.body("Standup notes").ends_with("Shipped WEB-102"));
    assert!(
        fixture
            .app
            .editing
            .as_ref()
            .expect("still editing")
            .editor
            .text()
            .ends_with("q:,?/")
    );
}

#[test]
fn pasting_keeps_line_breaks_in_the_editor() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-211");
    fixture.press(KeyCode::Char('e'));
    fixture.paste("a\r\nb");
    fixture.ctrl_key('s');
    assert_eq!(fixture.note_of("PAY-211").as_deref(), Some("a\nb"));
}

#[test]
fn quitting_while_editing_saves_the_note() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-211");
    fixture.press(KeyCode::Char('e'));
    fixture.type_text("kept");
    let flow = fixture.app.handle_key(
        KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
        &mut fixture.service,
    );
    assert_eq!(flow, Flow::Quit);
    assert_eq!(fixture.note_of("PAY-211").as_deref(), Some("kept"));
}

#[test]
fn a_standalone_note_is_renamed_with_r() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select_note("Retro ideas");
    fixture.press(KeyCode::Char('r'));
    fixture.ctrl_key('u');
    fixture.type_text("Retro 2");
    fixture.press(KeyCode::Enter);
    assert!(
        fixture.app.snapshot.workspace.profiles()[0]
            .notes
            .iter()
            .any(|note| note.title == "Retro 2")
    );
}

#[test]
fn note_editor_frame_120x30() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select_note("Standup notes");
    fixture.press(KeyCode::Char('e'));
    fixture.type_text("\n- one more line");
    insta::assert_snapshot!(fixture.screen());
}

#[test]
fn a_long_note_keeps_the_cursor_in_view() {
    let mut fixture = Fixture::new(120, 20);
    fixture.select("PAY-211");
    fixture.press(KeyCode::Char('e'));
    for n in 0..40 {
        fixture.type_text(&format!("line {n}\n"));
    }
    fixture.type_text("the end");
    assert!(fixture.screen().contains("the end"));
    for _ in 0..45 {
        fixture.press(KeyCode::Up);
    }
    assert!(fixture.screen().contains("line 0"));
}

// ---- the view --------------------------------------------------------------------

/// A line as text, with `[…]` around links and `{…}` around task boxes.
fn show(lines: &[markdown::MdLine]) -> String {
    lines
        .iter()
        .map(|line| {
            let text: String = line
                .spans
                .iter()
                .map(|span| span.content.as_ref())
                .collect();
            let mut chars: Vec<char> = text.chars().collect();
            let mut marks: Vec<(usize, char)> = Vec::new();
            for hit in &line.hits {
                let (open, close) = match hit.kind {
                    HitKind::Link(_) => ('[', ']'),
                    HitKind::Task(_) => ('{', '}'),
                };
                marks.push((hit.from, open));
                marks.push((hit.to, close));
            }
            marks.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
            for (at, mark) in marks {
                chars.insert(at.min(chars.len()), mark);
            }
            chars.into_iter().collect::<String>().trim_end().to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

const SAMPLE: &str = "# Title\n\nSome *emphasis*, **strong** and `code` with a [link](https://example.com/x) and PAY-210 plus https://a.dev/b.\nA second line of the same paragraph that is long enough to wrap around the narrow width.\n\n- first\n- [ ] open task\n- [x] done task\n  1. nested one\n  2. nested two\n\n> quoted text\n\n```\nlet x = 1;\n```\n\n---\n| a | b |\n|---|---|\n| 1 | 2 |\n";

fn keys_of(fixture: &Fixture) -> markdown::Keys {
    markdown::ticket_keys(&fixture.app.snapshot.workspace)
}

#[test]
fn markdown_renders_blocks_and_marks_links_and_task_boxes() {
    let fixture = Fixture::new(120, 30);
    let lines = markdown::render(SAMPLE, &Theme::default(), &keys_of(&fixture), 40);
    insta::assert_snapshot!(show(&lines));
}

#[test]
fn markdown_styles_headings_emphasis_and_links() {
    use ratatui::style::Modifier;
    let fixture = Fixture::new(120, 30);
    let theme = Theme::default();
    let lines = markdown::render(
        "## Head\n\n*a* **b** [c](https://x.dev) PAY-210",
        &theme,
        &keys_of(&fixture),
        60,
    );
    let heading = &lines[0].spans[0];
    assert!(heading.style.add_modifier.contains(Modifier::BOLD));
    assert_eq!(heading.style.fg, Some(theme.main));
    let styled = |text: &str| {
        lines
            .iter()
            .flat_map(|line| &line.spans)
            .find(|span| span.content == text)
            .unwrap_or_else(|| panic!("no span {text:?}"))
            .style
    };
    assert!(styled("a").add_modifier.contains(Modifier::ITALIC));
    assert!(styled("b").add_modifier.contains(Modifier::BOLD));
    assert!(styled("c").add_modifier.contains(Modifier::UNDERLINED));
    assert!(
        styled("PAY-210")
            .add_modifier
            .contains(Modifier::UNDERLINED)
    );
}

#[test]
fn only_keys_of_known_tickets_become_links_and_never_inside_code() {
    let fixture = Fixture::new(120, 30);
    let lines = markdown::render(
        "PAY-210 and NOPE-1 and `PAY-211` and [PAY-212](https://x.dev)",
        &Theme::default(),
        &keys_of(&fixture),
        100,
    );
    let links = markdown::links_of(&lines);
    assert_eq!(links.len(), 2);
    assert_eq!(links[0], Link::Ticket(fixture.ticket("PAY-210")));
    assert_eq!(links[1], Link::Url("https://x.dev".to_owned()));
}

#[test]
fn toggling_a_task_flips_the_nth_box_and_skips_code() {
    let note = "- [x] a\n```\n- [ ] not a task\n```\n* [ ] b\n1. [X] c";
    assert_eq!(
        markdown::toggle_task(note, 0),
        note.replace("- [x] a", "- [ ] a")
    );
    assert_eq!(
        markdown::toggle_task(note, 1),
        note.replace("* [ ] b", "* [x] b")
    );
    assert_eq!(
        markdown::toggle_task(note, 2),
        note.replace("1. [X] c", "1. [ ] c")
    );
    assert_eq!(markdown::toggle_task(note, 3), note);
    assert_eq!(markdown::toggle_task("plain", 0), "plain");
}

#[test]
fn clicking_a_task_box_toggles_it_in_the_saved_note() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-200");
    fixture.press(KeyCode::Char('3'));
    let before = fixture.note_of("PAY-200").expect("note");
    let (column, row) = fixture.find_hit(|kind| matches!(kind, HitKind::Task(2)));
    fixture.click(column, row);
    let after = fixture.note_of("PAY-200").expect("note");
    assert_ne!(before, after);
    assert!(after.contains("- [x] Rollout plan for EU"));
}

impl Fixture {
    /// Where on the screen a hit of the detail is.
    fn find_hit(&self, wanted: impl Fn(&HitKind) -> bool) -> (u16, u16) {
        let area = crate::layout::inner(self.app.areas().detail.expect("detail"));
        let lines = ui::detail::lines(&self.app, usize::from(area.width) - 2);
        let scroll = self.app.detail_scroll.get();
        for (at, line) in lines.iter().enumerate() {
            if let Some(hit) = line.hits.iter().find(|hit| wanted(&hit.kind)) {
                return (area.x + 1 + hit.from as u16, area.y + (at - scroll) as u16);
            }
        }
        panic!("no such hit in the detail");
    }
}

// ---- links --------------------------------------------------------------------------

#[test]
fn f_lists_the_links_of_a_note_and_a_ticket_key_jumps_to_its_ticket() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select_note("Standup notes");
    fixture.press(KeyCode::Char('3'));
    fixture.press(KeyCode::Char('f'));
    let Some(Popup::List(list)) = &fixture.app.popup else {
        panic!("expected the links");
    };
    let labels: Vec<&str> = list.items.iter().map(|item| item.label.as_str()).collect();
    assert_eq!(
        labels,
        [
            "PAY-210 Saved cards",
            "PAY-223 Domain verification file",
            "WEB-102 Copy in Spanish"
        ]
    );
    assert!(matches!(
        list.items[0].choice,
        Choice::Link(Link::Ticket(_))
    ));

    fixture.press(KeyCode::Char('2'));
    assert_eq!(fixture.selected_title(), "Domain verification file");
    assert_eq!(fixture.app.pane(), Pane::Detail);
}

#[test]
fn clicking_a_ticket_key_in_a_note_jumps_to_it() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select_note("Standup notes");
    fixture.press(KeyCode::Char('3'));
    let (column, row) = fixture.find_hit(|kind| matches!(kind, HitKind::Link(Link::Ticket(_))));
    fixture.click(column, row);
    assert_eq!(fixture.selected_title(), "Saved cards");
}

#[test]
fn f_says_when_there_are_no_links() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select("PAY-211");
    fixture.press(KeyCode::Char('3'));
    fixture.press(KeyCode::Char('f'));
    assert_eq!(fixture.app.notice.as_deref(), Some("No links in this note"));
    assert!(fixture.app.popup.is_none());
}

#[test]
fn f_only_works_in_the_detail() {
    let mut fixture = Fixture::new(120, 30);
    fixture.select_note("Standup notes");
    fixture.press(KeyCode::Char('f'));
    assert!(fixture.app.popup.is_none());
    assert!(keymap::entry_for("f", Ctx::Detail).is_some());
    assert!(keymap::entry_for("f", Ctx::Tickets).is_none());
}

// ---- palette --------------------------------------------------------------------------

fn palette_hits(fixture: &Fixture) -> Vec<String> {
    let Some(Popup::Palette(palette)) = &fixture.app.popup else {
        panic!("the palette is not open");
    };
    fixture
        .app
        .palette_hits(palette)
        .iter()
        .map(|hit| match hit {
            crate::palette::Hit::Command(entry) => format!("cmd {}", entry.label),
            crate::palette::Hit::Ticket { key, title, .. } => {
                format!("ticket {} {title}", key.as_deref().unwrap_or("-"))
            }
            crate::palette::Hit::Note { title, .. } => format!("note {title}"),
        })
        .collect()
}

#[test]
fn colon_and_ctrl_k_open_the_palette_and_esc_closes_it() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char(':'));
    assert!(matches!(fixture.app.popup, Some(Popup::Palette(_))));
    fixture.press(KeyCode::Esc);
    assert!(fixture.app.popup.is_none());
    fixture.ctrl_key('k');
    assert!(matches!(fixture.app.popup, Some(Popup::Palette(_))));
    fixture.ctrl_key('k');
    assert!(fixture.app.popup.is_none());
}

#[test]
fn an_empty_palette_lists_the_current_profile_first_then_commands() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char(':'));
    let hits = palette_hits(&fixture);
    assert!(hits[0].starts_with("ticket"), "{}", hits[0]);
    let first_command = hits
        .iter()
        .position(|hit| hit.starts_with("cmd"))
        .expect("commands");
    assert!(
        hits[..first_command]
            .iter()
            .any(|hit| hit.starts_with("note"))
    );
    assert!(hits.contains(&"cmd New status".to_owned()));
    assert!(hits.contains(&"cmd Settings".to_owned()));
    assert!(
        !hits.contains(&"cmd Move down".to_owned()),
        "quiet entries stay out"
    );
    assert!(
        hits.iter().any(|hit| hit.contains("ACM-5")),
        "every profile is searched"
    );
}

#[test]
fn typing_filters_with_a_fuzzy_match_and_puts_the_best_first() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char(':'));
    fixture.type_text("applpay");
    let hits = palette_hits(&fixture);
    assert_eq!(
        hits.first().map(String::as_str),
        Some("ticket PAY-220 Apple Pay")
    );
    fixture.press(KeyCode::Backspace);
    fixture.press(KeyCode::Backspace);
    fixture.press(KeyCode::Backspace);
    fixture.press(KeyCode::Backspace);
    fixture.type_text("zzzzzz");
    assert!(palette_hits(&fixture).is_empty());
}

#[test]
fn a_command_matches_by_label_and_runs_with_enter() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char(':'));
    fixture.type_text("new status");
    assert_eq!(palette_hits(&fixture)[0], "cmd New status");
    fixture.press(KeyCode::Enter);
    let Some(Popup::Prompt(prompt)) = &fixture.app.popup else {
        panic!("expected the new status prompt");
    };
    assert_eq!(prompt.title, "new status");
}

#[test]
fn the_palette_runs_help_and_settings() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char(':'));
    fixture.type_text("settings");
    fixture.press(KeyCode::Enter);
    assert!(fixture.app.settings.is_some());
}

#[test]
fn a_ticket_of_another_profile_is_a_jump_that_switches_profile() {
    let mut fixture = Fixture::new(120, 30);
    assert_eq!(fixture.app.profile, 0);
    fixture.press(KeyCode::Char(':'));
    fixture.type_text("ACM-5");
    fixture.press(KeyCode::Enter);
    assert!(fixture.app.popup.is_none());
    assert_eq!(fixture.app.profile, 1);
    assert_eq!(fixture.selected_title(), "Layout shift on hero");
}

#[test]
fn a_note_is_a_jump_too() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char(':'));
    fixture.type_text("reading list");
    fixture.press(KeyCode::Enter);
    assert_eq!(fixture.app.profile, 2);
    assert_eq!(fixture.selected_title(), "Reading list");
    assert!(matches!(
        fixture.app.current(),
        Some(crate::app::Current::Note { .. })
    ));
}

#[test]
fn arrows_move_the_selection_and_enter_runs_it() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char(':'));
    fixture.type_text("pay-2");
    let hits = palette_hits(&fixture);
    assert!(hits.len() > 2);
    fixture.press(KeyCode::Down);
    fixture.press(KeyCode::Down);
    fixture.press(KeyCode::Up);
    let expected = hits[1].clone();
    fixture.press(KeyCode::Enter);
    let title = expected.rsplit(' ').collect::<Vec<_>>();
    assert!(!title.is_empty());
    assert!(expected.starts_with("ticket PAY-"), "{expected}");
    assert!(
        fixture
            .screen()
            .contains(expected.splitn(3, ' ').nth(2).unwrap_or("")),
        "the item is on screen"
    );
}

#[test]
fn clicking_a_result_runs_it() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char(':'));
    fixture.type_text("acm-5");
    let area = crate::ui::palette::area(fixture.app.size);
    fixture.click(area.x + 4, area.y + 2);
    assert_eq!(fixture.app.profile, 1);
    assert_eq!(fixture.selected_title(), "Layout shift on hero");
}

#[test]
fn palette_frame_120x30() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char(':'));
    fixture.type_text("pay");
    insta::assert_snapshot!(fixture.screen());
}

#[test]
fn the_target_of_a_hit_is_its_ticket_or_note() {
    let mut fixture = Fixture::new(120, 30);
    fixture.press(KeyCode::Char(':'));
    let Some(Popup::Palette(palette)) = &fixture.app.popup else {
        panic!("palette");
    };
    let hits = fixture.app.palette_hits(palette);
    assert!(matches!(hits[0].target(), Some(Target::Ticket(_))));
    assert!(hits.last().expect("hits").target().is_none());
}
