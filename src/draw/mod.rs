//! Drawing the charts share: the style to draw in, its themes and palettes,
//! axes, bars, the title, the legend, the layout of charts on an x–y plane,
//! the warnings drawn under a chart, and the rules every drawn chart keeps.
//!
//! Each chart draws in two steps. Its layout places everything: the plot
//! areas and their scales, and each text, fitted to the room it has, such
//! as by shortening it with `…`. Painting then turns the layout into a
//! scene of shapes, which `kit::scene` writes as SVG or draws as a PNG. Text
//! is measured and drawn with the same embedded font, so it fits, and
//! charts look the same on every machine.

pub(crate) mod axes;
pub(crate) mod bars;
pub(crate) mod layout;
pub(crate) mod legend;
pub(crate) mod rules;
pub(crate) mod theme;
pub(crate) mod title;
pub(crate) mod warnings;
pub(crate) mod xy;

use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    /// A transparent background, for dark terminals.
    Dark,
    /// A white background, for files.
    Light,
    /// A transparent background, in the terminal's own colors.
    Terminal(TerminalColors),
}

/// The colors a terminal said it uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerminalColors {
    pub foreground: [u8; 3],
    pub background: [u8; 3],
    /// The 16 ANSI colors, normal then bright; `None` where it didn't say.
    pub ansi: [Option<[u8; 3]>; 16],
}

impl FromStr for Theme {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "dark" => Ok(Theme::Dark),
            "light" => Ok(Theme::Light),
            _ => Err(format!("unknown theme '{s}': use dark or light")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Style {
    pub theme: Theme,
    /// Width in CSS pixels. A PNG has twice as many pixels, for sharp text
    /// on high-density screens.
    pub width: u32,
    pub height: Height,
}

/// How tall to draw a chart, in CSS pixels. A chart that can't fit its axes
/// and labels in the height asked for is drawn taller.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Height {
    /// The chart picks its height from its width and contents.
    Auto,
    /// As `Auto`, but at most this tall, so it fits the terminal.
    AtMost(u32),
    /// This tall. Line charts fill it; timelines and flame charts stop short
    /// once their bars are as thick as they get.
    Fill(u32),
}

impl Style {
    /// The style for files: light, 800 pixels wide.
    pub fn saved() -> Style {
        Style {
            theme: Theme::Light,
            width: 800,
            height: Height::Auto,
        }
    }
}
