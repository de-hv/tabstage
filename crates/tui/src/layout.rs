//! Where the panes go for a terminal size, as `useColumns` and `Workbench`
//! decide in the React app: 3 panes from 100 columns, 2 from 80, else 1.

use ratatui::layout::{Constraint, Layout, Rect, Spacing};

use crate::app::Pane;

/// Columns from which the pinned pane is shown by default.
pub const THREE_PANES: u16 = 100;
/// Columns from which the detail sits beside the tickets.
pub const TWO_PANES: u16 = 80;

/// Whether the pinned pane is shown: by default from 100 columns, and the
/// user's toggle swaps it; below 80 it never is.
pub const fn pins_shown(columns: u16, toggled: bool) -> bool {
    if columns >= THREE_PANES {
        !toggled
    } else {
        columns >= TWO_PANES && toggled
    }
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
    pub pins: Option<Rect>,
    pub tickets: Option<Rect>,
    pub detail: Option<Rect>,
}

impl Areas {
    pub fn compute(area: Rect, pins: bool, focus: Pane) -> Self {
        let [header, body, footer] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
        ])
        .areas(area);
        let mut areas = Self {
            header,
            footer,
            pins: None,
            tickets: None,
            detail: None,
        };
        if is_narrow(area.width) {
            if focus == Pane::Detail {
                areas.detail = Some(body);
            } else {
                areas.tickets = Some(body);
            }
        } else if pins {
            let [pinned, tickets, detail] = Layout::horizontal([
                Constraint::Percentage(25),
                Constraint::Fill(1),
                Constraint::Percentage(35),
            ])
            .spacing(Spacing::Overlap(1))
            .areas(body);
            areas.pins = Some(pinned);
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
