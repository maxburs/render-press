//! What each column holds. Type detection reads a column as numbers,
//! datetimes or bools when more than half of its values are, passing over
//! empty cells and words for missing values. Shared by every chart kind.

mod datetime;
mod duration;
mod flag;
mod misfit;
mod names;
mod number;
mod percent;
mod placeholder;
mod settle;
mod size;

use std::borrow::Cow;
use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{Error, Options, Zone};
use crate::kit::table::{Column, Places, Table};
use crate::plan::names::{has_times_of_day, is_end, is_length, is_size, is_start};
use crate::plan::times::Calendar;
use crate::plan::units::Scale;
use datetime::{clock_cell, datetime_cell, read_datetimes, set_datetimes};
use duration::Duration;
pub(crate) use duration::parse as duration_text;
pub(crate) use flag::{spelled, spelled_flag};
use misfit::{Instead, Misfits, Missing};
pub(crate) use misfit::{LeavesOut, left_out};
use names::Doubt;
pub(crate) use names::{Named, go_together, is_stamp};
pub(crate) use number::{Decimal, parse_number};
use number::{is_integer, number_cell};
pub(crate) use percent::parse as percent_text;
use placeholder::{is_old, is_placeholder, starts_1970, without};
use size::Size;
pub(crate) use size::parse as size_text;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Kind {
    Empty,
    Nested,
    Datetime,
    Number,
    Percent,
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
            Kind::Percent => "percent",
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
    /// What gave its kind, if its values didn't: `ms, from --type`, or `ms,
    /// from its name`.
    pub(crate) given: Option<String>,
    /// The unit in its name, if its numbers were read in it.
    pub(crate) named: Option<Named>,
    /// `--type` names the column, even if only to say what it is already, so
    /// a chart draws it whatever values don't fit.
    pub(crate) asked: bool,
    /// How its datetimes are shown.
    pub(crate) calendar: Calendar,
    /// Every value is written as a whole number.
    pub(crate) integers: bool,
    /// One value per row, `None` where it's empty, missing or a misfit:
    /// numbers; durations in nanoseconds; file sizes in bytes; bools as 0 or
    /// 1; and datetimes in microseconds since 1970-01-01, in UTC or as
    /// written, by their calendar. Other kinds have no values.
    pub(crate) values: Vec<Option<f64>>,
    /// Distinct non-empty values, for strings, times of day, and columns with
    /// values that don't fit, which can be read as written.
    pub(crate) distinct: usize,
    /// Cells that aren't empty.
    pub(crate) present: usize,
    pub(crate) caveats: Caveats,
    /// The cells as read, for labels, ids and lists.
    pub(crate) cells: Vec<Value>,
    /// The rows with dates that stand for missing ones, in order. Their
    /// values are `None`, as an empty cell's is.
    placeholders: Vec<usize>,
    /// Its values don't say whether they're datetimes or durations, so its
    /// kind is a guess until [`TypedColumn::settle`]: every one could stand
    /// for a missing date, or they're clocks in a start or an end.
    pub(crate) undecided: bool,
}

impl TypedColumn {
    /// A column whose cells haven't been read.
    fn unread(name: String, cells: &[Value]) -> TypedColumn {
        TypedColumn {
            name,
            kind: Kind::Empty,
            converted: false,
            given: None,
            named: None,
            asked: false,
            calendar: Calendar::default(),
            integers: false,
            values: Vec::new(),
            distinct: 0,
            present: cells.iter().filter(|c| !is_empty(c)).count(),
            caveats: Caveats::default(),
            cells: Vec::new(),
            placeholders: Vec::new(),
            undecided: false,
        }
    }

    /// The column with its cells, as they were read.
    fn with_cells(mut self, cells: Vec<Value>) -> TypedColumn {
        let labels = self.kind == Kind::String || self.text_quantity() || self.is_undated();
        if labels || self.caveats.misfits.is_some() {
            let present = cells.iter().filter(|c| !is_empty(c));
            let distinct: HashSet<Cow<str>> = present
                .map(|c| c.as_str().map_or_else(|| label(c).into(), Cow::from))
                .collect();
            self.distinct = distinct.len();
        }
        self.cells = cells;
        self
    }

    /// Row `r`'s cell isn't empty, missing or a placeholder, but has no value
    /// of the column's kind.
    pub(crate) fn misfit(&self, r: usize) -> bool {
        self.caveats.misfits.is_some()
            && self.values[r].is_none()
            && !is_gap(&self.cells[r])
            && self.placeholders.binary_search(&r).is_err()
    }

    /// Whether a chart can draw the column without being asked to leave
    /// values out: all of them fit its kind, or `--type` names it. Clocks
    /// that the column's name doesn't say are lengths may be times of day,
    /// so they need `--type` too.
    pub(crate) fn fits(&self) -> bool {
        self.asked || (self.caveats.misfits.is_none() && self.caveats.time_of_day.is_none())
    }

    /// Leaves out the values of the rows given, keeping `integers` true to
    /// the values left.
    pub(crate) fn leave_out(&mut self, rows: &[usize]) {
        if rows.is_empty() {
            return;
        }
        for &r in rows {
            self.values[r] = None;
        }
        self.integers = self.integers
            || (self.cells.iter().zip(&self.values))
                .all(|(cell, v)| v.is_none() || is_integer(cell));
    }

    /// Every row's value of a column whose `distinct` is counted is
    /// different.
    pub(crate) fn unique(&self) -> bool {
        self.distinct == self.present
    }

    /// The first of its clocks, such as `00:01:30`, if they're read as
    /// durations but nothing says they aren't times of day.
    pub(crate) fn unclear_clock(&self) -> Option<&str> {
        let clock = self.caveats.time_of_day.as_deref();
        clock.filter(|_| !self.asked)
    }

    /// Whether it holds times of day with no date.
    pub(crate) fn is_undated(&self) -> bool {
        !self.calendar.has_dates()
    }

    /// How many different days it has, if it holds only dates.
    pub(crate) fn days(&self) -> Option<usize> {
        let times: HashSet<i64> = self.values.iter().flatten().map(|&t| t as i64).collect();
        let starts_day = |t: &i64| self.calendar.starts_day(*t as f64 / 1000.0);
        let dates = self.kind == Kind::Datetime && self.calendar.has_dates();
        (dates && !times.is_empty() && times.iter().all(starts_day)).then_some(times.len())
    }

    pub(crate) fn text_quantity(&self) -> bool {
        self.converted
            && self.named.is_none()
            && self.given.is_none()
            && matches!(self.kind, Kind::Duration | Kind::Filesize | Kind::Percent)
    }

    /// Whether all its values are quantities parsed from text. For
    /// [`TypedColumn::text_quantity`] most are enough, as in `build`, `5m`, `1m`.
    pub(crate) fn only_text_quantities(&self) -> bool {
        self.fits() && self.text_quantity()
    }

    /// Whether its cells can be used as text instead of the kind inferred
    /// from them: values that don't fit, or quantities and grouped numbers
    /// that were parsed from text.
    pub(crate) fn can_be_read_as_text(&self) -> bool {
        !self.fits()
            || self.text_quantity()
            || (self.kind == Kind::Number
                && self.converted
                && self.named.is_none()
                && self.given.is_none()
                && self
                    .cells
                    .iter()
                    .filter(|cell| !is_empty(cell))
                    .all(Value::is_string)
                && self
                    .cells
                    .iter()
                    .filter_map(Value::as_str)
                    .any(|value| value.contains(',')))
    }

    /// Durations, sizes or percents read from text whose values repeat, as
    /// labels such as 1m and 5m or 50% and 99% do: each value is in two rows
    /// on average.
    pub(crate) fn label_like(&self) -> bool {
        self.text_quantity() && self.distinct > 1 && self.distinct * 2 <= self.present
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
    /// Times without an offset read as local times, as others in the
    /// column, or in the other column of a span, have one.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub(crate) local: usize,
    /// The first place times of day jump by more than half a day, and so
    /// may pass midnight: `on line 5, from 23:59:50 to 00:00:10`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) midnight: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) misfits: Option<Misfits>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) missing: Option<Missing>,
    /// Dates that stand for missing ones, such as 0001-01-01.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) placeholders: Option<Missing>,
    /// The values or name could mean something other than their inferred kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) doubt: Option<Doubt>,
    /// A clock such as `10:30:00`, from a column whose name doesn't say
    /// whether its clocks are times of day or durations, so charts leave it
    /// out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) time_of_day: Option<String>,
    /// The first value, such as `2026-01`, of a column of months with no day,
    /// which stay text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) month: Option<String>,
    /// Nushell typed the column as durations, sizes or datetimes beside
    /// other values, which look like plain numbers or text in JSON.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) mix: bool,
    /// Some of a mix's cells are null or missing.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) sparse: bool,
}

impl Caveats {
    pub(crate) fn is_empty(&self) -> bool {
        *self == Caveats::default()
    }

    /// `at's times may pass midnight on line 5, from 23:59:50 to 00:00:10:
    /// add dates if so`.
    pub(crate) fn midnight_warning(&self, column: &str) -> Option<String> {
        let place = self.midnight.as_ref()?;
        Some(format!(
            "{column}'s times may pass midnight {place}: add dates if so"
        ))
    }
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// The help for an error about columns: each column and its kind, and the
/// values that don't fit the type `--type` gave.
pub(crate) fn columns_help(cols: &[TypedColumn]) -> String {
    let columns: Vec<String> = cols
        .iter()
        .map(|c| format!("{} ({})", c.name, c.kind.name()))
        .collect();
    let mut help = format!("columns: {}", columns.join(", "));
    for c in cols.iter().filter(|c| c.asked) {
        if let Some(misfits) = &c.caveats.misfits {
            help.push('\n');
            help.push_str(&misfits.warning(&c.name, c.kind, false));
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
        Value::String(s) if trimmed(s).is_empty() => NO_VALUE.to_owned(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// An empty cell: null, or text with nothing but spaces and tabs.
pub(crate) fn is_empty(cell: &Value) -> bool {
    match cell {
        Value::Null => true,
        Value::String(s) => trimmed(s).is_empty(),
        _ => false,
    }
}

/// A value without the spaces and tabs around it, which are ignored when
/// reading it.
fn trimmed(s: &str) -> &str {
    s.trim_matches([' ', '\t'])
}

/// The words that stand for a missing value, in any case: what tools and
/// languages write, and spreadsheets' errors.
const MISSING: [&str; 22] = [
    "null",
    "none",
    "nil",
    "undefined",
    "na",
    "n/a",
    "nan",
    "-",
    "--",
    "\\N",
    "(null)",
    "unknown",
    "unavailable",
    "#N/A",
    "#NULL!",
    "#DIV/0!",
    "#VALUE!",
    "#REF!",
    "#NAME?",
    "#NUM!",
    "#CALC!",
    "#SPILL!",
];

/// A word for a missing value, which is a gap in a column of any kind but
/// text.
fn is_missing(cell: &Value) -> bool {
    let word = cell.as_str().map(trimmed);
    word.is_some_and(|word| MISSING.iter().any(|m| m.eq_ignore_ascii_case(word)))
}

/// A cell that's a gap in a column of any kind but text.
pub(crate) fn is_gap(cell: &Value) -> bool {
    is_empty(cell) || is_missing(cell)
}

/// A table after type detection, which charts are planned from.
#[derive(Debug, Clone)]
pub(crate) struct TypedTable {
    pub(crate) rows: usize,
    /// The zone to show times in, and to read times without an offset in.
    pub(crate) zone: Zone,
    /// What reading the input left out.
    pub(crate) warnings: Vec<String>,
    /// Where each row is in the input.
    pub(crate) places: Places,
    pub(crate) columns: Vec<TypedColumn>,
}

/// What columns are read by, besides their own names and values.
#[derive(Clone, Copy)]
struct Context<'a> {
    options: &'a Options,
    /// Where each row is in the input.
    places: &'a Places,
    /// The chart draws spans, whose starts and ends may be placeholders for
    /// missing dates.
    spans: bool,
    /// The start of 1970 is as real as the table's other dates.
    old: bool,
}

impl Context<'_> {
    /// The rows whose cells are placeholders for missing dates, where numbers
    /// are Unix times in `unit`, if it's given.
    fn placeholders(&self, cells: &[Value], unit: Option<Scale>) -> Vec<usize> {
        if !self.spans || !self.options.detect_types {
            return Vec::new();
        }
        (0..cells.len())
            .filter(|&r| is_placeholder(&cells[r], unit))
            .filter(|&r| !(self.old && starts_1970(&cells[r])))
            .collect()
    }
}

/// Finds the type of each of the table's columns, from `--type` or else by
/// looking at its values, keeping their cells. In a chart of `spans`, some
/// dates stand for missing ones.
pub(crate) fn type_table(
    table: Table,
    chart: &'static str,
    spans: bool,
    options: &Options,
) -> Result<TypedTable, Error> {
    let fail = |(message, help)| Error {
        chart,
        message,
        help,
    };
    let context = Context {
        options,
        places: &table.places,
        spans,
        old: spans && is_old(&table.columns),
    };
    let given = flag::given(&table.columns, context).map_err(fail)?;
    let units = names::units(&table.columns);
    let columns = table.columns.into_iter().zip(units).zip(given);
    let columns = columns
        .map(|((column, unit), given)| match given {
            Some(given) => given.read(column, context),
            None => Ok(detect(column, unit, context)),
        })
        .collect::<Result<_, _>>()
        .map_err(fail)?;
    Ok(TypedTable {
        rows: table.rows,
        zone: options.zone.clone(),
        warnings: table.warnings,
        places: table.places,
        columns,
    })
}

/// Reads a column as its declared type, or else as the kind most of its
/// values are, with numbers in the unit its name gives.
fn detect(column: Column, unit: Option<Named>, context: Context) -> TypedColumn {
    let Context {
        options, places, ..
    } = context;
    let Column {
        name,
        declared,
        cells,
    } = column;
    let mut typed = TypedColumn::unread(name, &cells);
    if typed.present == 0 {
        return typed.with_cells(cells);
    }
    let mut has_size_text = false;
    let original = cells;
    let placeholders = context.placeholders(&original, None);
    let mut cells = Cow::from(&original);
    match declared.as_deref().and_then(declared_kind) {
        Some(kind) => {
            typed.kind = kind;
            typed.caveats.mix = kind == Kind::Mixed;
            typed.caveats.sparse = typed.caveats.mix && cells.iter().any(Value::is_null);
            // Durations and sizes are JSON numbers, so text among them has
            // no unit, even `150`.
            let fits = |c: &Value| kind == Kind::Number || c.is_number();
            if kind == Kind::Datetime {
                cells = typed.set_placeholders(placeholders, &original);
            }
            read(&mut typed, &cells, fits, &options.zone);
        }
        None => {
            let sizes = if options.detect_types {
                Size::column(&cells, is_size(&typed.name))
            } else {
                Vec::new()
            };
            has_size_text = cells
                .iter()
                .zip(&sizes)
                .any(|(c, size)| size.is_some() && number_cell(c).is_none());
            // Clocks are times of day if the column is named like a time.
            let clocks = options.detect_types && has_times_of_day(&typed.name);
            let infer = |cells| infer(cells, options, sizes.iter().flatten().count(), clocks);
            typed.kind = infer(&original);
            // Placeholders don't say if the others are datetimes.
            if !placeholders.is_empty() {
                let others = without(&original, &placeholders);
                typed.undecided = others.iter().all(is_gap);
                let kind = infer(&others);
                // Nor if they're numbers that a name gives a unit.
                let numbers = kind == Kind::Number && unit.is_some();
                let datetimes = [kind, typed.kind].contains(&Kind::Datetime);
                if !typed.undecided && (numbers || datetimes) {
                    typed.kind = kind;
                }
            }
            if typed.kind == Kind::Datetime {
                cells = typed.set_placeholders(placeholders, &original);
            }
            match typed.kind {
                Kind::Duration => {
                    let values: Vec<_> = cells.iter().map(Duration::cell).collect();
                    typed.caveats.doubt = Duration::doubt(&values, &cells);
                    // Clocks may be times of day unless the name says they're
                    // lengths, which have no other likely meaning.
                    if Duration::clocks(&values) {
                        if is_length(&typed.name) {
                            typed.caveats.doubt = None;
                        } else {
                            let clock = Duration::first_clock(&values);
                            typed.caveats.time_of_day = clock.map(|i| label(&cells[i]));
                        }
                    }
                    typed.values = values
                        .into_iter()
                        .map(|v| v.map(|d| d.nanos as f64))
                        .collect();
                }
                Kind::Filesize => {
                    typed.caveats.doubt = Size::doubt(&sizes, &cells);
                    typed.values = sizes
                        .into_iter()
                        .map(|v| v.map(|s| s.bytes as f64))
                        .collect();
                }
                Kind::Datetime => {
                    read_datetimes(&mut typed, &cells, clocks, places, &options.zone);
                    typed.caveats.doubt = datetime::doubt(&typed, &cells);
                    typed.undecided |= context.spans
                        && (is_start(&typed.name) || is_end(&typed.name))
                        && typed.caveats.doubt.is_some()
                        && datetime::have_seconds(&cells);
                }
                _ => read(&mut typed, &cells, |_| true, &options.zone),
            }
            if typed.kind == Kind::String && options.detect_types {
                typed.caveats.month = datetime::first_month(&cells);
            }
            let text = |(c, v): (&Value, &Option<f64>)| c.is_string() && v.is_some();
            typed.converted = cells.iter().zip(&typed.values).any(text);
        }
    }
    let unit_text = has_size_text
        || cells.iter().any(|c| {
            c.as_str().is_some_and(|s| {
                let text = trimmed(s);
                duration_text(text).is_some() || percent_text(text).is_some()
            })
        });
    // A name's unit reads plain numbers, unless some are written with a
    // unit, which `--type` with the name's unit then reads as written.
    let mut misfit_unit = None;
    if typed.kind == Kind::Number
        && options.detect_types
        && let Some(named) = unit
    {
        if unit_text {
            misfit_unit = Some(named.type_name());
        } else {
            let named = named.sized(&typed.name, &original);
            let missing = context.placeholders(&original, Some(named.unit));
            typed.undecided = named.is_open()
                && !missing.is_empty()
                && without(&original, &missing).iter().all(is_gap);
            if named.unix_times().is_some() {
                cells = typed.set_placeholders(missing, &original);
            }
            named.read(&mut typed, &cells, &options.zone);
            typed.named = Some(named);
        }
    }
    if !typed.values.is_empty() {
        typed.caveats.misfits = Misfits::of(&typed.values, &cells, places);
        let lacks = datetime::lacks(&typed, &cells);
        if let Some(misfits) = &mut typed.caveats.misfits {
            misfits.set_lacks(lacks);
            if let Some(named) = &typed.named {
                let likelier = named.likelier(&cells, &typed.values);
                misfits.set_unit(named.type_name(), likelier);
            } else if let Some(unit) = misfit_unit {
                misfits.set_unit(unit, None);
            }
            let unit = typed.named.is_some() || misfit_unit.is_some();
            if (typed.kind == Kind::Filesize || unit)
                && let Some(instead) = size::instead(&typed.values, &cells, unit)
            {
                misfits.set_instead(instead);
            }
            // Clocks that are all durations, such as 45:10 beside 12:30.
            let duration = |c: &Value| is_gap(c) || duration::flagged(c).is_some();
            if !typed.calendar.has_dates() && cells.iter().all(duration) {
                misfits.set_instead(Instead::Durations);
                typed.caveats.doubt = None;
            }
        }
        typed.caveats.missing = Missing::of(&cells);
    }
    drop(cells);
    typed.with_cells(original)
}

/// Sets a column's values to the cells of its kind that `fits` allows.
fn read(typed: &mut TypedColumn, cells: &[Value], fits: impl Fn(&Value) -> bool, zone: &Zone) {
    match typed.kind {
        Kind::Number | Kind::Duration | Kind::Filesize => {
            let value = |c| number_cell(c).filter(|_| fits(c));
            typed.values = cells.iter().map(value).collect();
            let mut values = cells.iter().zip(&typed.values);
            typed.integers = values.all(|(c, v)| v.is_none() || is_integer(c));
        }
        Kind::Datetime => {
            let parsed = cells.iter().map(datetime_cell).collect();
            set_datetimes(typed, parsed, zone);
        }
        Kind::Bool => typed.values = cells.iter().map(bool_cell).collect(),
        Kind::Percent => typed.values = cells.iter().map(|c| percent::cell(c, false)).collect(),
        Kind::Empty | Kind::Nested | Kind::String | Kind::Mixed => {}
    }
}

/// The kind a type the module declares fixes, or `None` to look at the
/// values, as for strings, which may hold numbers or dates. The types are
/// named as in Nushell, or `mixed` for durations, sizes or datetimes beside
/// other values, whose JSON would look like plain numbers or text.
fn declared_kind(declared: &str) -> Option<Kind> {
    match declared {
        "int" | "float" | "number" => Some(Kind::Number),
        "duration" => Some(Kind::Duration),
        "filesize" => Some(Kind::Filesize),
        "datetime" => Some(Kind::Datetime),
        "bool" => Some(Kind::Bool),
        "nothing" => Some(Kind::Empty),
        "mixed" => Some(Kind::Mixed),
        _ if ["list", "record", "table"]
            .iter()
            .any(|t| declared.starts_with(t)) =>
        {
            Some(Kind::Nested)
        }
        _ => None,
    }
}

/// The kind of a column whose type isn't known: the one more than half of
/// its values read as, or else text if they all are. Empty cells and words
/// for missing values don't count. With `clocks`, times of day are
/// datetimes. Without type detection, it's the one JSON type all its values
/// have.
fn infer(cells: &[Value], options: &Options, sizes: usize, clocks: bool) -> Kind {
    if cells.iter().any(|c| c.is_array() || c.is_object()) {
        return Kind::Nested;
    }
    let detect = options.detect_types;
    let ignored = if detect { is_gap } else { is_empty };
    let (mut values, mut texts) = (0, 0);
    let (mut datetimes, mut numbers, mut percents, mut durations, mut bools) = (0, 0, 0, 0, 0);
    for cell in cells.iter().filter(|c| !ignored(c)) {
        values += 1;
        let is_text = cell.is_string();
        texts += usize::from(is_text);
        if is_text && !detect {
            continue;
        }
        let clock = clocks && clock_cell(cell).is_some();
        datetimes += usize::from(clock || datetime_cell(cell).is_some());
        numbers += usize::from(number_cell(cell).is_some());
        percents += usize::from(detect && percent::cell(cell, false).is_some());
        durations += usize::from(detect && Duration::cell(cell).is_some());
        bools += usize::from(bool_cell(cell).is_some());
    }
    let enough = if detect {
        values / 2 + 1
    } else {
        values.max(1)
    };
    [
        (Kind::Datetime, datetimes),
        (Kind::Number, numbers),
        (Kind::Percent, percents),
        (Kind::Duration, durations),
        (Kind::Filesize, sizes),
        (Kind::Bool, bools),
    ]
    .into_iter()
    .rev()
    .max_by_key(|&(_, count)| count)
    .filter(|&(_, count)| count >= enough)
    .map_or(
        if texts == values {
            Kind::String
        } else {
            Kind::Mixed
        },
        |(kind, _)| kind,
    )
}

fn bool_cell(cell: &Value) -> Option<f64> {
    match cell {
        Value::Bool(b) => Some(f64::from(u8::from(*b))),
        Value::String(s) => parse_bool(trimmed(s)).map(|b| f64::from(u8::from(b))),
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
