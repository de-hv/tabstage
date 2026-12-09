//! Where the panes go for a terminal size: 3 panes from 100 columns, 2 from 80, else 1.

use ratatui::layout::{Constraint, Layout, Rect, Spacing};

use crate::app::Pane;

/// Columns from which the profiles column is shown.
pub const THREE_PANES: u16 = 100;
/// Columns from which the detail sits beside the tickets.
pub const TWO_PANES: u16 = 80;
/// Cells of the profiles column, borders included.
pub const PROFILES_WIDTH: u16 = 22;

/// Whether the profiles column is shown beside the tickets.
pub const fn profiles_shown(columns: u16) -> bool {
    columns >= THREE_PANES
}

/// Whether one pane fills the window.
pub const fn is_narrow(columns: u16) -> bool {
    columns < TWO_PANES
}

/// Every area of the screen; a pane that is not shown has none.
#[derive(Debug, Clone, Copy)]
pub struct Areas {
    pub header: Rect,
    pub footer: Rect,
    pub profiles: Option<Rect>,
    pub tickets: Option<Rect>,
    pub detail: Option<Rect>,
}

impl Areas {
    pub fn compute(area: Rect, focus: Pane) -> Self {
        let [header, body, footer] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
        ])
        .areas(area);
        let mut areas = Self {
            header,
            footer,
            profiles: None,
            tickets: None,
            detail: None,
        };
        if is_narrow(area.width) {
            match focus {
                Pane::Profiles => areas.profiles = Some(body),
                Pane::Detail => areas.detail = Some(body),
                Pane::Tickets => areas.tickets = Some(body),
            }
        } else if profiles_shown(area.width) {
            let [profiles, tickets, detail] = Layout::horizontal([
                Constraint::Length(PROFILES_WIDTH),
                Constraint::Fill(1),
                Constraint::Percentage(35),
            ])
            .spacing(Spacing::Overlap(1))
            .areas(body);
            areas.profiles = Some(profiles);
            areas.tickets = Some(tickets);
            areas.detail = Some(detail);
        } else {
            let [tickets, detail] =
                Layout::horizontal([Constraint::Fill(1), Constraint::Percentage(40)])
                    .spacing(Spacing::Overlap(1))
                    .areas(body);
            areas.tickets = Some(tickets);
            areas.detail = Some(detail);
        }
        areas
    }
}

/// The area inside a pane's border.
pub fn inner(area: Rect) -> Rect {
    Rect::new(
        area.x + 1,
        area.y + 1,
        area.width.saturating_sub(2),
        area.height.saturating_sub(2),
    )
}
