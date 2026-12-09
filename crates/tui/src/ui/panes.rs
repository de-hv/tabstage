use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::symbols::merge::MergeStrategy;
use ratatui::text::Span;
use ratatui::widgets::Block;

use super::{detail, list};
use crate::app::{App, Current, Pane};
use crate::layout::inner;
use crate::tree::count_all;

/// The key of the ticket on screen, else "detail".
fn detail_title(app: &App) -> String {
    match app.current() {
        Some(Current::Ticket(found)) => found
            .ticket
            .key
            .clone()
            .unwrap_or_else(|| "detail".to_owned()),
        _ => "detail".to_owned(),
    }
}

fn tickets_title(app: &App) -> String {
    app.profile_ref().map_or_else(
        || "tickets".to_owned(),
        |profile| format!("{} · {}", profile.name, count_all(&profile.tickets)),
    )
}

pub fn render(frame: &mut Frame, app: &App) {
    let areas = app.areas();
    let panes = [
        (Pane::Profiles, areas.profiles, "[1] profiles".to_owned()),
        (
            Pane::Tickets,
            areas.tickets,
            format!("[2] {}", tickets_title(app)),
        ),
        (
            Pane::Detail,
            areas.detail,
            format!("[3] {}", detail_title(app)),
        ),
    ];
    // The focused pane goes last so its border wins on the shared lines.
    let (rest, focused): (Vec<_>, Vec<_>) = panes
        .into_iter()
        .filter_map(|(pane, area, title)| area.map(|area| (pane, area, title)))
        .partition(|(pane, ..)| *pane != app.pane());
    for (pane, area, title) in rest.into_iter().chain(focused) {
        let is_focused = pane == app.pane();
        let (border, title_color) = if is_focused {
            (app.theme.main, app.theme.main)
        } else {
            (app.theme.bd, app.theme.dim)
        };
        let block = Block::bordered()
            .merge_borders(MergeStrategy::Exact)
            .border_style(Style::new().fg(border))
            .title(Span::styled(
                format!(" {title} "),
                Style::new().fg(title_color),
            ));
        frame.render_widget(block, area);
        let content: Rect = inner(area);
        match pane {
            Pane::Profiles => list::render_profiles(frame, content, app),
            Pane::Tickets => list::render_tickets(frame, content, app),
            Pane::Detail => detail::render(frame, content, app),
        }
    }
}
