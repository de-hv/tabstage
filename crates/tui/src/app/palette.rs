//! The palette `:` (and Ctrl+K): what its keys and clicks do.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use tabstage_app::{AppService, System};

use super::{App, Pane};
use crate::palette::{self, Hit, Palette, ROWS};
use crate::popup::Popup;

impl App {
    pub(super) fn open_palette(&mut self) {
        self.popup = Some(Popup::Palette(Palette::default()));
    }

    /// The results for what is typed.
    pub fn palette_hits(&self, palette: &Palette) -> Vec<Hit> {
        palette::results(
            &self.snapshot.workspace,
            self.profile_ref().map(|profile| profile.id),
            palette.query.text(),
        )
    }

    pub(super) fn palette_key<S: System>(
        &mut self,
        mut palette: Palette,
        key: KeyEvent,
        service: &mut AppService<S>,
    ) {
        let hits = self.palette_hits(&palette);
        let last = hits.len().saturating_sub(1);
        palette.index = palette.index.min(last);
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Esc => return,
            KeyCode::Char('k') if ctrl => return,
            KeyCode::Enter => {
                if let Some(hit) = hits.get(palette.index) {
                    self.run_hit(hit, service);
                }
                return;
            }
            KeyCode::Down => palette.index = (palette.index + 1).min(last),
            KeyCode::Char('n') if ctrl => palette.index = (palette.index + 1).min(last),
            KeyCode::Up => palette.index = palette.index.saturating_sub(1),
            KeyCode::Char('p') if ctrl => palette.index = palette.index.saturating_sub(1),
            KeyCode::PageDown => palette.index = (palette.index + ROWS).min(last),
            KeyCode::PageUp => palette.index = palette.index.saturating_sub(ROWS),
            _ => {
                if palette.query.handle_key(key) {
                    palette.index = 0;
                }
            }
        }
        self.popup = Some(Popup::Palette(palette));
    }

    /// Runs a command, or goes to a ticket or note in its profile.
    pub(super) fn run_hit<S: System>(&mut self, hit: &Hit, service: &mut AppService<S>) {
        match hit {
            Hit::Command(entry) => {
                self.run(entry.id, service);
            }
            other => {
                if let Some(target) = other.target() {
                    self.reveal(target, Pane::Tickets);
                }
            }
        }
    }
}
