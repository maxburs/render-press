use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::draw::Theme;

// The options every chart takes. They change how the chart is drawn, so its
// plan keeps them, and a saved plan draws with them. No doc comment, for the
// same reason as `Common`.
#[derive(Debug, Clone, PartialEq, Default, clap::Args, Serialize, Deserialize)]
pub struct ChartOptions {
    /// A title above the chart; one starting with - goes after =, as in --title=-5%
    #[arg(long, value_name = "TEXT")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Names the x axis, in place of its column's name; "" leaves it out, and one starting with - goes after =
    #[arg(long, value_name = "TEXT")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x_title: Option<String>,
    /// Where the legend goes: top, the default, or none to leave it out
    #[arg(long, value_enum, value_name = "WHERE", hide_possible_values = true)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub legend: Option<LegendPlace>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LegendPlace {
    Top,
    None,
}

impl ChartOptions {
    pub(crate) fn is_default(&self) -> bool {
        *self == ChartOptions::default()
    }

    /// The options as the plan keeps them: `--title ""` is no title.
    pub(crate) fn planned(&self) -> ChartOptions {
        ChartOptions {
            title: self.title.clone().filter(|t| !t.is_empty()),
            ..self.clone()
        }
    }

    pub(crate) fn title(&self) -> Option<&str> {
        self.title.as_deref().filter(|t| !t.is_empty())
    }

    pub(crate) fn legend(&self) -> bool {
        self.legend != Some(LegendPlace::None)
    }

    /// The x axis's title: `--x-title` if given, else `default`, or `None`
    /// for `--x-title ""`, which leaves the title out, unit and zone too.
    pub(crate) fn x_title(&self, default: impl FnOnce() -> String) -> Option<String> {
        match self.x_title.as_deref() {
            Some("") => None,
            Some(title) => Some(title.to_owned()),
            None => Some(default()),
        }
    }

    /// The options given, as `--explain` lists them.
    pub(crate) fn explain(&self) -> Map<String, Value> {
        let mut out = Map::new();
        if let Some(title) = &self.title {
            out.insert("title".into(), json!(title));
        }
        if let Some(title) = &self.x_title {
            out.insert("x_title".into(), json!(title));
        }
        if let Some(legend) = self.legend {
            out.insert("legend".into(), json!(legend));
        }
        out
    }
}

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
    /// How to read a column, as in --type took=ms,day=datetime; `render --help` lists the types
    #[arg(long = "type", value_name = "COLUMN=TYPE")]
    pub types: Vec<String>,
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
