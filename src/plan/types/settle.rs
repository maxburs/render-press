//! Starts and ends whose values don't say whether they're datetimes or
//! durations, which a chart of spans settles by its other columns.

use serde_json::Value;

use super::datetime::clock_cell;
use super::duration::{self, Duration};
use super::misfit::Misfits;
use super::number::number_cell;
use super::{Kind, TypedColumn, is_gap, trimmed};
use crate::kit::table::Places;
use crate::plan::Zone;
use crate::plan::times::Calendar;

impl TypedColumn {
    /// Whether it has clocks that could be either, and the table's first is in
    /// the first hour after 00:00:00, as where they count from the start of a
    /// recording. Times of day rarely start there.
    ///
    /// The first says more than the lowest, as shifts may pass midnight.
    pub(crate) fn starts_recording(&self) -> bool {
        const HOUR: f64 = 3600e6;
        let first = self.values.iter().flatten().next();
        self.undecided_clocks() && first.is_some_and(|&time| time < HOUR)
    }

    /// Whether any row has a time, or may have once it's settled: 0 could be
    /// an offset.
    pub(crate) fn has_times(&self) -> bool {
        let number = |cell| number_cell(cell).is_some();
        self.values.iter().any(Option::is_some) || self.undecided && self.cells.iter().any(number)
    }

    /// Whether it has clocks that could be times of day or durations.
    pub(crate) fn undecided_clocks(&self) -> bool {
        self.undecided && self.is_undated()
    }

    /// Whether it has clocks read as durations that may be times of day.
    pub(crate) fn may_be_clocks(&self) -> bool {
        self.kind == Kind::Duration
            && self.caveats.doubt.is_some()
            && (self.cells.iter()).all(|cell| is_gap(cell) || clock_cell(cell).is_some())
    }

    /// Whether it has clocks that `--type` reads as times of day or durations.
    pub(crate) fn typed_clocks(&self) -> bool {
        self.asked && matches!(self.kind, Kind::Datetime | Kind::Duration) && self.has_clocks()
    }

    /// Whether it has only clocks, which may go past 24:00:00.
    pub(crate) fn has_clocks(&self) -> bool {
        let clock = |cell: &Value| {
            let text = cell.as_str().map(trimmed);
            text.is_some_and(|s| s.contains(':') && duration::parse(s).is_some())
        };
        self.cells.iter().all(|cell| is_gap(cell) || clock(cell))
    }

    /// Reads a column that could be either as `kind`, a datetime or a
    /// duration, as the column `like` is.
    pub(crate) fn settle(&mut self, kind: Kind, like: &str, zone: &Zone, places: &Places) {
        if !std::mem::take(&mut self.undecided) {
            return;
        }
        let cells = std::mem::take(&mut self.cells);
        if !self.is_undated() {
            self.reread_placeholders(kind, like, &cells, zone);
        } else if kind == Kind::Duration {
            self.reread_clocks(like, &cells, places);
        }
        self.cells = cells;
    }

    /// Reads values that could all stand for missing dates. As datetimes
    /// they're all missing, but as durations, numbers such as 0 are real.
    fn reread_placeholders(&mut self, kind: Kind, like: &str, cells: &[Value], zone: &Zone) {
        self.present += std::mem::take(&mut self.placeholders).len();
        let number = |cell: &Value| self.named.is_some() && number_cell(cell).is_some();
        let missing = |cell: &Value| !is_gap(cell) && (kind == Kind::Datetime || !number(cell));
        let rows = (0..cells.len()).filter(|&r| missing(&cells[r])).collect();
        let read = self.set_placeholders(rows, cells);
        self.caveats.misfits = None;
        self.values = vec![None; cells.len()];
        if let Some(named) = self.named.take() {
            let was = self.kind;
            let named = named.counting(&self.name, kind == Kind::Datetime);
            named.read(self, &read, zone);
            if was != kind {
                self.given = Some(named.given(&format!("like {like}")));
            }
            self.caveats.doubt = None;
            self.named = Some(named);
        }
        self.kind = kind;
    }

    /// Reads clocks as durations. Only the one that settles it warns that they
    /// may be times of day, as its type settles the others too.
    fn reread_clocks(&mut self, like: &str, cells: &[Value], places: &Places) {
        let read: Vec<_> = cells.iter().map(Duration::cell).collect();
        let doubt = Duration::doubt(&read, cells);
        self.caveats.doubt = doubt.filter(|_| self.name == like);
        self.caveats.midnight = None;
        self.calendar = Calendar::default();
        self.kind = Kind::Duration;
        self.values = (read.into_iter())
            .map(|read| read.map(|d| d.nanos as f64))
            .collect();
        self.caveats.misfits = Misfits::of(&self.values, cells, places);
    }
}
