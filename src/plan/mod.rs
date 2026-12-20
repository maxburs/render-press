//! Picks a chart's columns and prepares its data: a [`Table`] and a
//! [`Request`] become a [`Plan`], which `draw` turns into an image.
//!
//! The plan holds every choice that depends on the data, so `--explain` can
//! report them, and the same plan draws the same chart at any size or in
//! either theme. It holds no plotters types, colors or pixel sizes, and it
//! round-trips through JSON, so the Nushell module can keep it in a chart
//! value and pass it back to be drawn. Its warnings come from what it holds,
//! so they go wherever it goes and are drawn with it.

pub(crate) mod columns;
pub(crate) mod names;
pub(crate) mod report;
pub(crate) mod spans;
pub(crate) mod times;
pub(crate) mod typed;
pub(crate) mod units;

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::charts::{flamechart, linechart, timeline};
use crate::kit::table::Table;

pub use crate::kit::zone::Zone;
pub use flamechart::FlamePlan;
pub use linechart::LinePlan;
pub(crate) use spans::{End, Meaning};
pub use timeline::TimelinePlan;
pub(crate) use typed::Kind;

/// The chart to draw, with any roles the user set by hand.
#[derive(Debug, Clone, PartialEq)]
pub enum Request {
    Linechart {
        x: Option<String>,
        y: Vec<String>,
        by: Vec<String>,
    },
    Timeline {
        start: Option<String>,
        end: Option<String>,
        duration: Option<String>,
        by: Vec<String>,
        color: Option<String>,
    },
    Flamechart {
        start: Option<String>,
        end: Option<String>,
        duration: Option<String>,
        name: Option<String>,
        color: Option<String>,
        id: Option<String>,
        parent: Option<String>,
        path: Option<String>,
    },
}

impl Request {
    pub fn chart(&self) -> &'static str {
        match self {
            Request::Linechart { .. } => "linechart",
            Request::Timeline { .. } => "timeline",
            Request::Flamechart { .. } => "flamechart",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    /// Convert text columns whose every non-empty value reads as a number or
    /// a date. `--no-detect-types` turns this off.
    pub detect_types: bool,
    /// The zone to show times with an offset in, and to read times without
    /// one in when they share a column or a span with times that have one.
    /// UTC by default; `render` passes the local zone.
    pub zone: Zone,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            detect_types: true,
            zone: Zone::utc(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "chart", rename_all = "lowercase")]
pub enum Plan {
    Linechart(LinePlan),
    Timeline(TimelinePlan),
    Flamechart(FlamePlan),
}

impl Plan {
    pub fn chart(&self) -> &'static str {
        match self {
            Plan::Linechart(_) => "linechart",
            Plan::Timeline(_) => "timeline",
            Plan::Flamechart(_) => "flamechart",
        }
    }

    /// The plan without its data, as `--explain` prints it, with its
    /// warnings and info.
    pub fn explain(&self) -> serde_json::Value {
        let mut out = match self {
            Plan::Linechart(plan) => plan.explain(),
            Plan::Timeline(plan) => plan.explain(),
            Plan::Flamechart(plan) => plan.explain(),
        };
        out["warnings"] = self.warnings().into();
        out["info"] = self.info().into();
        out
    }

    /// What was drawn, in one line: `x=date, y=active_users, by=platform, 355 rows`.
    pub fn summary(&self) -> String {
        match self {
            Plan::Linechart(plan) => plan.summary(),
            Plan::Timeline(plan) => plan.summary(),
            Plan::Flamechart(plan) => plan.summary(),
        }
    }

    /// Where the chart differs from the data, or the data doesn't add up:
    /// rows or lines left out, spans moved, values lumped together. They're
    /// drawn under the chart and printed on stderr.
    pub fn warnings(&self) -> Vec<String> {
        match self {
            Plan::Linechart(plan) => plan.warnings(),
            Plan::Timeline(plan) => plan.warnings(),
            Plan::Flamechart(plan) => plan.warnings(),
        }
    }

    /// Everything else worth knowing, such as the columns ignored, printed
    /// with `--verbose`.
    pub fn info(&self) -> Vec<String> {
        match self {
            Plan::Linechart(plan) => plan.info(),
            Plan::Timeline(plan) => plan.info(),
            Plan::Flamechart(plan) => plan.info(),
        }
    }
}

/// Why a chart can't be planned, such as a misspelled column, with help
/// listing what the table does have.
#[derive(Debug, Clone, PartialEq)]
pub struct Error {
    pub chart: &'static str,
    pub message: String,
    pub help: Option<String>,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "render {}: {}", self.chart, self.message)?;
        if let Some(help) = &self.help {
            write!(f, "\nhelp: {help}")?;
        }
        Ok(())
    }
}

impl std::error::Error for Error {}

pub fn plan(table: Table, request: &Request, options: Options) -> Result<Plan, Error> {
    if table.rows == 0 {
        return Err(Error {
            chart: request.chart(),
            message: "nothing to draw: the table has no rows".into(),
            help: None,
        });
    }
    let table = typed::detect_table(table, &options);
    match request {
        Request::Linechart { x, y, by } => {
            linechart::plan::plan(table, x.as_deref(), y, by).map(Plan::Linechart)
        }
        Request::Timeline {
            start,
            end,
            duration,
            by,
            color,
        } => {
            let flags = timeline::plan::Flags {
                start: start.as_deref(),
                end: end.as_deref(),
                duration: duration.as_deref(),
                by,
                color: color.as_deref(),
            };
            timeline::plan::plan(table, &flags).map(Plan::Timeline)
        }
        Request::Flamechart {
            start,
            end,
            duration,
            name,
            color,
            id,
            parent,
            path,
        } => {
            let flags = flamechart::plan::Flags {
                start: start.as_deref(),
                end: end.as_deref(),
                duration: duration.as_deref(),
                name: name.as_deref(),
                color: color.as_deref(),
                id: id.as_deref(),
                parent: parent.as_deref(),
                path: path.as_deref(),
            };
            flamechart::plan::plan(table, &flags).map(Plan::Flamechart)
        }
    }
}
