//! Dates that stand for a missing start or end, such as 0001-01-01.

use std::borrow::Cow;

use serde_json::Value;

use super::datetime::{Written, datetime_cell, parse_datetime, unix_cell};
use super::misfit::Missing;
use super::names::Named;
use super::number::number_cell;
use super::{TypedColumn, trimmed};
use crate::kit::table::Column;
use crate::plan::units::Scale;

/// What the other dates that stand for a missing one start with.
const DATES: [&str; 2] = ["0001-", "9999-12-31"];

/// What the start of 1970 in UTC starts with, there and west of it.
const START_OF_1970: [&str; 2] = ["1970-01-01", "1969-12-31"];

/// The microseconds since 1970 of year 1, and of 9999-12-31 on.
const YEAR_1: std::ops::Range<i64> = -62_135_596_800_000_000..-62_104_060_800_000_000;
const LAST_DAY: std::ops::RangeFrom<i64> = 253_402_214_400_000_000..;

/// The start of September 2001, in microseconds. Times with 10 digits in Unix
/// seconds are later.
const RECENT: i64 = 1_000_000_000_000_000;

/// Whether a table's other dates are mostly old enough that 1970-01-01 is one
/// of them, and doesn't stand for a missing one. Tools that draw only dates are
/// given times from 0 as if they were in 1970.
pub(super) fn is_old(columns: &[Column]) -> bool {
    if !columns.iter().flat_map(|c| &c.cells).any(starts_1970) {
        return false;
    }
    let (mut old, mut recent) = (0, 0);
    for c in columns {
        let unix = Named::of(&c.name).and_then(|named| named.sized(&c.name, &c.cells).unix_times());
        for cell in c.cells.iter().filter(|cell| !is_placeholder(cell, unix)) {
            let unix = unix.and_then(|unit| unix_cell(cell, unit));
            match unix.or_else(|| datetime_cell(cell)).map(Written::instant) {
                Some(time) if time < RECENT => old += 1,
                Some(_) => recent += 1,
                None => {}
            }
        }
    }
    old > recent
}

/// Whether a cell is the start of 1970 in UTC.
pub(super) fn starts_1970(cell: &Value) -> bool {
    let text = cell.as_str().map(trimmed);
    let Some(date) = text.filter(|s| START_OF_1970.iter().any(|date| s.starts_with(date))) else {
        return false;
    };
    // Microseconds are rounded down, so the digits say if it's later.
    let later = date.split_once('.').is_some_and(|(_, s)| {
        let mut digits = s.bytes().take_while(u8::is_ascii_digit);
        digits.any(|digit| digit != b'0')
    });
    !later && parse_datetime(date).is_some_and(|t| t.instant() == 0)
}

/// Whether a start or end stands for a missing one: any time in year 1, which
/// Go and .NET write; any on the last day of 9999; the start of 1970 in UTC;
/// or `infinity` or `-infinity`, which PostgreSQL writes. With a `unit`,
/// numbers are Unix times in it, and 0 and -1 stand for missing ones too.
///
/// Year 1 and the last day of 9999 are as written, whatever the offset from
/// UTC.
pub(super) fn is_placeholder(cell: &Value, unit: Option<Scale>) -> bool {
    let text = cell.as_str().map(trimmed);
    let infinite = |s: &str| {
        let s = s.strip_prefix('-').unwrap_or(s);
        s.eq_ignore_ascii_case("infinity")
    };
    if text.is_some_and(infinite) {
        return true;
    }
    if starts_1970(cell) || unit.is_some() && matches!(number_cell(cell), Some(0.0 | -1.0)) {
        return true;
    }
    let date = || {
        let date = text.filter(|s| DATES.iter().any(|date| s.starts_with(date)));
        date.and_then(parse_datetime)
    };
    let time = unit.and_then(|unit| unix_cell(cell, unit)).or_else(date);
    time.is_some_and(|t| YEAR_1.contains(&t.micros) || LAST_DAY.contains(&t.micros))
}

/// A column's cells, with those in some rows empty.
pub(super) fn without<'a>(cells: &'a [Value], rows: &[usize]) -> Cow<'a, [Value]> {
    let mut cells = Cow::from(cells);
    for &r in rows {
        cells.to_mut()[r] = Value::Null;
    }
    cells
}

impl TypedColumn {
    /// Takes the dates in these rows as missing, and returns the cells
    /// without them.
    pub(super) fn set_placeholders<'a>(
        &mut self,
        rows: Vec<usize>,
        cells: &'a [Value],
    ) -> Cow<'a, [Value]> {
        self.present -= rows.len();
        self.caveats.placeholders = Missing::in_rows(rows.iter().copied(), cells);
        self.placeholders = rows;
        without(cells, &self.placeholders)
    }
}
