use std::path::Path;

use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::text;
use crate::app::App;

const NAME: &str = "tabstage";
/// Columns before the first tab: padding, the name and a gap.
const NAME_CELLS: u16 = 1 + NAME.len() as u16 + 2;

/// Column, width and profile index of each profile tab.
pub fn tabs(app: &App) -> Vec<(u16, u16, usize)> {
    let mut x = NAME_CELLS;
    app.snapshot
        .workspace
        .profiles()
        .iter()
        .enumerate()
        .map(|(index, profile)| {
            let width = text::width(&profile.name) as u16 + 2;
            let at = x;
            x += width;
            (at, width, index)
        })
        .collect()
}

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let mut spans = vec![
        Span::raw(" "),
        Span::styled(NAME, Style::new().add_modifier(Modifier::BOLD)),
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
