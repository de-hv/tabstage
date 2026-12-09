//! Writing the note of the selected item in the detail pane, and following
//! the links in it.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEvent, MouseEventKind};
use tabstage_app::{AppService, Command, System};
use tabstage_browsers::Opened;
use tabstage_core::{Target, TextOwner};

use super::edit::{Failure, failure_text};
use super::{App, Pane, WHEEL_LINES};
use crate::editor::TextEditor;
use crate::markdown::{self, HitKind, Link};
use crate::popup::{self, Popup};

/// A note open in the editor.
#[derive(Debug)]
pub struct NoteEdit {
    pub owner: TextOwner,
    pub target: Target,
    pub editor: TextEditor,
    /// The text on disk, so leaving without changes saves nothing.
    saved: String,
}

fn owner_of(target: Target) -> TextOwner {
    match target {
        Target::Ticket(id) => TextOwner::Ticket(id),
        Target::Note(id) => TextOwner::Note(id),
    }
}

impl App {
    /// The target and Markdown text of the item the detail shows.
    fn current_text(&self) -> Option<(Target, String)> {
        let target = self.current_target()?;
        let workspace = &self.snapshot.workspace;
        let text = match target {
            Target::Ticket(id) => workspace.ticket(id)?.ticket.note.clone(),
            Target::Note(id) => workspace.note(id)?.1.body.clone(),
        };
        Some((target, text.unwrap_or_default()))
    }

    pub(super) fn start_note_edit(&mut self) {
        if self.item_or_notice().is_none() {
            return;
        }
        let Some((target, text)) = self.current_text() else {
            return;
        };
        self.editing = Some(NoteEdit {
            owner: owner_of(target),
            target,
            editor: TextEditor::new(&text),
            saved: text,
        });
        self.focus = Pane::Detail;
    }

    pub(super) fn note_key<S: System>(&mut self, key: KeyEvent, service: &mut AppService<S>) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        match key.code {
            KeyCode::Esc => self.finish_note_edit(true, service),
            KeyCode::Char('s') if ctrl => self.finish_note_edit(true, service),
            KeyCode::Enter if alt || ctrl => self.finish_note_edit(true, service),
            KeyCode::Char('g') if ctrl => {
                self.finish_note_edit(false, service);
                self.notify("Discarded");
            }
            _ => {
                let page = usize::from(self.size.height / 2);
                if let Some(edit) = &mut self.editing {
                    edit.editor.handle_key(key, page);
                }
            }
        }
    }

    /// While a note is open the wheel only scrolls.
    pub(super) fn note_mouse(&mut self, event: MouseEvent) {
        let scroll = &self.detail_scroll;
        match event.kind {
            MouseEventKind::ScrollDown => scroll.set(scroll.get().saturating_add(WHEEL_LINES)),
            MouseEventKind::ScrollUp => scroll.set(scroll.get().saturating_sub(WHEEL_LINES)),
            _ => {}
        }
    }

    /// Closes the editor, saving the text unless it is unchanged or `save`
    /// is false. A save that fails keeps the editor open.
    pub(super) fn finish_note_edit<S: System>(&mut self, save: bool, service: &mut AppService<S>) {
        let Some(edit) = self.editing.take() else {
            return;
        };
        let text = edit.editor.text();
        if !save || text == edit.saved {
            return;
        }
        let command = Command::SetText {
            owner: edit.owner,
            text,
        };
        match self.commit(service, command, true) {
            Ok(()) => self.notify("Saved"),
            Err(Failure::Text(text)) => {
                self.editing = Some(edit);
                self.notify(text);
            }
            Err(Failure::Conflict) => {}
        }
    }

    pub(super) fn act_follow_link(&mut self) {
        let Some((target, text)) = self.current_text() else {
            return;
        };
        let keys = markdown::ticket_keys(&self.snapshot.workspace);
        let lines = markdown::render(&text, &self.theme, &keys, 80);
        let links = markdown::links_of(&lines);
        if links.is_empty() {
            self.notify("No links in this note");
            return;
        }
        let list = popup::links_list(&self.snapshot.workspace, target, &links);
        self.popup = Some(Popup::List(list));
    }

    pub(super) fn follow<S: System>(&mut self, link: Link, service: &mut AppService<S>) {
        match link {
            Link::Ticket(id) => self.reveal(Target::Ticket(id), Pane::Detail),
            Link::Url(url) => {
                let Some(profile) = self.current_profile_id() else {
                    return;
                };
                let text = match service.open_url(profile, &url) {
                    Ok(Opened::OpenedNew) => "Opened".to_owned(),
                    Ok(Opened::FocusedExisting) => "Already open".to_owned(),
                    Err(error) => failure_text(&error),
                };
                self.notify(text);
                self.refresh(service.snapshot());
            }
        }
    }

    /// A click on a link or a task box of the note.
    pub(super) fn follow_hit<S: System>(&mut self, kind: HitKind, service: &mut AppService<S>) {
        match kind {
            HitKind::Link(link) => self.follow(link, service),
            HitKind::Task(index) => {
                let Some((target, text)) = self.current_text() else {
                    return;
                };
                let toggled = markdown::toggle_task(&text, index);
                if toggled != text {
                    self.apply(
                        service,
                        Command::SetText {
                            owner: owner_of(target),
                            text: toggled,
                        },
                    );
                }
            }
        }
    }
}
