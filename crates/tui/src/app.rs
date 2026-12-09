//! State of the UI and what the keys and the mouse do to it.

mod edit;
mod notes;
mod palette;
mod settings;

use std::cell::Cell;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use crossterm::event::{
    KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::Rect;
use tabstage_app::{AppService, Snapshot, System};
use tabstage_browsers::Opened;
use tabstage_core::{Note, Profile, ProfileId, Target, TicketId, TicketRef, Workspace};

pub use self::notes::NoteEdit;
use crate::clipboard::{self, Clipboard};
use crate::keymap::{self, Ctx, QUIT};
use crate::layout::{self, Areas};
use crate::popup::Popup;
use crate::prefs;
use crate::reveal::{self, Reveal};
use crate::settings::Settings;
use crate::theme::Theme;
use crate::tree::{self, Row, RowId};
use crate::ui;

/// The three panes, in focus-key order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pane {
    Pinned,
    Tickets,
    Detail,
}

impl Pane {
    pub const fn ctx(self) -> Ctx {
        match self {
            Self::Pinned => Ctx::Pinned,
            Self::Tickets => Ctx::Tickets,
            Self::Detail => Ctx::Detail,
        }
    }
}

/// What the event loop does after a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    Continue,
    Quit,
}

/// The item the detail pane shows.
pub enum Current<'a> {
    Ticket(TicketRef<'a>),
    Note {
        note: &'a Note,
        profile: &'a Profile,
    },
}

/// Cells the wheel scrolls the detail by.
const WHEEL_LINES: usize = 3;
/// Two clicks on the same cell within this time are a double click.
const DOUBLE_CLICK: Duration = Duration::from_millis(400);

/// Everything the UI draws from.
#[derive(Debug)]
pub struct App {
    pub snapshot: Snapshot,
    pub theme: Theme,
    pub focus: Pane,
    /// Index of the active profile in the workspace.
    pub profile: usize,
    /// Size of the terminal, kept for the layout the keys depend on.
    pub size: Rect,
    /// Selected row of the tickets pane; `None` until one is chosen.
    pub selected: Option<RowId>,
    pub pin_index: usize,
    /// The list the detail follows when it has focus.
    pub last_list: Pane,
    pub filter: String,
    pub filtering: bool,
    pub help_open: bool,
    pub notice: Option<String>,
    pub popup: Option<Popup>,
    /// The note being written in the detail pane.
    pub editing: Option<NoteEdit>,
    pub settings: Option<Settings>,
    /// Workspaces before each change, newest last, for `u`.
    history: Vec<Workspace>,
    pub clipboard: Box<dyn Clipboard>,
    pub reveal: Box<dyn Reveal>,
    pub prefs: prefs::Store,
    /// Selection each profile had when it was left.
    remembered: BTreeMap<ProfileId, RowId>,
    pub tickets_offset: Cell<usize>,
    pub pins_offset: Cell<usize>,
    pub detail_scroll: Cell<usize>,
    pub help_scroll: Cell<usize>,
    last_click: Option<(Instant, u16, u16)>,
}

impl App {
    pub fn new(snapshot: Snapshot, theme: Theme, prefs: prefs::Store) -> Self {
        Self {
            snapshot,
            theme,
            focus: Pane::Tickets,
            profile: 0,
            size: Rect::new(0, 0, 120, 30),
            selected: None,
            pin_index: 0,
            last_list: Pane::Tickets,
            filter: String::new(),
            filtering: false,
            help_open: false,
            notice: None,
            popup: None,
            editing: None,
            settings: None,
            history: Vec::new(),
            clipboard: Box::new(clipboard::System::default()),
            reveal: Box::new(reveal::System),
            prefs,
            remembered: BTreeMap::new(),
            tickets_offset: Cell::new(0),
            pins_offset: Cell::new(0),
            detail_scroll: Cell::new(0),
            help_scroll: Cell::new(0),
            last_click: None,
        }
    }

    /// Takes the state the service has after an action.
    pub fn refresh(&mut self, snapshot: Snapshot) {
        self.snapshot = snapshot;
        self.profile = self
            .profile
            .min(self.snapshot.workspace.profiles().len().saturating_sub(1));
    }

    pub fn set_size(&mut self, width: u16, height: u16) {
        self.size = Rect::new(0, 0, width, height);
    }

    // ---- what is shown ----------------------------------------------------

    pub fn profile_ref(&self) -> Option<&Profile> {
        self.snapshot.workspace.profiles().get(self.profile)
    }

    pub fn rows(&self) -> Vec<Row> {
        self.profile_ref().map_or_else(Vec::new, |profile| {
            tree::build_rows(
                &self.snapshot.workspace,
                profile,
                &self.prefs.prefs.folds,
                &self.filter,
            )
        })
    }

    /// The selected row: the chosen one, else the first ticket (not a lane
    /// header), else the first row.
    pub fn selected_id(&self, rows: &[Row]) -> Option<RowId> {
        let items = tree::item_rows(rows);
        let chosen = self
            .selected
            .as_ref()
            .filter(|id| items.iter().any(|row| row.row_id().as_ref() == Some(*id)));
        chosen
            .cloned()
            .or_else(|| {
                items
                    .iter()
                    .find(|row| !matches!(row, Row::Lane { .. }))
                    .and_then(|row| row.row_id())
            })
            .or_else(|| items.first().and_then(|row| row.row_id()))
    }

    pub fn pins_shown(&self) -> bool {
        layout::pins_shown(self.size.width, self.prefs.prefs.pins_toggled)
    }

    /// The focused pane, falling back to the tickets while pinned is hidden.
    pub fn pane(&self) -> Pane {
        if self.focus == Pane::Pinned && !self.pins_shown() {
            Pane::Tickets
        } else {
            self.focus
        }
    }

    pub fn areas(&self) -> Areas {
        Areas::compute(self.size, self.pins_shown(), self.pane())
    }

    /// The list the current item comes from.
    pub fn source(&self) -> Pane {
        match self.pane() {
            Pane::Detail if self.pins_shown() => self.last_list,
            Pane::Detail => Pane::Tickets,
            pane => pane,
        }
    }

    pub fn pin_cursor(&self) -> usize {
        let count = tree::pinned_items(&self.snapshot.workspace).len();
        self.pin_index.min(count.saturating_sub(1))
    }

    pub fn current_target(&self) -> Option<Target> {
        if self.source() == Pane::Pinned {
            return tree::pinned_items(&self.snapshot.workspace)
                .get(self.pin_cursor())
                .map(|(target, _)| *target);
        }
        match self.selected_id(&self.rows())? {
            RowId::Ticket(id) => Some(Target::Ticket(id)),
            RowId::Note(id) => Some(Target::Note(id)),
            RowId::Lane(_) => None,
        }
    }

    /// The ticket or note the detail shows.
    pub fn current(&self) -> Option<Current<'_>> {
        let workspace = &self.snapshot.workspace;
        match self.current_target()? {
            Target::Ticket(id) => workspace.ticket(id).map(Current::Ticket),
            Target::Note(id) => workspace
                .note(id)
                .map(|(profile, note)| Current::Note { note, profile }),
        }
    }

    /// Whether the tickets pane is the source and a lane header is selected.
    pub fn on_lane(&self) -> bool {
        self.source() == Pane::Tickets
            && matches!(self.selected_id(&self.rows()), Some(RowId::Lane(_)))
    }

    // ---- keys -------------------------------------------------------------

    pub fn handle_key<S: System>(&mut self, key: KeyEvent, service: &mut AppService<S>) -> Flow {
        if key.kind == KeyEventKind::Release {
            return Flow::Continue;
        }
        self.notice = None;
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.finish_note_edit(true, service);
            return Flow::Quit;
        }
        if let Some(popup) = self.popup.take() {
            self.popup_key(popup, key, service);
            return Flow::Continue;
        }
        if self.settings.is_some() {
            self.settings_key(key, service);
            return Flow::Continue;
        }
        if self.editing.is_some() {
            self.note_key(key, service);
            return Flow::Continue;
        }
        if self.help_open {
            self.help_key(key);
            return Flow::Continue;
        }
        if self.filtering {
            self.filter_key(key);
            return Flow::Continue;
        }
        let Some(name) = keymap::event_key(key) else {
            return Flow::Continue;
        };
        match keymap::entry_for(&name, self.pane().ctx()) {
            Some(entry) => self.run(entry.id, service),
            None => Flow::Continue,
        }
    }

    fn help_key(&mut self, key: KeyEvent) {
        let scroll = &self.help_scroll;
        match key.code {
            KeyCode::Esc | KeyCode::Char('?' | 'q') => self.help_open = false,
            KeyCode::Char('j') | KeyCode::Down => scroll.set(scroll.get().saturating_add(1)),
            KeyCode::Char('k') | KeyCode::Up => scroll.set(scroll.get().saturating_sub(1)),
            KeyCode::Char('g') => scroll.set(0),
            KeyCode::Char('G') => scroll.set(usize::MAX),
            _ => {}
        }
    }

    fn filter_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Enter => self.filtering = false,
            KeyCode::Esc => self.clear_filter(),
            KeyCode::Backspace => {
                self.filter.pop();
            }
            KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.filter.push(c);
            }
            _ => {}
        }
    }

    fn clear_filter(&mut self) {
        self.filter.clear();
        self.filtering = false;
    }

    /// Runs an action as if its key was pressed in the focused pane.
    pub fn run<S: System>(&mut self, id: &str, service: &mut AppService<S>) -> Flow {
        let Some(entry) = keymap::find_entry(id) else {
            return Flow::Continue;
        };
        if !entry.implemented {
            self.notice = Some(format!("{}: not available yet", entry.label));
            return Flow::Continue;
        }
        match id {
            QUIT => return Flow::Quit,
            "down" => self.step(1),
            "up" => self.step(-1),
            "first" => self.jump(false),
            "last" => self.jump(true),
            "expand" => self.expand(),
            "collapse" => self.collapse(),
            "nextPane" => self.next_pane(),
            "pane1" => self.focus_pane(Pane::Pinned),
            "pane2" => self.focus_pane(Pane::Tickets),
            "pane3" => self.focus_pane(Pane::Detail),
            "togglePins" => self.toggle_pins(),
            "enter" => self.enter(),
            "escape" => self.escape(),
            "filter" => self.filtering = true,
            "prevProfile" => self.cycle_profile(-1),
            "nextProfile" => self.cycle_profile(1),
            "help" => {
                self.help_open = true;
                self.help_scroll.set(0);
            }
            "palette" => self.open_palette(),
            "settings" => self.open_settings(),
            other => self.edit_action(other, service),
        }
        Flow::Continue
    }

    fn focus_pane(&mut self, pane: Pane) {
        if pane == Pane::Pinned && !self.pins_shown() {
            return;
        }
        if pane != Pane::Detail {
            self.last_list = pane;
        }
        self.focus = pane;
    }

    fn next_pane(&mut self) {
        let order: Vec<Pane> = [Pane::Pinned]
            .into_iter()
            .filter(|_| self.pins_shown())
            .chain([Pane::Tickets, Pane::Detail])
            .collect();
        let at = order
            .iter()
            .position(|pane| *pane == self.pane())
            .unwrap_or(0);
        self.focus_pane(order[(at + 1) % order.len()]);
    }

    fn toggle_pins(&mut self) {
        if self.pins_shown() && self.focus == Pane::Pinned {
            self.focus_pane(Pane::Tickets);
        }
        self.prefs.prefs.pins_toggled = !self.prefs.prefs.pins_toggled;
        self.prefs.save();
    }

    pub fn select(&mut self, id: RowId) {
        self.selected = Some(id);
        self.detail_scroll.set(0);
    }

    fn select_pin(&mut self, index: usize) {
        self.pin_index = index;
        self.detail_scroll.set(0);
    }

    fn step(&mut self, delta: isize) {
        self.move_cursor(Some(delta), None);
    }

    fn jump(&mut self, last: bool) {
        self.move_cursor(None, Some(last));
    }

    /// Moves the cursor of the focused pane by `delta`, or to an edge.
    fn move_cursor(&mut self, delta: Option<isize>, edge: Option<bool>) {
        let target = |at: usize, len: usize| -> usize {
            match (delta, edge) {
                (_, Some(false)) => 0,
                (_, Some(true)) => len.saturating_sub(1),
                (Some(delta), None) => at.saturating_add_signed(delta).min(len.saturating_sub(1)),
                (None, None) => at,
            }
        };
        match self.pane() {
            Pane::Detail => {
                let scroll = &self.detail_scroll;
                match (delta, edge) {
                    (_, Some(false)) => scroll.set(0),
                    (_, Some(true)) => scroll.set(usize::MAX),
                    (Some(delta), None) => {
                        scroll.set(scroll.get().saturating_add_signed(delta));
                    }
                    (None, None) => {}
                }
            }
            Pane::Pinned => {
                let count = tree::pinned_items(&self.snapshot.workspace).len();
                if count > 0 {
                    self.select_pin(target(self.pin_cursor(), count));
                }
            }
            Pane::Tickets => {
                let rows = self.rows();
                let items: Vec<RowId> = tree::item_rows(&rows)
                    .iter()
                    .filter_map(|row| row.row_id())
                    .collect();
                if items.is_empty() {
                    return;
                }
                let at = self
                    .selected_id(&rows)
                    .and_then(|id| items.iter().position(|item| *item == id))
                    .unwrap_or(0);
                self.select(items[target(at, items.len())].clone());
            }
        }
    }

    fn set_fold(&mut self, key: &str, expanded: bool) {
        // Expanded is the default, so only folded keys are stored.
        if expanded {
            self.prefs.prefs.folds.remove(key);
        } else {
            self.prefs.prefs.folds.insert(key.to_owned(), false);
        }
        self.prefs.save();
    }

    /// The row after `id` among the rows that can be selected.
    fn next_item(&self, rows: &[Row], id: &RowId) -> Option<RowId> {
        let items = tree::item_rows(rows);
        let at = items
            .iter()
            .position(|row| row.row_id().as_ref() == Some(id))?;
        items.get(at + 1).and_then(|row| row.row_id())
    }

    fn row_by_id<'r>(rows: &'r [Row], id: &RowId) -> Option<&'r Row> {
        rows.iter().find(|row| row.row_id().as_ref() == Some(id))
    }

    fn expand(&mut self) {
        if self.pane() != Pane::Tickets {
            return;
        }
        let rows = self.rows();
        let Some(id) = self.selected_id(&rows) else {
            return;
        };
        match Self::row_by_id(&rows, &id) {
            Some(Row::Lane {
                id: key, expanded, ..
            }) => {
                if *expanded {
                    if let Some(next) = self.next_item(&rows, &id) {
                        self.select(next);
                    }
                } else {
                    let key = key.clone();
                    self.set_fold(&key, true);
                }
            }
            Some(Row::Ticket {
                id: ticket,
                has_children: true,
                expanded,
                ..
            }) => {
                if *expanded {
                    if let Some(next) = self.next_item(&rows, &id) {
                        self.select(next);
                    }
                } else {
                    let key = ticket.to_string();
                    self.set_fold(&key, true);
                }
            }
            _ => {}
        }
    }

    fn collapse(&mut self) {
        if self.pane() != Pane::Tickets {
            return;
        }
        let rows = self.rows();
        let Some(id) = self.selected_id(&rows) else {
            return;
        };
        match Self::row_by_id(&rows, &id) {
            Some(Row::Lane {
                id: key, expanded, ..
            }) => {
                if *expanded && self.filter.is_empty() {
                    let key = key.clone();
                    self.set_fold(&key, false);
                }
            }
            Some(Row::Ticket {
                id: ticket,
                parent,
                has_children,
                expanded,
                lane,
                ..
            }) => {
                if *has_children && *expanded && self.filter.is_empty() {
                    let key = ticket.to_string();
                    self.set_fold(&key, false);
                } else {
                    let up = parent.map_or_else(|| RowId::Lane(lane.clone()), RowId::Ticket);
                    self.select(up);
                }
            }
            _ => {}
        }
    }

    fn enter(&mut self) {
        match self.pane() {
            Pane::Tickets => {
                let rows = self.rows();
                match self.selected_id(&rows) {
                    Some(RowId::Lane(key)) => {
                        if self.filter.is_empty() {
                            let expanded = tree::is_expanded(&self.prefs.prefs.folds, &key);
                            self.set_fold(&key, !expanded);
                        }
                    }
                    Some(_) => self.focus = Pane::Detail,
                    None => {}
                }
            }
            Pane::Pinned => {
                if let Some(target) = self.current_target() {
                    self.reveal(target, Pane::Tickets);
                }
            }
            Pane::Detail => self.start_note_edit(),
        }
    }

    fn escape(&mut self) {
        if !self.filter.is_empty() {
            self.clear_filter();
        } else if self.pane() != Pane::Tickets {
            self.focus_pane(Pane::Tickets);
        }
    }

    /// Shows an item in its profile's tree, unfolded down to it.
    pub(super) fn reveal(&mut self, target: Target, focus: Pane) {
        let workspace = &self.snapshot.workspace;
        let found = match target {
            Target::Ticket(id) => workspace
                .ticket(id)
                .map(|found| (found.profile.id, RowId::Ticket(id))),
            Target::Note(id) => workspace
                .note(id)
                .map(|(profile, _)| (profile.id, RowId::Note(id))),
        };
        let Some((profile_id, row)) = found else {
            return;
        };
        let Some(index) = workspace
            .profiles()
            .iter()
            .position(|profile| profile.id == profile_id)
        else {
            return;
        };
        let mut unfold = Vec::new();
        if let (Target::Ticket(id), Some(profile)) = (target, workspace.profiles().get(index)) {
            let ancestors = tree::ancestors_of(profile, id).unwrap_or_default();
            unfold.extend(ancestors.iter().map(ToString::to_string));
            let top = ancestors.first().copied().unwrap_or(id);
            if let Some(top) = workspace.ticket(top) {
                let status = top
                    .ticket
                    .status
                    .filter(|status| workspace.status(*status).is_some());
                unfold.push(tree::lane_id(profile, status));
            }
        }
        self.remember_selection();
        self.profile = index;
        self.clear_filter();
        for key in unfold {
            self.set_fold(&key, true);
        }
        self.select(row);
        self.focus_pane(focus);
    }

    fn remember_selection(&mut self) {
        let rows = self.rows();
        if let (Some(profile), Some(id)) =
            (self.profile_ref().map(|p| p.id), self.selected_id(&rows))
        {
            self.remembered.insert(profile, id);
        }
    }

    fn cycle_profile(&mut self, delta: isize) {
        let count = self.snapshot.workspace.profiles().len();
        if count == 0 {
            return;
        }
        let next = self.profile.saturating_add_signed(delta + count as isize) % count;
        self.switch_profile(next);
    }

    /// Goes to a profile, with the row that was selected the last time there.
    pub fn switch_profile(&mut self, index: usize) {
        if index == self.profile || index >= self.snapshot.workspace.profiles().len() {
            return;
        }
        self.remember_selection();
        self.profile = index;
        self.selected = self
            .profile_ref()
            .and_then(|profile| self.remembered.get(&profile.id))
            .cloned();
        self.clear_filter();
        self.tickets_offset.set(0);
        self.detail_scroll.set(0);
    }

    // ---- mouse ------------------------------------------------------------

    pub fn handle_mouse<S: System>(&mut self, event: MouseEvent, service: &mut AppService<S>) {
        if let Some(popup) = self.popup.take() {
            self.popup_mouse(popup, event, service);
            return;
        }
        if self.settings.is_some() {
            return;
        }
        if self.editing.is_some() {
            self.note_mouse(event);
            return;
        }
        if self.help_open {
            let scroll = &self.help_scroll;
            match event.kind {
                MouseEventKind::ScrollDown => scroll.set(scroll.get().saturating_add(1)),
                MouseEventKind::ScrollUp => scroll.set(scroll.get().saturating_sub(1)),
                _ => {}
            }
            return;
        }
        let areas = self.areas();
        let at = (event.column, event.row);
        let inside = |area: Option<Rect>| area.filter(|area| area.contains(at.into()));
        match event.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                self.notice = None;
                let double = self.is_double_click(at);
                if event.row == areas.header.y {
                    self.click_tab(event.column);
                } else if event.row == areas.footer.y {
                    self.click_footer(event.column, service);
                } else if let Some(area) = inside(areas.pins) {
                    self.click_pins(area, event.row);
                    if double {
                        self.enter();
                    }
                } else if let Some(area) = inside(areas.tickets) {
                    self.click_tickets(area, event.column, event.row, double, service);
                } else if let Some(area) = inside(areas.detail) {
                    self.click_detail(area, event.column, event.row, service);
                }
            }
            MouseEventKind::ScrollDown | MouseEventKind::ScrollUp => {
                let down = matches!(event.kind, MouseEventKind::ScrollDown);
                let delta = if down { 1 } else { -1 };
                if inside(areas.pins).is_some() {
                    self.wheel_list(Pane::Pinned, delta);
                } else if inside(areas.tickets).is_some() {
                    self.wheel_list(Pane::Tickets, delta);
                } else if inside(areas.detail).is_some() {
                    let scroll = &self.detail_scroll;
                    scroll.set(if down {
                        scroll.get().saturating_add(WHEEL_LINES)
                    } else {
                        scroll.get().saturating_sub(WHEEL_LINES)
                    });
                }
            }
            _ => {}
        }
    }

    fn is_double_click(&mut self, at: (u16, u16)) -> bool {
        let now = Instant::now();
        let double = self
            .last_click
            .is_some_and(|(when, x, y)| (x, y) == at && now.duration_since(when) <= DOUBLE_CLICK);
        self.last_click = if double {
            None
        } else {
            Some((now, at.0, at.1))
        };
        double
    }

    fn wheel_list(&mut self, pane: Pane, delta: isize) {
        let previous = self.focus;
        self.focus = pane;
        self.step(delta);
        self.focus = previous;
    }

    fn click_tab(&mut self, column: u16) {
        let hit = ui::header::tabs(self)
            .into_iter()
            .find(|(x, width, _)| (*x..x + width).contains(&column));
        if let Some((_, _, index)) = hit {
            self.switch_profile(index);
        }
    }

    fn click_footer<S: System>(&mut self, column: u16, service: &mut AppService<S>) {
        if self.filtering {
            return;
        }
        let hit = ui::footer::plan(self, self.size.width)
            .into_iter()
            .find(|(hint, x)| (*x..*x + hint.width() as u16).contains(&column));
        if let Some((hint, _)) = hit {
            self.run(hint.id, service);
        }
    }

    fn click_pins(&mut self, area: Rect, row: u16) {
        self.focus_pane(Pane::Pinned);
        let inner = layout::inner(area);
        if row < inner.y {
            return;
        }
        let index = self.pins_offset.get() + usize::from(row - inner.y);
        if index < tree::pinned_items(&self.snapshot.workspace).len() {
            self.select_pin(index);
        }
    }

    fn click_tickets<S: System>(
        &mut self,
        area: Rect,
        column: u16,
        row: u16,
        double: bool,
        service: &mut AppService<S>,
    ) {
        self.focus_pane(Pane::Tickets);
        let inner = layout::inner(area);
        if row < inner.y {
            return;
        }
        let rows = self.rows();
        let Some(clicked) = rows.get(self.tickets_offset.get() + usize::from(row - inner.y)) else {
            return;
        };
        let Some(id) = clicked.row_id() else {
            return;
        };
        self.select(id);
        match clicked {
            Row::Lane {
                id: key, expanded, ..
            } => {
                if self.filter.is_empty() {
                    self.set_fold(key, !expanded);
                }
            }
            Row::Ticket {
                id: ticket,
                depth,
                has_children,
                expanded,
                ..
            } => {
                let twisty = inner.x + 1 + (*depth as u16) * 2;
                if *has_children && column == twisty && self.filter.is_empty() {
                    self.set_fold(&ticket.to_string(), !expanded);
                } else if double {
                    self.open_link(*ticket, service);
                }
            }
            Row::Note { .. } | Row::Separator => {}
        }
    }

    fn click_detail<S: System>(
        &mut self,
        area: Rect,
        column: u16,
        row: u16,
        service: &mut AppService<S>,
    ) {
        self.focus_pane(Pane::Detail);
        let inner = layout::inner(area);
        if row < inner.y {
            return;
        }
        let line = self.detail_scroll.get() + usize::from(row - inner.y);
        let lines = ui::detail::lines(self, inner.width.saturating_sub(2).into());
        let Some(clicked) = lines.get(line) else {
            return;
        };
        let cell = usize::from(column.saturating_sub(inner.x + 1));
        let hit = clicked
            .hits
            .iter()
            .find(|hit| (hit.from..hit.to).contains(&cell))
            .map(|hit| hit.kind.clone());
        if let Some(kind) = hit {
            self.follow_hit(kind, service);
        } else if let Some(target) = clicked.target {
            self.reveal(target, Pane::Detail);
        } else if let Some(action) = clicked.action {
            self.run(action, service);
        }
    }

    /// Opens a ticket's link in its profile's browser.
    pub(super) fn open_link<S: System>(&mut self, ticket: TicketId, service: &mut AppService<S>) {
        let has_link = self
            .snapshot
            .workspace
            .ticket(ticket)
            .is_some_and(|found| found.ticket.url.is_some());
        self.notice = Some(if has_link {
            match service.open_ticket(ticket) {
                Ok(Opened::FocusedExisting) => {
                    format!("Already open in {}", self.browser_name(ticket))
                }
                Ok(Opened::OpenedNew) => "Opened".to_owned(),
                Err(error) => error.to_string(),
            }
        } else {
            "No link · L adds one".to_owned()
        });
        self.refresh(service.snapshot());
    }

    /// The browser the ticket's profile opens in.
    fn browser_name(&self, ticket: TicketId) -> String {
        let profile = self
            .snapshot
            .workspace
            .ticket(ticket)
            .map(|found| found.profile.id);
        profile
            .and_then(|id| {
                self.snapshot
                    .profiles
                    .iter()
                    .find(|view| view.profile == id)
            })
            .and_then(|view| view.browser.as_ref())
            .and_then(|id| {
                self.snapshot
                    .browsers
                    .iter()
                    .find(|browser| &browser.id == id)
            })
            .map_or_else(|| "the browser".to_owned(), |browser| browser.name.clone())
    }
}
