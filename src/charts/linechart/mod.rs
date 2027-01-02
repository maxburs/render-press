pub(crate) mod draw;
pub(crate) mod plan;

pub use crate::plan::units::Quantity;
pub use plan::LinePlan;

use super::common::ChartOptions;
use super::{Chart, Drawn};
use crate::draw::Style;
use crate::plan::Error;
use crate::plan::axes::Axes;
use crate::plan::types::TypedTable;

const HELP: &str = "\
How it picks columns, unless flags name them:
  --x   the first datetime, preferring names like time, date or *_at; else a
        number or duration already sorted in the input, if another measure is
        left for y; else the row number
  --y   every number, percent, duration and file size left, except columns named like
        IDs (id, uuid, *_id); bools, drawn as steps, only if there's nothing
        else
  --by  text columns whose values repeat, each kept if it splits the rows
        further: one line for each value. A column of numbers with a few words
        is used if it's named like an ID, or tells apart rows that share an x.
        Then durations, sizes or percents written as text whose values repeat,
        such as 5m or 99%, while another measure is left: if at least half the
        rows share an x, those that tell them apart; else, if nothing has split
        them, a duration or size with at most 5 values, if no measure left is
        of its kind, with a warning

It draws at most 10 lines, counting each measure in each series. When it
leaves some out, it keeps those with the largest totals if they're counts,
durations or sizes, else the first. A wide table, with a column for each
series, works as it is. Measures whose units or ranges differ get their own
panels, which share the x axis. Irregular times, as from sensors that report
on change, are drawn as steps.

--y-min and --y-max set the range of one kind of measure: a number, such as
100 or -5, sets plain numbers'; a duration, such as 2sec or 500ms, durations';
and a file size, such as 10MB or 2GiB, file sizes'. Use 100% for a percent
panel. Repeat them for more than
one kind. A bare 0 sets every kind not given a value of its own. A --y-max puts
all measures of its kind in one panel, however far apart they are. Numbers
named with a unit, such as took_ms, are durations or file sizes, so their range
needs a unit too: --y-max 2000ms or --y-max 2sec. Lines are cut where they
leave the range; --verbose counts the points past it.

--y-log and --x-log draw an axis on a log scale, for values that span powers
of 10. With --y-log, every panel but a bool's is on one, and all measures of a
kind share a panel. --x-log needs an x of numbers or durations. A log scale
can't show values at or below 0, so they're left out, with a warning that
counts them.

Examples:
  render linechart daily-users.csv
  render linechart --y active_users --by platform daily-users.csv
  render linechart --title 'Daily users' --y-max 20000 daily-users.csv
  render linechart --y-log request-latency.csv
  render linechart --out users.png daily-users.csv";

/// Draw lines over time, or over any sorted measure
#[derive(Debug, Clone, PartialEq, Default, clap::Args)]
#[command(after_long_help = HELP)]
pub struct Flags {
    /// Column for the x axis
    #[arg(long)]
    pub x: Option<String>,
    /// Columns to plot, separated by commas
    #[arg(long, value_delimiter = ',')]
    pub y: Vec<String>,
    /// Columns that split the rows into one line per value, separated by commas
    #[arg(long, value_delimiter = ',')]
    pub by: Vec<String>,
    #[command(flatten)]
    pub options: ChartOptions,
    /// Names the y axis of a chart with one panel, in place of its measures' names; "" leaves it out, and one starting with - goes after =, as in --y-title='-log10(p)'
    #[arg(long, value_name = "TEXT")]
    pub y_title: Option<String>,
    /// Where the y axis starts, such as 0, -5, 2sec or 10MB; repeat for each kind of measure
    #[arg(long, value_name = "VALUE", allow_hyphen_values = true, value_parser = Quantity::parse)]
    pub y_min: Vec<Quantity>,
    /// Where the y axis ends, such as 100, 2sec or 10MB; repeat for each kind of measure
    #[arg(long, value_name = "VALUE", allow_hyphen_values = true, value_parser = Quantity::parse)]
    pub y_max: Vec<Quantity>,
    /// Draws the y axis on a log scale, leaving out values at or below 0
    #[arg(long)]
    pub y_log: bool,
    /// Draws the x axis on a log scale, leaving out rows with x at or below 0
    #[arg(long)]
    pub x_log: bool,
}

impl Chart for Flags {
    type Plan = LinePlan;

    fn plan(&self, table: TypedTable) -> Result<LinePlan, Error> {
        let axes = Axes::new(
            "linechart",
            self.y_title.as_deref(),
            (&self.y_min, &self.y_max),
            self.y_log,
            self.x_log,
        )?;
        let mut plan = plan::plan(table, self.x.as_deref(), &self.y, &self.by, axes)?;
        plan.options = self.options.planned();
        Ok(plan)
    }

    fn draw(plan: &LinePlan, warnings: Vec<String>, style: &Style) -> Drawn {
        Drawn {
            scene: draw::draw(plan, &warnings, style),
            warnings,
        }
    }
}
