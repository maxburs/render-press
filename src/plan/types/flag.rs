//! `--type`, which says how to read a column.

use std::borrow::Cow;

use serde_json::Value;

use super::datetime::{self, datetime_cell, read_datetimes, set_datetimes, unix_cell};
use super::misfit::{Misfits, Missing};
use super::names::{Named, units, unix_unit};
use super::number::{has_text_after, number_cell, parse_number, read_numbers};
use super::{
    Context, Kind, TypedColumn, bool_cell, columns_help, declared_kind, detect, is_empty, label,
};
use crate::kit::table::Column;
use crate::plan::units::{Quantity, Scale};

/// The types, as an error lists them.
const TYPES: &str = "types: number, percent, duration, filesize, datetime, bool or string; \
     the unit of bare numbers, such as ms, s, min, h, day, B, MB or MiB; \
     or, for Unix times, unix, unix-ms, unix-us or unix-ns";

/// How to read a column's values.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Reading {
    Number,
    Percent,
    Duration,
    Filesize,
    /// Durations or sizes, with bare numbers in this unit.
    Unit(Scale),
    Datetime,
    /// Unix times, in this unit.
    Unix(Scale),
    Bool,
    String,
}

impl Reading {
    fn named(name: &str) -> Option<Reading> {
        Some(match name.to_ascii_lowercase().as_str() {
            "number" => Reading::Number,
            "percent" => Reading::Percent,
            "duration" => Reading::Duration,
            "filesize" => Reading::Filesize,
            "datetime" => Reading::Datetime,
            "unix" => Reading::Unix(Scale::named("s")?),
            "unix-ms" => Reading::Unix(Scale::named("ms")?),
            "unix-us" => Reading::Unix(Scale::named("us")?),
            "unix-ns" => Reading::Unix(Scale::named("ns")?),
            "bool" => Reading::Bool,
            "string" => Reading::String,
            _ => Reading::Unit(Scale::named(name)?),
        })
    }

    fn kind(self) -> Kind {
        match self {
            Reading::Number => Kind::Number,
            Reading::Percent => Kind::Percent,
            Reading::Duration => Kind::Duration,
            Reading::Filesize => Kind::Filesize,
            Reading::Unit(unit) => unit.kind,
            Reading::Datetime | Reading::Unix(_) => Kind::Datetime,
            Reading::Bool => Kind::Bool,
            Reading::String => Kind::String,
        }
    }
}

/// A column's type, from the flag.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Given {
    column: String,
    /// The type's name, as given.
    name: String,
    reading: Reading,
}

/// A mistake in the flag: the message, and any help.
pub(super) type Mistake = (String, Option<String>);

/// The flag that gives `column` the type `name`, spelled for both bash and
/// Nushell: `--type took=ms`, or `--type 'Duration (ms)=ms'`.
pub(crate) fn spelled(column: &str, name: &str) -> String {
    spelled_flag("--type", &format!("{column}={name}"))
}

/// A flag and its value, quoted if the value needs it in bash or Nushell:
/// `--y cpu,mem`, or `--y 'window size,mem'`.
pub(crate) fn spelled_flag(flag: &str, value: &str) -> String {
    let plain = |c: char| c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | '/' | '=' | ',');
    let quote = if value.chars().all(plain) {
        ""
    } else if value.contains('\'') {
        "\""
    } else {
        "'"
    };
    format!("{flag} {quote}{value}{quote}")
}

/// Each column's type from the flags given, in the table's order.
pub(super) fn given(table: &[Column], context: Context) -> Result<Vec<Option<Given>>, Mistake> {
    let mut columns: Vec<Option<Given>> = vec![None; table.len()];
    let is_column = |name: &str| table.iter().any(|c| c.name == name);
    for flag in &context.options.types {
        for given in parse(flag, is_column)? {
            if !is_column(&given.column) {
                let columns: Vec<TypedColumn> = (table.iter().cloned().zip(units(table)))
                    .map(|(c, unit)| detect(c, unit, context))
                    .collect();
                return Err((
                    format!("{}: no column named '{}'", given.spelled(), given.column),
                    Some(columns_help(&columns)),
                ));
            }
            // All of them, as a CSV header can repeat a name.
            let named = columns.iter_mut().zip(table);
            for (column, _) in named.filter(|(_, c)| c.name == given.column) {
                if let Some(other) = column
                    && other.reading != given.reading
                {
                    let (column, one, two) = (&given.column, &other.name, &given.name);
                    return Err((
                        format!("--type: {column} is given two types, {one} and {two}"),
                        None,
                    ));
                }
                *column = Some(given.clone());
            }
        }
    }
    Ok(columns)
}

/// The columns and types in one flag: `dist=number,took=ms`. A column's name
/// can have commas and `=` too, as in `http{code="200",method="get"}`, so
/// each piece ends at the first comma that leaves a column's name before its
/// last `=`, or if none does, at the first that leaves any name.
fn parse(flag: &str, is_column: impl Fn(&str) -> bool) -> Result<Vec<Given>, Mistake> {
    let mut given = Vec::new();
    let mut start = 0;
    while let Some(rest) = flag.get(start..) {
        let ends = rest.match_indices(',').map(|(i, _)| i).chain([rest.len()]);
        let mut pieces = ends.filter_map(|end| Some((end, rest[..end].rsplit_once('=')?)));
        let Some(first) = pieces.next() else {
            return Err((
                format!("--type '{rest}' has no type"),
                Some("give the type after an =, as in --type took=ms".to_owned()),
            ));
        };
        let named = |&(_, (column, _)): &(usize, (&str, &str))| is_column(column);
        let found = if named(&first) {
            None
        } else {
            pieces.find(named)
        };
        let (end, (column, name)) = found.unwrap_or(first);
        given.push(Given {
            column: column.to_owned(),
            name: name.to_owned(),
            reading: Reading::named(name).ok_or_else(|| unknown(column, name))?,
        });
        start += end + 1;
    }
    Ok(given)
}

fn unknown(column: &str, name: &str) -> Mistake {
    let flag = spelled(column, name);
    if name.eq_ignore_ascii_case("m") {
        return (
            format!("{flag}: {name} may be minutes, meters or millions"),
            Some("use min for minutes, or number for any others".to_owned()),
        );
    }
    (
        format!("{flag}: no type named '{name}'"),
        Some(TYPES.to_owned()),
    )
}

/// A command that converts a column in Nushell: `update took { into int }`.
/// It passes over values it can't convert: those a `sparse` column has none
/// of, and any others in one where it `fails`.
pub(super) fn nu_update(column: &str, convert: &str, sparse: bool, fails: bool) -> String {
    let path = nu_path(column, sparse);
    if sparse || fails {
        format!("update {path} {{ try {{ {convert} }} }}")
    } else {
        format!("update {path} {{ {convert} }}")
    }
}

/// A column's path in Nushell, quoted if it needs to be, and optional if
/// some records don't have it: `"load avg"?`.
fn nu_path(column: &str, sparse: bool) -> String {
    let bare = column.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && (column.chars()).all(|c| c.is_ascii_alphanumeric() || c == '_');
    let optional = if sparse { "?" } else { "" };
    if bare {
        format!("{column}{optional}")
    } else {
        format!("{column:?}{optional}")
    }
}

impl Given {
    fn spelled(&self) -> String {
        spelled(&self.column, &self.name)
    }

    /// How `--explain` says where the type came from: `ms, from --type`,
    /// or `from --type` when the type's name is the kind's.
    fn explained(&self) -> String {
        if self.reading == Reading::Percent {
            return "%, from --type".to_owned();
        }
        if self.name.eq_ignore_ascii_case(self.reading.kind().name()) {
            "from --type".to_owned()
        } else {
            format!("{}, from --type", self.name)
        }
    }

    /// Whether a column Nushell typed as `declared` is what the flag says
    /// already. Fails if Nushell typed it as something else to convert.
    pub(super) fn is_already(&self, column: &Column, declared: Kind) -> Result<bool, Mistake> {
        let to = self.reading.kind();
        let is = match declared {
            Kind::Duration | Kind::Filesize | Kind::Datetime if declared == to => return Ok(true),
            Kind::Duration | Kind::Filesize | Kind::Datetime => {
                format!("is a {} in Nushell", declared.name())
            }
            Kind::Mixed => "has a mix of types in Nushell".to_owned(),
            _ => return Ok(false),
        };
        let convert = match (declared, to) {
            (Kind::Duration, Kind::Number) => "$in / 1sec",
            (Kind::Datetime, Kind::String) => "format date '%+'",
            (Kind::Mixed, _) | (_, Kind::String) => "into string",
            _ => "into int",
        };
        // These don't fit whole numbers, so they need another type after.
        let then = match (declared, self.reading) {
            (Kind::Datetime, _) if to == Kind::Duration => Some("ns"),
            (Kind::Duration, _) if to == Kind::Datetime => Some("unix-ns"),
            (Kind::Filesize, Reading::Duration) => Some("ms"),
            (Kind::Filesize, Reading::Datetime) => Some("unix"),
            _ => None,
        };
        let then = then.filter(|name| !self.name.eq_ignore_ascii_case(name));
        let then = then.map(|name| {
            let flag = spelled(&self.column, name);
            format!(", then say what its numbers are, as in {flag}")
        });
        let sparse = column.cells.iter().any(Value::is_null);
        // Datetimes are text in JSON too.
        let is_text =
            |c: &Value| c.is_string() && (declared != Kind::Datetime || datetime_cell(c).is_none());
        let fails = convert != "into string" && column.cells.iter().any(is_text);
        let update = nu_update(&self.column, convert, sparse, fails);
        Err((
            format!("{}: {} {is}", self.spelled(), self.column),
            Some(format!(
                "convert it first, for example with `{update}`{}",
                then.unwrap_or_default()
            )),
        ))
    }

    /// Reads the column as the flag says. Fails if none of its values fit,
    /// or if Nushell typed it as something else to convert.
    pub(super) fn read(&self, column: Column, context: Context) -> Result<TypedColumn, Mistake> {
        let Context {
            places, options, ..
        } = context;
        let declared = column.declared.as_deref().and_then(declared_kind);
        if let Some(declared) = declared
            && self.is_already(&column, declared)?
        {
            let mut typed = detect(column, None, context);
            typed.asked = true;
            return Ok(typed);
        }
        let mut original = column.cells;
        let mut typed = TypedColumn::unread(column.name, &original);
        typed.asked = true;
        if typed.present == 0 {
            return Ok(typed.with_cells(original));
        }
        if self.reading == Reading::String {
            typed.kind = Kind::String;
            typed.given = Some(self.explained());
            for cell in original.iter_mut().filter(|c| !is_empty(c)) {
                *cell = Value::String(label(cell));
            }
            return Ok(typed.with_cells(original));
        }
        let cells = match self.reading {
            Reading::Datetime => {
                typed.set_placeholders(context.placeholders(&original, None), &original)
            }
            Reading::Unix(unit) => {
                typed.set_placeholders(context.placeholders(&original, Some(unit)), &original)
            }
            _ => Cow::from(&original),
        };
        let kind = self.reading.kind();
        typed.kind = kind;
        typed.given = Some(self.explained());
        match self.reading {
            Reading::Number => (typed.values, typed.integers) = read_numbers(&cells),
            Reading::Percent => {
                typed.values = cells
                    .iter()
                    .map(|c| super::percent::cell(c, true))
                    .collect();
            }
            Reading::Duration => {
                typed.values = cells.iter().map(super::duration::flagged).collect();
            }
            Reading::Filesize | Reading::Unit(_) => {
                let unit = match self.reading {
                    Reading::Unit(unit) => unit,
                    _ => Scale::BYTES,
                };
                typed.named = Named::confirmed(&typed.name, unit);
                let read = |cell: &Value| Quantity::in_cell(cell, kind, Some(unit));
                typed.values = cells.iter().map(read).collect();
            }
            Reading::Datetime => {
                read_datetimes(&mut typed, &cells, true, places, &options.zone);
            }
            Reading::Unix(unit) => {
                let parsed = cells.iter().map(|c| unix_cell(c, unit)).collect();
                set_datetimes(&mut typed, parsed, &options.zone);
            }
            Reading::Bool => typed.values = cells.iter().map(read_bool).collect(),
            Reading::String => {}
        }
        if typed.values.iter().any(Option::is_some) {
            let lacks = datetime::lacks(&typed, &cells);
            typed.caveats.misfits = Misfits::of(&typed.values, &cells, places);
            if let Some(misfits) = &mut typed.caveats.misfits {
                misfits.set_lacks(lacks);
            }
            typed.caveats.missing = Missing::of(&cells);
            drop(cells);
            return Ok(typed.with_cells(original));
        }
        // Words for missing values too, so that the message has every value.
        let present = (0..cells.len()).filter(|&r| !is_empty(&cells[r]));
        let Some(misfits) = Misfits::in_rows(present, &cells, places) else {
            drop(cells);
            return Ok(typed.with_cells(original));
        };
        let kind = kind.name();
        let none = if misfits.count == 1 {
            format!("its only value isn't a {kind}")
        } else {
            format!("none of its {} values is a {kind}", misfits.count)
        };
        Err((
            format!("{}: {none}, {}", self.spelled(), misfits.place()),
            self.help(&cells),
        ))
    }

    /// What to try when none of the values fit.
    fn help(&self, cells: &[Value]) -> Option<String> {
        let present = || cells.iter().filter(|c| !is_empty(c));
        let numbers = present().map(|cell| match cell {
            Value::String(s) => parse_number(s.trim()),
            _ => number_cell(cell),
        });
        let numbers: Option<Vec<f64>> = numbers.collect();
        let all_numbers = numbers.is_some();
        let unix = || {
            let (unit, name) = unix_unit(numbers?)?;
            Some((unit, spelled(&self.column, name)))
        };
        match self.reading {
            Reading::Datetime => {
                let (unit, flag) = unix()?;
                Some(format!("for Unix times in {unit}, use {flag}"))
            }
            Reading::Unix(_) => {
                let (unit, flag) = unix()?;
                Some(format!("is the unit right? For {unit}, use {flag}"))
            }
            Reading::Duration if all_numbers => {
                let flag = spelled(&self.column, "ms");
                Some(format!("for bare numbers, give their unit, as in {flag}"))
            }
            Reading::Number if present().all(has_text_after) => Some(
                "text after the numbers is dropped if it's the same in more than half of them"
                    .to_owned(),
            ),
            _ => None,
        }
    }
}

/// A cell as `--type`'s `bool` reads it.
fn read_bool(cell: &Value) -> Option<f64> {
    match cell {
        Value::String(s) => match s.trim().to_ascii_lowercase().as_str() {
            "true" | "yes" | "on" | "1" => Some(1.0),
            "false" | "no" | "off" | "0" => Some(0.0),
            _ => None,
        },
        Value::Number(_) => number_cell(cell).filter(|&v| v == 0.0 || v == 1.0),
        _ => bool_cell(cell),
    }
}
