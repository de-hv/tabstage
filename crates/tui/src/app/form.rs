//! The form that creates a ticket: keys, mouse and the creation itself.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use tabstage_app::{AppService, Command, System};
use tabstage_core::{StatusId, TagId, Target, TicketId, TicketPlace};

use super::edit::Failure;
use super::{App, Pane};
use crate::form::{Field, Over, TicketForm};
use crate::popup::{self, Popup, Prompt, Purpose, next_tag_color};
use crate::ui;

/// What the backend says of an address that is not a web one, as `L` shows it.
const INVALID_URL: &str = "Enter an address that starts with http:// or https://";

impl App {
    /// Opens the form for a new ticket in `place`, starting in `status`.
    pub(super) fn open_ticket_form(&mut self, place: TicketPlace, status: Option<StatusId>) {
        if let Some(form) = TicketForm::new(&self.snapshot.workspace, place, status) {
            self.popup = Some(Popup::Form(Box::new(form)));
        }
    }

    pub(super) fn form_key<S: System>(
        &mut self,
        mut form: TicketForm,
        key: KeyEvent,
        service: &mut AppService<S>,
    ) {
        if let Some(over) = form.over.take() {
            self.over_key(form, over, key, service);
            return;
        }
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Esc => return,
            KeyCode::Char('s') if ctrl => return self.create_ticket(form, service),
            KeyCode::Up => form.move_field(-1),
            KeyCode::Down => form.move_field(1),
            KeyCode::Tab | KeyCode::BackTab => {}
            KeyCode::Enter if form.field == Field::Tags => self.open_tags(&mut form),
            KeyCode::Enter => return self.create_ticket(form, service),
            KeyCode::Char(' ') if form.field == Field::Tags => self.open_tags(&mut form),
            KeyCode::Left if matches!(form.field, Field::Kind | Field::Status) => form.cycle(-1),
            KeyCode::Right if matches!(form.field, Field::Kind | Field::Status) => form.cycle(1),
            _ => {
                let editor = match form.field {
                    Field::Title => Some(&mut form.title),
                    Field::Link => Some(&mut form.link),
                    _ => None,
                };
                if editor.is_some_and(|editor| editor.handle_key(key)) {
                    form.error.clear();
                }
            }
        }
        self.popup = Some(Popup::Form(Box::new(form)));
    }

    pub(super) fn form_paste(&mut self, text: &str) -> bool {
        let Some(Popup::Form(form)) = &mut self.popup else {
            return false;
        };
        let line: String = text.chars().filter(|c| !c.is_control()).collect();
        match (&mut form.over, form.field) {
            (None, Field::Title) => form.title.insert_str(&line),
            (None, Field::Link) => form.link.insert_str(&line),
            (Some(Over::NewTag(prompt)), _) => prompt.editor.insert_str(&line),
            _ => return true,
        }
        form.error.clear();
        true
    }

    fn open_tags(&self, form: &mut TicketForm) {
        let list = self.tags_over(form, 0);
        form.over = Some(Over::Tags(list));
    }

    fn tags_over(&self, form: &TicketForm, index: usize) -> popup::List {
        popup::tags_list_for(&self.snapshot.workspace, &form.tags, None, index)
    }

    fn toggle_tag(form: &mut TicketForm, tag: TagId) {
        match form.tags.iter().position(|chosen| *chosen == tag) {
            Some(at) => {
                form.tags.remove(at);
            }
            None => form.tags.push(tag),
        }
    }

    fn pick_tag(&mut self, form: &mut TicketForm, list: &popup::List, at: usize) {
        match list.items.get(at).map(|item| item.choice.clone()) {
            Some(popup::Choice::Tag(tag)) => {
                Self::toggle_tag(form, tag);
                let next = self.tags_over(form, at);
                form.over = Some(Over::Tags(next));
            }
            Some(popup::Choice::NewTag) => {
                form.over = Some(Over::NewTag(Prompt::new("new tag", "", Purpose::Settings)));
            }
            _ => form.over = Some(Over::Tags(self.tags_over(form, at))),
        }
    }

    fn over_key<S: System>(
        &mut self,
        mut form: TicketForm,
        over: Over,
        key: KeyEvent,
        service: &mut AppService<S>,
    ) {
        match over {
            Over::Tags(mut list) => {
                let at = list.index;
                match key.code {
                    KeyCode::Esc | KeyCode::Enter => {}
                    KeyCode::Char('j') | KeyCode::Down => {
                        list.step(1);
                        form.over = Some(Over::Tags(list));
                    }
                    KeyCode::Char('k') | KeyCode::Up => {
                        list.step(-1);
                        form.over = Some(Over::Tags(list));
                    }
                    KeyCode::Char(' ') => self.pick_tag(&mut form, &list, at),
                    KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                        match list.items.iter().position(|item| item.key == Some(c)) {
                            Some(index) => self.pick_tag(&mut form, &list, index),
                            None => form.over = Some(Over::Tags(list)),
                        }
                    }
                    _ => form.over = Some(Over::Tags(list)),
                }
            }
            Over::NewTag(mut prompt) => match key.code {
                KeyCode::Esc => form.over = Some(Over::Tags(self.tags_over(&form, 0))),
                KeyCode::Enter => {
                    let name = prompt.editor.text().trim().to_owned();
                    if name.is_empty() {
                        form.over = Some(Over::NewTag(prompt));
                    } else {
                        let id = TagId::new();
                        let command = Command::AddTag {
                            id: Some(id),
                            name,
                            color: next_tag_color(&self.snapshot.workspace),
                            ticket: None,
                        };
                        match self.commit(service, command, true) {
                            Ok(()) => {
                                form.tags.push(id);
                                form.over = Some(Over::Tags(self.tags_over(&form, 0)));
                            }
                            Err(Failure::Text(text)) => {
                                prompt.error = text;
                                form.over = Some(Over::NewTag(prompt));
                            }
                            Err(Failure::Conflict) => return,
                        }
                    }
                }
                _ => {
                    if prompt.editor.handle_key(key) {
                        prompt.error.clear();
                    }
                    form.over = Some(Over::NewTag(prompt));
                }
            },
        }
        self.popup = Some(Popup::Form(Box::new(form)));
    }

    /// Creates the ticket in one change, so `u` takes all of it back.
    fn create_ticket<S: System>(&mut self, mut form: TicketForm, service: &mut AppService<S>) {
        let (key, title) = form.parsed();
        if title.trim().is_empty() {
            form.field = Field::Title;
            form.error = "Give it a title".to_owned();
            self.popup = Some(Popup::Form(Box::new(form)));
            return;
        }
        let id = TicketId::new();
        let link = form.link.text().trim().to_owned();
        let command = Command::AddTicket {
            id: Some(id),
            place: form.place,
            title,
            key,
            status: form.status_value(),
            kind: Some(form.kind_value()),
            tags: form.tags.clone(),
            url: (!link.is_empty()).then_some(link),
        };
        match self.commit(service, command, true) {
            Ok(()) => self.reveal(Target::Ticket(id), Pane::Tickets),
            Err(Failure::Text(text)) => {
                if text == INVALID_URL {
                    form.field = Field::Link;
                }
                form.error = text;
                self.popup = Some(Popup::Form(Box::new(form)));
            }
            Err(Failure::Conflict) => {}
        }
    }

    pub(super) fn form_mouse(&mut self, mut form: TicketForm, event: MouseEvent) {
        let screen = self.size;
        if let Some(over) = form.over.take() {
            if let (MouseEventKind::Down(MouseButton::Left), Over::Tags(list)) = (event.kind, &over)
            {
                let area = ui::popup::list_area(list, screen);
                if let Some(at) = ui::popup::row_at(list, area, event.row)
                    && area.contains((event.column, event.row).into())
                {
                    self.pick_tag(&mut form, list, at);
                    self.popup = Some(Popup::Form(Box::new(form)));
                    return;
                }
            }
            form.over = Some(over);
            self.popup = Some(Popup::Form(Box::new(form)));
            return;
        }
        let area = ui::form::area(screen);
        if !matches!(event.kind, MouseEventKind::Down(MouseButton::Left)) {
            self.popup = Some(Popup::Form(Box::new(form)));
            return;
        }
        if !area.contains((event.column, event.row).into()) {
            return;
        }
        if let Some(field) = ui::form::field_at(area, event.row) {
            form.field = field;
            match field {
                Field::Kind => {
                    let column = usize::from(event.column.saturating_sub(area.x + 1));
                    let spans = ui::form::kind_spans(&form);
                    if let Some(at) = spans
                        .iter()
                        .position(|(start, end)| (*start..*end).contains(&column))
                    {
                        form.kind = at;
                    }
                }
                Field::Status => form.cycle(1),
                Field::Tags => self.open_tags(&mut form),
                Field::Title | Field::Link => {}
            }
        }
        self.popup = Some(Popup::Form(Box::new(form)));
    }
}
