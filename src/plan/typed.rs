//! What each column holds. Type detection reads numbers, datetimes and bools
//! out of text when every non-empty value reads as one; only `""` and null
//! count as empty. Shared by every chart kind.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{Options, Zone, names};
use crate::kit::table::{Column, Table};

/// The most words an [`Almost`] lists.
const WORDS_LISTED: usize = 3;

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

/// A column after type detection, with its cells as read.
#[derive(Debug, Clone)]
pub(crate) struct TypedColumn {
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
    pub(crate) caveats: Caveats,
    /// The cells as read, for labels, ids and lists.
    pub(crate) cells: Vec<Value>,
}

impl TypedColumn {
    /// Leaves out the values of the rows given, keeping `integers` true to
    /// the values left.
    pub(crate) fn leave_out(&mut self, rows: &[usize]) {
        if rows.is_empty() {
            return;
        }
        for &r in rows {
            self.values[r] = None;
        }
        self.integers =
            (self.cells.iter().zip(&self.values)).all(|(cell, v)| v.is_none() || is_integer(cell));
    }

    /// Every row's value of a string column is different.
    pub(crate) fn unique(&self) -> bool {
        self.distinct == self.present
    }
}

/// How type detection read a column, where the chart may differ from what
/// was meant, for warnings.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Caveats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) almost: Option<Almost>,
    /// Times without an offset read as local times, as others in the
    /// column, or in the other column of a span, have one.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub(crate) local: usize,
}

impl Caveats {
    pub(crate) fn is_empty(&self) -> bool {
        *self == Caveats::default()
    }
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// A column kept as text by a few words among numbers or datetimes, such as
/// Home Assistant's `unavailable`: most of its values are one kind, and the
/// rest are words without digits.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Almost {
    /// [`Kind::Number`] or [`Kind::Datetime`].
    pub(crate) kind: Kind,
    /// Cells holding words.
    pub(crate) words: usize,
    /// The most common words, up to [`WORDS_LISTED`].
    pub(crate) listed: Vec<String>,
    /// There are more words than those listed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) more: bool,
    /// The column is [`Kind::Mixed`], as JSON numbers among strings are.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) mixed: bool,
    /// Some cells are null, perhaps from records without the column.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) sparse: bool,
}

impl Almost {
    /// `state is text because 12 values aren't numbers: unavailable, unknown`.
    pub(crate) fn warning(&self, column: &str) -> String {
        let (because, listed) = self.because();
        format!("{column} {because}: {listed}")
    }

    /// The warning and how to empty the words, for an error's help.
    fn help(&self, column: &str) -> String {
        let (because, listed) = self.because();
        let them = if self.words == 1 { "it" } else { "them" };
        format!(
            "{column} {because} ({listed}); empty {them} first, for example with `{}` in Nushell",
            self.cleanup(column)
        )
    }

    /// `is text because 12 values aren't numbers`, and the words listed.
    fn because(&self) -> (String, String) {
        let kind = self.kind.name();
        let is = if self.mixed { "mixed" } else { "text" };
        let because = if self.words == 1 {
            format!("is {is} because 1 value isn't a {kind}")
        } else {
            format!("is {is} because {} values aren't {kind}s", self.words)
        };
        // Quoted when they'd blur the list, as `"N/A, pending"` or `" "`.
        let mut listed: Vec<String> = self
            .listed
            .iter()
            .map(|w| {
                if w.contains(',') || w.trim() != w || w.chars().any(char::is_control) {
                    format!("{w:?}")
                } else {
                    w.clone()
                }
            })
            .collect();
        if self.more {
            listed.push("…".to_owned());
        }
        (because, listed.join(", "))
    }

    /// How to empty the words in Nushell: `update state { try { into float } }`.
    /// `into datetime` would read words such as `now` as times, so a
    /// datetime column's words are emptied by name, or as values without
    /// digits when there are more than are listed.
    fn cleanup(&self, column: &str) -> String {
        let bare = column.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
            && column
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_');
        let mut path = if bare {
            column.to_owned()
        } else {
            format!("{column:?}")
        };
        if self.sparse {
            path.push('?');
        }
        match self.kind {
            Kind::Datetime if self.more => {
                format!("update {path} {{ try {{ if $in =~ '\\d' {{ $in }} }} }}")
            }
            Kind::Datetime => {
                let words: Vec<String> = self.listed.iter().map(|w| format!("{w:?}")).collect();
                format!(
                    "update {path} {{ if $in not-in [{}] {{ $in }} }}",
                    words.join(" ")
                )
            }
            _ => format!("update {path} {{ try {{ into float }} }}"),
        }
    }
}

/// Whether a text or mixed column is almost all one kind, as [`Almost`]
/// says: more values of that kind than words.
fn almost(cells: &[Value], present: usize, mixed: bool) -> Option<Almost> {
    let (mut numbers, mut datetimes, mut words) = (0, 0, 0);
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for cell in cells.iter().filter(|c| !is_empty(c)) {
        match cell {
            Value::Number(_) => numbers += 1,
            Value::String(s) if parse_number(s).is_some() => numbers += 1,
            Value::String(s) if parse_datetime(s).is_some() => datetimes += 1,
            Value::String(s) if !s.bytes().any(|b| b.is_ascii_digit()) => {
                words += 1;
                if words * 2 >= present {
                    return None;
                }
                *counts.entry(s).or_default() += 1;
            }
            _ => return None,
        }
    }
    let kind = match (numbers, datetimes) {
        (n, 0) if n > words => Kind::Number,
        (0, d) if d > words => Kind::Datetime,
        _ => return None,
    };
    if words == 0 {
        return None;
    }
    let mut common: Vec<(&str, usize)> = counts.into_iter().collect();
    common.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    Some(Almost {
        kind,
        words,
        more: common.len() > WORDS_LISTED,
        listed: common
            .iter()
            .take(WORDS_LISTED)
            .map(|(w, _)| (*w).to_owned())
            .collect(),
        mixed,
        sparse: cells.iter().any(Value::is_null),
    })
}

/// The help for an error about columns: each column and its kind, and how
/// to clean any kept as text by a few words.
pub(crate) fn columns_help(cols: &[TypedColumn]) -> String {
    let columns: Vec<String> = cols
        .iter()
        .map(|c| format!("{} ({})", c.name, c.kind.name()))
        .collect();
    let mut help = format!("columns: {}", columns.join(", "));
    for c in cols {
        if let Some(almost) = &c.caveats.almost {
            help.push('\n');
            help.push_str(&almost.help(&c.name));
        }
    }
    help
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

/// A table after type detection, which charts are planned from.
#[derive(Debug, Clone)]
pub(crate) struct TypedTable {
    pub(crate) rows: usize,
    /// The zone to show times in, and to read times without an offset in.
    pub(crate) zone: Zone,
    /// What reading the input left out.
    pub(crate) warnings: Vec<String>,
    pub(crate) columns: Vec<TypedColumn>,
}

/// Detects the type of each of the table's columns, keeping their cells.
pub(crate) fn detect_table(table: Table, options: &Options) -> TypedTable {
    TypedTable {
        rows: table.rows,
        zone: options.zone.clone(),
        warnings: table.warnings,
        columns: table
            .columns
            .into_iter()
            .map(|c| detect(c, options))
            .collect(),
    }
}

fn detect(column: Column, options: &Options) -> TypedColumn {
    let present = column.cells.iter().filter(|c| !is_empty(c)).count();
    let mut typed = TypedColumn {
        name: column.name,
        kind: Kind::Empty,
        converted: false,
        naive: false,
        integers: false,
        values: Vec::new(),
        distinct: 0,
        present,
        caveats: Caveats::default(),
        cells: Vec::new(),
    };
    if present == 0 {
        typed.cells = column.cells;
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
    typed.cells = column.cells;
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

fn infer(typed: &mut TypedColumn, cells: &[Value], options: &Options) {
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
        // ID columns are labels, whatever they hold.
        Kind::String | Kind::Mixed if options.detect_types && !names::is_id(&typed.name) => {
            typed.caveats.almost = almost(cells, typed.present, kind == Kind::Mixed);
        }
        _ => {}
    }
}

/// Reads datetimes. In a column where some have an offset, those without
/// are local times in `zone`.
fn set_datetimes(typed: &mut TypedColumn, cells: &[Value], zone: &Zone) {
    let parsed: Vec<Option<(i64, bool)>> = cells
        .iter()
        .map(|cell| parse_datetime(cell.as_str()?))
        .collect();
    let offsets = parsed.iter().flatten().any(|&(_, offset)| offset);
    if offsets {
        typed.caveats.local = parsed.iter().flatten().filter(|&&(_, o)| !o).count();
    }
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
