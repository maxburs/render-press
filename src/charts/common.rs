use std::path::PathBuf;

use crate::draw::Theme;

// The flags every chart shares. No doc comment: clap would take it as each
// chart's about text, in place of the chart's own.
#[derive(Debug, Clone, PartialEq, Default, clap::Args)]
pub struct Common {
    /// A CSV, JSON or JSON Lines file; without one, reads stdin
    pub file: Option<PathBuf>,
    /// Print the chosen columns as JSON instead of drawing
    #[arg(long, conflicts_with = "out")]
    pub explain: bool,
    /// Write a .png, a .svg, or a .md with a .png beside it, instead of drawing
    #[arg(long)]
    pub out: Option<PathBuf>,
    /// dark or light [default: the terminal's colors inline, light for --out]
    #[arg(long)]
    pub theme: Option<Theme>,
    /// Height in terminal rows; 16 pixels a row in an SVG, 32 in a PNG [default: what the chart needs, up to the terminal's height inline]
    #[arg(long, value_name = "ROWS", value_parser = clap::value_parser!(u16).range(1..))]
    pub height: Option<u16>,
    /// Keep text columns as text, instead of reading numbers and dates in them
    #[arg(long)]
    pub no_detect_types: bool,
    /// Also print info on stderr, such as the columns ignored; warnings are always printed
    #[arg(long)]
    pub verbose: bool,
    /// Print the summary, warnings, info and whole plan as JSON, for the Nushell module
    #[arg(long, hide = true, conflicts_with_all = ["explain", "out"])]
    pub plan: bool,
}
