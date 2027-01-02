pub(crate) mod draw;
pub(crate) mod plan;

pub use plan::FlamePlan;

use super::common::ChartOptions;
use super::{Chart, Drawn};
use crate::draw::Style;
use crate::plan::Error;
use crate::plan::types::TypedTable;

const HELP: &str = "\
Each span is drawn on the row below its parent. Siblings that overlap in time,
such as parallel jobs, each get a band of rows. It draws at most 64 rows, and
leaves out the deepest levels past that.

How it picks columns, unless flags name them:
  --parent  a column named like a parent (parent_id, parentId, parent,
  --id      parent_span_id), and the id it points into (id, span_id)
  --path    without those, a column named like a path (path, stack, frames):
            a list, or text split on ; or /
  --start   a datetime named like a start; else a duration named like a start
            (start_ms, ts_ms), if there's a duration named like an end too, or
            no datetime; else the first datetime
  --end     one named like an end, of the same type as the start, else the
            start plus a length, such as took_ms
  --name    a text column named like a name (name, task, step, operation),
            else the text column with the most values
  --color   a column named like a state (result, status), else the name

Examples:
  render flamechart run-steps.json
  render flamechart --explain run-steps.json";

/// Draw nested spans of time, each on the row below its parent, such as a pipeline's steps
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
    /// Column that names the spans
    #[arg(long)]
    pub name: Option<String>,
    /// Column that colors the spans [default: a state such as result, else the name]
    #[arg(long)]
    pub color: Option<String>,
    /// Column that identifies each span, for --parent
    #[arg(long, conflicts_with = "path")]
    pub id: Option<String>,
    /// Column with the id of each span's parent
    #[arg(long, conflicts_with = "path")]
    pub parent: Option<String>,
    /// Column with each span's path from the root: a list, or text split on / or ;
    #[arg(long)]
    pub path: Option<String>,
    #[command(flatten)]
    pub options: ChartOptions,
}

impl Chart for Flags {
    const SPANS: bool = true;

    type Plan = FlamePlan;

    fn plan(&self, table: TypedTable) -> Result<FlamePlan, Error> {
        let flags = plan::Flags {
            start: self.start.as_deref(),
            end: self.end.as_deref(),
            duration: self.duration.as_deref(),
            name: self.name.as_deref(),
            color: self.color.as_deref(),
            id: self.id.as_deref(),
            parent: self.parent.as_deref(),
            path: self.path.as_deref(),
        };
        let mut plan = plan::plan(table, &flags)?;
        plan.options = self.options.planned();
        Ok(plan)
    }

    fn draw(plan: &FlamePlan, warnings: Vec<String>, style: &Style) -> Drawn {
        Drawn {
            scene: draw::draw(plan, &warnings, style),
            warnings,
        }
    }
}
