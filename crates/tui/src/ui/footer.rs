use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::App;

/// Placeholder until the keymap (phase 1) generates the hints per pane.
const HINTS: [(&str, &str); 3] = [("1-3", "pane"), ("[/]", "profile"), ("q", "quit")];

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let mut spans = vec![Span::raw(" ")];
    for (index, (keys, label)) in HINTS.iter().enumerate() {
        if index > 0 {
            spans.push(Span::raw("  "));
        }
        spans.push(Span::styled(*keys, Style::new().fg(theme.main)));
        spans.push(Span::styled(
            format!(" {label}"),
            Style::new().fg(theme.dim),
        ));
    }
    frame.render_widget(Paragraph::new(Line::from(spans)), area);
}
