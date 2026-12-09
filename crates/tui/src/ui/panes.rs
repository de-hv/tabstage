use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect, Spacing};
use ratatui::style::Style;
use ratatui::symbols::merge::MergeStrategy;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};
use tabstage_core::Ticket;

use crate::app::{App, Pane};

fn count(tickets: &[Ticket]) -> usize {
    tickets
        .iter()
        .map(|ticket| 1 + count(&ticket.children))
        .sum()
}

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let profile = app.snapshot.workspace.profiles().get(app.profile);
    let tickets_title = profile.map_or_else(
        || "tickets".to_owned(),
        |profile| format!("{} · {}", profile.name, count(&profile.tickets)),
    );
    let total = profile.map_or(0, |profile| count(&profile.tickets));
    let tickets_empty = if total == 0 {
        "No tickets yet · a adds one".to_owned()
    } else {
        format!("{total} tickets")
    };
    let panes = [
        (Pane::Pinned, "[1] pinned".to_owned(), "No pinned items"),
        (
            Pane::Tickets,
            format!("[2] {tickets_title}"),
            tickets_empty.as_str(),
        ),
        (Pane::Detail, "[3] detail".to_owned(), "Nothing selected"),
    ];
    let areas: [Rect; 3] = Layout::horizontal([
        Constraint::Percentage(25),
        Constraint::Fill(1),
        Constraint::Percentage(35),
    ])
    .spacing(Spacing::Overlap(1))
    .areas(area);

    // The focused pane goes last so its border wins on the shared lines.
    let order = panes
        .iter()
        .zip(areas)
        .filter(|((pane, ..), _)| *pane != app.focus);
    let focused = panes
        .iter()
        .zip(areas)
        .filter(|((pane, ..), _)| *pane == app.focus);
    for ((pane, title, empty), area) in order.chain(focused) {
        let is_focused = *pane == app.focus;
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
        let inner = block.inner(area);
        frame.render_widget(block, area);
        frame.render_widget(
            Paragraph::new(Line::styled(
                format!(" {empty}"),
                Style::new().fg(app.theme.dim),
            )),
            inner,
        );
    }
}
