use std::path::Path;

use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::App;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let mut spans = vec![
        Span::raw(" "),
        Span::styled("tabstage", Style::new().add_modifier(Modifier::BOLD)),
        Span::raw("  "),
    ];
    for (index, profile) in app.snapshot.workspace.profiles().iter().enumerate() {
        let label = format!(" {} ", profile.name);
        spans.push(if index == app.profile {
            Span::styled(label, Style::new().fg(theme.bg).bg(theme.main))
        } else {
            Span::styled(label, Style::new().fg(theme.dim))
        });
    }
    spans.push(Span::styled("  [ ]", Style::new().fg(theme.dim)));

    let file = Path::new(&app.snapshot.data_path)
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    frame.render_widget(Paragraph::new(Line::from(spans)), area);
    frame.render_widget(
        Paragraph::new(Span::styled(
            format!("{file} · saved "),
            Style::new().fg(theme.dim),
        ))
        .alignment(Alignment::Right),
        area,
    );
}
