//! What the keys of the Settings panel do. Changes go through
//! `App::commit` like every other change.

use std::collections::HashMap;
use std::path::PathBuf;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use tabstage_app::config::data_file_in;
use tabstage_app::{
    AppService, Command, ImportKind, Relocate, System, inspect_data_file, inspect_import,
};
use tabstage_core::{ProfileColor, TagId};
use tabstage_store::FORMAT_VERSION;

use super::App;
use super::edit::{Failure, failure_text};
use crate::keymap;
use crate::popup::{
    Choice, Confirm, Item, List, Pick, Popup, Prompt, Purpose, next_status_color, next_tag_color,
};
use crate::settings::{
    self, COLOR_NAMES, DataFileChoice, Dialog, Id, Pending, Section, Settings, all_tickets,
    bound_browser, browser_name, expand_home, hex_of, parse_hex, plural, row_count, sorted_tags,
};
use crate::theme::THEMES;

/// Index of "Custom color…" in the color list.
const CUSTOM: usize = COLOR_NAMES.len();

fn clamp(value: usize, len: usize) -> usize {
    value.min(len.saturating_sub(1))
}

fn digit(index: usize) -> Option<char> {
    u32::try_from(index + 1)
        .ok()
        .filter(|number| *number <= 9)
        .and_then(|number| char::from_digit(number, 10))
}

fn prompt(title: &str, initial: &str, placeholder: &str) -> Popup {
    Popup::Prompt(Prompt::new(title, initial, Purpose::Settings).placeholder(placeholder))
}

fn confirm(message: String, yes: &'static str) -> Popup {
    Popup::Confirm(Confirm::new(message, yes))
}

fn confirm_delete(message: String) -> Popup {
    Popup::Confirm(Confirm::delete(message))
}

impl App {
    pub(super) fn open_settings(&mut self) {
        let mut state = Settings::new(Section::Theme, false);
        let current = THEMES
            .iter()
            .position(|(_, _, theme)| *theme == self.theme)
            .unwrap_or(0);
        state.set_at(Section::Theme, current);
        self.settings = Some(state);
    }

    /// Opens a dialog of the profiles section for the active profile, over
    /// the main screen.
    pub(super) fn open_profile_dialog(&mut self, action: &str) {
        let mut state = Settings::new(Section::Profiles, true);
        state.overlay = true;
        state.set_at(Section::Profiles, self.profile);
        match action {
            "profileNew" => state.dialog = self.add_dialog(Section::Profiles),
            "profileRename" => self.settings_rename(&mut state),
            "profileDelete" => state.dialog = self.delete_dialog(&mut state),
            "profileColor" => state.dialog = self.color_dialog(&state),
            _ => state.dialog = self.browser_dialog(&state),
        }
        if state.dialog.is_some() {
            self.settings = Some(state);
        }
    }

    /// Opens the prompt for a data file to import, over the main screen.
    pub(super) fn open_import_dialog(&mut self) {
        let mut state = Settings::new(Section::Import, true);
        state.overlay = true;
        state.dialog = Some(self.import_dialog());
        self.settings = Some(state);
    }

    fn import_dialog(&self) -> Dialog {
        let saved_aside = self.snapshot.legacy_backup.clone().unwrap_or_default();
        import_prompt(&saved_aside)
    }

    /// Pasted text goes to the prompt of Settings when one is open.
    pub(super) fn settings_paste(&mut self, text: &str) -> bool {
        let Some(settings) = &mut self.settings else {
            return false;
        };
        if let Some(Dialog {
            popup: Popup::Prompt(prompt),
            ..
        }) = &mut settings.dialog
        {
            prompt.editor.insert_str(text);
            prompt.error.clear();
        }
        true
    }

    pub(super) fn settings_key<S: System>(&mut self, key: KeyEvent, service: &mut AppService<S>) {
        let Some(mut state) = self.settings.take() else {
            return;
        };
        let open = self.settings_step(&mut state, key, service);
        self.clamp_cursors(&mut state);
        if state.overlay && state.dialog.is_none() {
            if state.section != Section::Profiles {
                return;
            }
            let last = self.snapshot.workspace.profiles().len().saturating_sub(1);
            let at = state.at().min(last);
            if at != self.profile {
                self.land_on_profile(at);
            }
            return;
        }
        if open && self.settings.is_none() {
            self.settings = Some(state);
        }
    }

    fn clamp_cursors(&self, state: &mut Settings) {
        for section in Section::ALL {
            let count = row_count(&self.snapshot.workspace, section);
            state.set_at(section, clamp(state.cursor[section.index()], count));
        }
    }

    /// Whether the panel stays open after the key.
    fn settings_step<S: System>(
        &mut self,
        state: &mut Settings,
        key: KeyEvent,
        service: &mut AppService<S>,
    ) -> bool {
        if state.help {
            let scroll = &state.help_scroll;
            match key.code {
                KeyCode::Esc | KeyCode::Char('?') => state.help = false,
                KeyCode::Char('j') | KeyCode::Down => scroll.set(scroll.get().saturating_add(1)),
                KeyCode::Char('k') | KeyCode::Up => scroll.set(scroll.get().saturating_sub(1)),
                _ => {}
            }
            return true;
        }
        if let Some(dialog) = state.dialog.take() {
            return self.dialog_key(state, dialog, key, service);
        }
        if key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
        {
            return true;
        }
        let Some(name) = keymap::event_key(key) else {
            return true;
        };
        let Some(entry) = settings::entry_for(&name, state.scope()) else {
            return true;
        };
        self.settings_action(state, entry.id, &name, service)
    }

    fn settings_action<S: System>(
        &mut self,
        state: &mut Settings,
        id: &str,
        key: &str,
        service: &mut AppService<S>,
    ) -> bool {
        let section = state.section;
        let count = row_count(&self.snapshot.workspace, section);
        let last_section = Section::ALL.len() - 1;
        match id {
            "down" | "up" => {
                let delta = if id == "down" { 1 } else { -1 };
                if state.in_content {
                    let at = state.at().saturating_add_signed(delta);
                    state.set_at(section, clamp(at, count));
                } else {
                    let at = section.index().saturating_add_signed(delta);
                    state.section = Section::ALL[clamp(at, last_section + 1)];
                }
            }
            "first" | "last" => {
                let last = id == "last";
                if state.in_content {
                    state.set_at(section, if last { count.saturating_sub(1) } else { 0 });
                } else {
                    state.section = Section::ALL[if last { last_section } else { 0 }];
                }
            }
            "jump" => {
                if let Some(index) = key.parse::<usize>().ok().and_then(|n| n.checked_sub(1)) {
                    state.section = Section::ALL[clamp(index, last_section + 1)];
                    state.in_content = true;
                }
            }
            "open" => state.in_content = true,
            "back" => state.in_content = false,
            "close" => return false,
            "apply" => self.apply_theme(state.at()),
            "rename" => self.settings_rename(state),
            "add" => state.dialog = self.add_dialog(section),
            "delete" => state.dialog = self.delete_dialog(state),
            "moveDown" => self.settings_reorder(state, 1, service),
            "moveUp" => self.settings_reorder(state, -1, service),
            "color" => state.dialog = self.color_dialog(state),
            "browser" => state.dialog = self.browser_dialog(state),
            "reveal" => self.reveal_data_file(service),
            "move" => state.dialog = Some(move_prompt()),
            "run" => match state.at() {
                0 => self.reveal_data_file(service),
                _ => state.dialog = Some(move_prompt()),
            },
            "choose" => state.dialog = Some(self.import_dialog()),
            "help" => {
                state.help = true;
                state.help_scroll.set(0);
            }
            _ => {}
        }
        true
    }

    // ---- rows -------------------------------------------------------------------

    fn row_id(&self, state: &Settings) -> Option<Id> {
        let workspace = &self.snapshot.workspace;
        let at = state.at();
        match state.section {
            Section::Statuses => workspace.statuses().get(at).map(|s| Id::Status(s.id)),
            Section::Tags => sorted_tags(workspace).get(at).map(|t| Id::Tag(t.id)),
            Section::Profiles => workspace.profiles().get(at).map(|p| Id::Profile(p.id)),
            _ => None,
        }
    }

    fn named(&self, id: Id) -> Option<(String, ProfileColor)> {
        let workspace = &self.snapshot.workspace;
        match id {
            Id::Status(id) => workspace.status(id).map(|s| (s.name.clone(), s.color)),
            Id::Tag(id) => workspace.tag(id).map(|t| (t.name.clone(), t.color)),
            Id::Profile(id) => workspace.profile(id).map(|p| (p.name.clone(), p.color)),
        }
    }

    fn apply_theme(&mut self, index: usize) {
        let Some((name, _, theme)) = THEMES.get(index) else {
            return;
        };
        self.theme = *theme;
        self.prefs.prefs.theme = Some((*name).to_owned());
        self.prefs.save();
    }

    fn settings_rename(&mut self, state: &mut Settings) {
        let Some(id) = self.row_id(state) else {
            return;
        };
        let Some((name, _)) = self.named(id) else {
            return;
        };
        let title = match id {
            Id::Status(_) => "rename status",
            Id::Tag(_) => "rename tag",
            Id::Profile(_) => "rename profile",
        };
        state.dialog = Some(Dialog {
            popup: prompt(title, &name, ""),
            pending: Pending::Rename(id),
        });
    }

    fn add_dialog(&self, section: Section) -> Option<Dialog> {
        let (title, placeholder) = match section {
            Section::Statuses => ("new status", "New status, for example In review"),
            Section::Tags => ("new tag", "New tag, for example frontend"),
            Section::Profiles => ("new profile", "New profile, for example Client X"),
            _ => return None,
        };
        Some(Dialog {
            popup: prompt(title, "", placeholder),
            pending: Pending::Add(section),
        })
    }

    fn used_by(&self, id: Id) -> usize {
        all_tickets(&self.snapshot.workspace)
            .iter()
            .filter(|ticket| match id {
                Id::Status(status) => ticket.status == Some(status),
                Id::Tag(tag) => ticket.tags.contains(&tag),
                Id::Profile(_) => false,
            })
            .count()
    }

    fn delete_dialog(&mut self, state: &mut Settings) -> Option<Dialog> {
        let id = self.row_id(state)?;
        let (name, _) = self.named(id)?;
        let used = self.used_by(id);
        let who = if used == 0 {
            "No ticket has it.".to_owned()
        } else {
            format!("{} it.", plural(used, "ticket has", "tickets have"))
        };
        match id {
            Id::Status(status) => Some(Dialog {
                popup: confirm_delete(format!(
                    "Delete the “{name}” status? {who} They stay, with no status."
                )),
                pending: Pending::DeleteStatus(status),
            }),
            Id::Tag(tag) => Some(Dialog {
                popup: confirm_delete(format!(
                    "Delete the “{name}” tag? {who} They keep everything else."
                )),
                pending: Pending::DeleteTag(tag),
            }),
            Id::Profile(profile) => {
                let others: Vec<_> = self
                    .snapshot
                    .workspace
                    .profiles()
                    .iter()
                    .filter(|other| other.id != profile)
                    .map(|other| (other.id, other.name.clone()))
                    .collect();
                if others.is_empty() {
                    self.notice = Some("Keep at least one profile".to_owned());
                    return None;
                }
                let items = others
                    .iter()
                    .enumerate()
                    .map(|(at, (_, name))| Item::new(digit(at), name.clone(), Choice::Index(at)))
                    .collect();
                let list = List::new(
                    format!("Delete “{name}”: move its items to"),
                    "1–9 delete and move · Esc cancel",
                    None,
                    items,
                    0,
                );
                Some(Dialog {
                    popup: Popup::List(list),
                    pending: Pending::DeleteProfile(
                        profile,
                        others.into_iter().map(|(id, _)| id).collect(),
                    ),
                })
            }
        }
    }

    fn settings_reorder<S: System>(
        &mut self,
        state: &mut Settings,
        delta: isize,
        service: &mut AppService<S>,
    ) {
        let section = state.section;
        let at = state.at();
        let count = row_count(&self.snapshot.workspace, section);
        let Some(target) = at
            .checked_add_signed(delta)
            .filter(|target| *target < count)
        else {
            return;
        };
        let command = match self.row_id(state) {
            Some(Id::Status(status)) => Command::MoveStatus {
                status,
                index: target,
            },
            Some(Id::Profile(profile)) => Command::MoveProfile {
                profile,
                index: target,
            },
            _ => return,
        };
        if self.apply(service, command) {
            state.set_at(section, target);
        }
    }

    fn color_dialog(&self, state: &Settings) -> Option<Dialog> {
        let id = self.row_id(state)?;
        let (name, current) = self.named(id)?;
        let mut items: Vec<Item> = COLOR_NAMES
            .iter()
            .enumerate()
            .map(|(at, name)| {
                let color = ProfileColor::Palette(u8::try_from(at).unwrap_or(0));
                Item::new(digit(at), *name, Choice::Index(at))
                    .colored(color)
                    .current(color == current)
            })
            .collect();
        items.push(
            Item::new(Some('#'), "Custom color…", Choice::Index(CUSTOM))
                .current(hex_of(current).is_some()),
        );
        let index = List::at_current(&items);
        let list = List::new(
            format!("color of {name}"),
            "j/k move · 1–9 set · # custom · Esc close",
            None,
            items,
            index,
        );
        Some(Dialog {
            popup: Popup::List(list),
            pending: Pending::Color(id),
        })
    }

    fn browser_dialog(&self, state: &Settings) -> Option<Dialog> {
        let Some(Id::Profile(profile)) = self.row_id(state) else {
            return None;
        };
        let (name, _) = self.named(Id::Profile(profile))?;
        let snapshot = &self.snapshot;
        let bound = bound_browser(snapshot, profile);
        let system = snapshot
            .system_browser
            .as_ref()
            .map_or_else(|| "none found".to_owned(), |id| browser_name(snapshot, id));
        let mut items = vec![
            Item::new(
                Some('0'),
                format!("System browser ({system})"),
                Choice::Index(0),
            )
            .current(bound.is_none()),
        ];
        let mut browsers = vec![None];
        for (at, browser) in snapshot.browsers.iter().enumerate() {
            items.push(
                Item::new(digit(at), browser.name.clone(), Choice::Index(at + 1))
                    .current(bound.as_ref() == Some(&browser.id)),
            );
            browsers.push(Some(browser.id.clone()));
        }
        let index = List::at_current(&items);
        let list = List::new(
            format!("browser for {name}"),
            "j/k move · 1–9 set · 0 system · Esc close",
            None,
            items,
            index,
        );
        Some(Dialog {
            popup: Popup::List(list),
            pending: Pending::Browser(profile, browsers),
        })
    }

    fn reveal_data_file<S: System>(&mut self, service: &AppService<S>) {
        let path = service.data_path().to_path_buf();
        if !self.reveal.reveal(&path) {
            self.notice = Some("Could not show the data file".to_owned());
        }
    }

    // ---- dialogs ----------------------------------------------------------------

    fn dialog_key<S: System>(
        &mut self,
        state: &mut Settings,
        dialog: Dialog,
        key: KeyEvent,
        service: &mut AppService<S>,
    ) -> bool {
        let Dialog { popup, pending } = dialog;
        match popup {
            Popup::List(mut list) => match list.pick_key(key) {
                Pick::Stay => state.dialog = Some(Dialog::list(list, pending)),
                Pick::Close => {}
                Pick::Chosen(index) => return self.chosen(state, pending, index, service),
            },
            Popup::Confirm(confirm) => match key.code {
                KeyCode::Char('y' | 'Y') => return self.confirmed_setting(pending, service),
                KeyCode::Esc | KeyCode::Enter | KeyCode::Char('n' | 'N') => {}
                _ => {
                    state.dialog = Some(Dialog {
                        popup: Popup::Confirm(confirm),
                        pending,
                    });
                }
            },
            Popup::Prompt(mut prompt) => match key.code {
                KeyCode::Esc => {}
                KeyCode::Enter => {
                    let text = prompt.editor.text().trim().to_owned();
                    if text.is_empty() {
                        state.dialog = Some(Dialog::prompt(prompt, pending));
                        return true;
                    }
                    match self.submit_setting(state, &pending, &text, service) {
                        Ok(next) => state.dialog = next,
                        Err(Failure::Text(error)) => {
                            prompt.error = error;
                            state.dialog = Some(Dialog::prompt(prompt, pending));
                        }
                        Err(Failure::Conflict) => {}
                    }
                }
                _ => {
                    if prompt.editor.handle_key(key) {
                        prompt.error.clear();
                    }
                    state.dialog = Some(Dialog::prompt(prompt, pending));
                }
            },
            other => {
                state.dialog = Some(Dialog {
                    popup: other,
                    pending,
                })
            }
        }
        true
    }

    fn chosen<S: System>(
        &mut self,
        state: &mut Settings,
        pending: Pending,
        index: usize,
        service: &mut AppService<S>,
    ) -> bool {
        match pending {
            Pending::Color(id) => {
                let Some((_, current)) = self.named(id) else {
                    return true;
                };
                if index == CUSTOM {
                    state.dialog = Some(Dialog {
                        popup: prompt(
                            "custom color",
                            &hex_of(current).unwrap_or_default(),
                            "#ff6a3d",
                        ),
                        pending: Pending::CustomColor(id),
                    });
                } else if let Ok(color) = u8::try_from(index).map(ProfileColor::Palette)
                    && color != current
                {
                    self.set_color(id, color, service);
                }
            }
            Pending::DeleteProfile(profile, others) => {
                if let Some(to) = others.get(index) {
                    self.apply(
                        service,
                        Command::RemoveProfile {
                            profile,
                            move_items_to: *to,
                        },
                    );
                }
            }
            Pending::Browser(profile, browsers) => {
                if let Some(browser) = browsers.get(index) {
                    self.apply(
                        service,
                        Command::BindProfile {
                            profile,
                            browser: browser.clone(),
                        },
                    );
                }
            }
            Pending::ImportChoice(choice) => match index {
                0 => return !self.merge_file(*choice, service),
                1 => state.dialog = Some(open_confirm(&choice)),
                _ => {}
            },
            Pending::Relocate(file) => match index {
                0 => self.relocate_notice(file, Relocate::UseExisting, service),
                1 => self.relocate_notice(file, Relocate::ReplaceWithMine, service),
                _ => {}
            },
            _ => {}
        }
        true
    }

    fn relocate_notice<S: System>(
        &mut self,
        file: PathBuf,
        mode: Relocate,
        service: &mut AppService<S>,
    ) {
        if let Err(Failure::Text(text)) = self.relocate_to(file, mode, service) {
            self.notice = Some(text);
        }
    }

    fn set_color<S: System>(&mut self, id: Id, color: ProfileColor, service: &mut AppService<S>) {
        let command = match id {
            Id::Status(status) => Command::SetStatusColor { status, color },
            Id::Tag(tag) => Command::SetTagColor { tag, color },
            Id::Profile(profile) => Command::SetProfileColor { profile, color },
        };
        self.apply(service, command);
    }

    fn confirmed_setting<S: System>(
        &mut self,
        pending: Pending,
        service: &mut AppService<S>,
    ) -> bool {
        match pending {
            Pending::DeleteStatus(status) => {
                self.apply(service, Command::RemoveStatus { status });
            }
            Pending::DeleteTag(tag) => {
                self.apply(service, Command::RemoveTag { tag });
            }
            Pending::ImportConfirm(path) => {
                return !self.import_file(path, service);
            }
            Pending::OpenConfirm(path) => return !self.open_file(path, service),
            _ => {}
        }
        true
    }

    /// Merges a data file into mine as one change. Returns whether the panel
    /// can close: it did, or the data changed on disk and the conflict popup
    /// took over.
    fn merge_file<S: System>(
        &mut self,
        choice: DataFileChoice,
        service: &mut AppService<S>,
    ) -> bool {
        // What the merge does only depends on both workspaces, so a trial run
        // tells what the real one will report.
        let report = self.snapshot.workspace.clone().merge(&choice.source);
        match self.commit(
            service,
            Command::Merge {
                source: choice.source,
            },
            true,
        ) {
            Ok(()) => {
                self.notice = Some(report.to_string());
                true
            }
            Err(Failure::Conflict) => true,
            Err(Failure::Text(text)) => {
                self.notice = Some(text);
                false
            }
        }
    }

    /// Switches to a data file. Returns whether it worked.
    fn open_file<S: System>(&mut self, path: PathBuf, service: &mut AppService<S>) -> bool {
        match self.relocate_to(path.clone(), Relocate::UseExisting, service) {
            Ok(()) => {
                self.notice = Some(format!("Now using {}", file_name(&path)));
                true
            }
            Err(Failure::Text(text)) => {
                self.notice = Some(text);
                false
            }
            Err(Failure::Conflict) => false,
        }
    }

    /// Imports a file with the suggested role of each old item. Returns
    /// whether it worked, which closes the panel.
    fn import_file<S: System>(&mut self, path: PathBuf, service: &mut AppService<S>) -> bool {
        match service.import(Some(path), &HashMap::new()) {
            Ok(snapshot) => {
                self.history.clear();
                self.refresh(snapshot);
                self.notice = Some("Imported".to_owned());
                true
            }
            Err(error) => {
                self.notice = Some(failure_text(&error));
                false
            }
        }
    }

    /// Saves what a prompt of Settings asked for. The dialog to show next,
    /// if any.
    fn submit_setting<S: System>(
        &mut self,
        state: &mut Settings,
        pending: &Pending,
        text: &str,
        service: &mut AppService<S>,
    ) -> Result<Option<Dialog>, Failure> {
        match pending {
            Pending::Rename(id) => {
                if self.named(*id).is_some_and(|(name, _)| name != text) {
                    let name = text.to_owned();
                    let command = match *id {
                        Id::Status(status) => Command::RenameStatus { status, name },
                        Id::Tag(tag) => Command::RenameTag { tag, name },
                        Id::Profile(profile) => Command::RenameProfile { profile, name },
                    };
                    self.commit(service, command, true)?;
                }
            }
            Pending::Add(section) => self.add_row(state, *section, text, service)?,
            Pending::CustomColor(id) => {
                let color = parse_hex(text)
                    .ok_or_else(|| Failure::Text("Enter a color like #ff6a3d".to_owned()))?;
                if self.named(*id).is_some_and(|(_, current)| current != color) {
                    let command = match *id {
                        Id::Status(status) => Command::SetStatusColor { status, color },
                        Id::Tag(tag) => Command::SetTagColor { tag, color },
                        Id::Profile(profile) => Command::SetProfileColor { profile, color },
                    };
                    self.commit(service, command, true)?;
                }
            }
            Pending::MoveFolder => return self.move_folder(text, service),
            Pending::ImportPath => return self.preview_file(text, service),
            _ => {}
        }
        Ok(None)
    }

    /// Adds a row after the selected one, as the desktop app does.
    fn add_row<S: System>(
        &mut self,
        state: &mut Settings,
        section: Section,
        name: &str,
        service: &mut AppService<S>,
    ) -> Result<(), Failure> {
        let at = state.at();
        let workspace = &self.snapshot.workspace;
        let command = match section {
            Section::Statuses => {
                if workspace
                    .statuses()
                    .iter()
                    .any(|status| status.name.trim().to_lowercase() == name.to_lowercase())
                {
                    return Err(Failure::Text(format!(
                        "a status named {name:?} already exists"
                    )));
                }
                Command::AddStatus {
                    name: name.to_owned(),
                    color: next_status_color(workspace),
                }
            }
            Section::Tags => Command::AddTag {
                id: Some(TagId::new()),
                name: name.to_owned(),
                color: next_tag_color(workspace),
                ticket: None,
            },
            Section::Profiles => Command::AddProfile {
                name: name.to_owned(),
            },
            _ => return Ok(()),
        };
        self.commit(service, command, true)?;
        let workspace = &self.snapshot.workspace;
        match section {
            Section::Tags => {
                let found = sorted_tags(workspace)
                    .iter()
                    .rposition(|tag| tag.name == name);
                state.set_at(section, found.unwrap_or(at));
            }
            Section::Statuses | Section::Profiles => {
                let found = row_count(workspace, section).saturating_sub(1);
                let index = (at + 1).min(found);
                let moving = match section {
                    Section::Statuses => {
                        workspace
                            .statuses()
                            .last()
                            .map(|status| Command::MoveStatus {
                                status: status.id,
                                index,
                            })
                    }
                    _ => workspace
                        .profiles()
                        .last()
                        .map(|profile| Command::MoveProfile {
                            profile: profile.id,
                            index,
                        }),
                };
                if let Some(command) = moving.filter(|_| index < found) {
                    self.apply(service, command);
                }
                state.set_at(section, index);
            }
            _ => {}
        }
        Ok(())
    }

    // ---- data file and import -----------------------------------------------------

    fn move_folder<S: System>(
        &mut self,
        text: &str,
        service: &mut AppService<S>,
    ) -> Result<Option<Dialog>, Failure> {
        let folder = expand_home(text);
        if !folder.is_dir() {
            return Err(Failure::Text(format!(
                "{} is not a folder",
                folder.display()
            )));
        }
        let file = data_file_in(&folder);
        let info = inspect_data_file(&file).map_err(|error| Failure::Text(failure_text(&error)))?;
        if !info.exists {
            self.relocate_to(file, Relocate::UseExisting, service)?;
            return Ok(None);
        }
        let items = vec![
            Item::new(
                Some('1'),
                format!(
                    "Use that data · {}, {}",
                    plural(info.tickets, "ticket", "tickets"),
                    plural(info.notes, "note", "notes")
                ),
                Choice::Index(0),
            ),
            Item::new(Some('2'), "Replace with my current data", Choice::Index(1)),
            Item::new(Some('3'), "Cancel", Choice::Index(2)),
        ];
        let list = List::new(
            "That folder already has Tabstage data",
            "1–3 choose · Esc cancels",
            None,
            items,
            0,
        );
        Ok(Some(Dialog {
            popup: Popup::List(list),
            pending: Pending::Relocate(file),
        }))
    }

    pub(super) fn relocate_to<S: System>(
        &mut self,
        file: PathBuf,
        mode: Relocate,
        service: &mut AppService<S>,
    ) -> Result<(), Failure> {
        match service.relocate(file, mode) {
            Ok(snapshot) => {
                self.history.clear();
                self.refresh(snapshot);
                self.notice = Some("Data file moved".to_owned());
                Ok(())
            }
            Err(error) => Err(Failure::Text(failure_text(&error))),
        }
    }

    fn preview_file<S: System>(
        &mut self,
        text: &str,
        service: &mut AppService<S>,
    ) -> Result<Option<Dialog>, Failure> {
        let path = expand_home(text);
        if same_file(&path, service.data_path()) {
            return Err(Failure::Text(
                "That is the data file Tabstage is already using".to_owned(),
            ));
        }
        let kind = inspect_import(&path).map_err(|error| Failure::Text(failure_text(&error)))?;
        let summary = match kind {
            ImportKind::Tickets(summary) => summary,
            ImportKind::Legacy => return self.preview_legacy(path, service),
        };
        let items = vec![
            Item::new(Some('1'), "Merge into my data", Choice::Index(0)),
            Item::new(Some('2'), "Open this file instead", Choice::Index(1)),
            Item::new(Some('3'), "Cancel", Choice::Index(2)),
        ];
        let list = List::new(
            summary.describe(),
            "1–3 choose · Esc cancels",
            None,
            items,
            0,
        );
        Ok(Some(Dialog {
            popup: Popup::List(list),
            pending: Pending::ImportChoice(Box::new(DataFileChoice {
                path,
                version: summary.version,
                source: summary.workspace,
            })),
        }))
    }

    fn preview_legacy<S: System>(
        &mut self,
        path: PathBuf,
        service: &mut AppService<S>,
    ) -> Result<Option<Dialog>, Failure> {
        let preview = service
            .preview_import(Some(path.clone()), &HashMap::new())
            .map_err(|error| Failure::Text(failure_text(&error)))?;
        let summary = &preview.summary;
        let message = format!(
            "Import {}, {}, {} and {} from {}? Nothing here is replaced.",
            plural(summary.statuses, "status", "statuses"),
            plural(summary.tickets, "ticket", "tickets"),
            plural(summary.notes, "note", "notes"),
            plural(summary.links, "link", "links"),
            file_name(&path),
        );
        Ok(Some(Dialog {
            popup: confirm(message, "import"),
            pending: Pending::ImportConfirm(path),
        }))
    }
}

fn file_name(path: &std::path::Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

fn same_file(a: &std::path::Path, b: &std::path::Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// The question before the data file of another path replaces this one.
fn open_confirm(choice: &DataFileChoice) -> Dialog {
    let upgrade = if choice.version < FORMAT_VERSION {
        let stem = choice.path.file_stem().map_or_else(
            || "workspace".to_owned(),
            |s| s.to_string_lossy().into_owned(),
        );
        format!(
            " and upgrade it to format {FORMAT_VERSION} when it saves; a copy of the original is kept as {stem}.v{}-backup.json.",
            choice.version
        )
    } else {
        ".".to_owned()
    };
    Dialog {
        popup: confirm(
            format!("Tabstage will use this file from now on{upgrade}"),
            "open",
        ),
        pending: Pending::OpenConfirm(choice.path.clone()),
    }
}

fn move_prompt() -> Dialog {
    Dialog {
        popup: prompt(
            "move data to",
            "",
            "Folder for the data file, e.g. ~/Documents/Tabstage",
        ),
        pending: Pending::MoveFolder,
    }
}

/// `initial` is the file set aside at startup, if there is one.
fn import_prompt(initial: &str) -> Dialog {
    Dialog {
        popup: prompt(
            "import data file",
            initial,
            "Path of a Tabstage data file (.json)",
        ),
        pending: Pending::ImportPath,
    }
}

impl Dialog {
    fn list(list: List, pending: Pending) -> Self {
        Self {
            popup: Popup::List(list),
            pending,
        }
    }

    fn prompt(prompt: Prompt, pending: Pending) -> Self {
        Self {
            popup: Popup::Prompt(prompt),
            pending,
        }
    }
}
