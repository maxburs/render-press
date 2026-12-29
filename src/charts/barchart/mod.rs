mod draw;
mod names;
mod plan;

pub use plan::BarPlan;

use super::{Chart, ChartOptions, DrawWarnings};
use crate::draw::Style;
use crate::kit::scene::Scene;
use crate::plan::Error;
use crate::plan::categories::Direction;
use crate::plan::types::TypedTable;
use crate::plan::units::Quantity;

const HELP: &str = "\
How it picks columns, unless flags name them:
  --x   the first datetime binned by day or on a regular grid of whole
        minutes; else the first text or bool with more than one value,
        preferring it to an ID (id, *_id) unique to each row
        If no binned date, text/bool or text ID is selected, a column with bad
        values or quantities and grouped numbers read from text can be a
        category, drawn as written, if a measure remains. Plain numbers need --x
  --by  repeated text or bool values, and columns named like a state
        (such as status), each kept if it splits rows with the same x. A
        column of numbers with a few words is used if it's named like an
        ID, or tells apart rows that share an x. Repeated durations, sizes
        or percents read from text can also split rows that share an x
  --y   every number, percent, duration and file size left, except IDs and
        states

These charts draw summarized tables: x and the series must tell every row
apart. When x repeats, unbinned times or unique IDs suggest these are events.
Count them first; the error shows how. --by skips the check for events.
The first 10 bars per category are kept, counting measures and series
together. A bar chart keeps at most 24 categories; a column chart keeps
at most 100 columns and fewer if they don't fit at 2 pixels each.

Measures of different kinds or very different sizes get separate panels.
--y-min and --y-max take one value per kind (for example 100, 50%, 2sec or
10MB).
--y-log draws from the bottom of the value axis and leaves out values at
or below 0. --x-title always names the categories, even on a bar chart.

Examples:
  render columnchart ci-daily.csv
  open ci-runs.json | select pipeline result | uniq --count | flatten | render barchart
  render barchart --by result --out runs.png ci-summary.csv";

/// Draw horizontal bars for summarized categories
#[derive(Debug, Clone, PartialEq, Default, clap::Args)]
#[command(after_long_help = HELP)]
pub struct BarFlags {
    #[command(flatten)]
    pub fields: Flags,
}

/// Draw vertical columns for summarized categories
#[derive(Debug, Clone, PartialEq, Default, clap::Args)]
#[command(after_long_help = HELP)]
pub struct ColumnFlags {
    #[command(flatten)]
    pub fields: Flags,
}

#[derive(Debug, Clone, PartialEq, Default, clap::Args)]
pub struct Flags {
    /// Column for the categories
    #[arg(long)]
    pub x: Option<String>,
    /// Measures to plot, separated by commas
    #[arg(long, value_delimiter = ',')]
    pub y: Vec<String>,
    /// Columns that split each category into series, separated by commas
    #[arg(long, value_delimiter = ',')]
    pub by: Vec<String>,
    #[command(flatten)]
    pub options: ChartOptions,
    /// Names the value axis of a chart with one panel; "" leaves it out
    #[arg(long, value_name = "TEXT")]
    pub y_title: Option<String>,
    /// Where the value axis starts (e.g. 0, -5, 2sec or 10MB); repeat for each kind
    #[arg(long, value_name = "VALUE", allow_hyphen_values = true, value_parser = Quantity::parse)]
    pub y_min: Vec<Quantity>,
    /// Where the value axis ends (e.g. 100, 2sec or 10MB); repeat for each kind
    #[arg(long, value_name = "VALUE", allow_hyphen_values = true, value_parser = Quantity::parse)]
    pub y_max: Vec<Quantity>,
    /// Draws the value axis on a log scale, leaving out values at or below 0
    #[arg(long)]
    pub y_log: bool,
}

macro_rules! chart {
    ($flags:ty, $direction:expr) => {
        impl Chart for $flags {
            type Plan = BarPlan;

            fn plan(&self, table: TypedTable) -> Result<BarPlan, Error> {
                plan::plan($direction, &self.fields, table)
            }

            fn draw(plan: &BarPlan, warnings: &[String], style: &Style) -> Scene {
                draw::draw(plan, warnings, style).0
            }

            fn draw_with_warnings(
                plan: &BarPlan,
                warnings: &[String],
                style: &Style,
            ) -> (Scene, DrawWarnings) {
                draw::draw(plan, warnings, style)
            }
        }
    };
}

chart!(BarFlags, Direction::Horizontal);
chart!(ColumnFlags, Direction::Vertical);
