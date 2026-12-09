//! State of the UI and what the keys do to it.

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use tabstage_app::Snapshot;

use crate::theme::Theme;

/// The three panes, in focus-key order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pane {
    Pinned,
    Tickets,
    Detail,
}

/// What the event loop does after a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    Continue,
    Quit,
}

/// Everything the UI draws from.
#[derive(Debug)]
pub struct App {
    pub snapshot: Snapshot,
    pub theme: Theme,
    pub focus: Pane,
    /// Index of the active profile in the workspace.
    pub profile: usize,
}

impl App {
    pub fn new(snapshot: Snapshot, theme: Theme) -> Self {
        Self {
            snapshot,
            theme,
            focus: Pane::Tickets,
            profile: 0,
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> Flow {
        if key.kind == KeyEventKind::Release {
            return Flow::Continue;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) {
            return if key.code == KeyCode::Char('c') {
                Flow::Quit
            } else {
                Flow::Continue
            };
        }
        match key.code {
            KeyCode::Char('q') => return Flow::Quit,
            KeyCode::Char('1') => self.focus = Pane::Pinned,
            KeyCode::Char('2') => self.focus = Pane::Tickets,
            KeyCode::Char('3') => self.focus = Pane::Detail,
            KeyCode::Char('[') => self.step_profile(-1),
            KeyCode::Char(']') => self.step_profile(1),
            _ => {}
        }
        Flow::Continue
    }

    fn step_profile(&mut self, delta: isize) {
        let count = self.snapshot.workspace.profiles().len();
        if count > 0 {
            self.profile = self.profile.saturating_add_signed(delta + count as isize) % count;
        }
    }
}
