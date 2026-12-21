pub(crate) mod draw;
pub(crate) mod plan;

pub use plan::LinePlan;

use super::Chart;
use super::common::ChartOptions;
use crate::draw::Style;
use crate::kit::scene::Scene;
use crate::plan::Error;
use crate::plan::typed::TypedTable;

const HELP: &str = "\
How it picks columns, unless flags name them:
  --x   the first datetime, preferring names like time, date or *_at; else a
        number or duration already sorted in the input, if another measure is
        left for y; else the row number
  --y   every number, duration and file size left, except columns named like
        IDs (id, uuid, *_id); bools, drawn as steps, only if there's nothing
        else
  --by  text columns whose values repeat, each kept if it splits the rows
        further: one line for each value

It draws at most 10 lines, counting each measure in each series. When it
leaves some out, it keeps those with the largest totals if they're counts,
durations or sizes, else the first. A wide table, with a column for each
series, works as it is. Measures whose units or ranges differ get their own
panels, which share the x axis. Irregular times, as from sensors that report
on change, are drawn as steps.

Examples:
  render linechart daily-users.csv
  render linechart --y active_users --by platform daily-users.csv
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
}

impl Chart for Flags {
    type Plan = LinePlan;

    fn plan(&self, table: TypedTable) -> Result<LinePlan, Error> {
        let mut plan = plan::plan(table, self.x.as_deref(), &self.y, &self.by)?;
        plan.options = self.options.planned();
        Ok(plan)
    }

    fn draw(plan: &LinePlan, warnings: &[String], style: &Style) -> Scene {
        draw::draw(plan, warnings, style)
    }
}
