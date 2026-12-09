//! The popups: lists, prompts and questions, centered over the screen.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph};

use super::list::{glyph, keep_visible};
use super::palette;
use super::text::{filled, fit, pad, spans_width, width, wrap};
use crate::app::App;
use crate::editor::LineEditor;
use crate::popup::{Confirm, ConfirmLine, Item, List, Popup, Prompt};
use crate::theme::Theme;

/// Widest message and prompt popups, in cells.
const WIDE: u16 = 64;
const CONFLICT: &str =
    "The data changed on another computer. Load those changes, or save this window's over them.";
const CONFLICT_HINT: &str = " l load changes · k keep mine · Esc cancel";
const NO: &str = "[N] keep";
/// Narrowest question popup, in cells.
const CONFIRM_MIN: usize = 36;
/// Rows of a list taken by the borders and the hint.
const LIST_CHROME: u16 = 3;
/// Cells of an item's row besides its label: padding, key, check, glyph, mark.
const ITEM_PADDING: usize = 2;
/// Most cells of the dim sample after an item's label.
const PREVIEW: usize = 40;

pub fn centered(screen: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(screen.width);
    let height = height.min(screen.height);
    Rect::new(
        screen.x + (screen.width - width) / 2,
        screen.y + (screen.height - height) / 2,
        width,
        height,
    )
}

pub fn wide(screen: Rect) -> u16 {
    WIDE.min(screen.width.saturating_sub(4)).max(20)
}

/// The lines of a message in a popup `popup_width` cells wide.
fn message_lines(text: &str, popup_width: u16) -> Vec<String> {
    wrap(text, usize::from(popup_width).saturating_sub(4))
}

fn yes_label(confirm: &Confirm) -> String {
    format!("[y] {}", confirm.yes)
}

fn confirm_cells(line: &ConfirmLine) -> usize {
    width(&line.lead) + if line.kind.is_some() { 2 } else { 0 } + width(&line.text)
}

/// The cells the answers take: `[y] delete  [N] keep`.
fn answers_cells(confirm: &Confirm) -> usize {
    width(&yes_label(confirm)) + 2 + width(NO)
}

/// Width of a question popup: what its longest line needs, within the screen.
fn confirm_width(confirm: &Confirm, screen: Rect) -> u16 {
    let question = confirm
        .head
        .as_ref()
        .map_or_else(|| width(&confirm.message), confirm_cells);
    let lines = confirm.lines.iter().map(confirm_cells).max().unwrap_or(0);
    let bottom = width(confirm.hint) + 2 + answers_cells(confirm);
    let cells = question.max(lines).max(bottom).max(CONFIRM_MIN) + 4;
    u16::try_from(cells).unwrap_or(u16::MAX).min(wide(screen))
}

/// The lines above the answers in a popup `popup_width` cells wide: the
/// question, what it affects, and a blank row.
fn confirm_body(confirm: &Confirm, popup_width: u16) -> Vec<ConfirmLine> {
    let room = usize::from(popup_width).saturating_sub(4);
    let mut body = match &confirm.head {
        Some(head) => {
            let mut head = head.clone();
            let used = width(&head.lead) + if head.kind.is_some() { 2 } else { 0 };
            head.text = fit(&head.text, room.saturating_sub(used));
            vec![head]
        }
        None => wrap(&confirm.message, room)
            .into_iter()
            .map(ConfirmLine::plain)
            .collect(),
    };
    if !confirm.lines.is_empty() {
        body.push(ConfirmLine::plain(""));
        for line in &confirm.lines {
            let mut line = line.clone();
            let used = width(&line.lead) + if line.kind.is_some() { 2 } else { 0 };
            line.text = fit(&line.text, room.saturating_sub(used));
            body.push(line);
        }
    }
    body.push(ConfirmLine::plain(""));
    body
}

fn item_cells(item: &Item, align: usize) -> usize {
    let aligned = if item.preview.is_some() {
        align.saturating_sub(width(&item.label))
    } else {
        0
    };
    aligned
        + ITEM_PADDING
        + 2
        + if item.checked.is_some() { 4 } else { 0 }
        + if item.kind.is_some() { 2 } else { 0 }
        + width(&item.label)
        + item
            .preview
            .as_ref()
            .map_or(0, |preview| 2 + width(preview).min(PREVIEW))
        + if item.current { 2 } else { 0 }
}

/// Cells the labels of the items with a sample are padded to.
fn preview_align(list: &List) -> usize {
    list.items
        .iter()
        .filter(|item| item.preview.is_some())
        .map(|item| width(&item.label))
        .max()
        .unwrap_or(0)
}

/// Rows of a list that fit on the screen.
fn list_rows(list: &List, screen: Rect) -> u16 {
    let wanted = u16::try_from(list.items.len().max(1)).unwrap_or(u16::MAX);
    wanted.min(screen.height.saturating_sub(LIST_CHROME + 2).max(1))
}

pub fn list_area(list: &List, screen: Rect) -> Rect {
    let align = preview_align(list);
    let content = list
        .items
        .iter()
        .map(|item| item_cells(item, align))
        .max()
        .unwrap_or(0);
    let cells = content
        .max(width(list.hint) + 1)
        .max(width(&list.title) + 4);
    let cells = u16::try_from(cells).unwrap_or(u16::MAX).saturating_add(2);
    centered(screen, cells.max(28), list_rows(list, screen) + LIST_CHROME)
}

pub fn prompt_area(prompt: &Prompt, screen: Rect) -> Rect {
    let rows = 4 + u16::from(!prompt.error.is_empty());
    centered(screen, wide(screen), rows)
}

/// Where a popup is drawn on a screen.
pub fn area(popup: &Popup, screen: Rect) -> Rect {
    match popup {
        Popup::List(list) => list_area(list, screen),
        Popup::Prompt(prompt) => prompt_area(prompt, screen),
        Popup::Form(_) => super::form::area(screen),
        Popup::Confirm(confirm) => {
            let cells = confirm_width(confirm, screen);
            let rows = u16::try_from(confirm_body(confirm, cells).len()).unwrap_or(1) + 3;
            centered(screen, cells, rows)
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

/// Whether a click at (`column`, `row`) is on the `[y] delete` of a question.
pub fn on_choice(confirm: &Confirm, area: Rect, column: u16, row: u16) -> bool {
    if row + 2 != area.bottom() {
        return false;
    }
    let yes = u16::try_from(width(&yes_label(confirm))).unwrap_or(0);
    let after = u16::try_from(2 + width(NO)).unwrap_or(0);
    let start = area.right().saturating_sub(2 + after + yes);
    (start..start + yes).contains(&column)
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
    if let Popup::Form(form) = popup {
        super::form::render(frame, app, form);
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
        Popup::Palette(_) | Popup::Form(_) => return,
    };
    let inner = boxed(frame, theme, area, title);
    match popup {
        Popup::List(list) => render_list(frame, theme, list, inner),
        Popup::Prompt(prompt) => render_prompt(frame, theme, prompt, inner),
        Popup::Confirm(confirm) => render_confirm(frame, theme, confirm, area.width, inner),
        Popup::Conflict { .. } => {
            let lines = message_lines(CONFLICT, area.width);
            render_message(frame, &lines, inner);
            let hint = Rect::new(inner.x, inner.bottom().saturating_sub(1), inner.width, 1);
            render_hint(frame, theme, CONFLICT_HINT, hint);
        }
        Popup::Palette(_) | Popup::Form(_) => {}
    }
}

/// Draws a list that is open over a form.
pub fn render_list_over(frame: &mut Frame, app: &App, list: &List) {
    let area = list_area(list, frame.area());
    frame.render_widget(Clear, area);
    let inner = boxed(frame, &app.theme, area, &list.title);
    render_list(frame, &app.theme, list, inner);
}

/// Draws a prompt that is open over a form.
pub fn render_prompt_over(frame: &mut Frame, app: &App, prompt: &Prompt) {
    let area = prompt_area(prompt, frame.area());
    frame.render_widget(Clear, area);
    let inner = boxed(frame, &app.theme, area, &prompt.title);
    render_prompt(frame, &app.theme, prompt, inner);
}

/// Draws the border and title of a popup; the room inside it.
pub fn boxed(frame: &mut Frame, theme: &Theme, area: Rect, title: &str) -> Rect {
    let block = Block::bordered()
        .border_style(Style::new().fg(theme.main))
        .style(Style::new().fg(theme.fg).bg(theme.bg))
        .title(Span::styled(
            format!(" {title} "),
            Style::new().fg(theme.main),
        ));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    inner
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

fn item_line(
    theme: &Theme,
    item: &Item,
    selected: bool,
    cells: usize,
    align: usize,
) -> Line<'static> {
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
    let label = fit(&item.label, room);
    let label = if item.preview.is_some() {
        pad(&label, align)
    } else {
        label
    };
    let left = room.saturating_sub(width(&label));
    spans.push(Span::styled(label, Style::new().fg(label_color)));
    if let Some(preview) = &item.preview
        && left > 2
    {
        spans.push(Span::styled(
            format!("  {}", fit(preview, (left - 2).min(PREVIEW))),
            Style::new().fg(theme.dim),
        ));
    }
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
    let align = preview_align(list);
    let lines: Vec<Line> = if list.items.is_empty() {
        vec![Line::styled(" Nothing here", Style::new().fg(theme.dim))]
    } else {
        list.items
            .iter()
            .enumerate()
            .skip(start)
            .take(usize::from(height))
            .map(|(at, item)| item_line(theme, item, at == list.index, cells, align))
            .collect()
    };
    frame.render_widget(Paragraph::new(lines), rows);
    let hint = Rect::new(inner.x, inner.y + height, inner.width, 1);
    render_hint(frame, theme, &format!(" {}", list.hint), hint);
}

/// The part of a line that fits in `cells` with the cursor in view, and the
/// cells before the cursor in it.
pub fn visible_text(editor: &LineEditor, cells: usize) -> (String, usize) {
    let chars: Vec<char> = editor.text().chars().collect();
    let cursor = editor.cursor();
    let before = |start: usize| -> usize {
        chars[start..cursor]
            .iter()
            .map(|c| width(&c.to_string()))
            .sum()
    };
    let mut start = 0;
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
    (shown, before(start))
}

fn render_prompt(frame: &mut Frame, theme: &Theme, prompt: &Prompt, inner: Rect) {
    let cells = usize::from(inner.width).saturating_sub(4);
    let chars: Vec<char> = prompt.editor.text().chars().collect();
    let (shown, before) = visible_text(&prompt.editor, cells);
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
    let column = inner.x + 3 + u16::try_from(before).unwrap_or(0);
    frame.set_cursor_position((column.min(inner.right().saturating_sub(1)), inner.y));
}

/// The lines of a message.
fn render_message(frame: &mut Frame, lines: &[String], inner: Rect) {
    let text: Vec<Line> = lines
        .iter()
        .map(|line| Line::from(format!(" {line}")))
        .collect();
    frame.render_widget(Paragraph::new(text), inner);
}

/// A question: what it asks, what it affects, and `[y] delete  [N] keep`.
fn render_confirm(frame: &mut Frame, theme: &Theme, confirm: &Confirm, wide: u16, inner: Rect) {
    let body = confirm_body(confirm, wide);
    let lines: Vec<Line> = body
        .iter()
        .enumerate()
        .map(|(at, line)| {
            let mut spans = vec![Span::raw(format!(" {}", line.lead))];
            if let Some(kind) = line.kind {
                spans.push(glyph(theme, kind, None));
                spans.push(Span::raw(" "));
            }
            let style = if line.dim {
                Style::new().fg(theme.dim)
            } else if at == 0 {
                Style::new().fg(theme.fg).add_modifier(Modifier::BOLD)
            } else {
                Style::new().fg(theme.fg)
            };
            spans.push(Span::styled(line.text.clone(), style));
            Line::from(spans)
        })
        .collect();
    frame.render_widget(Paragraph::new(lines), inner);
    let yes = yes_label(confirm);
    let used = width(confirm.hint) + answers_cells(confirm);
    let gap = usize::from(inner.width).saturating_sub(used + 2);
    let yes_color = if confirm.danger {
        theme.error()
    } else {
        theme.main
    };
    let row = Line::from(vec![
        Span::styled(
            format!(" {}{}", confirm.hint, " ".repeat(gap)),
            Style::new().fg(theme.dim),
        ),
        Span::styled(yes, Style::new().fg(yes_color).add_modifier(Modifier::BOLD)),
        Span::raw("  "),
        Span::styled(NO, Style::new().fg(theme.main)),
    ]);
    let bottom = Rect::new(inner.x, inner.bottom().saturating_sub(1), inner.width, 1);
    frame.render_widget(Paragraph::new(row), bottom);
}
