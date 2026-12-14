//! Colors for each theme, and a palette of line colors that reads on both a
//! dark terminal and white paper.

use plotters::style::RGBColor;

use super::Theme;

pub(super) struct Colors {
    /// `None` leaves the background transparent.
    pub(super) background: Option<RGBColor>,
    pub(super) text: RGBColor,
    pub(super) grid: RGBColor,
    pub(super) axis: RGBColor,
}

pub(super) fn colors(theme: Theme) -> Colors {
    match theme {
        Theme::Dark => Colors {
            background: None,
            text: RGBColor(0xd0, 0xd0, 0xd0),
            grid: RGBColor(0x3a, 0x3a, 0x3a),
            axis: RGBColor(0x80, 0x80, 0x80),
        },
        Theme::Light => Colors {
            background: Some(RGBColor(0xff, 0xff, 0xff)),
            text: RGBColor(0x33, 0x33, 0x33),
            grid: RGBColor(0xe6, 0xe6, 0xe6),
            axis: RGBColor(0x88, 0x88, 0x88),
        },
    }
}

/// Tableau 10, with the yellow and gray darkened to show on white.
const PALETTE: [RGBColor; 10] = [
    RGBColor(0x4e, 0x79, 0xa7),
    RGBColor(0xf2, 0x8e, 0x2b),
    RGBColor(0xe1, 0x57, 0x59),
    RGBColor(0x76, 0xb7, 0xb2),
    RGBColor(0x59, 0xa1, 0x4f),
    RGBColor(0xd4, 0xa9, 0x1b),
    RGBColor(0xb0, 0x7a, 0xa1),
    RGBColor(0xff, 0x9d, 0xa7),
    RGBColor(0x9c, 0x75, 0x5f),
    RGBColor(0x9d, 0x95, 0x90),
];

pub(super) fn line_color(index: usize) -> RGBColor {
    PALETTE[index % PALETTE.len()]
}
