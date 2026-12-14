//! Picks a chart's columns and prepares its data: a [`Table`] and a
//! [`Request`] become a [`Plan`], which `draw` turns into an image.
//!
//! The plan holds every choice that depends on the data, so `--explain` can
//! report them, and the same plan draws the same chart at any size or in
//! either theme. It holds no plotters types, colors or pixel sizes, and it
//! round-trips through JSON, so the Nushell module can keep it in a chart
//! value and pass it back to be drawn.

mod kinds;
mod linechart;
mod names;
mod units;

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::input::Table;

pub(crate) use kinds::Kind;
pub use linechart::LinePlan;
pub(crate) use linechart::{Line, X};

/// The chart to draw, with any roles the user set by hand.
#[derive(Debug, Clone, PartialEq)]
pub enum Request {
    Linechart {
        x: Option<String>,
        y: Vec<String>,
        by: Vec<String>,
    },
}

impl Request {
    pub fn chart(&self) -> &'static str {
        match self {
            Request::Linechart { .. } => "linechart",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Options {
    /// Convert text columns whose every non-empty value reads as a number or
    /// a date. `--no-detect-types` turns this off.
    pub detect_types: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options { detect_types: true }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "chart", rename_all = "lowercase")]
pub enum Plan {
    Linechart(LinePlan),
}

impl Plan {
    pub fn chart(&self) -> &'static str {
        match self {
            Plan::Linechart(_) => "linechart",
        }
    }

    /// The plan without its data, as `--explain` prints it.
    pub fn explain(&self) -> serde_json::Value {
        match self {
            Plan::Linechart(plan) => plan.explain(),
        }
    }

    /// What was drawn, in one line: `x=date, y=active_users, by=platform, 355 rows`.
    pub fn summary(&self) -> String {
        match self {
            Plan::Linechart(plan) => plan.summary(),
        }
    }

    /// Columns ignored and lines left out, worth a line on stderr, if any.
    pub fn notes(&self) -> Option<String> {
        match self {
            Plan::Linechart(plan) => plan.notes(),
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

pub fn plan(table: &Table, request: &Request, options: Options) -> Result<Plan, Error> {
    match request {
        Request::Linechart { x, y, by } => {
            linechart::plan(table, x.as_deref(), y, by, options).map(Plan::Linechart)
        }
    }
}
