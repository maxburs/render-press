//! Reads the table `render` draws: CSV, a JSON array of records or JSON
//! Lines, read by [`kit::table`](crate::kit::table), or the typed JSON the
//! Nushell module sends.

use serde_json::{Map, Value};

use crate::kit::table;
pub use crate::kit::table::{Column, Error, Table};

/// The key that marks the module's typed JSON:
/// `{"render-press": "table", "columns": [{"name", "type"}], "rows": [{…}]}`.
pub const TYPED_MARKER: &str = "render-press";

/// Reads a table. A table Nushell drew as text, starting with a
/// box-drawing character, is an error that says how to pass it as data.
pub fn read(bytes: &[u8]) -> Result<Table, Error> {
    let text = std::str::from_utf8(bytes).unwrap_or_default();
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    match text.trim_start().chars().next() {
        // Nushell pipes a table to a program as it would print it.
        Some('\u{2500}'..='\u{257f}') => Err(Error(
            "the input looks like a table drawn as text, not CSV or JSON\n\
             help: in Nushell, load the render module so tables are passed as \
             data (see `render init --help`)"
                .into(),
        )),
        Some('{') => match serde_json::from_str(text) {
            Ok(Value::Object(object))
                if object.get(TYPED_MARKER).and_then(Value::as_str) == Some("table") =>
            {
                from_typed(object)
            }
            _ => table::read(bytes),
        },
        _ => table::read(bytes),
    }
}

fn from_typed(mut object: Map<String, Value>) -> Result<Table, Error> {
    let bad = || Error("the typed table is malformed".into());
    let rows = match object.remove("rows") {
        Some(Value::Array(rows)) => rows,
        _ => return Err(bad()),
    };
    let mut table = table::from_records(rows)?;
    for declared in object
        .get("columns")
        .and_then(Value::as_array)
        .ok_or_else(bad)?
    {
        let name = declared
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(bad)?;
        let kind = declared
            .get("type")
            .and_then(Value::as_str)
            .ok_or_else(bad)?;
        match table.columns.iter_mut().find(|c| c.name == name) {
            Some(column) => column.declared = Some(kind.to_owned()),
            None => table.columns.push(Column {
                name: name.to_owned(),
                declared: Some(kind.to_owned()),
                cells: vec![Value::Null; table.rows],
            }),
        }
    }
    Ok(table)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn typed_json_keeps_declared_types() {
        let input = json!({
            "render-press": "table",
            "columns": [{"name": "took", "type": "duration"}, {"name": "empty", "type": "nothing"}],
            "rows": [{"took": 60_000_000_000_i64}],
        });
        let table = read(input.to_string().as_bytes()).unwrap();
        assert_eq!(table.columns[0].declared.as_deref(), Some("duration"));
        assert_eq!(table.columns[1].cells, vec![Value::Null]);
    }

    #[test]
    fn a_table_nushell_drew_as_text_points_to_the_module() {
        let error = read("╭───┬───╮\n│ # │ a │\n".as_bytes())
            .unwrap_err()
            .to_string();
        assert!(error.contains("drawn as text"));
        assert!(error.contains("render init --help"));
    }
}
