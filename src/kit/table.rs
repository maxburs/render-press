//! Reads a table from CSV, a JSON array of records, or JSON Lines.

use std::fmt;

use serde_json::Value;

/// A table, column by column. Every column has a cell for every row, and a
/// missing value is `Value::Null`. Cells from CSV are all strings.
#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    pub columns: Vec<Column>,
    pub rows: usize,
    /// What reading the input left out, such as CSV fields past the
    /// header's columns.
    pub warnings: Vec<String>,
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
            let values = serde_json::Deserializer::from_str(text)
                .into_iter::<Value>()
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| Error(format!("the input isn't valid JSON or JSON Lines: {e}")))?;
            from_records(values)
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
    let mut rows = 0;
    // Rows with more fields than the header, and the line of the first.
    let (mut long, mut first_long) = (0, 0);
    for record in reader.records() {
        let record = record.map_err(bad)?;
        if record.len() > columns.len() {
            long += 1;
            if long == 1 {
                first_long = record.position().map_or(0, |p| line_at(text, p.byte()));
            }
        }
        for (i, column) in columns.iter_mut().enumerate() {
            column.cells.push(
                record
                    .get(i)
                    .map_or(Value::Null, |s| Value::String(s.to_owned())),
            );
        }
        rows += 1;
    }
    let mut warnings = Vec::new();
    if long > 0 {
        let rows = if long == 1 {
            format!("1 row on line {first_long}")
        } else {
            format!("{long} rows, first on line {first_long}")
        };
        let header = if columns.len() == 1 {
            "1 header column".to_owned()
        } else {
            format!("{} header columns", columns.len())
        };
        warnings.push(format!("left out fields past the {header} in {rows}"));
    }
    Ok(Table {
        columns,
        rows,
        warnings,
    })
}

/// The line, from 1, of the record whose position is `byte`. The CSV reader
/// counts from the end of the previous record, so this skips the line
/// breaks and blank lines between them.
fn line_at(text: &str, byte: u64) -> u64 {
    let bytes = text.as_bytes();
    let mut start = usize::try_from(byte)
        .unwrap_or(bytes.len())
        .min(bytes.len());
    while matches!(bytes.get(start), Some(b'\r' | b'\n')) {
        start += 1;
    }
    bytes[..start].iter().filter(|&&b| b == b'\n').count() as u64 + 1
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
    fn a_list_of_numbers_is_an_error() {
        assert!(
            read(b"[1, 2]")
                .unwrap_err()
                .to_string()
                .contains("item 0 is a number")
        );
    }
}
