//! Draws a [`Plan`] as an SVG with plotters, or as a PNG by rendering that
//! SVG with resvg. Text is measured and drawn with the same embedded font,
//! so charts look the same on every machine.

pub(crate) mod axes;
pub(crate) mod bars;
pub(crate) mod theme;
pub(crate) mod warnings;

use std::str::FromStr;

use crate::charts::{flamechart, linechart, timeline};
use crate::kit::svg::font;
use crate::plan::Plan;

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

pub fn svg(plan: &Plan, style: &Style) -> String {
    font::register();
    let warnings = plan.warnings();
    match plan {
        Plan::Linechart(plan) => linechart::draw::draw(plan, &warnings, style),
        Plan::Timeline(plan) => timeline::draw::draw(plan, &warnings, style),
        Plan::Flamechart(plan) => flamechart::draw::draw(plan, &warnings, style),
    }
}

/// The chart as PNG bytes, drawn at twice the style's size.
pub fn png(plan: &Plan, style: &Style) -> Vec<u8> {
    let svg = svg(plan, style);
    let resolvers = resvg::usvg::Resolvers {
        font: &font::Embedded,
        ..Default::default()
    };
    let tree = resvg::usvg::Tree::from_str(&svg, &resvg::usvg::Options::default(), &resolvers)
        .expect("plotters writes valid SVG");
    let size = tree
        .size()
        .to_int_size()
        .scale_by(2.0)
        .expect("the chart has a size");
    let mut pixmap =
        resvg::tiny_skia::Pixmap::new(size.width(), size.height()).expect("the chart has a size");
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(2.0, 2.0),
        &mut pixmap.as_mut(),
    );
    pixmap.encode_png().expect("a pixmap encodes as PNG")
}
