//! The tickets pane (lanes, nested tickets, notes) and the pinned pane.

use std::cell::Cell;

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use tabstage_core::{Icon, Note, Status, Ticket, TicketKind, Workspace};

use super::text::{filled, fit, pad, pad_left, spans_width};
use crate::app::{App, Pane};
use crate::theme::Theme;
use crate::tree::{self, Pinned, Row};

/// The glyph of a kind in its color, or the custom icon when the item has
/// one (icons from the desktop icon set have no terminal form and fall back
/// to the glyph of their kind).
pub fn glyph(theme: &Theme, kind: TicketKind, icon: Option<&Icon>) -> Span<'static> {
    if let Some(Icon::Emoji(text) | Icon::Text(text)) = icon {
        return Span::raw(text.clone());
    }
    let (glyph, color) = match kind {
        TicketKind::Epic => ("◆", theme.acc),
        TicketKind::Story => ("■", theme.main),
        TicketKind::Task => ("□", theme.dim),
        TicketKind::Bug => ("✗", theme.test()),
        TicketKind::Spike => ("◇", theme.review()),
    };
    Span::styled(glyph, Style::new().fg(color))
}

/// The glyph of a note: `≡`, or its custom icon.
pub fn note_glyph(theme: &Theme, icon: Option<&Icon>) -> Span<'static> {
    match icon {
        Some(Icon::Emoji(text) | Icon::Text(text)) => Span::raw(text.clone()),
        _ => Span::styled("≡", Style::new().fg(theme.dim)),
    }
}

/// A status name in a column `cells` wide, aligned right and colored.
pub fn status_word(theme: &Theme, status: Option<&Status>, cells: usize) -> Span<'static> {
    status.map_or_else(
        || Span::raw(" ".repeat(cells)),
        |status| {
            Span::styled(
                pad_left(&fit(&status.name, cells), cells),
                Style::new().fg(theme.color(status.color)),
            )
        },
    )
}

/// The first row to draw so `selected` stays in view, remembered in `offset`.
pub fn keep_visible(offset: &Cell<usize>, selected: usize, len: usize, height: usize) -> usize {
    let mut start = offset.get();
    if selected < start {
        start = selected;
    } else if height > 0 && selected >= start + height {
        start = selected + 1 - height;
    }
    start = start.min(len.saturating_sub(height));
    offset.set(start);
    start
}

/// Spans of a row from the parts around its flexible title.
struct Parts {
    left: Vec<Span<'static>>,
    title: String,
    title_style: Style,
    right: Vec<Span<'static>>,
}

fn assemble(parts: Parts, cells: usize, fill: Style) -> Line<'static> {
    let fixed = spans_width(&parts.left) + spans_width(&parts.right) + 1;
    let room = cells.saturating_sub(fixed);
    let mut spans = parts.left;
    spans.push(Span::styled(
        pad(&fit(&parts.title, room), room),
        parts.title_style,
    ));
    spans.extend(parts.right);
    spans.push(Span::raw(" "));
    filled(spans, cells, fill)
}

fn dim(theme: &Theme, text: impl Into<String>) -> Span<'static> {
    Span::styled(text.into(), Style::new().fg(theme.dim))
}

/// Width of a row and how it is filled (the selection band).
#[derive(Clone, Copy)]
struct Band {
    cells: usize,
    fill: Style,
    /// Cells of the status column in this list.
    column: usize,
}

fn ticket_row(
    theme: &Theme,
    workspace: &Workspace,
    ticket: &Ticket,
    indent: usize,
    twisty: &str,
    show_status: bool,
    band: Band,
) -> Line<'static> {
    let mut left = vec![
        Span::raw(" ".repeat(1 + indent)),
        dim(theme, twisty),
        Span::raw(" "),
        glyph(theme, ticket.kind, ticket.icon.as_ref()),
        Span::raw(" "),
    ];
    if let Some(key) = &ticket.key {
        left.push(dim(theme, key.clone()));
        left.push(Span::raw(" "));
    }
    let mut right = Vec::new();
    if !ticket.children.is_empty() {
        let count = format!(
            "{}/{}",
            tree::done_count(workspace, ticket),
            ticket.children.len()
        );
        right.push(Span::raw(" "));
        right.push(dim(theme, count));
    }
    // Rows that say no status give the column to the title.
    let status = show_status
        .then(|| ticket.status.and_then(|status| workspace.status(status)))
        .flatten();
    if let Some(status) = status {
        right.push(Span::raw(" "));
        right.push(status_word(theme, Some(status), band.column));
    }
    assemble(
        Parts {
            left,
            title: ticket.title.clone(),
            title_style: Style::new(),
            right,
        },
        band.cells,
        band.fill,
    )
}

fn lane_row(
    theme: &Theme,
    workspace: &Workspace,
    status: Option<tabstage_core::StatusId>,
    count: usize,
    expanded: bool,
    cells: usize,
    fill: Style,
) -> Line<'static> {
    let (name, color) = status
        .and_then(|status| workspace.status(status))
        .map_or(("No status".to_owned(), theme.dim), |status| {
            (status.name.clone(), theme.color(status.color))
        });
    filled(
        vec![
            Span::raw(" "),
            dim(theme, if expanded { "▾" } else { "▸" }),
            Span::raw(" "),
            Span::styled(name, Style::new().fg(color)),
            dim(theme, format!(" · {count}")),
        ],
        cells,
        fill,
    )
}

fn note_row(theme: &Theme, note: &Note, cells: usize, fill: Style) -> Line<'static> {
    assemble(
        Parts {
            left: vec![
                Span::raw("   "),
                note_glyph(theme, note.icon.as_ref()),
                Span::raw(" "),
            ],
            title: note.title.clone(),
            title_style: Style::new(),
            right: Vec::new(),
        },
        cells,
        fill,
    )
}

/// Draws the visible rows of a list of `len` rows from `offset`.
fn paint(frame: &mut Frame, area: Rect, lines: Vec<Line<'static>>, fg_bg: Style) {
    frame.render_widget(Paragraph::new(lines).style(fg_bg), area);
}

pub fn render_tickets(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let workspace = &app.snapshot.workspace;
    let rows = app.rows();
    if rows.is_empty() {
        let message = if app.filter.trim().is_empty() {
            "No tickets yet · a adds one"
        } else {
            "No match"
        };
        frame.render_widget(
            Paragraph::new(Line::styled(
                format!(" {message}"),
                Style::new().fg(theme.dim),
            )),
            area,
        );
        return;
    }
    let selected = app.selected_id(&rows);
    let at = selected
        .as_ref()
        .and_then(|id| {
            rows.iter()
                .position(|row| row.row_id().as_ref() == Some(id))
        })
        .unwrap_or(0);
    let height = usize::from(area.height);
    let start = keep_visible(&app.tickets_offset, at, rows.len(), height);
    let cells = usize::from(area.width);
    let band = if app.pane() == Pane::Tickets {
        theme.sel_focus
    } else {
        theme.sel
    };
    let column = tree::status_width(rows.iter().filter_map(|row| match row {
        Row::Ticket {
            id,
            show_status: true,
            ..
        } => workspace.ticket(*id).map(|found| {
            found
                .ticket
                .status
                .and_then(|status| workspace.status(status))
        }),
        _ => None,
    }));
    let lines = rows
        .iter()
        .enumerate()
        .skip(start)
        .take(height)
        .map(|(index, row)| {
            let fill = if index == at {
                Style::new().bg(band)
            } else {
                Style::new()
            };
            match row {
                Row::Separator => filled(vec![dim(theme, " ── notes")], cells, fill),
                Row::Lane {
                    status,
                    count,
                    expanded,
                    ..
                } => lane_row(theme, workspace, *status, *count, *expanded, cells, fill),
                Row::Note { id } => workspace.note(*id).map_or_else(Line::default, |(_, note)| {
                    note_row(theme, note, cells, fill)
                }),
                Row::Ticket {
                    id,
                    depth,
                    has_children,
                    expanded,
                    show_status,
                    ..
                } => workspace.ticket(*id).map_or_else(Line::default, |found| {
                    let twisty = match (has_children, expanded) {
                        (false, _) => " ",
                        (true, true) => "▾",
                        (true, false) => "▸",
                    };
                    ticket_row(
                        theme,
                        workspace,
                        found.ticket,
                        depth * 2,
                        twisty,
                        *show_status,
                        Band {
                            cells,
                            fill,
                            column,
                        },
                    )
                }),
            }
        })
        .collect();
    paint(frame, area, lines, Style::new());
}

pub fn render_pins(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let workspace = &app.snapshot.workspace;
    let items = tree::pinned_items(workspace);
    if items.is_empty() {
        frame.render_widget(
            Paragraph::new(Line::styled(
                " No pinned items · p pins one",
                Style::new().fg(theme.dim),
            )),
            area,
        );
        return;
    }
    let at = app.pin_cursor();
    let height = usize::from(area.height);
    let start = keep_visible(&app.pins_offset, at, items.len(), height);
    let cells = usize::from(area.width);
    let band = if app.pane() == Pane::Pinned {
        theme.sel_focus
    } else {
        theme.sel
    };
    let column = tree::status_width(items.iter().map(|(_, item)| match item {
        Pinned::Ticket { status, .. } => *status,
        Pinned::Note(_) => None,
    }));
    let lines = items
        .iter()
        .enumerate()
        .skip(start)
        .take(height)
        .map(|(index, (_, item))| {
            let fill = if index == at {
                Style::new().bg(band)
            } else {
                Style::new()
            };
            match item {
                Pinned::Ticket { ticket, status } => {
                    let mut left = vec![
                        Span::raw(" "),
                        glyph(theme, ticket.kind, ticket.icon.as_ref()),
                        Span::raw(" "),
                    ];
                    if let Some(key) = &ticket.key {
                        left.push(dim(theme, key.clone()));
                        left.push(Span::raw(" "));
                    }
                    let mut right = Vec::new();
                    if status.is_some() {
                        right.push(Span::raw(" "));
                        right.push(status_word(theme, *status, column));
                    }
                    assemble(
                        Parts {
                            left,
                            title: ticket.title.clone(),
                            title_style: Style::new(),
                            right,
                        },
                        cells,
                        fill,
                    )
                }
                Pinned::Note(note) => assemble(
                    Parts {
                        left: vec![
                            Span::raw(" "),
                            note_glyph(theme, note.icon.as_ref()),
                            Span::raw(" "),
                        ],
                        title: note.title.clone(),
                        title_style: Style::new(),
                        right: Vec::new(),
                    },
                    cells,
                    fill,
                ),
            }
        })
        .collect();
    paint(frame, area, lines, Style::new());
}
