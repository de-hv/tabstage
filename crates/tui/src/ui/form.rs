//! The form that creates a ticket.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Clear, Paragraph};

use super::list::glyph;
use super::popup::{boxed, centered, render_list_over, render_prompt_over, visible_text, wide};
use super::text::{filled, fit, width};
use crate::app::App;
use crate::form::{FIELDS, Field, Over, TicketForm};
use crate::theme::Theme;

/// Rows inside the form: the fields, the live hint and the keys.
const ROWS: u16 = 7;
/// Cells before a field's value: a space, the label and a space.
const LABEL: usize = 10;
const KEYS: &str = " ↑↓ field · ←→ choose · ⏎ create · Esc cancel";
const LATER: &str = " everything can be changed later";

pub fn area(screen: Rect) -> Rect {
    centered(screen, wide(screen), ROWS + 2)
}

/// The cells each type option takes in the row, from `inner.x`: the chosen
/// one is wrapped in `‹ ›`.
pub fn kind_spans(form: &TicketForm) -> Vec<(usize, usize)> {
    let mut at = LABEL;
    form.kinds
        .iter()
        .enumerate()
        .map(|(index, kind)| {
            let chosen = index == form.kind;
            let cells = 2 + width(&kind.to_string()) + if chosen { 4 } else { 0 };
            let span = (at, at + cells);
            at += cells + 2;
            span
        })
        .collect()
}

/// The field at a screen row, if it is one of the five.
pub fn field_at(area: Rect, row: u16) -> Option<Field> {
    let at = usize::from(row.checked_sub(area.y + 1)?);
    FIELDS.get(at).copied()
}

pub fn render(frame: &mut Frame, app: &App, form: &TicketForm) {
    let theme = &app.theme;
    let area = area(frame.area());
    frame.render_widget(Clear, area);
    let inner = boxed(frame, theme, area, &form.heading);
    let cells = usize::from(inner.width);
    let mut lines: Vec<Line> = FIELDS
        .iter()
        .map(|field| field_line(app, form, *field, cells))
        .collect();
    lines.push(live_line(theme, form, cells));
    lines.push(Line::styled(fit(KEYS, cells), Style::new().fg(theme.dim)));
    frame.render_widget(Paragraph::new(lines), inner);
    if form.over.is_none() {
        place_cursor(frame, form, inner);
    }
    match &form.over {
        Some(Over::Tags(list)) => render_list_over(frame, app, list),
        Some(Over::NewTag(prompt)) => render_prompt_over(frame, app, prompt),
        None => {}
    }
}

fn place_cursor(frame: &mut Frame, form: &TicketForm, inner: Rect) {
    let editor = match form.field {
        Field::Title => &form.title,
        Field::Link => &form.link,
        _ => return,
    };
    let room = usize::from(inner.width).saturating_sub(LABEL + 1);
    let (_, before) = visible_text(editor, room);
    let column = inner.x + u16::try_from(LABEL + before).unwrap_or(0);
    let row = inner.y + u16::try_from(form.field.row()).unwrap_or(0);
    frame.set_cursor_position((column.min(inner.right().saturating_sub(1)), row));
}

fn live_line(theme: &Theme, form: &TicketForm, cells: usize) -> Line<'static> {
    if !form.error.is_empty() {
        return Line::styled(
            format!(" {}", fit(&form.error, cells.saturating_sub(1))),
            Style::new().fg(theme.error()),
        );
    }
    let (key, title) = form.parsed();
    let text = match key {
        Some(key) => format!(" key {key} · title {title}"),
        None => LATER.to_owned(),
    };
    Line::styled(fit(&text, cells), Style::new().fg(theme.dim))
}

fn field_line(app: &App, form: &TicketForm, field: Field, cells: usize) -> Line<'static> {
    let theme = &app.theme;
    let focused = form.field == field;
    let label_style = if focused {
        Style::new().fg(theme.main).add_modifier(Modifier::BOLD)
    } else {
        Style::new().fg(theme.dim)
    };
    let mut spans = vec![Span::styled(format!(" {:<8} ", field.label()), label_style)];
    let room = cells.saturating_sub(LABEL + 1);
    match field {
        Field::Title => text_value(theme, &mut spans, &form.title, room, ""),
        Field::Link => text_value(theme, &mut spans, &form.link, room, "https://…  (optional)"),
        Field::Kind => kind_value(theme, &mut spans, form),
        Field::Status => status_value(app, &mut spans, form),
        Field::Tags => tags_value(app, &mut spans, form, focused),
    }
    let fill = if focused {
        Style::new().bg(theme.sel_focus)
    } else {
        Style::new()
    };
    filled(spans, cells, fill)
}

fn text_value(
    theme: &Theme,
    spans: &mut Vec<Span<'static>>,
    editor: &crate::editor::LineEditor,
    room: usize,
    placeholder: &str,
) {
    if editor.text().is_empty() {
        spans.push(Span::styled(
            fit(placeholder, room),
            Style::new().fg(theme.dim),
        ));
    } else {
        spans.push(Span::raw(visible_text(editor, room).0));
    }
}

fn kind_value(theme: &Theme, spans: &mut Vec<Span<'static>>, form: &TicketForm) {
    for (index, kind) in form.kinds.iter().enumerate() {
        let chosen = index == form.kind;
        let style = theme.kind_style(*kind);
        if index > 0 {
            spans.push(Span::raw("  "));
        }
        if chosen {
            spans.push(Span::styled("‹ ", Style::new().fg(theme.main)));
        }
        spans.push(glyph(theme, *kind, None));
        let name = Style::new().fg(style.color);
        spans.push(Span::styled(
            format!(" {kind}"),
            if chosen {
                name.add_modifier(Modifier::BOLD)
            } else {
                name
            },
        ));
        if chosen {
            spans.push(Span::styled(" ›", Style::new().fg(theme.main)));
        }
    }
}

fn status_value(app: &App, spans: &mut Vec<Span<'static>>, form: &TicketForm) {
    let theme = &app.theme;
    let status = form
        .status_value()
        .and_then(|id| app.snapshot.workspace.status(id));
    let (name, color) = status.map_or(("none".to_owned(), theme.dim), |status| {
        (status.name.clone(), theme.color(status.color))
    });
    spans.push(Span::styled("‹ ", Style::new().fg(theme.main)));
    spans.push(Span::styled(name, Style::new().fg(color)));
    spans.push(Span::styled(" ›", Style::new().fg(theme.main)));
}

fn tags_value(app: &App, spans: &mut Vec<Span<'static>>, form: &TicketForm, focused: bool) {
    let theme = &app.theme;
    let workspace = &app.snapshot.workspace;
    for tag in form.tags.iter().filter_map(|id| workspace.tag(*id)) {
        spans.push(Span::styled(
            format!("#{}  ", tag.name),
            Style::new().fg(theme.color(tag.color)),
        ));
    }
    let hint = match (form.tags.is_empty(), focused) {
        (true, true) => "none · Space adds",
        (true, false) => "none",
        (false, true) => "Space edits",
        (false, false) => "",
    };
    spans.push(Span::styled(hint, Style::new().fg(theme.dim)));
}
