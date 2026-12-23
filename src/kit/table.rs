//! Reads a table from CSV, a JSON array of records, or JSON Lines.

use std::cmp::Ordering;
use std::fmt;

use serde_json::Value;

/// A table, column by column. Every column has a cell for every row, and a
/// missing value is `Value::Null`. Cells from CSV are all strings.
#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    pub columns: Vec<Column>,
    pub rows: usize,
    pub places: Places,
    /// What reading the input left out, such as CSV fields past the
    /// header's columns.
    pub warnings: Vec<String>,
}

/// Where each row is in the input, for messages.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Places {
    /// Rows of a list, counted from 0 as Nushell counts them.
    #[default]
    Rows,
    /// The line each row starts on, counted from 1 as editors count them.
    Lines(Vec<usize>),
}

impl Places {
    /// `on line 4` or `in row 1`.
    pub(crate) fn of(&self, row: usize) -> String {
        match self {
            Places::Rows => format!("in row {row}"),
            Places::Lines(lines) => format!("on line {}", lines[row]),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Column {
    pub name: String,
    /// The type the source declared, if any, such as `duration` or
    /// `filesize`, which plain JSON can't tell from a number.
    pub declared: Option<String>,
    pub cells: Vec<Value>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Error(pub String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

/// Reads a table, telling the format from the first character: `[` is a
/// JSON array of records, `{` is JSON Lines, and anything else is CSV with a
/// header row.
pub fn read(bytes: &[u8]) -> Result<Table, Error> {
    let text =
        std::str::from_utf8(bytes).map_err(|_| Error("the input isn't UTF-8 text".into()))?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    match text.trim_start().chars().next() {
        None => Err(Error("no input: pass a file, or pipe a table in".into())),
        Some('[') => {
            let values: Vec<Value> = serde_json::from_str(text)
                .map_err(|e| Error(format!("the input isn't valid JSON: {e}")))?;
            from_records(values)
        }
        Some('{') => {
            let mut records = serde_json::Deserializer::from_str(text).into_iter::<Value>();
            let mut counter = LineCounter::new(text);
            let (mut values, mut lines) = (Vec::new(), Vec::new());
            loop {
                let rest = text[records.byte_offset()..].trim_start();
                let Some(value) = records.next() else { break };
                values.push(value.map_err(|e| {
                    Error(format!("the input isn't valid JSON or JSON Lines: {e}"))
                })?);
                lines.push(counter.line_at(text.len() - rest.len()));
            }
            let mut table = from_records(values)?;
            table.places = Places::Lines(lines);
            Ok(table)
        }
        Some(_) => from_csv(text),
    }
}

/// Columns come in the order they're first seen, so a column that only later
/// records have still gets a place.
pub fn from_records(values: Vec<Value>) -> Result<Table, Error> {
    let rows = values.len();
    let mut columns: Vec<Column> = Vec::new();
    for (row, value) in values.into_iter().enumerate() {
        let Value::Object(record) = value else {
            return Err(Error(format!(
                "expected a list of records, but item {row} is {}",
                json_type(&value)
            )));
        };
        for (name, cell) in record {
            let column = match columns.iter().position(|c| c.name == name) {
                Some(i) => &mut columns[i],
                None => {
                    columns.push(Column {
                        name,
                        declared: None,
                        cells: vec![Value::Null; rows],
                    });
                    columns.last_mut().unwrap()
                }
            };
            column.cells[row] = cell;
        }
    }
    Ok(Table {
        columns,
        rows,
        places: Places::Rows,
        warnings: Vec::new(),
    })
}

fn from_csv(text: &str) -> Result<Table, Error> {
    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .from_reader(text.as_bytes());
    let bad = |e: csv::Error| Error(format!("the input isn't valid CSV: {e}"));
    let names: Vec<String> = reader
        .headers()
        .map_err(bad)?
        .iter()
        .map(str::to_owned)
        .collect();
    let mut columns: Vec<Column> = names
        .into_iter()
        .map(|name| Column {
            name,
            declared: None,
            cells: Vec::new(),
        })
        .collect();
    let mut counter = LineCounter::new(text);
    let mut lines = Vec::new();
    // The lines of rows with more fields than the header, and with fewer.
    let (mut long, mut short) = (Vec::new(), Vec::new());
    for record in reader.records() {
        let record = record.map_err(bad)?;
        // The reader's position is the end of the previous record, so skip
        // the line breaks and blank lines between them.
        let end = record.position().map_or(0, |p| p.byte() as usize);
        let rest = text[end..].trim_start_matches(['\r', '\n']);
        let line = counter.line_at(text.len() - rest.len());
        lines.push(line);
        match record.len().cmp(&columns.len()) {
            Ordering::Greater => long.push(line),
            Ordering::Less => short.push(line),
            Ordering::Equal => {}
        }
        for (i, column) in columns.iter_mut().enumerate() {
            column.cells.push(
                record
                    .get(i)
                    .map_or(Value::Null, |s| Value::String(s.to_owned())),
            );
        }
    }
    let mut warnings = Vec::new();
    if let Some(first) = long.first() {
        let rows = match long.len() {
            1 => format!("1 row on line {first}"),
            n => format!("{n} rows, first on line {first}"),
        };
        let header = if columns.len() == 1 {
            "1 header column".to_owned()
        } else {
            format!("{} header columns", columns.len())
        };
        warnings.push(format!("left out fields past the {header} in {rows}"));
    }
    if let Some(first) = short.first() {
        warnings.push(match short.len() {
            1 => format!(
                "1 row on line {first} has fewer fields than the header, \
                 so its last columns are empty"
            ),
            n => format!(
                "{n} rows, first on line {first}, have fewer fields than the header, \
                 so their last columns are empty"
            ),
        });
    }
    Ok(Table {
        columns,
        rows: lines.len(),
        places: Places::Lines(lines),
        warnings,
    })
}

/// Counts lines from 1, for offsets that only grow.
struct LineCounter<'a> {
    text: &'a [u8],
    offset: usize,
    line: usize,
}

impl LineCounter<'_> {
    fn new(text: &str) -> LineCounter<'_> {
        LineCounter {
            text: text.as_bytes(),
            offset: 0,
            line: 1,
        }
    }

    fn line_at(&mut self, offset: usize) -> usize {
        // Lines can also end with \r\n, or with just \r in old Mac files.
        let ends = |&i: &usize| match self.text[i] {
            b'\n' => true,
            b'\r' => self.text.get(i + 1) != Some(&b'\n'),
            _ => false,
        };
        self.line += (self.offset..offset).filter(ends).count();
        self.offset = offset;
        self.line
    }
}

fn json_type(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "a bool",
        Value::Number(_) => "a number",
        Value::String(_) => "a string",
        Value::Array(_) => "a list",
        Value::Object(_) => "a record",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn cells(table: &Table, name: &str) -> Vec<Value> {
        table
            .columns
            .iter()
            .find(|c| c.name == name)
            .unwrap()
            .cells
            .clone()
    }

    #[test]
    fn csv_cells_are_strings() {
        let table = read(b"date,n\n2026-01-01,3\n2026-01-02,\n").unwrap();
        assert_eq!(table.rows, 2);
        assert_eq!(cells(&table, "n"), vec![json!("3"), json!("")]);
    }

    #[test]
    fn json_lines_fill_missing_cells_with_null() {
        let table = read(b"{\"a\": 1}\n{\"a\": 2, \"b\": \"x\"}\n").unwrap();
        assert_eq!(cells(&table, "b"), vec![Value::Null, json!("x")]);
    }

    #[test]
    fn rows_know_their_lines() {
        let lines = |text: &str| match read(text.as_bytes()).unwrap().places {
            Places::Lines(lines) => lines,
            Places::Rows => Vec::new(),
        };
        // Blank lines are skipped, and quoted fields may span lines.
        assert_eq!(
            lines("\u{feff}a,b\r\n\r\n1,\"x\r\ny\"\r\n\n2,z\r\n"),
            [3, 6]
        );
        assert_eq!(lines("a,b\r1,x\r2,y\r"), [2, 3]);
        assert_eq!(
            lines("\n{\"a\": 1}\n\n {\"a\":\n2} {\"a\": 3}\n{\"a\": 4}"),
            [2, 4, 5, 6]
        );
        assert!(lines("[{\"a\": 1},\n{\"a\": 2}]").is_empty());
    }

    #[test]
    fn a_list_of_numbers_is_an_error() {
        assert!(
            read(b"[1, 2]")
                .unwrap_err()
                .to_string()
                .contains("item 0 is a number")
        );
    }
}
