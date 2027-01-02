pub(crate) mod draw;
pub(crate) mod plan;

pub use plan::TimelinePlan;

use super::common::ChartOptions;
use super::{Chart, Drawn};
use crate::draw::Style;
use crate::plan::Error;
use crate::plan::types::TypedTable;

const HELP: &str = "\
Rows are intervals when they have an end or a length: --end, --duration, a
datetime named like an end (end, finished_at, completed_at, until), or a
duration, such as numbers named took_ms or given --type took=ms. Otherwise
they're state changes, as in Home Assistant history: each state lasts until its
lane's next change, and the last one runs to the end of the data.

Starts and ends can also be durations from when a run started, such as start_ms
and end_ms, or 00:01:30 in a recording. Then the axis is durations too.

How it picks columns, unless flags name them:
  --start  a datetime named like a start (started_at, created_at), or for
           state changes, like a change (last_changed); else a duration
           named like a start (start_ms, ts_ms), if there's a duration named
           like an end too, or no datetime; else the first datetime
  --by     a text column whose values repeat and that isn't named like a
           state, such as entity_id or stage: one lane for each value. A
           column of numbers with a few words is used if it's named like an ID.
           If state changes share a lane and a time, a column of text or whole
           numbers that tells them apart, such as device, names the lanes too,
           unless it follows from the state or has more values per lane than
           there are changes at one time
  --color  a column named like a state (state, status, result, conclusion),
           else another text column that tells a lane's rows apart

Common states have fixed colors: on, ok and success are green; off, idle and
skipped are gray; unavailable, error and failed are red. It draws at most 24
rows of lanes, counting the extra rows that overlapping spans take.

Examples:
  render timeline ci-runs.json
  render timeline --by branch --out runs.png ci-runs.json";

/// Draw spans of time in lanes: intervals, or state changes that last until the next
#[derive(Debug, Clone, PartialEq, Default, clap::Args)]
#[command(after_long_help = HELP)]
pub struct Flags {
    /// Column for when each span starts: a datetime, or a duration from when the run started
    #[arg(long)]
    pub start: Option<String>,
    /// Column for when each span ends, of the same type as the start
    #[arg(long, conflicts_with = "duration")]
    pub end: Option<String>,
    /// Column for how long each span lasts, instead of --end
    #[arg(long)]
    pub duration: Option<String>,
    /// Columns that split the spans into one lane per value, separated by commas
    #[arg(long, value_delimiter = ',')]
    pub by: Vec<String>,
    /// Column that colors the spans, such as a state or result
    #[arg(long)]
    pub color: Option<String>,
    #[command(flatten)]
    pub options: ChartOptions,
}

impl Chart for Flags {
    const SPANS: bool = true;

    type Plan = TimelinePlan;

    fn plan(&self, table: TypedTable) -> Result<TimelinePlan, Error> {
        let flags = plan::Flags {
            start: self.start.as_deref(),
            end: self.end.as_deref(),
            duration: self.duration.as_deref(),
            by: &self.by,
            color: self.color.as_deref(),
        };
        let mut plan = plan::plan(table, &flags)?;
        plan.options = self.options.planned();
        Ok(plan)
    }

    fn draw(plan: &TimelinePlan, warnings: Vec<String>, style: &Style) -> Drawn {
        Drawn {
            scene: draw::draw(plan, &warnings, style),
            warnings,
        }
    }
}
