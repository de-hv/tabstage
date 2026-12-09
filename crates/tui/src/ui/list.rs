//! The tickets pane (lanes, nested tickets, notes) and the profiles pane.

use std::cell::Cell;

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use tabstage_core::{Icon, Note, Status, Ticket, TicketKind, Workspace};

use super::text::{filled, fit, pad, pad_left, spans_width, width};
use crate::app::{App, Pane};
use crate::theme::{KINDS, Theme, holds};
use crate::tree::{self, Row};

/// The glyph of a kind in its color, or the custom icon when the item has
/// one (icons from the desktop icon set have no terminal form and fall back
/// to the glyph of their kind).
pub fn glyph(theme: &Theme, kind: TicketKind, icon: Option<&Icon>) -> Span<'static> {
    if let Some(Icon::Emoji(text) | Icon::Text(text)) = icon {
        return Span::raw(text.clone());
    }
    let style = theme.kind_style(kind);
    Span::styled(style.glyph, Style::new().fg(style.color))
}

/// The legend of the ticket kinds, glyphs in the colors of `preview`.
pub fn kind_legend(theme: &Theme, preview: &Theme) -> Vec<Line<'static>> {
    let mut lines = vec![Line::styled(
        "Ticket types",
        Style::new().fg(theme.main).add_modifier(Modifier::BOLD),
    )];
    for kind in KINDS {
        let style = preview.kind_style(kind);
        lines.push(Line::from(vec![
            Span::styled(style.glyph, Style::new().fg(style.color)),
            Span::styled(
                format!(" {:<6}", kind.to_string()),
                Style::new().fg(style.color),
            ),
            Span::styled(
                format!(" holds {}", holds(kind)),
                Style::new().fg(theme.dim),
            ),
        ]));
    }
    lines.push(Line::from(vec![
        Span::styled("T", Style::new().fg(theme.main)),
        Span::styled(" changes the type", Style::new().fg(theme.dim)),
    ]));
    lines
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
    /// `#name` of each tag, in its color, shown after the title.
    tags: Vec<(String, Style)>,
    right: Vec<Span<'static>>,
}

/// Title chars kept before the `+N` of hidden tags gives up its room.
const MIN_TITLE: usize = 8;

/// The title and its tags in `room` cells. Tags go first when it is tight,
/// from the last one, leaving `+N`; then the title is cut with `…`, down to
/// `MIN_TITLE` chars before `+N` goes too.
pub fn title_with_tags(
    theme: &Theme,
    title: &str,
    title_style: Style,
    tags: &[(String, Style)],
    room: usize,
) -> Vec<Span<'static>> {
    let title_cells = width(title);
    let more = |shown: usize| format!(" +{}", tags.len() - shown);
    let tags_cells = |shown: usize| {
        let own: usize = tags[..shown].iter().map(|(name, _)| 1 + width(name)).sum();
        own + if shown < tags.len() {
            width(&more(shown))
        } else {
            0
        }
    };
    let fits = (0..=tags.len())
        .rev()
        .find(|shown| title_cells + tags_cells(*shown) <= room);
    let (shown, show_more, title_room) = match fits {
        Some(shown) => (shown, shown < tags.len(), title_cells),
        None => {
            let left = room.saturating_sub(tags_cells(0));
            if !tags.is_empty() && left >= MIN_TITLE.min(title_cells) {
                (0, true, left)
            } else {
                (0, false, room)
            }
        }
    };
    let mut spans = vec![Span::styled(fit(title, title_room), title_style)];
    for (name, style) in &tags[..shown] {
        spans.push(Span::raw(" "));
        spans.push(Span::styled(name.clone(), *style));
    }
    if show_more {
        spans.push(dim(theme, more(shown)));
    }
    let used = spans_width(&spans);
    spans.push(Span::raw(" ".repeat(room.saturating_sub(used))));
    spans
}

fn assemble(theme: &Theme, parts: Parts, cells: usize, fill: Style) -> Line<'static> {
    let fixed = spans_width(&parts.left) + spans_width(&parts.right) + 1;
    let room = cells.saturating_sub(fixed);
    let mut spans = parts.left;
    spans.extend(title_with_tags(
        theme,
        &parts.title,
        parts.title_style,
        &parts.tags,
        room,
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

fn count_text(workspace: &Workspace, ticket: &Ticket) -> Option<String> {
    (!ticket.children.is_empty()).then(|| {
        format!(
            "{}/{}",
            tree::done_count(workspace, ticket),
            ticket.children.len()
        )
    })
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
    if let Some(count) = count_text(workspace, ticket) {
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
    let tags = ticket
        .tags
        .iter()
        .filter_map(|tag| workspace.tag(*tag))
        .map(|tag| {
            (
                format!("#{}", tag.name),
                Style::new().fg(theme.color(tag.color)),
            )
        })
        .collect();
    assemble(
        theme,
        Parts {
            left,
            title: ticket.title.clone(),
            title_style: Style::new(),
            tags,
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
        theme,
        Parts {
            left: vec![
                Span::raw("   "),
                note_glyph(theme, note.icon.as_ref()),
                Span::raw(" "),
            ],
            title: note.title.clone(),
            title_style: Style::new(),
            tags: Vec::new(),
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

pub fn render_profiles(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let profiles = app.snapshot.workspace.profiles();
    let height = usize::from(area.height);
    let start = keep_visible(&app.profiles_offset, app.profile, profiles.len(), height);
    let cells = usize::from(area.width);
    let band = if app.pane() == Pane::Profiles {
        theme.sel_focus
    } else {
        theme.sel
    };
    let lines = profiles
        .iter()
        .enumerate()
        .skip(start)
        .take(height)
        .map(|(index, profile)| {
            let fill = if index == app.profile {
                Style::new().bg(band)
            } else {
                Style::new()
            };
            let count = tree::count_all(&profile.tickets).to_string();
            let left = vec![
                Span::raw(" "),
                Span::styled("●", Style::new().fg(theme.color(profile.color))),
                Span::raw(" "),
            ];
            let room = cells.saturating_sub(spans_width(&left) + width(&count) + 2);
            let mut spans = left;
            spans.push(Span::raw(pad(&fit(&profile.name, room), room)));
            spans.push(Span::raw(" "));
            spans.push(dim(theme, count));
            filled(spans, cells, fill)
        })
        .collect();
    paint(frame, area, lines, Style::new());
}
