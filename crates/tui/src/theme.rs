//! The three themes, with the exact values of `ui/src/styles/theme.css`.

use ratatui::style::Color;
use tabstage_core::ProfileColor;

/// Colors of one theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    pub bg: Color,
    pub fg: Color,
    pub dim: Color,
    pub main: Color,
    pub acc: Color,
    pub bd: Color,
    pub sel: Color,
    pub sel_focus: Color,
    /// red, orange, yellow, green, cyan, blue, violet, pink.
    named: [Color; 8],
}

const fn rgb(hex: u32) -> Color {
    Color::Rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// Named color each of the 20 palette indexes maps to (see `--profile-n`).
#[expect(dead_code, reason = "phase 1 colors statuses and tags")]
const PALETTE_TO_NAMED: [usize; 20] = [7, 0, 0, 1, 1, 2, 2, 3, 3, 3, 4, 4, 5, 5, 5, 6, 6, 6, 7, 7];

#[expect(dead_code, reason = "phase 1 draws bug glyphs")]
const NAMED_ORANGE: usize = 1;
#[expect(dead_code, reason = "phase 1 draws spike glyphs")]
const NAMED_VIOLET: usize = 6;

impl Theme {
    pub const PHOSPHOR: Self = Self {
        bg: rgb(0x0e1110),
        fg: rgb(0xd7dcd8),
        dim: rgb(0x959f99),
        main: rgb(0x7fd69a),
        acc: rgb(0xf2b45a),
        bd: rgb(0x2c3530),
        sel: rgb(0x19201c),
        sel_focus: rgb(0x22392b),
        named: [
            rgb(0xf28b82),
            rgb(0xf2a65a),
            rgb(0xe5d36a),
            rgb(0x7fd69a),
            rgb(0x6fd3d0),
            rgb(0x7db4f2),
            rgb(0xb79cf2),
            rgb(0xf29cc8),
        ],
    };

    pub const TOKYO: Self = Self {
        bg: rgb(0x16161e),
        fg: rgb(0xc0caf5),
        dim: rgb(0x939cc8),
        main: rgb(0x7aa2f7),
        acc: rgb(0xbb9af7),
        bd: rgb(0x2a2e42),
        sel: rgb(0x1e2030),
        sel_focus: rgb(0x283457),
        named: [
            rgb(0xf7768e),
            rgb(0xff9e64),
            rgb(0xe0af68),
            rgb(0x9ece6a),
            rgb(0x7dcfff),
            rgb(0x7aa2f7),
            rgb(0xbb9af7),
            rgb(0xff8fd0),
        ],
    };

    pub const PAPER: Self = Self {
        bg: rgb(0xf4f1ea),
        fg: rgb(0x2a2a2a),
        dim: rgb(0x6a6558),
        main: rgb(0x2b4c7e),
        acc: rgb(0xa4471f),
        bd: rgb(0xcfc8b8),
        sel: rgb(0xeae5d9),
        sel_focus: rgb(0xdce3ee),
        named: [
            rgb(0xa82019),
            rgb(0x97490a),
            rgb(0x6e5800),
            rgb(0x25602b),
            rgb(0x0a6068),
            rgb(0x2b4c7e),
            rgb(0x63399a),
            rgb(0x9a2a66),
        ],
    };

    /// The theme called `name` (`phosphor`, `tokyo` or `paper`).
    pub fn by_name(name: &str) -> Option<Self> {
        match name {
            "phosphor" => Some(Self::PHOSPHOR),
            "tokyo" => Some(Self::TOKYO),
            "paper" => Some(Self::PAPER),
            _ => None,
        }
    }

    #[expect(dead_code, reason = "phase 1 colors statuses and tags")]
    /// Color of a profile, status or tag; custom colors are used as they are.
    pub fn color(&self, color: ProfileColor) -> Color {
        match color {
            ProfileColor::Palette(index) => {
                let named = PALETTE_TO_NAMED
                    .get(usize::from(index))
                    .copied()
                    .unwrap_or(0);
                self.named[named]
            }
            ProfileColor::Custom([r, g, b]) => Color::Rgb(r, g, b),
        }
    }

    #[expect(dead_code, reason = "phase 1 draws bug glyphs")]
    /// `--st-test`: bugs.
    pub fn test(&self) -> Color {
        self.named[NAMED_ORANGE]
    }

    #[expect(dead_code, reason = "phase 1 draws spike glyphs")]
    /// `--st-review`: spikes.
    pub fn review(&self) -> Color {
        self.named[NAMED_VIOLET]
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::PHOSPHOR
    }
}
