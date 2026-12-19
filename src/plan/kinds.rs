//! What each column holds. Type detection reads numbers, datetimes and bools
//! out of text when every non-empty value reads as one; only `""` and null
//! count as empty. Shared by every chart kind.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{Options, Zone};
use crate::input::Column;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Kind {
    Empty,
    Nested,
    Datetime,
    Number,
    Duration,
    Filesize,
    Bool,
    String,
    Mixed,
}

impl Kind {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Kind::Empty => "empty",
            Kind::Nested => "nested",
            Kind::Datetime => "datetime",
            Kind::Number => "number",
            Kind::Duration => "duration",
            Kind::Filesize => "filesize",
            Kind::Bool => "bool",
            Kind::String => "string",
            Kind::Mixed => "mixed",
        }
    }

    /// Numbers, durations and file sizes: values that can be plotted.
    pub(crate) fn is_measure(self) -> bool {
        matches!(self, Kind::Number | Kind::Duration | Kind::Filesize)
    }
}

/// A column after type detection.
#[derive(Debug, Clone)]
pub(crate) struct Typed {
    pub(crate) name: String,
    pub(crate) kind: Kind,
    /// Read from text by type detection.
    pub(crate) converted: bool,
    /// Datetimes written without an offset, to be shown as written.
    pub(crate) naive: bool,
    /// Every value is written as a whole number.
    pub(crate) integers: bool,
    /// One value per row, `None` where it's empty: numbers; durations in
    /// nanoseconds; file sizes in bytes; bools as 0 or 1; and datetimes in
    /// microseconds since 1970-01-01 in UTC, or as written when naive.
    /// Other kinds have no values.
    pub(crate) values: Vec<Option<f64>>,
    /// Distinct non-empty values, for strings.
    pub(crate) distinct: usize,
    /// Cells that aren't empty.
    pub(crate) present: usize,
}

impl Typed {
    /// Every row's value of a string column is different.
    pub(crate) fn unique(&self) -> bool {
        self.distinct == self.present
    }
}

/// The help for an error about columns: each column and its kind.
pub(crate) fn columns_help(cols: &[Typed]) -> String {
    let columns: Vec<String> = cols
        .iter()
        .map(|c| format!("{} ({})", c.name, c.kind.name()))
        .collect();
    format!("columns: {}", columns.join(", "))
}

/// How a series, lane or state with no value is labeled.
pub(crate) const NO_VALUE: &str = "(none)";

/// A cell as text, to name a series, lane or state; empty cells are
/// [`NO_VALUE`].
pub(crate) fn label(cell: &Value) -> String {
    match cell {
        Value::Null => NO_VALUE.to_owned(),
        Value::String(s) if s.is_empty() => NO_VALUE.to_owned(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// An empty cell: null or `""`.
pub(crate) fn is_empty(cell: &Value) -> bool {
    match cell {
        Value::Null => true,
        Value::String(s) => s.is_empty(),
        _ => false,
    }
}

pub(crate) fn detect(column: &Column, options: &Options) -> Typed {
    let present = column.cells.iter().filter(|c| !is_empty(c)).count();
    let mut typed = Typed {
        name: column.name.clone(),
        kind: Kind::Empty,
        converted: false,
        naive: false,
        integers: false,
        values: Vec::new(),
        distinct: 0,
        present,
    };
    if present == 0 {
        return typed;
    }
    let declared = column.declared.as_deref().and_then(declared_kind);
    match declared {
        Some(kind @ (Kind::Number | Kind::Duration | Kind::Filesize)) => {
            typed.kind = kind;
            typed.values = column.cells.iter().map(number_cell).collect();
            typed.integers = column.cells.iter().all(|c| is_empty(c) || is_integer(c));
        }
        Some(Kind::Datetime) => {
            typed.kind = Kind::Datetime;
            set_datetimes(&mut typed, &column.cells, &options.zone);
        }
        Some(Kind::Bool) => {
            typed.kind = Kind::Bool;
            typed.values = column.cells.iter().map(bool_cell).collect();
        }
        Some(kind) => typed.kind = kind,
        None => infer(&mut typed, &column.cells, options),
    }
    if typed.kind == Kind::String {
        let distinct: HashSet<&str> = column
            .cells
            .iter()
            .filter_map(|c| c.as_str())
            .filter(|s| !s.is_empty())
            .collect();
        typed.distinct = distinct.len();
    }
    typed
}

/// The kind a Nushell type name fixes, or `None` to look at the values, as
/// for strings, which may hold numbers or dates.
fn declared_kind(declared: &str) -> Option<Kind> {
    match declared {
        "int" | "float" | "number" => Some(Kind::Number),
        "duration" => Some(Kind::Duration),
        "filesize" => Some(Kind::Filesize),
        "datetime" => Some(Kind::Datetime),
        "bool" => Some(Kind::Bool),
        "nothing" => Some(Kind::Empty),
        _ if ["list", "record", "table"]
            .iter()
            .any(|t| declared.starts_with(t)) =>
        {
            Some(Kind::Nested)
        }
        _ => None,
    }
}

fn infer(typed: &mut Typed, cells: &[Value], options: &Options) {
    let (mut numbers, mut bools, mut strings, mut nested) = (false, false, false, false);
    for cell in cells.iter().filter(|c| !is_empty(c)) {
        match cell {
            Value::Number(_) => numbers = true,
            Value::Bool(_) => bools = true,
            Value::String(_) => strings = true,
            _ => nested = true,
        }
    }
    let texts = || {
        cells
            .iter()
            .filter_map(|c| c.as_str())
            .filter(|s| !s.is_empty())
    };
    let all_texts = |parse: fn(&str) -> bool| options.detect_types && texts().all(parse);
    let datetime = |s: &str| parse_datetime(s).is_some();
    let number = |s: &str| parse_number(s).is_some();
    let boolean = |s: &str| parse_bool(s).is_some();
    let kind = match (numbers, bools, strings) {
        _ if nested => Kind::Nested,
        (true, false, false) => Kind::Number,
        (false, true, false) => Kind::Bool,
        (false, false, true) if all_texts(datetime) => Kind::Datetime,
        (_, false, true) if all_texts(number) => Kind::Number,
        (false, _, true) if all_texts(boolean) => Kind::Bool,
        (false, false, true) => Kind::String,
        _ => Kind::Mixed,
    };
    typed.kind = kind;
    typed.converted = strings && matches!(kind, Kind::Datetime | Kind::Number | Kind::Bool);
    match kind {
        Kind::Datetime => set_datetimes(typed, cells, &options.zone),
        Kind::Number => {
            typed.values = cells.iter().map(number_cell).collect();
            typed.integers = cells.iter().all(|c| is_empty(c) || is_integer(c));
        }
        Kind::Bool => typed.values = cells.iter().map(bool_cell).collect(),
        _ => {}
    }
}

/// Reads datetimes. In a column where some have an offset, those without
/// are local times in `zone`.
fn set_datetimes(typed: &mut Typed, cells: &[Value], zone: &Zone) {
    let parsed: Vec<Option<(i64, bool)>> = cells
        .iter()
        .map(|cell| parse_datetime(cell.as_str()?))
        .collect();
    let offsets = parsed.iter().flatten().any(|&(_, offset)| offset);
    typed.values = parsed
        .into_iter()
        .map(|p| {
            let (micros, offset) = p?;
            let micros = if offsets && !offset {
                zone.instant(micros)
            } else {
                micros
            };
            Some(micros as f64)
        })
        .collect();
    typed.naive = !offsets;
}

fn number_cell(cell: &Value) -> Option<f64> {
    match cell {
        Value::Number(n) => n.as_f64().filter(|v| v.is_finite()),
        Value::String(s) => parse_number(s),
        _ => None,
    }
}

fn bool_cell(cell: &Value) -> Option<f64> {
    match cell {
        Value::Bool(b) => Some(f64::from(u8::from(*b))),
        Value::String(s) => parse_bool(s).map(|b| f64::from(u8::from(b))),
        _ => None,
    }
}

fn is_integer(cell: &Value) -> bool {
    match cell {
        Value::Number(n) => n.is_i64() || n.is_u64(),
        Value::String(s) => parse_number(s).is_some() && !s.contains(['.', 'e', 'E']),
        _ => false,
    }
}

/// A number written as `^[-+]?(\d+\.?\d*|\.\d+)([eE][-+]?\d+)?$`.
pub(crate) fn parse_number(s: &str) -> Option<f64> {
    let b = s.as_bytes();
    let mut i = usize::from(matches!(b.first(), Some(b'-' | b'+')));
    let digits = |i: &mut usize| {
        let start = *i;
        while b.get(*i).is_some_and(u8::is_ascii_digit) {
            *i += 1;
        }
        *i - start
    };
    let whole = digits(&mut i);
    let mut fraction = 0;
    if b.get(i) == Some(&b'.') {
        i += 1;
        fraction = digits(&mut i);
    }
    if whole == 0 && fraction == 0 {
        return None;
    }
    if matches!(b.get(i), Some(b'e' | b'E')) {
        i += 1;
        if matches!(b.get(i), Some(b'-' | b'+')) {
            i += 1;
        }
        if digits(&mut i) == 0 {
            return None;
        }
    }
    if i != b.len() {
        return None;
    }
    s.parse::<f64>().ok().filter(|v| v.is_finite())
}

fn parse_bool(s: &str) -> Option<bool> {
    if s.eq_ignore_ascii_case("true") {
        Some(true)
    } else if s.eq_ignore_ascii_case("false") {
        Some(false)
    } else {
        None
    }
}

/// An ISO 8601 date or datetime, such as `2026-01-02`, `2026-01-02 10:00`,
/// `2026-01-02T10:00:00.5Z` or `2026-01-02T10:00:00+01:00`: microseconds
/// since 1970 in UTC (as written, if there's no offset), and whether it had
/// an offset.
pub(crate) fn parse_datetime(s: &str) -> Option<(i64, bool)> {
    let b = s.as_bytes();
    let num = |from: usize, len: usize| -> Option<u32> {
        let part = b.get(from..from + len)?;
        part.iter()
            .all(u8::is_ascii_digit)
            .then(|| part.iter().fold(0, |n, d| n * 10 + u32::from(d - b'0')))
    };
    if b.len() < 10 || b[4] != b'-' || b[7] != b'-' {
        return None;
    }
    let date =
        jiff::civil::Date::new(num(0, 4)? as i16, num(5, 2)? as i8, num(8, 2)? as i8).ok()?;
    let mut i = 10;
    let mut time = jiff::civil::Time::midnight();
    if matches!(b.get(i), Some(b'T' | b't' | b' ')) {
        if b.get(i + 3) != Some(&b':') {
            return None;
        }
        let (hour, minute) = (num(i + 1, 2)?, num(i + 4, 2)?);
        i += 6;
        let mut second = 0;
        let mut nanos = 0;
        if b.get(i) == Some(&b':') {
            second = num(i + 1, 2)?;
            i += 3;
            if b.get(i) == Some(&b'.') {
                i += 1;
                let start = i;
                while b.get(i).is_some_and(u8::is_ascii_digit) {
                    i += 1;
                }
                if i == start {
                    return None;
                }
                let digits = &s[start..i.min(start + 9)];
                nanos = digits.parse::<u32>().ok()? * 10u32.pow(9 - digits.len() as u32);
            }
        }
        let small = |n: u32| i8::try_from(n).ok();
        time = jiff::civil::Time::new(small(hour)?, small(minute)?, small(second)?, nanos as i32)
            .ok()?;
    }
    let mut offset_seconds = 0i32;
    let offset = i < b.len();
    match b.get(i) {
        None => {}
        Some(b'Z' | b'z') if i + 1 == b.len() => {}
        Some(sign @ (b'+' | b'-')) => {
            let hours = num(i + 1, 2)?;
            let minutes = match b.len() - i {
                3 => 0,
                5 => num(i + 3, 2)?,
                6 if b[i + 3] == b':' => num(i + 4, 2)?,
                _ => return None,
            };
            if minutes > 59 {
                return None;
            }
            offset_seconds = i32::try_from(hours * 3600 + minutes * 60).ok()?;
            if *sign == b'-' {
                offset_seconds = -offset_seconds;
            }
        }
        _ => return None,
    }
    jiff::tz::Offset::from_seconds(offset_seconds).ok()?;
    // Counted from 1970 in civil time, as jiff's instants end on 9999-12-30,
    // and rounded down, so a time just before a daylight saving change stays
    // before it.
    let epoch = jiff::civil::date(1970, 1, 1).at(0, 0, 0, 0);
    let nanos = date.to_datetime(time).duration_since(epoch).as_nanos();
    let micros = i64::try_from(nanos.div_euclid(1000)).ok()?;
    Some((micros - i64::from(offset_seconds) * 1_000_000, offset))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_follow_the_pattern() {
        for (s, v) in [
            ("41", 41.0),
            ("-1.5", -1.5),
            ("+.5", 0.5),
            ("2.", 2.0),
            ("1e3", 1000.0),
        ] {
            assert_eq!(parse_number(s), Some(v), "{s}");
        }
        for s in ["", ".", "1,000", "1e", "nan", "inf", "0x10", " 1", "1.2.3"] {
            assert_eq!(parse_number(s), None, "{s}");
        }
    }

    #[test]
    fn datetimes_with_and_without_offsets() {
        let base = parse_datetime("2026-01-02T10:00:00Z").unwrap();
        assert!(base.1);
        assert_eq!(parse_datetime("2026-01-02T11:00:00+01:00"), Some(base));
        assert_eq!(parse_datetime("2026-01-02T05:00:00-0500"), Some(base));
        assert_eq!(parse_datetime("2026-01-02 10:00"), Some((base.0, false)));
        assert_eq!(
            parse_datetime("2026-01-02T10:00:00.25"),
            Some((base.0 + 250_000, false))
        );
        assert_eq!(
            parse_datetime("2026-01-02"),
            Some((base.0 - 10 * 3_600_000_000, false))
        );
        assert_eq!(
            parse_datetime("1969-12-31T23:59:59.9999999Z"),
            Some((-1, true))
        );
        assert!(parse_datetime("9999-12-31").is_some());
        for s in [
            "2026-13-01",
            "2026-01-02T25:00",
            "2026-01-02T10",
            "20260102",
            "2026-01-02x",
        ] {
            assert_eq!(parse_datetime(s), None, "{s}");
        }
    }
}
