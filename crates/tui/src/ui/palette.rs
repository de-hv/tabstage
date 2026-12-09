//! The palette popup: a search line and the results under it.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph};

use super::list::{glyph, keep_visible, note_glyph};
use super::text::{filled, fit, spans_width, width};
use crate::app::App;
use crate::palette::{Hit, Palette, ROWS, command_keys};
use crate::theme::Theme;

/// Widest palette, in cells.
const WIDE: u16 = 72;
/// Rows taken by the borders, the search line and the hint.
const CHROME: u16 = 4;
const PLACEHOLDER: &str = "Search tickets, notes and commands";
const HINT: &str = " ↑↓ move · Enter runs · Esc closes";

/// Where the palette is drawn on a screen; the size does not depend on the
/// results, so it stays still while typing.
pub fn area(screen: Rect) -> Rect {
    let width = WIDE
        .min(screen.width.saturating_sub(4))
        .max(20)
        .min(screen.width);
    let rows = u16::try_from(ROWS).unwrap_or(9);
    let height = (rows + CHROME).min(screen.height);
    Rect::new(
        screen.x + (screen.width - width) / 2,
        screen.y + (screen.height - height) / 2,
        width,
        height,
    )
}

/// The result under screen row `row`, as an index among `count` results.
pub fn row_at(palette: &Palette, area: Rect, row: u16, count: usize) -> Option<usize> {
    let top = area.y + 2;
    let visible = area.height.saturating_sub(CHROME);
    if row < top || row >= top + visible {
        return None;
    }
    let index = palette.offset.get() + usize::from(row - top);
    (index < count).then_some(index)
}

fn result_line(theme: &Theme, hit: &Hit, selected: bool, cells: usize) -> Line<'static> {
    let dim = Style::new().fg(theme.dim);
    let (mut left, right): (Vec<Span<'static>>, Vec<Span<'static>>) = match hit {
        Hit::Command(entry) => (
            vec![Span::raw(" "), Span::raw(entry.label)],
            vec![Span::styled(command_keys(entry), dim)],
        ),
        Hit::Ticket {
            kind,
            icon,
            key,
            title,
            status,
            profile,
            ..
        } => {
            let mut left = vec![
                Span::raw(" "),
                glyph(theme, *kind, icon.as_ref()),
                Span::raw(" "),
            ];
            if let Some(key) = key {
                left.push(Span::styled(format!("{key} "), dim));
            }
            left.push(Span::raw(title.clone()));
            let mut right = Vec::new();
            if let Some((name, color)) = status {
                right.push(Span::styled(
                    name.clone(),
                    Style::new().fg(theme.color(*color)),
                ));
                right.push(Span::styled(" · ", dim));
            }
            right.push(Span::styled(profile.clone(), dim));
            (left, right)
        }
        Hit::Note {
            icon,
            title,
            profile,
            ..
        } => (
            vec![
                Span::raw(" "),
                note_glyph(theme, icon.as_ref()),
                Span::raw(format!(" {title}")),
            ],
            vec![Span::styled(profile.clone(), dim)],
        ),
    };
    let right_cells = spans_width(&right) + 1;
    let room = cells.saturating_sub(right_cells + 1);
    // The label is cut, never the right side: it says where the item lives.
    let left_text: String = left.iter().map(|span| span.content.as_ref()).collect();
    if width(&left_text) > room {
        let cut = fit(&left_text, room);
        left = vec![Span::raw(cut)];
    }
    let gap = cells.saturating_sub(spans_width(&left) + spans_width(&right) + 1);
    let mut spans = left;
    spans.push(Span::raw(" ".repeat(gap)));
    spans.extend(right);
    spans.push(Span::raw(" "));
    let fill = if selected {
        Style::new().bg(theme.sel_focus)
    } else {
        Style::new()
    };
    filled(spans, cells, fill)
}

pub fn render(frame: &mut Frame, app: &App, palette: &Palette) {
    let theme = &app.theme;
    let area = area(frame.area());
    frame.render_widget(Clear, area);
    let block = Block::bordered()
        .border_style(Style::new().fg(theme.main))
        .style(Style::new().fg(theme.fg).bg(theme.bg))
        .title(Span::styled(" palette ", Style::new().fg(theme.main)));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.height < 3 {
        return;
    }

    let query = palette.query.text();
    let mut prompt = vec![
        Span::styled(" › ", Style::new().fg(theme.main)),
        Span::raw(fit(query, usize::from(inner.width).saturating_sub(4))),
    ];
    if query.is_empty() {
        prompt.push(Span::styled(PLACEHOLDER, Style::new().fg(theme.dim)));
    }
    frame.render_widget(
        Paragraph::new(Line::from(prompt)),
        Rect::new(inner.x, inner.y, inner.width, 1),
    );
    let before: usize = query
        .chars()
        .take(palette.query.cursor())
        .map(|c| width(&c.to_string()))
        .sum();
    let column = inner.x + 3 + u16::try_from(before).unwrap_or(0);
    frame.set_cursor_position((column.min(inner.right().saturating_sub(1)), inner.y));

    let hits = app.palette_hits(palette);
    let height = usize::from(inner.height.saturating_sub(2));
    let rows = Rect::new(
        inner.x,
        inner.y + 1,
        inner.width,
        inner.height.saturating_sub(2),
    );
    let selected = palette.index.min(hits.len().saturating_sub(1));
    let start = keep_visible(&palette.offset, selected, hits.len(), height);
    let cells = usize::from(inner.width);
    let lines: Vec<Line> = if hits.is_empty() {
        vec![Line::styled(" Nothing matches", Style::new().fg(theme.dim))]
    } else {
        hits.iter()
            .enumerate()
            .skip(start)
            .take(height)
            .map(|(at, hit)| result_line(theme, hit, at == selected, cells))
            .collect()
    };
    frame.render_widget(Paragraph::new(lines), rows);
    frame.render_widget(
        Paragraph::new(Span::styled(HINT, Style::new().fg(theme.dim))),
        Rect::new(inner.x, inner.bottom().saturating_sub(1), inner.width, 1),
    );
}
