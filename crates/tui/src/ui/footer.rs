use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::text::width;
use crate::app::App;
use crate::keymap::{self, HINT_GAP, Hint};

/// Cells of the footer's own padding.
const PADDING: usize = 2;

/// Cells the filter and the message on the right take, with their gaps.
fn reserved(app: &App) -> usize {
    let filter = if app.filter.is_empty() || app.filtering {
        0
    } else {
        width(&format!("filter: {}", app.filter)) + 2
    };
    let notice = app.notice.as_ref().map_or(0, |text| width(text) + 2);
    filter + notice
}

/// The hints that fit and the column each starts at.
pub fn plan(app: &App, columns: u16) -> Vec<(Hint, u16)> {
    let room = usize::from(columns).saturating_sub(PADDING + reserved(app));
    let hints = keymap::fit_hints(keymap::footer_for(app.pane().ctx(), app.on_lane()), room);
    let mut x = 1;
    hints
        .into_iter()
        .map(|hint| {
            let at = x;
            x += hint.width() as u16 + HINT_GAP as u16;
            (hint, at)
        })
        .collect()
}

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    if app.filtering {
        let line = Line::from(vec![
            Span::styled(" /", Style::new().fg(theme.main)),
            Span::raw(app.filter.clone()),
        ]);
        let cursor = width(&app.filter) as u16 + 2;
        frame.render_widget(Paragraph::new(line), area);
        frame.render_widget(
            Paragraph::new(Span::styled(
                "Enter keeps · Esc clears ",
                Style::new().fg(theme.dim),
            ))
            .alignment(Alignment::Right),
            area,
        );
        frame.set_cursor_position((area.x + cursor, area.y));
        return;
    }
    if app.editing.is_some() {
        let spans = vec![
            Span::styled(" Esc", Style::new().fg(theme.main)),
            Span::styled(" save", Style::new().fg(theme.dim)),
            Span::raw("  "),
            Span::styled("Ctrl+S", Style::new().fg(theme.main)),
            Span::styled(" save", Style::new().fg(theme.dim)),
            Span::raw("  "),
            Span::styled("Ctrl+G", Style::new().fg(theme.main)),
            Span::styled(" discard", Style::new().fg(theme.dim)),
        ];
        frame.render_widget(Paragraph::new(Line::from(spans)), area);
        return;
    }
    let mut spans = vec![Span::raw(" ")];
    for (index, (hint, _)) in plan(app, area.width).into_iter().enumerate() {
        if index > 0 {
            spans.push(Span::raw(" ".repeat(HINT_GAP)));
        }
        spans.push(Span::styled(hint.keys, Style::new().fg(theme.main)));
        spans.push(Span::styled(
            format!(" {}", hint.label),
            Style::new().fg(theme.dim),
        ));
    }
    frame.render_widget(Paragraph::new(Line::from(spans)), area);

    let mut right = Vec::new();
    if !app.filter.is_empty() {
        right.push(Span::styled(
            format!("filter: {}", app.filter),
            Style::new().fg(theme.acc),
        ));
    }
    if let Some(notice) = &app.notice {
        if !right.is_empty() {
            right.push(Span::raw("  "));
        }
        right.push(Span::styled(notice.clone(), Style::new().fg(theme.acc)));
    }
    right.push(Span::raw(" "));
    frame.render_widget(
        Paragraph::new(Line::from(right)).alignment(Alignment::Right),
        area,
    );
}
