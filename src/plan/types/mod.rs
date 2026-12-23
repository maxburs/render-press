//! What each column holds. Type detection reads numbers, datetimes and bools
//! out of text when every non-empty value reads as one; only `""` and null
//! count as empty. Shared by every chart kind.

mod almost;
mod datetime;
mod number;

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{Options, Zone, names};
use crate::kit::table::{Column, Table};
pub(crate) use almost::Almost;
use almost::almost;
use datetime::{parse_datetime, set_datetimes};
pub(crate) use number::parse_number;
use number::{is_integer, number_cell};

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

    /// No value is below the one before it, passing over empty cells.
    pub(crate) fn is_sorted(&self) -> bool {
        self.values.iter().flatten().is_sorted()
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
fn bool_cell(cell: &Value) -> Option<f64> {
    match cell {
        Value::Bool(b) => Some(f64::from(u8::from(*b))),
        Value::String(s) => parse_bool(s).map(|b| f64::from(u8::from(b))),
        _ => None,
    }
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
