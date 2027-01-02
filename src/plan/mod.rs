//! Planning the charts share: the typed table each chart plans from, what
//! column names say, time axes and zones, units, how charts pick their
//! columns and report how they used them, and the series, panels and axes of
//! charts on an x–y plane.
//!
//! A plan holds every choice that depends on the data, so `--explain` can
//! report them, and the same plan draws the same chart at any size or in
//! either theme. It holds no colors or pixel sizes, and it round-trips
//! through JSON, so the Nushell module can keep it in a chart value and pass
//! it back to be drawn. Its warnings come from what it holds, so they go
//! wherever it goes and are drawn with it.

pub(crate) mod axes;
pub(crate) mod categories;
pub(crate) mod counting;
pub(crate) mod names;
pub(crate) mod pick;
pub(crate) mod report;
pub(crate) mod spans;
pub(crate) mod times;
pub(crate) mod types;
pub(crate) mod units;
pub(crate) mod xy;

use std::fmt;

pub use crate::kit::zone::Zone;
pub(crate) use spans::{End, Meaning};
pub(crate) use types::Kind;

#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    /// Read numbers, bools and dates in text, and units and Unix times in
    /// the names of columns of numbers. `--no-detect-types` turns this off.
    pub detect_types: bool,
    /// Columns' types as `--type` gives them, such as `took=ms`, each of
    /// which may hold several with commas between them.
    pub types: Vec<String>,
    /// The zone to show times with an offset in, and to read times without
    /// one in when they share a column or a span with times that have one.
    /// UTC by default; `render` passes the local zone.
    pub zone: Zone,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            detect_types: true,
            types: Vec::new(),
            zone: Zone::utc(),
        }
    }
}

/// Why a chart can't be planned, such as a misspelled column, with help
/// listing what the table does have, and warnings that may explain it.
#[derive(Debug, Clone, PartialEq)]
pub struct Error {
    pub chart: &'static str,
    pub message: String,
    pub help: Option<String>,
    pub warnings: Vec<String>,
}

impl Error {
    pub(crate) fn new(chart: &'static str, message: impl Into<String>) -> Self {
        Error {
            chart,
            message: message.into(),
            help: None,
            warnings: Vec::new(),
        }
    }

    /// An error about the table's columns, whose help lists them. It warns of
    /// values that don't fit the types `--type` gave.
    pub(crate) fn about(
        cols: &[types::TypedColumn],
        chart: &'static str,
        message: impl Into<String>,
    ) -> Self {
        Error {
            help: Some(types::columns_help(cols)),
            warnings: types::asked_misfits(cols),
            ..Error::new(chart, message)
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "render {}: {}", self.chart, self.message)?;
        let more: Vec<&str> = (self.help.iter().chain(&self.warnings))
            .map(String::as_str)
            .collect();
        if !more.is_empty() {
            write!(f, "\nhelp: {}", more.join("\n"))?;
        }
        Ok(())
    }
}

impl std::error::Error for Error {}
