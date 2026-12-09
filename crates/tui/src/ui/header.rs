use std::path::Path;

use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::text;
use crate::app::App;

const NAME: &str = "tabstage";

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let spans = vec![
        Span::raw(" "),
        Span::styled(NAME, Style::new().add_modifier(Modifier::BOLD)),
    ];
    let file = Path::new(&app.snapshot.data_path)
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    let used = text::spans_width(&spans);
    frame.render_widget(Paragraph::new(Line::from(spans)), area);
    let status = format!("{file} · saved ");
    if used + text::width(&status) < usize::from(area.width) {
        frame.render_widget(
            Paragraph::new(Span::styled(status, Style::new().fg(theme.dim)))
                .alignment(Alignment::Right),
            area,
        );
    }
}
