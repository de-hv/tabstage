//! The Settings panel: sections on the left, the selected one on the right.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect, Spacing};
use ratatui::style::{Modifier, Style};
use ratatui::symbols::merge::MergeStrategy;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph};
use tabstage_app::DataLocationKind;

use super::list::keep_visible;
use super::popup::render_popup;
use super::text::{filled, fit, pad_left, spans_width, width, wrap};
use crate::app::App;
use crate::keymap::{self, HINT_GAP};
use crate::settings::{
    self, Section, Settings, all_tickets, bound_browser, browser_name, plural, sorted_tags,
};
use crate::theme::{THEMES, Theme};

/// Widest panel, in cells.
const MAX_WIDTH: u16 = 100;
const MAX_HEIGHT: u16 = 22;
const SECTIONS_WIDTH: u16 = 20;
/// Longest data path shown before its middle is cut.
const PATH_CELLS: usize = 64;

/// Keeps both ends of a long path, which carry the meaning.
fn middle_ellipsis(text: &str, max: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max {
        return text.to_owned();
    }
    let keep = max.saturating_sub(1);
    let head = keep.div_ceil(2);
    let tail = keep - head;
    format!(
        "{}…{}",
        chars[..head].iter().collect::<String>(),
        chars[chars.len() - tail..].iter().collect::<String>()
    )
}

fn panel(screen: Rect) -> Rect {
    let width = (screen.width * 96 / 100)
        .clamp(20, MAX_WIDTH)
        .min(screen.width);
    let height = MAX_HEIGHT.min(screen.height);
    Rect::new(
        screen.x + (screen.width - width) / 2,
        screen.y + (screen.height - height) / 2,
        width,
        height,
    )
}

/// What a section is about, above its rows.
fn note_lines(app: &App, section: Section, cells: usize) -> Vec<Line<'static>> {
    let dim = Style::new().fg(app.theme.dim);
    let text = match section {
        Section::Theme => "Colors of this terminal UI.".to_owned(),
        Section::Statuses => "The steps tickets move through, shared by every profile. Their order is the order the < and > keys step through.".to_owned(),
        Section::Tags => "Labels for any ticket or sub-ticket, shared by every profile. Listed alphabetically.".to_owned(),
        Section::Profiles => "Profiles keep personal, work and client tabs apart. Each one opens in the browser you choose here.".to_owned(),
        Section::Import => "Bring in a Tabstage data file, such as a copy from another computer or one from an earlier version: merge it into your data, or open it instead. Files from before version 0.5 (groups, folders and tabs) are converted with suggested roles. The file you choose is never changed by merging.".to_owned(),
        Section::Data => return data_note(app, cells),
    };
    wrap(&text, cells)
        .into_iter()
        .map(|line| Line::styled(line, dim))
        .collect()
}

fn data_note(app: &App, cells: usize) -> Vec<Line<'static>> {
    let snapshot = &app.snapshot;
    let kind = snapshot.data_location.kind;
    let service = match kind {
        DataLocationKind::ICloudDrive => Some("iCloud Drive"),
        DataLocationKind::Dropbox => Some("Dropbox"),
        DataLocationKind::OneDrive => Some("OneDrive"),
        DataLocationKind::GoogleDrive => Some("Google Drive"),
        DataLocationKind::AppData | DataLocationKind::Folder => None,
    };
    let place = match (kind, service) {
        (DataLocationKind::AppData, _) => format!(
            "On this {}",
            if cfg!(target_os = "macos") {
                "Mac"
            } else {
                "computer"
            }
        ),
        (_, Some(service)) => format!("In {service}"),
        _ => "In a folder you chose".to_owned(),
    };
    let detail = if service.is_some() {
        "Cloud folders are no longer supported. Move the file to a local folder."
    } else {
        "A local file. Changes save instantly."
    };
    let dim = Style::new().fg(app.theme.dim);
    let place_style = if service.is_some() {
        Style::new().fg(app.theme.acc)
    } else {
        dim
    };
    let mut lines = vec![Line::styled(fit(&place, cells), place_style)];
    lines.extend(
        wrap(detail, cells)
            .into_iter()
            .map(|line| Line::styled(line, dim)),
    );
    lines.push(Line::styled(
        middle_ellipsis(&snapshot.data_path, PATH_CELLS.min(cells)),
        dim,
    ));
    lines
}

/// A name with its colored dot, as the lists of statuses, tags and profiles
/// show it.
fn dot(theme: &Theme, color: tabstage_core::ProfileColor, text: &str) -> Span<'static> {
    Span::styled(format!("● {text}"), Style::new().fg(theme.color(color)))
}

/// The label and the detail on the right of each row of a section.
fn rows(app: &App, section: Section) -> Vec<(Vec<Span<'static>>, String)> {
    let theme = &app.theme;
    let workspace = &app.snapshot.workspace;
    let tickets = all_tickets(workspace);
    match section {
        Section::Theme => THEMES
            .iter()
            .map(|(_, label, candidate)| {
                let mark = if candidate == theme { "●" } else { " " };
                (
                    vec![
                        Span::styled(mark, Style::new().fg(theme.main)),
                        Span::raw(format!(" {label}")),
                    ],
                    String::new(),
                )
            })
            .collect(),
        Section::Statuses => workspace
            .statuses()
            .iter()
            .map(|status| {
                let used = tickets
                    .iter()
                    .filter(|t| t.status == Some(status.id))
                    .count();
                (
                    vec![dot(theme, status.color, &status.name)],
                    plural(used, "ticket", "tickets"),
                )
            })
            .collect(),
        Section::Tags => sorted_tags(workspace)
            .into_iter()
            .map(|tag| {
                let used = tickets.iter().filter(|t| t.tags.contains(&tag.id)).count();
                (
                    vec![dot(theme, tag.color, &tag.name)],
                    plural(used, "ticket", "tickets"),
                )
            })
            .collect(),
        Section::Profiles => workspace
            .profiles()
            .iter()
            .map(|profile| {
                let snapshot = &app.snapshot;
                let browser = bound_browser(snapshot, profile.id).map_or_else(
                    || "System browser".to_owned(),
                    |id| browser_name(snapshot, &id),
                );
                let mut spans = vec![
                    dot(theme, profile.color, &profile.name),
                    Span::styled(format!(" · {browser}"), Style::new().fg(theme.dim)),
                ];
                let fallback = snapshot
                    .profiles
                    .iter()
                    .find(|view| view.profile == profile.id)
                    .is_some_and(|view| view.is_fallback);
                if fallback {
                    spans.push(Span::styled(
                        " · not installed here",
                        Style::new().fg(theme.acc),
                    ));
                }
                (spans, String::new())
            })
            .collect(),
        Section::Data => vec![
            (
                vec![Span::raw(if cfg!(target_os = "macos") {
                    "Show in Finder"
                } else {
                    "Show in folder"
                })],
                String::new(),
            ),
            (vec![Span::raw("Move to another folder…")], String::new()),
        ],
        Section::Import => vec![(vec![Span::raw("Choose a data file…")], String::new())],
    }
}

fn pane_block(theme: &Theme, title: String, focused: bool) -> Block<'static> {
    let (border, title_color) = if focused {
        (theme.main, theme.main)
    } else {
        (theme.bd, theme.dim)
    };
    Block::bordered()
        .merge_borders(MergeStrategy::Exact)
        .border_style(Style::new().fg(border))
        .title(Span::styled(
            format!(" {title} "),
            Style::new().fg(title_color),
        ))
}

pub fn render(frame: &mut Frame, app: &App) {
    let Some(state) = &app.settings else {
        return;
    };
    if state.overlay {
        if let Some(dialog) = &state.dialog {
            render_popup(frame, app, &dialog.popup);
        }
        return;
    }
    let theme = &app.theme;
    let area = panel(frame.area());
    frame.render_widget(Clear, area);
    frame.render_widget(
        Block::new().style(Style::new().fg(theme.fg).bg(theme.bg)),
        area,
    );
    let [panes, footer] =
        Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(area);
    let [left, right] =
        Layout::horizontal([Constraint::Length(SECTIONS_WIDTH), Constraint::Fill(1)])
            .spacing(Spacing::Overlap(1))
            .areas(panes);

    let sections_block = pane_block(theme, "sections".to_owned(), !state.in_content);
    let content_block = pane_block(
        theme,
        state.section.title().to_lowercase(),
        state.in_content,
    );
    let (sections_inner, content_inner) = (sections_block.inner(left), content_block.inner(right));
    // The focused pane goes last so its border wins on the shared line.
    if state.in_content {
        frame.render_widget(sections_block, left);
        frame.render_widget(content_block, right);
    } else {
        frame.render_widget(content_block, right);
        frame.render_widget(sections_block, left);
    }

    render_sections(frame, app, state, sections_inner);
    render_content(frame, app, state, content_inner);
    render_footer(frame, app, state, footer);

    if state.help {
        render_help(frame, app, state);
    }
    if let Some(dialog) = &state.dialog {
        render_popup(frame, app, &dialog.popup);
    }
}

fn selection(theme: &Theme, focused: bool) -> Style {
    Style::new().bg(if focused { theme.sel_focus } else { theme.sel })
}

fn render_sections(frame: &mut Frame, app: &App, state: &Settings, area: Rect) {
    let theme = &app.theme;
    let lines: Vec<Line> = Section::ALL
        .iter()
        .enumerate()
        .map(|(index, section)| {
            let spans = vec![
                Span::styled(format!(" {} ", index + 1), Style::new().fg(theme.dim)),
                Span::raw(section.title()),
            ];
            let fill = if *section == state.section {
                selection(theme, !state.in_content)
            } else {
                Style::new()
            };
            filled(spans, usize::from(area.width), fill)
        })
        .collect();
    frame.render_widget(Paragraph::new(lines), area);
}

fn render_content(frame: &mut Frame, app: &App, state: &Settings, area: Rect) {
    let theme = &app.theme;
    let cells = usize::from(area.width).saturating_sub(2);
    let mut lines: Vec<Line> = note_lines(app, state.section, cells)
        .into_iter()
        .map(|line| {
            let mut spans = vec![Span::raw(" ")];
            spans.extend(line.spans);
            Line::from(spans).style(line.style)
        })
        .collect();
    lines.push(Line::default());
    let head = lines.len();
    let items = rows(app, state.section);
    if items.is_empty() {
        let empty = if state.section == Section::Tags {
            " No tags yet · a adds one"
        } else {
            " Nothing here"
        };
        lines.push(Line::styled(empty, Style::new().fg(theme.dim)));
        frame.render_widget(Paragraph::new(lines), area);
        return;
    }
    let room = usize::from(area.height).saturating_sub(head).max(1);
    let at = state.at().min(items.len() - 1);
    let start = keep_visible(&state.offset, at, items.len(), room);
    let total = usize::from(area.width);
    for (index, (label, detail)) in items.into_iter().enumerate().skip(start).take(room) {
        let mut spans = vec![Span::raw(" ")];
        spans.extend(label);
        if !detail.is_empty() {
            let gap = total.saturating_sub(spans_width(&spans) + width(&detail) + 1);
            spans.push(Span::raw(" ".repeat(gap)));
            spans.push(Span::styled(
                pad_left(&detail, width(&detail)),
                Style::new().fg(theme.dim),
            ));
        }
        let fill = if index == at {
            selection(theme, state.in_content)
        } else {
            Style::new()
        };
        lines.push(filled(spans, total, fill));
    }
    if state.section == Section::Theme {
        let preview = THEMES
            .get(at)
            .map_or(*theme, |(_, _, candidate)| *candidate);
        lines.push(Line::default());
        for line in super::list::kind_legend(theme, &preview) {
            let mut spans = vec![Span::raw(" ")];
            spans.extend(line.spans);
            lines.push(Line::from(spans));
        }
    }
    frame.render_widget(Paragraph::new(lines), area);
}

fn render_footer(frame: &mut Frame, app: &App, state: &Settings, area: Rect) {
    let theme = &app.theme;
    let room = usize::from(area.width).saturating_sub(2);
    let hints = keymap::fit_hints(settings::footer_for(state.scope()), room);
    let mut spans = vec![Span::raw(" ")];
    for (index, hint) in hints.into_iter().enumerate() {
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
}

fn render_help(frame: &mut Frame, app: &App, state: &Settings) {
    let theme = &app.theme;
    let mut lines: Vec<Line> = Vec::new();
    let mut groups: Vec<&str> = Vec::new();
    for entry in settings::KEYMAP {
        if !groups.contains(&entry.group) {
            groups.push(entry.group);
        }
    }
    let screen = frame.area();
    let popup_width = (screen.width * 94 / 100).clamp(20, 64).min(screen.width);
    let cells = usize::from(popup_width).saturating_sub(4);
    lines.extend(super::list::kind_legend(theme, theme));
    lines.push(Line::default());
    for group in groups {
        lines.push(Line::styled(
            group.to_owned(),
            Style::new().fg(theme.main).add_modifier(Modifier::BOLD),
        ));
        for entry in settings::KEYMAP.iter().filter(|entry| entry.group == group) {
            let keys = entry
                .keys
                .iter()
                .map(|key| keymap::show_key(key))
                .collect::<Vec<_>>()
                .join(" · ");
            let label_cells = cells.saturating_sub(width(&keys) + 1);
            lines.push(Line::from(vec![
                Span::raw(super::text::pad(
                    &fit(entry.label, label_cells),
                    label_cells,
                )),
                Span::raw(" "),
                Span::styled(keys, Style::new().fg(theme.main)),
            ]));
        }
        lines.push(Line::default());
    }
    let height = u16::try_from(lines.len() + 3)
        .unwrap_or(u16::MAX)
        .min(screen.height.saturating_sub(2).max(5))
        .min(screen.height);
    let area = Rect::new(
        screen.x + (screen.width - popup_width) / 2,
        screen.y + (screen.height - height) / 2,
        popup_width,
        height,
    );
    frame.render_widget(Clear, area);
    let block = Block::bordered()
        .border_style(Style::new().fg(theme.main))
        .style(Style::new().fg(theme.fg).bg(theme.bg))
        .title(Span::styled(" settings keys ", Style::new().fg(theme.main)));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let body_height = usize::from(inner.height.saturating_sub(1));
    let start = state
        .help_scroll
        .get()
        .min(lines.len().saturating_sub(body_height));
    state.help_scroll.set(start);
    let visible: Vec<Line> = lines
        .into_iter()
        .skip(start)
        .take(body_height)
        .map(|line| {
            let mut spans = vec![Span::raw(" ")];
            spans.extend(line.spans);
            Line::from(spans)
        })
        .collect();
    frame.render_widget(
        Paragraph::new(visible),
        Rect::new(
            inner.x,
            inner.y,
            inner.width,
            inner.height.saturating_sub(1),
        ),
    );
    frame.render_widget(
        Paragraph::new(Span::styled(
            " ? or Esc closes · j/k scrolls",
            Style::new().fg(theme.dim),
        )),
        Rect::new(inner.x, inner.bottom().saturating_sub(1), inner.width, 1),
    );
}
