//! What changes the workspace: the actions of the keymap, the popups they
//! open and undo. Every change goes through `AppService::apply`.

use std::collections::HashSet;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use tabstage_app::{AppError, AppService, Command, ErrorPayload, System};
use tabstage_core::{Icon, NoteId, ProfileId, StatusId, Target, Ticket, TicketId, TicketPlace};

use super::{App, Current, Pane};
use crate::popup::{
    self, Choice, Confirm, ConfirmLine, CopyField, CopyOption, List, Popup, Prompt, Purpose,
    next_status_color, next_tag_color,
};
use crate::tree::{self, Row, RowId};
use crate::ui;

/// How many changes `u` can take back.
pub const UNDO_LIMIT: usize = 50;

/// The text the backend's message gets for an address that is not a web one.
const INVALID_URL: &str = "Enter an address that starts with http:// or https://";

/// Why a change was not saved.
pub enum Failure {
    /// Something to tell the user.
    Text(String),
    /// The file changed on disk; the conflict popup is open.
    Conflict,
}

pub(super) fn failure_text(error: &AppError) -> String {
    if error.code() == "invalidUrl" {
        INVALID_URL.to_owned()
    } else {
        ErrorPayload::from(error).message
    }
}

/// Ids of a ticket and of everything under it.
fn subtree(ticket: &Ticket, out: &mut HashSet<TicketId>) {
    out.insert(ticket.id);
    for child in &ticket.children {
        subtree(child, out);
    }
}

fn count_below(ticket: &Ticket) -> usize {
    ticket
        .children
        .iter()
        .map(|child| 1 + count_below(child))
        .sum()
}

/// How a ticket reads in a question: `PAY-214 Title`, or just the title.
fn reference(ticket: &Ticket) -> String {
    match ticket.key.as_deref().filter(|key| !key.is_empty()) {
        Some(key) => format!("{key} {}", ticket.title),
        None => ticket.title.clone(),
    }
}

fn sub_tickets(count: usize) -> String {
    if count == 1 {
        "1 sub-ticket".to_owned()
    } else {
        format!("{count} sub-tickets")
    }
}

/// Rows of children a delete question lists, with its "… and N more".
const LISTED_CHILDREN: usize = 4;

pub(crate) fn delete_ticket_question(ticket: &Ticket) -> Confirm {
    let name = reference(ticket);
    let mut confirm = Confirm::delete(format!("Delete {name}?"));
    confirm.head = Some(ConfirmLine {
        lead: "Delete ".to_owned(),
        kind: Some(ticket.kind),
        text: format!("{name}?"),
        dim: false,
    });
    let count = count_below(ticket);
    if count == 0 {
        return confirm;
    }
    let verb = if count == 1 { "is" } else { "are" };
    confirm.lines.push(ConfirmLine::plain(format!(
        "Its {} {verb} deleted with it:",
        sub_tickets(count)
    )));
    let children = &ticket.children;
    let shown = if children.len() > LISTED_CHILDREN {
        LISTED_CHILDREN - 1
    } else {
        children.len()
    };
    for child in &children[..shown] {
        let below = count_below(child);
        let mut text = reference(child);
        if below > 0 {
            text = format!("{text} ({})", sub_tickets(below));
        }
        confirm.lines.push(ConfirmLine {
            lead: "  ".to_owned(),
            kind: Some(child.kind),
            text,
            dim: false,
        });
    }
    if children.len() > shown {
        confirm.lines.push(ConfirmLine {
            lead: "  ".to_owned(),
            ..ConfirmLine::dim(format!("… and {} more", children.len() - shown))
        });
    }
    confirm
}

/// Where `a` puts a new ticket or note.
enum Add {
    Ticket {
        place: TicketPlace,
        status: Option<StatusId>,
    },
    Note(ProfileId),
}

impl App {
    // ---- helpers ------------------------------------------------------------

    pub(super) fn notify(&mut self, text: impl Into<String>) {
        self.notice = Some(text.into());
    }

    /// The current item, or `None` with a notice when a lane header is selected.
    pub(super) fn item_or_notice(&mut self) -> Option<Target> {
        let target = self.current_target();
        if target.is_none() && self.on_lane() {
            self.notify("Select a ticket first");
        }
        target
    }

    /// The current ticket, or `None` with a notice saying why not.
    fn ticket_only(&mut self, what: &str) -> Option<TicketId> {
        match self.current_target() {
            None => {
                self.notify(if self.on_lane() {
                    "Select a ticket first"
                } else {
                    "Nothing selected"
                });
                None
            }
            Some(Target::Note(_)) => {
                self.notify(format!("Notes have no {what}"));
                None
            }
            Some(Target::Ticket(id)) => Some(id),
        }
    }

    /// Saves a change, keeping what it replaces for undo.
    pub(super) fn commit<S: System>(
        &mut self,
        service: &mut AppService<S>,
        command: Command,
        record: bool,
    ) -> Result<(), Failure> {
        if service.has_external_change().unwrap_or(false) {
            self.popup = Some(Popup::Conflict { command, record });
            return Err(Failure::Conflict);
        }
        let before = self.snapshot.workspace.clone();
        match service.apply(command.clone()) {
            Ok(snapshot) => {
                if record {
                    self.history.push(before);
                    let extra = self.history.len().saturating_sub(UNDO_LIMIT);
                    self.history.drain(..extra);
                }
                self.refresh(snapshot);
                Ok(())
            }
            Err(error) if error.code() == "conflict" => {
                self.popup = Some(Popup::Conflict { command, record });
                Err(Failure::Conflict)
            }
            Err(error) => Err(Failure::Text(failure_text(&error))),
        }
    }

    /// Saves a change made outside a prompt; a failure goes to the footer.
    pub(super) fn apply<S: System>(
        &mut self,
        service: &mut AppService<S>,
        command: Command,
    ) -> bool {
        match self.commit(service, command, true) {
            Ok(()) => true,
            Err(Failure::Text(text)) => {
                self.notify(text);
                false
            }
            Err(Failure::Conflict) => false,
        }
    }

    pub(super) fn open_prompt(&mut self, prompt: Prompt) {
        self.popup = Some(Popup::Prompt(prompt));
    }

    // ---- actions ------------------------------------------------------------

    /// Runs the action of the keymap with this id.
    pub(super) fn edit_action<S: System>(&mut self, id: &str, service: &mut AppService<S>) {
        match id {
            "open" => self.act_open(service),
            "status" => {
                if let Some(ticket) = self.ticket_only("status") {
                    self.open_status(ticket);
                }
            }
            "statusPrev" => self.step_status(-1, service),
            "statusNext" => self.step_status(1, service),
            "tags" => {
                if let Some(ticket) = self.ticket_only("tags") {
                    let workspace = &self.snapshot.workspace;
                    if let Some(found) = workspace.ticket(ticket) {
                        let list = popup::tags_list(workspace, found.ticket, 0);
                        self.popup = Some(Popup::List(list));
                    }
                }
            }
            "kind" => {
                if let Some(ticket) = self.ticket_only("type") {
                    let workspace = &self.snapshot.workspace;
                    if let Some(found) = workspace.ticket(ticket) {
                        let list = popup::kind_list(found.parent, found.ticket);
                        self.popup = Some(Popup::List(list));
                    }
                }
            }
            "icon" => self.act_icon(),
            "rename" => self.act_rename(),
            "link" => self.act_text_field("link"),
            "key" => self.act_text_field("key"),
            "copy" => self.act_copy(),
            "copyLink" => self.copy_field(CopyField::Link),
            "copyTitle" => self.copy_field(CopyField::Title),
            "copyKey" => self.copy_field(CopyField::Key),
            "copyReference" => self.copy_field(CopyField::Reference),
            "copyMarkdown" => self.copy_field(CopyField::Markdown),
            "copyNote" => self.copy_field(CopyField::Note),
            "move" => {
                if let Some(target) = self.item_or_notice() {
                    let list = popup::move_list(&self.snapshot.workspace, target);
                    self.popup = Some(Popup::List(list));
                }
            }
            "delete" => self.act_delete(),
            "add" => self.act_add(),
            "addChild" => self.act_add_child(),
            "newStatus" => {
                let ticket = match self.current_target() {
                    Some(Target::Ticket(id)) => Some(id),
                    _ => None,
                };
                self.open_new_status(ticket);
            }
            "newNote" => {
                let profile = self.current_profile_id();
                if let Some(profile) = profile {
                    self.open_new_note(profile);
                }
            }
            "undo" => self.undo(service),
            "editNote" => self.start_note_edit(),
            "followLink" => self.act_follow_link(),
            _ => {}
        }
    }

    pub(super) fn current_profile_id(&self) -> Option<ProfileId> {
        match self.current() {
            Some(Current::Ticket(found)) => Some(found.profile.id),
            Some(Current::Note { profile, .. }) => Some(profile.id),
            None => self.profile_ref().map(|profile| profile.id),
        }
    }

    fn act_open<S: System>(&mut self, service: &mut AppService<S>) {
        match self.item_or_notice() {
            Some(Target::Ticket(id)) => self.open_link(id, service),
            Some(Target::Note(_)) => self.notify("Notes have no link"),
            None => {}
        }
    }

    fn open_status(&mut self, ticket: TicketId) {
        let workspace = &self.snapshot.workspace;
        if let Some(found) = workspace.ticket(ticket) {
            let list = popup::status_list(workspace, found.ticket);
            self.popup = Some(Popup::List(list));
        }
    }

    /// Sets a status and opens its lane, so the ticket stays in view.
    fn set_status<S: System>(
        &mut self,
        ticket: TicketId,
        status: Option<StatusId>,
        service: &mut AppService<S>,
    ) {
        let lane = self
            .snapshot
            .workspace
            .ticket(ticket)
            .filter(|found| found.parent.is_none())
            .map(|found| tree::lane_id(found.profile, status));
        if let Some(lane) = lane {
            self.set_fold(&lane, true);
        }
        self.apply(service, Command::SetTicketStatus { ticket, status });
    }

    fn step_status<S: System>(&mut self, direction: isize, service: &mut AppService<S>) {
        let Some(ticket) = self.ticket_only("status") else {
            return;
        };
        let workspace = &self.snapshot.workspace;
        let statuses: Vec<StatusId> = workspace
            .statuses()
            .iter()
            .map(|status| status.id)
            .collect();
        let at = workspace
            .ticket(ticket)
            .and_then(|found| found.ticket.status)
            .and_then(|status| statuses.iter().position(|candidate| *candidate == status));
        let at = at.map_or(-1, |at| at as isize);
        let next = at + direction;
        if next >= statuses.len() as isize {
            self.notify("Already at the last status");
        } else if next < 0 && at < 0 {
            self.notify("No status yet");
        } else {
            let status = usize::try_from(next)
                .ok()
                .and_then(|next| statuses.get(next))
                .copied();
            self.set_status(ticket, status, service);
        }
    }

    fn open_new_status(&mut self, ticket: Option<TicketId>) {
        self.open_prompt(Prompt::new("new status", "", Purpose::NewStatus(ticket)));
    }

    fn open_new_note(&mut self, profile: ProfileId) {
        self.open_prompt(Prompt::new("new note", "", Purpose::AddNote(profile)));
    }

    fn act_icon(&mut self) {
        let Some(target) = self.item_or_notice() else {
            return;
        };
        let workspace = &self.snapshot.workspace;
        let icon = match target {
            Target::Ticket(id) => workspace
                .ticket(id)
                .and_then(|found| found.ticket.icon.as_ref()),
            Target::Note(id) => workspace.note(id).and_then(|(_, note)| note.icon.as_ref()),
        };
        self.popup = Some(Popup::List(popup::icon_list(icon, target)));
    }

    fn act_rename(&mut self) {
        let Some(target) = self.item_or_notice() else {
            return;
        };
        let workspace = &self.snapshot.workspace;
        let title = match target {
            Target::Ticket(id) => workspace.ticket(id).map(|found| found.ticket.title.clone()),
            Target::Note(id) => workspace.note(id).map(|(_, note)| note.title.clone()),
        };
        if let Some(title) = title {
            self.open_prompt(Prompt::new("rename", &title, Purpose::Rename(target)));
        }
    }

    /// The `link` and `key` prompts, which are the same but for the field.
    fn act_text_field(&mut self, field: &str) {
        let Some(ticket) = self.ticket_only(field) else {
            return;
        };
        let Some(found) = self.snapshot.workspace.ticket(ticket) else {
            return;
        };
        let prompt = if field == "link" {
            let url = found.ticket.url.as_ref().map_or("", |url| url.as_str());
            Prompt::new("link", url, Purpose::Link(ticket))
                .placeholder("https://…, or empty to remove")
        } else {
            let key = found.ticket.key.as_deref().unwrap_or("");
            Prompt::new("key", key, Purpose::Key(ticket)).placeholder("PAY-214, or empty to remove")
        };
        self.open_prompt(prompt.allow_empty());
    }

    /// `y`: the list of what can be copied from the item.
    fn act_copy(&mut self) {
        let Some(target) = self.item_or_notice() else {
            return;
        };
        let list = popup::copy_list(&self.snapshot.workspace, target);
        self.popup = Some(Popup::List(list));
    }

    /// Copies one detail of the current item and says so.
    fn copy_field(&mut self, field: CopyField) {
        let Some(target) = self.item_or_notice() else {
            return;
        };
        let options = popup::copy_options(&self.snapshot.workspace, target);
        match options.into_iter().find(|option| option.field == field) {
            Some(option) => self.put_on_clipboard(&option),
            None => self.notify(match field {
                CopyField::Key => "No key · # adds one",
                CopyField::Link | CopyField::Markdown => "No link · L adds one",
                CopyField::Reference => "No key · # adds one",
                CopyField::Note => "No note",
                CopyField::Title => "Nothing to copy",
            }),
        }
    }

    fn copy_field_of(&mut self, target: Target, field: CopyField) {
        let options = popup::copy_options(&self.snapshot.workspace, target);
        if let Some(option) = options.into_iter().find(|option| option.field == field) {
            self.put_on_clipboard(&option);
        }
    }

    fn put_on_clipboard(&mut self, option: &CopyOption) {
        let copied = self.clipboard.copy(&option.value);
        self.notify(if copied {
            format!("Copied {}", option.noun)
        } else {
            format!("Couldn't copy the {}", option.noun)
        });
    }

    fn act_delete(&mut self) {
        let Some(target) = self.item_or_notice() else {
            return;
        };
        let workspace = &self.snapshot.workspace;
        let confirm = match target {
            Target::Ticket(id) => workspace
                .ticket(id)
                .map(|found| delete_ticket_question(found.ticket)),
            Target::Note(id) => workspace
                .note(id)
                .map(|(_, note)| Confirm::delete(format!("Delete note {}?", note.title))),
        };
        if let Some(mut confirm) = confirm {
            confirm.target = Some(target);
            self.popup = Some(Popup::Confirm(confirm));
        }
    }

    fn remove<S: System>(&mut self, target: Target, service: &mut AppService<S>) {
        let rows = self.rows();
        let items = tree::item_rows(&rows);
        let mut gone = HashSet::new();
        let command = match target {
            Target::Ticket(id) => {
                if let Some(found) = self.snapshot.workspace.ticket(id) {
                    subtree(found.ticket, &mut gone);
                }
                Command::RemoveTicket { ticket: id }
            }
            Target::Note(note) => Command::RemoveNote { note },
        };
        let own = match target {
            Target::Ticket(id) => RowId::Ticket(id),
            Target::Note(id) => RowId::Note(id),
        };
        let ids: Vec<RowId> = items.iter().filter_map(|row| row.row_id()).collect();
        let is_gone =
            |row: &RowId| *row == own || matches!(row, RowId::Ticket(id) if gone.contains(id));
        let neighbor = ids.iter().position(|row| *row == own).and_then(|at| {
            ids[at + 1..]
                .iter()
                .find(|row| !is_gone(row))
                .or_else(|| at.checked_sub(1).and_then(|before| ids.get(before)))
                .cloned()
        });
        if self.apply(service, command) {
            if let Some(neighbor) = neighbor {
                self.select(neighbor);
            }
            self.notify("Deleted · u to undo");
        }
    }

    fn act_add(&mut self) {
        let plan = if self.on_lane() {
            let rows = self.rows();
            let status = match self.selected_id(&rows) {
                Some(RowId::Lane(id)) => rows.iter().find_map(|row| match row {
                    Row::Lane {
                        id: lane, status, ..
                    } if *lane == id => Some(*status),
                    _ => None,
                }),
                _ => None,
            };
            self.profile_ref().map(|profile| Add::Ticket {
                place: TicketPlace::Profile(profile.id),
                status: status.flatten(),
            })
        } else {
            match self.current() {
                Some(Current::Note { profile, .. }) => Some(Add::Note(profile.id)),
                Some(Current::Ticket(found)) => Some(match found.parent {
                    Some(parent) => Add::Ticket {
                        place: TicketPlace::Ticket(parent.id),
                        status: None,
                    },
                    None => Add::Ticket {
                        place: TicketPlace::Profile(found.profile.id),
                        status: found
                            .ticket
                            .status
                            .filter(|status| self.snapshot.workspace.status(*status).is_some()),
                    },
                }),
                None => self.profile_ref().map(|profile| Add::Ticket {
                    place: TicketPlace::Profile(profile.id),
                    status: None,
                }),
            }
        };
        match plan {
            Some(Add::Ticket { place, status }) => self.open_ticket_form(place, status),
            Some(Add::Note(profile)) => self.open_new_note(profile),
            None => {}
        }
    }

    fn act_add_child(&mut self) {
        if self.on_lane() {
            self.notify("Select a ticket to add a sub-ticket");
            return;
        }
        let Some(ticket) = self.ticket_only("sub-tickets") else {
            return;
        };
        let Some(kind) = self
            .snapshot
            .workspace
            .ticket(ticket)
            .map(|found| found.ticket.kind)
        else {
            return;
        };
        if kind.default_child().is_none() {
            self.notify(format!("A {kind} can't hold sub-tickets"));
            return;
        }
        self.open_ticket_form(TicketPlace::Ticket(ticket), None);
    }

    fn undo<S: System>(&mut self, service: &mut AppService<S>) {
        let Some(previous) = self.history.pop() else {
            self.notify("Nothing to undo");
            return;
        };
        let command = Command::Restore {
            workspace: previous.clone(),
        };
        match self.commit(service, command, false) {
            Ok(()) => self.notify("Undone"),
            Err(Failure::Text(text)) => {
                self.history.push(previous);
                self.notify(text);
            }
            Err(Failure::Conflict) => self.history.push(previous),
        }
    }

    // ---- moving -------------------------------------------------------------

    fn move_to<S: System>(
        &mut self,
        subject: Target,
        place: TicketPlace,
        service: &mut AppService<S>,
    ) {
        let workspace = &self.snapshot.workspace;
        let (command, shown) = match (subject, place) {
            (Target::Note(note), TicketPlace::Profile(profile)) => {
                let Some(to) = workspace.profile(profile) else {
                    return;
                };
                let same = to.notes.iter().any(|candidate| candidate.id == note);
                let index = to.notes.len() - usize::from(same);
                (
                    Command::MoveNote {
                        note,
                        profile,
                        index,
                    },
                    Target::Note(note),
                )
            }
            (Target::Note(_), TicketPlace::Ticket(_)) => return,
            (Target::Ticket(ticket), place) => {
                let (len, same) = match place {
                    TicketPlace::Profile(profile) => workspace.profile(profile).map(|p| &p.tickets),
                    TicketPlace::Ticket(parent) => {
                        workspace.ticket(parent).map(|found| &found.ticket.children)
                    }
                }
                .map_or((0, false), |list| {
                    (
                        list.len(),
                        list.iter().any(|candidate| candidate.id == ticket),
                    )
                });
                (
                    Command::MoveTicket {
                        ticket,
                        place,
                        index: len - usize::from(same),
                        lane: None,
                    },
                    Target::Ticket(ticket),
                )
            }
        };
        if self.apply(service, command) {
            let focus = self.pane();
            self.reveal(shown, focus);
            self.notify("Moved");
        }
    }

    // ---- popups -------------------------------------------------------------

    pub(super) fn popup_key<S: System>(
        &mut self,
        popup: Popup,
        key: KeyEvent,
        service: &mut AppService<S>,
    ) {
        match popup {
            Popup::List(list) => self.list_key(list, key, service),
            Popup::Prompt(prompt) => self.prompt_key(prompt, key, service),
            Popup::Form(form) => self.form_key(*form, key, service),
            Popup::Palette(palette) => self.palette_key(palette, key, service),
            Popup::Confirm(confirm) => match key.code {
                KeyCode::Char('y' | 'Y') if no_modifiers(key) => {
                    if let Some(target) = confirm.target {
                        self.confirmed(target, service);
                    }
                }
                KeyCode::Esc | KeyCode::Enter | KeyCode::Char('n' | 'N') => {}
                _ => self.popup = Some(Popup::Confirm(confirm)),
            },
            Popup::Conflict { command, record } => match key.code {
                KeyCode::Char('l') if no_modifiers(key) => self.load_changes(service),
                KeyCode::Char('k') if no_modifiers(key) => {
                    self.keep_mine(command, record, service);
                }
                KeyCode::Esc => {}
                _ => self.popup = Some(Popup::Conflict { command, record }),
            },
        }
    }

    fn confirmed<S: System>(&mut self, target: Target, service: &mut AppService<S>) {
        self.remove(target, service);
    }

    fn load_changes<S: System>(&mut self, service: &mut AppService<S>) {
        match service.reload() {
            Ok(snapshot) => {
                self.history.clear();
                self.refresh(snapshot);
                self.notify("Loaded the changes · do your edit again");
            }
            Err(error) => self.notify(failure_text(&error)),
        }
    }

    fn keep_mine<S: System>(
        &mut self,
        command: Command,
        record: bool,
        service: &mut AppService<S>,
    ) {
        let saved = service.force_save().map_err(|error| failure_text(&error));
        let outcome = saved.and_then(|snapshot| {
            self.refresh(snapshot);
            self.commit(service, command, record)
                .map_err(|failure| match failure {
                    Failure::Text(text) => text,
                    Failure::Conflict => "The data changed again".to_owned(),
                })
        });
        if let Err(text) = outcome {
            self.notify(text);
        }
    }

    fn list_key<S: System>(&mut self, mut list: List, key: KeyEvent, service: &mut AppService<S>) {
        if key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
        {
            self.popup = Some(Popup::List(list));
            return;
        }
        if list.filter.is_some() {
            match key.code {
                KeyCode::Esc if list.filter_text().is_empty() => return,
                KeyCode::Enter => {
                    let index = list.index;
                    return self.choose(list, index, service);
                }
                _ => list.filter_key(key),
            }
            self.popup = Some(Popup::List(list));
            return;
        }
        match key.code {
            KeyCode::Esc => return,
            KeyCode::Char('j') | KeyCode::Down => list.step(1),
            KeyCode::Char('k') | KeyCode::Up => list.step(-1),
            KeyCode::Enter if list.toggles => return,
            KeyCode::Enter => {
                let index = list.index;
                return self.choose(list, index, service);
            }
            KeyCode::Char(' ') if list.toggles => {
                let index = list.index;
                return self.choose(list, index, service);
            }
            KeyCode::Char(c) => {
                if let Some(index) = list.items.iter().position(|item| item.key == Some(c)) {
                    return self.choose(list, index, service);
                }
            }
            _ => {}
        }
        self.popup = Some(Popup::List(list));
    }

    /// Picks the item at `index`; the list is closed unless it toggles.
    fn choose<S: System>(&mut self, list: List, index: usize, service: &mut AppService<S>) {
        let Some(item) = list.items.get(index).cloned() else {
            self.popup = Some(Popup::List(list));
            return;
        };
        if let Choice::Profile(profile) = item.choice {
            let at = self
                .snapshot
                .workspace
                .profiles()
                .iter()
                .position(|candidate| candidate.id == profile);
            if let Some(at) = at {
                self.switch_profile(at);
            }
            return;
        }
        let Some(subject) = list.subject else {
            return;
        };
        let ticket = match subject {
            Target::Ticket(id) => Some(id),
            Target::Note(_) => None,
        };
        match (item.choice, ticket) {
            (Choice::Status(status), Some(ticket)) => self.set_status(ticket, status, service),
            (Choice::NewStatus, ticket) => self.open_new_status(ticket),
            (Choice::Tag(tag), Some(ticket)) => {
                let on = self
                    .snapshot
                    .workspace
                    .ticket(ticket)
                    .is_some_and(|found| !found.ticket.tags.contains(&tag));
                if self.apply(service, Command::SetTicketTag { ticket, tag, on }) {
                    let workspace = &self.snapshot.workspace;
                    if let Some(found) = workspace.ticket(ticket) {
                        let next = popup::tags_list(workspace, found.ticket, list.index);
                        self.popup = Some(Popup::List(next));
                    }
                }
            }
            (Choice::NewTag, Some(ticket)) => {
                self.open_prompt(Prompt::new("new tag", "", Purpose::NewTag(ticket)));
            }
            (Choice::Kind(kind), Some(ticket)) => {
                self.apply(service, Command::SetTicketKind { ticket, kind });
            }
            (Choice::Icon(icon), _) => {
                self.apply(
                    service,
                    Command::SetIcon {
                        target: subject,
                        icon,
                    },
                );
            }
            (Choice::IconText, _) => self.open_prompt(
                Prompt::new("icon", "", Purpose::IconText(subject))
                    .placeholder("1 to 3 characters"),
            ),
            (Choice::Copy(field), _) => self.copy_field_of(subject, field),
            (Choice::Place(place), _) => self.move_to(subject, place, service),
            (Choice::Link(link), _) => self.follow(link, service),
            _ => {}
        }
    }

    fn prompt_key<S: System>(
        &mut self,
        mut prompt: Prompt,
        key: KeyEvent,
        service: &mut AppService<S>,
    ) {
        match key.code {
            KeyCode::Esc => return,
            KeyCode::Enter => {
                let text = prompt.editor.text().trim().to_owned();
                if text.is_empty() && !prompt.allow_empty {
                    self.popup = Some(Popup::Prompt(prompt));
                    return;
                }
                match self.submit(&prompt.purpose, &text, service) {
                    Ok(next) => {
                        if self.popup.is_none() {
                            self.popup = next;
                        }
                    }
                    Err(Failure::Text(text)) => {
                        prompt.error = text;
                        self.popup = Some(Popup::Prompt(prompt));
                    }
                    Err(Failure::Conflict) => {}
                }
                return;
            }
            _ => {
                if prompt.editor.handle_key(key) {
                    prompt.error.clear();
                }
            }
        }
        self.popup = Some(Popup::Prompt(prompt));
    }

    /// Saves what a prompt asked for; the popup to show next, if any.
    fn submit<S: System>(
        &mut self,
        purpose: &Purpose,
        text: &str,
        service: &mut AppService<S>,
    ) -> Result<Option<Popup>, Failure> {
        match purpose {
            Purpose::Rename(target) => {
                let command = Command::Rename {
                    target: *target,
                    name: text.to_owned(),
                };
                self.commit(service, command, true)?;
            }
            Purpose::Key(ticket) => {
                let command = Command::SetTicketKey {
                    ticket: *ticket,
                    key: text.to_owned(),
                };
                self.commit(service, command, true)?;
            }
            Purpose::Link(ticket) => {
                let command = Command::SetTicketUrl {
                    ticket: *ticket,
                    url: text.to_owned(),
                };
                self.commit(service, command, true)?;
            }
            Purpose::AddNote(profile) => {
                let id = NoteId::new();
                let command = Command::AddNote {
                    id: Some(id),
                    profile: *profile,
                    title: text.to_owned(),
                };
                self.commit(service, command, true)?;
                self.reveal(Target::Note(id), Pane::Tickets);
            }
            Purpose::NewStatus(ticket) => self.add_status(*ticket, text, service)?,
            Purpose::Settings => {}
            Purpose::NewTag(ticket) => {
                let command = Command::AddTag {
                    id: None,
                    name: text.to_owned(),
                    color: next_tag_color(&self.snapshot.workspace),
                    ticket: Some(*ticket),
                };
                self.commit(service, command, true)?;
                let workspace = &self.snapshot.workspace;
                return Ok(workspace
                    .ticket(*ticket)
                    .map(|found| Popup::List(popup::tags_list(workspace, found.ticket, 0))));
            }
            Purpose::IconText(target) => {
                let icon = Icon::text(text).map_err(|error| Failure::Text(error.to_string()))?;
                let command = Command::SetIcon {
                    target: *target,
                    icon: Some(icon),
                };
                self.commit(service, command, true)?;
            }
        }
        Ok(None)
    }

    fn add_status<S: System>(
        &mut self,
        ticket: Option<TicketId>,
        name: &str,
        service: &mut AppService<S>,
    ) -> Result<(), Failure> {
        let exists = self
            .snapshot
            .workspace
            .statuses()
            .iter()
            .any(|status| status.name.trim().to_lowercase() == name.to_lowercase());
        if exists {
            return Err(Failure::Text(format!(
                "a status named {name:?} already exists"
            )));
        }
        let command = Command::AddStatus {
            name: name.to_owned(),
            color: next_status_color(&self.snapshot.workspace),
        };
        self.commit(service, command, true)?;
        let created = self
            .snapshot
            .workspace
            .statuses()
            .last()
            .map(|status| status.id);
        if let (Some(ticket), Some(created)) = (ticket, created) {
            self.set_status(ticket, Some(created), service);
        }
        Ok(())
    }

    pub fn handle_paste(&mut self, text: &str) {
        if self.settings_paste(text) {
            return;
        }
        if self.form_paste(text) {
        } else if let Some(Popup::Prompt(prompt)) = &mut self.popup {
            prompt.editor.insert_str(text);
            prompt.error.clear();
        } else if let Some(edit) = &mut self.editing {
            edit.editor.insert_str(text);
        } else if let Some(Popup::Palette(palette)) = &mut self.popup {
            palette.query.insert_str(text);
            palette.index = 0;
        } else if self.filtering {
            let line: String = text.chars().filter(|c| !c.is_control()).collect();
            self.filter.push_str(&line);
        }
    }

    // ---- mouse --------------------------------------------------------------

    pub(super) fn popup_mouse<S: System>(
        &mut self,
        popup: Popup,
        event: MouseEvent,
        service: &mut AppService<S>,
    ) {
        let area = ui::popup::area(&popup, self.size);
        match (event.kind, popup) {
            (_, Popup::Form(form)) => self.form_mouse(*form, event),
            (MouseEventKind::Down(MouseButton::Left), popup) => {
                if !area.contains((event.column, event.row).into()) {
                    return;
                }
                match popup {
                    Popup::List(mut list) => match ui::popup::row_at(&list, area, event.row) {
                        Some(index) => {
                            list.index = index;
                            self.choose(list, index, service);
                        }
                        None => self.popup = Some(Popup::List(list)),
                    },
                    Popup::Palette(palette) => {
                        let hits = self.palette_hits(&palette);
                        let row = ui::palette::row_at(&palette, area, event.row, hits.len());
                        match row.and_then(|index| hits.get(index)) {
                            Some(hit) => self.run_hit(hit, service),
                            None => self.popup = Some(Popup::Palette(palette)),
                        }
                    }
                    Popup::Confirm(confirm) => {
                        let target = confirm.target;
                        if let Some(target) = target
                            && ui::popup::on_choice(&confirm, area, event.column, event.row)
                        {
                            self.confirmed(target, service);
                        } else {
                            self.popup = Some(Popup::Confirm(confirm));
                        }
                    }
                    other => self.popup = Some(other),
                }
            }
            (MouseEventKind::ScrollDown | MouseEventKind::ScrollUp, Popup::List(mut list)) => {
                list.step(if matches!(event.kind, MouseEventKind::ScrollDown) {
                    1
                } else {
                    -1
                });
                self.popup = Some(Popup::List(list));
            }
            (
                MouseEventKind::ScrollDown | MouseEventKind::ScrollUp,
                Popup::Palette(mut palette),
            ) => {
                let down = matches!(event.kind, MouseEventKind::ScrollDown);
                let last = self.palette_hits(&palette).len().saturating_sub(1);
                palette.index = if down {
                    (palette.index + 1).min(last)
                } else {
                    palette.index.saturating_sub(1)
                };
                self.popup = Some(Popup::Palette(palette));
            }
            (_, popup) => self.popup = Some(popup),
        }
    }
}

fn no_modifiers(key: KeyEvent) -> bool {
    !key.modifiers
        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
}
