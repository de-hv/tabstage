//! The `?` popup: every key of the keymap, grouped.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph};

use super::list::kind_legend;
use super::text::{fit, pad, width};
use crate::app::App;
use crate::keymap::{self, KEYMAP};
use crate::theme::Theme;

/// Widest popup, in cells.
const MAX_WIDTH: u16 = 112;
/// Inner width from which the groups go in two columns.
const TWO_COLUMNS: u16 = 70;
const COLUMN_GAP: usize = 3;

/// The lines of one group: its heading, then a row per action.
fn group_lines(theme: &Theme, group: &str, cells: usize) -> Vec<Line<'static>> {
    let mut lines = vec![Line::styled(
        group.to_owned(),
        Style::new().fg(theme.main).add_modifier(Modifier::BOLD),
    )];
    for entry in KEYMAP.iter().filter(|entry| entry.group == group) {
        let keys = keymap::show_keys(entry);
        let label_cells = cells.saturating_sub(width(&keys) + 1);
        let (label_style, keys_style) = if entry.implemented {
            (Style::new(), Style::new().fg(theme.main))
        } else {
            (Style::new().fg(theme.dim), Style::new().fg(theme.dim))
        };
        lines.push(Line::from(vec![
            Span::styled(
                pad(&fit(entry.label, label_cells), label_cells),
                label_style,
            ),
            Span::raw(" "),
            Span::styled(keys, keys_style),
        ]));
    }
    lines.push(Line::default());
    lines
}

/// All the groups, in one column or split in two of about the same height.
fn body(theme: &Theme, cells: usize, two_columns: bool) -> Vec<Line<'static>> {
    let mut groups: Vec<&str> = Vec::new();
    for entry in KEYMAP {
        if !groups.contains(&entry.group) {
            groups.push(entry.group);
        }
    }
    let column = if two_columns {
        (cells - COLUMN_GAP) / 2
    } else {
        cells
    };
    let mut legend = kind_legend(theme, theme);
    legend.push(Line::default());
    let blocks: Vec<Vec<Line>> = std::iter::once(legend)
        .chain(groups.iter().map(|group| group_lines(theme, group, column)))
        .collect();
    if !two_columns {
        return blocks.into_iter().flatten().collect();
    }
    let total: usize = blocks.iter().map(Vec::len).sum();
    let (mut left, mut right) = (Vec::new(), Vec::new());
    for block in blocks {
        if left.len() < total.div_ceil(2) {
            left.extend(block);
        } else {
            right.extend(block);
        }
    }
    (0..left.len().max(right.len()))
        .map(|row| {
            let mut spans = left.get(row).map_or_else(
                || vec![Span::raw(" ".repeat(column))],
                |line| {
                    let used: usize = line.spans.iter().map(Span::width).sum();
                    let mut spans = line.spans.clone();
                    spans.push(Span::raw(" ".repeat(column.saturating_sub(used))));
                    spans
                },
            );
            spans.push(Span::raw(" ".repeat(COLUMN_GAP)));
            if let Some(line) = right.get(row) {
                spans.extend(line.spans.clone());
            }
            Line::from(spans)
        })
        .collect()
}

pub fn render(frame: &mut Frame, app: &App) {
    let theme = &app.theme;
    let screen = frame.area();
    let popup_width = (screen.width * 94 / 100).clamp(20, MAX_WIDTH);
    let popup_height = screen.height.saturating_sub(4).max(5);
    let [area] = Layout::horizontal([Constraint::Length(popup_width.min(screen.width))])
        .flex(ratatui::layout::Flex::Center)
        .areas(screen);
    let [area] = Layout::vertical([Constraint::Length(popup_height.min(screen.height))])
        .flex(ratatui::layout::Flex::Center)
        .areas(area);
    frame.render_widget(Clear, area);
    let block = Block::bordered()
        .border_style(Style::new().fg(theme.main))
        .style(Style::new().fg(theme.fg).bg(theme.bg))
        .title(Span::styled(" keys ", Style::new().fg(theme.main)));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let [content, hint]: [Rect; 2] =
        Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(inner);
    let cells = usize::from(content.width).saturating_sub(2);
    let lines = body(theme, cells, content.width >= TWO_COLUMNS);
    let height = usize::from(content.height);
    let start = app
        .help_scroll
        .get()
        .min(lines.len().saturating_sub(height));
    app.help_scroll.set(start);
    let visible: Vec<Line> = lines
        .into_iter()
        .skip(start)
        .take(height)
        .map(|line| {
            let mut spans = vec![Span::raw(" ")];
            spans.extend(line.spans);
            Line::from(spans)
        })
        .collect();
    frame.render_widget(Paragraph::new(visible), content);
    frame.render_widget(
        Paragraph::new(Span::styled(
            " ? or Esc closes · j/k scrolls",
            Style::new().fg(theme.dim),
        )),
        hint,
    );
}
