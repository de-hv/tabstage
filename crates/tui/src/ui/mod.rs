//! Rendering: header, panes and footer.

mod footer;
mod header;
mod panes;

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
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
    let [header, body, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .areas(frame.area());
    header::render(frame, header, app);
    panes::render(frame, body, app);
    footer::render(frame, footer, app);
}
