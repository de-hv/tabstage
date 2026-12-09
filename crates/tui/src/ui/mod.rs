//! Rendering: header, panes, footer and the popups.

pub mod detail;
pub mod footer;
pub mod header;
mod help;
mod list;
pub mod palette;
mod panes;
pub mod popup;
pub mod settings;
mod text;

use ratatui::Frame;
use ratatui::style::Style;
use ratatui::widgets::Block;

use crate::app::App;

/// Draws the whole screen.
pub fn render(frame: &mut Frame, app: &App) {
    let theme = &app.theme;
    frame.render_widget(
        Block::new().style(Style::new().fg(theme.fg).bg(theme.bg)),
        frame.area(),
    );
    let areas = app.areas();
    header::render(frame, areas.header, app);
    panes::render(frame, app);
    footer::render(frame, areas.footer, app);
    if app.help_open {
        help::render(frame, app);
    }
    if app.settings.is_some() {
        settings::render(frame, app);
    }
    popup::render(frame, app);
}
