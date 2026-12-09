//! The detail pane: fields, sub-tickets and the note of the selected item.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use tabstage_core::{Note, Profile, Target, Ticket};

use super::list::{glyph, note_glyph, status_word};
use super::text::{fit, pad, spans_width, width, wrap};
use crate::app::{App, Current};
use crate::theme::Theme;
use crate::tree;

/// Width of the field labels (`opens in` plus a gap).
const LABEL: usize = 10;
/// Cells of the sub-tickets progress bar.
const BAR: usize = 10;

/// A line of the detail and the item a click on it goes to.
pub struct DetailLine {
    pub line: Line<'static>,
    pub target: Option<Target>,
    /// The action a click on the line runs.
    pub action: Option<&'static str>,
}

fn plain(line: Line<'static>) -> DetailLine {
    DetailLine {
        line,
        target: None,
        action: None,
    }
}

fn clickable(line: Line<'static>, action: &'static str) -> DetailLine {
    DetailLine {
        action: Some(action),
        ..plain(line)
    }
}

fn dim(theme: &Theme, text: impl Into<String>) -> Span<'static> {
    Span::styled(text.into(), Style::new().fg(theme.dim))
}

/// `── label` on the left and `e edit` on the right.
fn rule(theme: &Theme, label: &str, hint: bool, cells: usize) -> Line<'static> {
    let left = format!("── {label}");
    if !hint {
        return Line::from(dim(theme, left));
    }
    let gap = cells.saturating_sub(left.chars().count() + "e edit".len());
    Line::from(vec![
        dim(theme, left),
        Span::raw(" ".repeat(gap)),
        Span::styled("e", Style::new().fg(theme.main)),
        dim(theme, " edit"),
    ])
}

/// The text of a note in plain form: headings, lists and code are marked up
/// lightly until the Markdown view arrives.
fn note_lines(theme: &Theme, text: &str, cells: usize) -> Vec<Line<'static>> {
    let mut in_code = false;
    let mut out = Vec::new();
    for source in text.lines() {
        let trimmed = source.trim_start();
        if trimmed.starts_with("```") {
            in_code = !in_code;
            out.push(Line::from(dim(theme, fit(source, cells))));
            continue;
        }
        let style = if in_code {
            Style::new().fg(theme.dim)
        } else if trimmed.starts_with('#') {
            Style::new().fg(theme.main).add_modifier(Modifier::BOLD)
        } else {
            Style::new()
        };
        let shown = if in_code || trimmed.starts_with('#') {
            source.to_owned()
        } else {
            bullet(source)
        };
        out.extend(
            wrap(&shown, cells)
                .into_iter()
                .map(|line| Line::styled(line, style)),
        );
    }
    out
}

fn bullet(line: &str) -> String {
    let indent = &line[..line.len() - line.trim_start().len()];
    let rest = line.trim_start();
    for (marker, mark) in [
        ("- [ ] ", "☐ "),
        ("- [x] ", "☑ "),
        ("- [X] ", "☑ "),
        ("- ", "• "),
        ("* ", "• "),
    ] {
        if let Some(text) = rest.strip_prefix(marker) {
            return format!("{indent}{mark}{text}");
        }
    }
    line.to_owned()
}

fn field(theme: &Theme, label: &str, mut value: Vec<Span<'static>>) -> Line<'static> {
    let mut spans = vec![dim(theme, pad(label, LABEL))];
    spans.append(&mut value);
    Line::from(spans)
}

fn none(theme: &Theme) -> Vec<Span<'static>> {
    vec![dim(theme, "none")]
}

fn note_section(theme: &Theme, text: Option<&str>, cells: usize, out: &mut Vec<DetailLine>) {
    out.push(plain(rule(theme, "note", true, cells)));
    match text.filter(|text| !text.trim().is_empty()) {
        Some(text) => out.extend(note_lines(theme, text, cells).into_iter().map(plain)),
        None => out.push(plain(Line::from(dim(theme, "No note · e writes one")))),
    }
}

fn ticket_lines(
    app: &App,
    ticket: &Ticket,
    parent: Option<&Ticket>,
    profile: &Profile,
    cells: usize,
) -> Vec<DetailLine> {
    let theme = &app.theme;
    let workspace = &app.snapshot.workspace;
    let mut out = vec![plain(Line::styled(
        fit(&ticket.title, cells),
        Style::new().add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
    ))];

    let mut meta = vec![
        glyph(theme, ticket.kind, None),
        Span::raw(format!(" {}", ticket.kind)),
    ];
    if let Some(key) = &ticket.key {
        meta.push(Span::raw(format!(" · {key}")));
    }
    meta.push(Span::raw(" · in "));
    match parent {
        Some(parent) => meta.push(Span::styled(
            parent.key.clone().unwrap_or_else(|| parent.title.clone()),
            Style::new().fg(theme.main),
        )),
        None => meta.push(Span::raw(profile.name.clone())),
    }
    out.push(DetailLine {
        line: Line::from(meta),
        target: parent.map(|parent| Target::Ticket(parent.id)),
        action: None,
    });
    out.push(plain(Line::default()));

    let status = ticket.status.and_then(|status| workspace.status(status));
    out.push(clickable(
        field(
            theme,
            "status",
            status.map_or_else(
                || none(theme),
                |status| {
                    vec![Span::styled(
                        status.name.clone(),
                        Style::new().fg(theme.color(status.color)),
                    )]
                },
            ),
        ),
        "status",
    ));

    let tags: Vec<Span> = ticket
        .tags
        .iter()
        .filter_map(|tag| workspace.tag(*tag))
        .flat_map(|tag| {
            [
                Span::styled(
                    format!("#{}", tag.name),
                    Style::new().fg(theme.color(tag.color)),
                ),
                Span::raw(" "),
            ]
        })
        .collect();
    out.push(clickable(
        field(
            theme,
            "tags",
            if tags.is_empty() { none(theme) } else { tags },
        ),
        "tags",
    ));

    out.push(clickable(
        field(
            theme,
            "link",
            ticket.url.as_ref().map_or_else(
                || none(theme),
                |url| {
                    vec![Span::styled(
                        fit(url.as_str(), cells.saturating_sub(LABEL)),
                        Style::new().fg(theme.main),
                    )]
                },
            ),
        ),
        "open",
    ));

    let view = app
        .snapshot
        .profiles
        .iter()
        .find(|view| view.profile == profile.id);
    let browser = view
        .and_then(|view| view.browser.as_ref())
        .and_then(|id| {
            app.snapshot
                .browsers
                .iter()
                .find(|browser| &browser.id == id)
        })
        .map_or("no browser", |browser| browser.name.as_str());
    let opens_in = format!("{browser} · {}", profile.name);
    let not_chosen = " · not chosen";
    let room = cells.saturating_sub(LABEL);
    let mut opens = vec![Span::raw(fit(&opens_in, room))];
    if view.is_none_or(|view| !view.is_bound || view.is_fallback)
        && width(&opens_in) + width(not_chosen) <= room
    {
        opens.push(Span::styled(not_chosen, Style::new().fg(theme.acc)));
    }
    out.push(plain(field(theme, "opens in", opens)));

    if !ticket.kind.allowed_children().is_empty() {
        out.push(plain(Line::default()));
        let total = ticket.children.len();
        let mut header = String::from("── sub-tickets");
        if total > 0 {
            let done = tree::done_count(workspace, ticket);
            let filled = (done as f64 / total as f64 * BAR as f64).round() as usize;
            header = format!(
                "{header} {done}/{total} {}{}",
                "▰".repeat(filled),
                "▱".repeat(BAR - filled)
            );
        }
        out.push(plain(Line::from(dim(theme, header))));
        if total == 0 {
            out.push(plain(Line::from(dim(theme, "No sub-tickets · A adds one"))));
        }
        let column = tree::status_width(workspace);
        for child in &ticket.children {
            let mut left = vec![
                glyph(theme, child.kind, child.icon.as_ref()),
                Span::raw(" "),
            ];
            if let Some(key) = &child.key {
                left.push(dim(theme, key.clone()));
                left.push(Span::raw(" "));
            }
            let right_cells = if column > 0 { column + 1 } else { 0 };
            let room = cells.saturating_sub(spans_width(&left) + right_cells);
            let mut spans = left;
            spans.push(Span::raw(pad(&fit(&child.title, room), room)));
            if column > 0 {
                spans.push(Span::raw(" "));
                spans.push(status_word(
                    theme,
                    child.status.and_then(|status| workspace.status(status)),
                    column,
                ));
            }
            out.push(DetailLine {
                line: Line::from(spans),
                target: Some(Target::Ticket(child.id)),
                action: None,
            });
        }
    }

    out.push(plain(Line::default()));
    note_section(theme, ticket.note.as_deref(), cells, &mut out);

    let mentions = tree::mentions_of(workspace, ticket.key.as_deref());
    if !mentions.is_empty() {
        out.push(plain(Line::default()));
        out.push(plain(rule(theme, "mentioned in", false, cells)));
        for note in mentions {
            out.push(mention_line(theme, note, cells));
        }
    }
    out
}

fn mention_line(theme: &Theme, note: &Note, cells: usize) -> DetailLine {
    DetailLine {
        line: Line::from(vec![
            note_glyph(theme, note.icon.as_ref()),
            Span::raw(format!(" {}", fit(&note.title, cells.saturating_sub(2)))),
        ]),
        target: Some(Target::Note(note.id)),
        action: None,
    }
}

fn note_view_lines(app: &App, note: &Note, profile: &Profile, cells: usize) -> Vec<DetailLine> {
    let theme = &app.theme;
    let mut out = vec![
        plain(Line::styled(
            fit(&note.title, cells),
            Style::new().add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
        )),
        plain(Line::from(format!("≡ note · {}", profile.name))),
        plain(Line::default()),
    ];
    note_section(theme, note.body.as_deref(), cells, &mut out);
    out
}

/// Every line of the detail for the current item, wrapped to `cells`.
pub fn lines(app: &App, cells: usize) -> Vec<DetailLine> {
    match app.current() {
        Some(Current::Ticket(found)) => {
            ticket_lines(app, found.ticket, found.parent, found.profile, cells)
        }
        Some(Current::Note { note, profile }) => note_view_lines(app, note, profile, cells),
        None => Vec::new(),
    }
}

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let theme = &app.theme;
    let cells = usize::from(area.width).saturating_sub(2);
    let all = lines(app, cells);
    if all.is_empty() {
        frame.render_widget(
            Paragraph::new(Line::styled(
                " Nothing selected",
                Style::new().fg(theme.dim),
            )),
            area,
        );
        return;
    }
    let height = usize::from(area.height);
    let max = all.len().saturating_sub(height);
    let start = app.detail_scroll.get().min(max);
    app.detail_scroll.set(start);
    let visible: Vec<Line> = all
        .into_iter()
        .skip(start)
        .take(height)
        .map(|row| {
            let mut spans = vec![Span::raw(" ")];
            spans.extend(row.line.spans);
            Line::from(spans).style(row.line.style)
        })
        .collect();
    frame.render_widget(Paragraph::new(visible), area);
}
