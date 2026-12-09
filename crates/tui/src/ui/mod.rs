//! Rendering: header, panes, footer and the popups.

pub mod detail;
pub mod footer;
pub mod form;
pub mod header;
mod help;
pub mod list;
pub mod palette;
mod panes;
pub mod popup;
pub mod settings;
mod text;

use ratatui::Frame;
use ratatui::style::{Color, Style};
use ratatui::widgets::Block;

use crate::app::App;
use crate::popup::Popup;
use crate::theme::Theme;

/// Share of the background that stays over the dimmed screen, like the 82%
/// backdrop of the desktop UI.
const BACKDROP_PERCENT: u16 = 82;

fn mix(color: Color, backdrop: Color) -> Color {
    match (color, backdrop) {
        (Color::Rgb(r, g, b), Color::Rgb(br, bg, bb)) => {
            let blend = |from: u8, to: u8| {
                ((u16::from(to) * BACKDROP_PERCENT + u16::from(from) * (100 - BACKDROP_PERCENT))
                    / 100) as u8
            };
            Color::Rgb(blend(r, br), blend(g, bg), blend(b, bb))
        }
        _ => color,
    }
}

/// Fades what is already drawn toward the background, so a large overlay
/// reads as the only thing to act on.
fn dim_screen(frame: &mut Frame, theme: &Theme) {
    let area = frame.area();
    let buffer = frame.buffer_mut();
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            let Some(cell) = buffer.cell_mut((x, y)) else {
                continue;
            };
            cell.set_fg(mix(cell.fg, theme.bg));
            cell.set_bg(mix(cell.bg, theme.bg));
        }
    }
}

/// Whether what is open covers the screen enough to dim it.
fn wants_backdrop(app: &App) -> bool {
    let asking =
        |popup: Option<&Popup>| matches!(popup, Some(Popup::Palette(_) | Popup::Confirm(_)));
    app.help_open
        || app.settings.as_ref().is_some_and(|settings| {
            !settings.overlay || asking(settings.dialog.as_ref().map(|dialog| &dialog.popup))
        })
        || asking(app.popup.as_ref())
}

/// Draws the whole screen.
pub fn render(frame: &mut Frame, app: &App) {
    let theme = &app.theme;
    frame.render_widget(
        Block::new().style(Style::new().fg(theme.fg).bg(theme.bg)),
        frame.area(),
    );
    let areas = app.areas();
    header::render(frame, areas.header, app);
    panes::render(frame, app);
    footer::render(frame, areas.footer, app);
    if wants_backdrop(app) {
        dim_screen(frame, theme);
    }
    if app.help_open {
        help::render(frame, app);
    }
    if app.settings.is_some() {
        settings::render(frame, app);
    }
    popup::render(frame, app);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_backdrop_pulls_a_color_toward_the_background() {
        let faded = mix(Color::Rgb(200, 100, 0), Color::Rgb(0, 0, 0));
        assert_eq!(faded, Color::Rgb(36, 18, 0));
        assert_eq!(mix(Color::Reset, Color::Rgb(0, 0, 0)), Color::Reset);
    }

    #[test]
    fn a_status_column_fits_the_longest_name_shown_up_to_the_cap() {
        use tabstage_core::{ProfileColor, Status, StatusId};
        let status = |name: &str| Status {
            id: StatusId::new(),
            name: name.to_owned(),
            color: ProfileColor::default(),
        };
        let short = status("Dev");
        let long = status("A very long status name");
        assert_eq!(crate::tree::status_width([Some(&short), None]), 3);
        assert_eq!(crate::tree::status_width([Some(&short), Some(&long)]), 14);
        assert_eq!(crate::tree::status_width([None]), 0);
    }
}
