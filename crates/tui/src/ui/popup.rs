//! The popups: lists, prompts and questions, centered over the screen.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph};

use super::list::{glyph, keep_visible};
use super::palette;
use super::text::{filled, fit, spans_width, width, wrap};
use crate::app::App;
use crate::popup::{Confirm, Item, List, Popup, Prompt};
use crate::theme::Theme;

/// Widest message and prompt popups, in cells.
const WIDE: u16 = 64;
const CONFLICT: &str =
    "The data changed on another computer. Load those changes, or save this window's over them.";
const CONFLICT_HINT: &str = " l load changes · k keep mine · Esc cancel";
const CHOICE: &str = "[y/N]";
/// Rows of a list taken by the borders and the hint.
const LIST_CHROME: u16 = 3;
/// Cells of an item's row besides its label: padding, key, check, glyph, mark.
const ITEM_PADDING: usize = 2;

fn centered(screen: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(screen.width);
    let height = height.min(screen.height);
    Rect::new(
        screen.x + (screen.width - width) / 2,
        screen.y + (screen.height - height) / 2,
        width,
        height,
    )
}

fn wide(screen: Rect) -> u16 {
    WIDE.min(screen.width.saturating_sub(4)).max(20)
}

/// The lines of a message in a popup `popup_width` cells wide.
fn message_lines(text: &str, popup_width: u16) -> Vec<String> {
    wrap(text, usize::from(popup_width).saturating_sub(4))
}

fn confirm_text(confirm: &Confirm) -> String {
    format!("{} {CHOICE}", confirm.message)
}

fn item_cells(item: &Item) -> usize {
    ITEM_PADDING
        + 2
        + if item.checked.is_some() { 4 } else { 0 }
        + if item.kind.is_some() { 2 } else { 0 }
        + width(&item.label)
        + if item.current { 2 } else { 0 }
}

/// Rows of a list that fit on the screen.
fn list_rows(list: &List, screen: Rect) -> u16 {
    let wanted = u16::try_from(list.items.len().max(1)).unwrap_or(u16::MAX);
    wanted.min(screen.height.saturating_sub(LIST_CHROME + 2).max(1))
}

/// Where a popup is drawn on a screen.
pub fn area(popup: &Popup, screen: Rect) -> Rect {
    match popup {
        Popup::List(list) => {
            let content = list.items.iter().map(item_cells).max().unwrap_or(0);
            let cells = content
                .max(width(list.hint) + 1)
                .max(width(&list.title) + 4);
            let cells = u16::try_from(cells).unwrap_or(u16::MAX).saturating_add(2);
            centered(screen, cells.max(28), list_rows(list, screen) + LIST_CHROME)
        }
        Popup::Prompt(prompt) => {
            let rows = 4 + u16::from(!prompt.error.is_empty());
            centered(screen, wide(screen), rows)
        }
        Popup::Confirm(confirm) => {
            let lines = message_lines(&confirm_text(confirm), wide(screen));
            let rows = u16::try_from(lines.len()).unwrap_or(1) + 2;
            centered(screen, wide(screen), rows)
        }
        Popup::Conflict { .. } => {
            let lines = message_lines(CONFLICT, wide(screen));
            let rows = u16::try_from(lines.len()).unwrap_or(1) + 3;
            centered(screen, wide(screen), rows)
        }
        Popup::Palette(_) => palette::area(screen),
    }
}

/// The item of a list under screen row `row`.
pub fn row_at(list: &List, area: Rect, row: u16) -> Option<usize> {
    let top = area.y + 1;
    let visible = area.height.saturating_sub(LIST_CHROME);
    if row < top || row >= top + visible {
        return None;
    }
    let index = list.offset.get() + usize::from(row - top);
    (index < list.items.len()).then_some(index)
}

/// Whether a click at (`column`, `row`) is on the `[y/N]` of a question.
pub fn on_choice(confirm: &Confirm, area: Rect, column: u16, row: u16) -> bool {
    let lines = message_lines(&confirm_text(confirm), area.width);
    let last = u16::try_from(lines.len().saturating_sub(1)).unwrap_or(0);
    let end = lines.last().map_or(0, |line| width(line));
    let start = area.x + 2 + u16::try_from(end.saturating_sub(CHOICE.len())).unwrap_or(0);
    row == area.y + 1 + last && (start..start + CHOICE.len() as u16).contains(&column)
}

pub fn render(frame: &mut Frame, app: &App) {
    if let Some(popup) = &app.popup {
        render_popup(frame, app, popup);
    }
}

/// Draws a popup; Settings draws its own dialogs this way too.
pub fn render_popup(frame: &mut Frame, app: &App, popup: &Popup) {
    if let Popup::Palette(state) = popup {
        palette::render(frame, app, state);
        return;
    }
    let theme = &app.theme;
    let area = area(popup, frame.area());
    frame.render_widget(Clear, area);
    let title = match popup {
        Popup::List(list) => list.title.as_str(),
        Popup::Prompt(prompt) => prompt.title.as_str(),
        Popup::Confirm(_) => "confirm",
        Popup::Conflict { .. } => "changed",
        Popup::Palette(_) => return,
    };
    let block = Block::bordered()
        .border_style(Style::new().fg(theme.main))
        .style(Style::new().fg(theme.fg).bg(theme.bg))
        .title(Span::styled(
            format!(" {title} "),
            Style::new().fg(theme.main),
        ));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    match popup {
        Popup::List(list) => render_list(frame, theme, list, inner),
        Popup::Prompt(prompt) => render_prompt(frame, theme, prompt, inner),
        Popup::Confirm(confirm) => {
            let lines = message_lines(&confirm_text(confirm), area.width);
            render_message(frame, theme, &lines, true, inner);
        }
        Popup::Conflict { .. } => {
            let lines = message_lines(CONFLICT, area.width);
            render_message(frame, theme, &lines, false, inner);
            let hint = Rect::new(inner.x, inner.bottom().saturating_sub(1), inner.width, 1);
            render_hint(frame, theme, CONFLICT_HINT, hint);
        }
        Popup::Palette(_) => {}
    }
}

fn render_hint(frame: &mut Frame, theme: &Theme, hint: &str, area: Rect) {
    frame.render_widget(
        Paragraph::new(Span::styled(
            fit(hint, usize::from(area.width)),
            Style::new().fg(theme.dim),
        )),
        area,
    );
}

fn item_line(theme: &Theme, item: &Item, selected: bool, cells: usize) -> Line<'static> {
    let label_color = match (item.color, item.dim) {
        (Some(color), _) => theme.color(color),
        (None, true) => theme.dim,
        (None, false) => theme.fg,
    };
    let key = item
        .key
        .map_or_else(|| " ".to_owned(), |key| key.to_string());
    let mut spans = vec![
        Span::raw(" "),
        Span::styled(key, Style::new().fg(theme.dim)),
        Span::raw(" "),
    ];
    if let Some(checked) = item.checked {
        spans.push(Span::raw(if checked { "[x] " } else { "[ ] " }));
    }
    if let Some(kind) = item.kind {
        spans.push(glyph(theme, kind, None));
        spans.push(Span::raw(" "));
    }
    let room = cells.saturating_sub(spans_width(&spans) + if item.current { 2 } else { 0 });
    spans.push(Span::styled(
        fit(&item.label, room),
        Style::new().fg(label_color),
    ));
    if item.current {
        spans.push(Span::styled(" ●", Style::new().fg(theme.main)));
    }
    let fill = if selected {
        Style::new().bg(theme.sel_focus)
    } else {
        Style::new()
    };
    filled(spans, cells, fill)
}

fn render_list(frame: &mut Frame, theme: &Theme, list: &List, inner: Rect) {
    let height = inner.height.saturating_sub(1);
    let rows = Rect::new(inner.x, inner.y, inner.width, height);
    let start = keep_visible(
        &list.offset,
        list.index,
        list.items.len(),
        usize::from(height),
    );
    let cells = usize::from(inner.width);
    let lines: Vec<Line> = if list.items.is_empty() {
        vec![Line::styled(" Nothing here", Style::new().fg(theme.dim))]
    } else {
        list.items
            .iter()
            .enumerate()
            .skip(start)
            .take(usize::from(height))
            .map(|(at, item)| item_line(theme, item, at == list.index, cells))
            .collect()
    };
    frame.render_widget(Paragraph::new(lines), rows);
    let hint = Rect::new(inner.x, inner.y + height, inner.width, 1);
    render_hint(frame, theme, &format!(" {}", list.hint), hint);
}

fn render_prompt(frame: &mut Frame, theme: &Theme, prompt: &Prompt, inner: Rect) {
    let cells = usize::from(inner.width).saturating_sub(4);
    let chars: Vec<char> = prompt.editor.text().chars().collect();
    let cursor = prompt.editor.cursor();
    let mut start = 0;
    let before = |start: usize| -> usize {
        chars[start..cursor]
            .iter()
            .map(|c| width(&c.to_string()))
            .sum()
    };
    while before(start) >= cells && start < cursor {
        start += 1;
    }
    let mut shown = String::new();
    for c in &chars[start..] {
        if width(&shown) + width(&c.to_string()) > cells {
            break;
        }
        shown.push(*c);
    }
    let mut spans = vec![
        Span::styled(" › ", Style::new().fg(theme.main)),
        Span::raw(shown),
    ];
    if chars.is_empty()
        && let Some(placeholder) = &prompt.placeholder
    {
        spans.push(Span::styled(
            fit(placeholder, cells),
            Style::new().fg(theme.dim),
        ));
    }
    frame.render_widget(
        Paragraph::new(Line::from(spans)),
        Rect::new(inner.x, inner.y, inner.width, 1),
    );
    let mut row = inner.y + 1;
    if !prompt.error.is_empty() {
        frame.render_widget(
            Paragraph::new(Span::styled(
                format!(" {}", fit(&prompt.error, usize::from(inner.width) - 2)),
                Style::new().fg(theme.error()),
            )),
            Rect::new(inner.x, row, inner.width, 1),
        );
        row += 1;
    }
    render_hint(
        frame,
        theme,
        " Enter saves · Esc cancels",
        Rect::new(inner.x, row, inner.width, 1),
    );
    let column = inner.x + 3 + u16::try_from(before(start)).unwrap_or(0);
    frame.set_cursor_position((column.min(inner.right().saturating_sub(1)), inner.y));
}

/// The lines of a question; the `[y/N]` at the end of a confirm is drawn
/// as a choice.
fn render_message(frame: &mut Frame, theme: &Theme, lines: &[String], choice: bool, inner: Rect) {
    let last = lines.len().saturating_sub(1);
    let text: Vec<Line> = lines
        .iter()
        .enumerate()
        .map(|(at, line)| {
            if choice && at == last {
                let body = line.strip_suffix(CHOICE).unwrap_or(line);
                Line::from(vec![
                    Span::raw(format!(" {body}")),
                    Span::styled(CHOICE, Style::new().fg(theme.acc)),
                ])
            } else {
                Line::from(format!(" {line}"))
            }
        })
        .collect();
    frame.render_widget(Paragraph::new(text), inner);
}
