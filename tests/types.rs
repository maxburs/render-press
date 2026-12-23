//! What kind each column of values is read as. Each case is written as CSV,
//! a JSON array, JSON Lines and the Nushell module's typed JSON, which must
//! all read it the same way.

use render_press::charts::{self, Request, linechart};
use render_press::input;
use render_press::plan::Options;
use serde_json::{Value, json};

/// Cells of text, as every input can hold them, and the kind they're read as.
const TEXT: &[(&[&str], &str)] = &[
    (&["", ""], "empty"),
    // Numbers
    (&["41", "-1.5", "+.5", "2.", "1e3", ""], "number"),
    (&["0", "007"], "number"),
    (&[" 2", "1"], "string"),
    (&["1,234", "2,500,000"], "string"),
    (&["1,2,3", "4,5,6"], "string"),
    (&["1.234,5", "2.000,1"], "string"),
    (&["1_000", "2_000"], "string"),
    (&["$5", "$1.50"], "string"),
    (&["45%", "50%"], "string"),
    (&["45%", "0.5"], "string"),
    (&["NaN", "1"], "string"),
    // Durations
    (&["1.5s", "1m30s", ""], "string"),
    (&["150 ms", "1.5 s"], "string"),
    (&["1,500ms", "20ms"], "string"),
    (&["1sec 500ms", "-2sec"], "string"),
    (&["-1min -59sec", "2sec"], "string"),
    (&["0", "1.5s", "2s"], "string"),
    (&["150", "1.5s"], "string"),
    (&["PT1M30S", "P1DT2H"], "string"),
    (&["00:01:30", "25:00:00"], "string"),
    (&["5m", "10m"], "string"),
    (&["5m", "45s"], "string"),
    (&["1h, 30m", "2h"], "string"),
    (&["+1s", "1s -5s"], "string"),
    (&["5m ago", "1h ago"], "string"),
    // Sizes
    (&["1.5GB", "512 B"], "string"),
    (&["512", "1.5M"], "string"),
    (&["128Mi", "1Gi"], "string"),
    (&["12K", "2K"], "string"),
    (&["7B", "1.2B"], "string"),
    (&["100mb", "100Mb"], "string"),
    (&["1.2kB / 648B", "0B / 0B"], "string"),
    // Dates and times
    (&["2026-01-02", "2026-01-02 10:00", ""], "datetime"),
    (
        &["2026-01-02T10:00:00.5Z", "2026-01-02T10:00:00+01:00"],
        "datetime",
    ),
    (&["2026-01-02", "2026-13-45"], "string"),
    (&["2026-01-02", "3"], "string"),
    (&["01/02/2026", "02/02/2026"], "string"),
    (&["Fri, 02 Jan 2026 10:00:00 +0000"], "string"),
    (&["10:30:00", "11:30:00"], "string"),
    (&["05:23", "06:10"], "string"),
    (&["20260102", "20260103"], "number"),
    // Bools
    (&["true", "False", ""], "bool"),
    (&["yes", "no"], "string"),
    (&["on", "off"], "string"),
    // Text among values
    (&["5mi", "3mi"], "string"),
    (&["unavailable", "unavailable"], "string"),
    (&["21.5", "22", "unavailable"], "string"),
    (&["21.5", "22", "NA"], "string"),
    (&["2026-01-02", "2026-01-03", "unknown"], "string"),
];

/// Cells that aren't all text: as JSON, with the type the module declares
/// for them; the kind they're read as from JSON; and the kind from CSV,
/// where they're all text.
const VALUES: &[(&str, Option<&str>, &str, &str)] = &[
    ("[null, null]", None, "empty", "empty"),
    ("[1, 2]", Some("int"), "number", "number"),
    ("[1.5, null, 2]", Some("number"), "number", "number"),
    ("[true, false]", Some("bool"), "bool", "bool"),
    (r#"[1, "2"]"#, None, "number", "number"),
    (r#"[true, "false"]"#, None, "bool", "bool"),
    (r#"[true, "maybe"]"#, None, "mixed", "string"),
    ("[1, true]", None, "mixed", "string"),
    (r#"[0, "1.5s"]"#, None, "mixed", "string"),
    (r#"[512, "1.5M"]"#, None, "mixed", "string"),
    (r#"[150, "1.5s"]"#, None, "mixed", "string"),
    (r#"[21.5, 22, "unavailable"]"#, None, "mixed", "string"),
    (r#"[1, "2026-01-02"]"#, None, "mixed", "string"),
];

/// Cells of the types only the module can declare, as its JSON holds them:
/// durations in nanoseconds, sizes in bytes and datetimes as text.
const DECLARED: &[(&str, &str, &str)] = &[
    ("duration", "[2000000000, null]", "duration"),
    ("filesize", "[1500, null]", "filesize"),
    (
        "datetime",
        r#"["2026-01-02T10:00:00+01:00", null]"#,
        "datetime",
    ),
    ("int", r#"[1, ""]"#, "number"),
    ("float", "[1.5, 2]", "number"),
];

/// The kind `--explain` gives a column of these cells, in a table with
/// numbers to draw beside it.
fn kind(input: &str) -> String {
    let table = input::read(input.as_bytes()).unwrap();
    let request = Request::Linechart(linechart::Flags {
        x: Some("x".to_owned()),
        y: vec!["y".to_owned()],
        ..Default::default()
    });
    let plan = charts::plan(table, &request, Options::default()).unwrap();
    let explained = plan.explain();
    let types = explained["types"].as_str().unwrap();
    let kind = types.strip_prefix("x: number, y: number, value: ");
    kind.unwrap_or_else(|| panic!("{types}")).to_owned()
}

fn records(cells: &[Value]) -> Vec<Value> {
    let rows = cells.iter().enumerate();
    rows.map(|(i, cell)| json!({"x": i, "y": i, "value": cell}))
        .collect()
}

fn csv(cells: &[Value]) -> String {
    let mut out = "x,y,value\n".to_owned();
    for (i, cell) in cells.iter().enumerate() {
        let text = match cell {
            Value::Null => String::new(),
            Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        out.push_str(&format!("{i},{i},\"{text}\"\n"));
    }
    out
}

fn json_array(cells: &[Value]) -> String {
    Value::Array(records(cells)).to_string()
}

fn json_lines(cells: &[Value]) -> String {
    let lines: Vec<String> = records(cells).iter().map(Value::to_string).collect();
    lines.join("\n")
}

fn typed_json(cells: &[Value], declared: Option<&str>) -> String {
    let mut columns = vec![
        json!({"name": "x", "type": "int"}),
        json!({"name": "y", "type": "int"}),
    ];
    if let Some(declared) = declared {
        columns.push(json!({"name": "value", "type": declared}));
    }
    json!({"render-press": "table", "columns": columns, "rows": records(cells)}).to_string()
}

#[test]
fn text_reads_the_same_from_every_input() {
    for (cells, expected) in TEXT {
        let cells: Vec<Value> = cells.iter().map(|c| json!(c)).collect();
        for (input, text) in [
            ("CSV", csv(&cells)),
            ("a JSON array", json_array(&cells)),
            ("JSON Lines", json_lines(&cells)),
            ("the module", typed_json(&cells, Some("string"))),
        ] {
            assert_eq!(kind(&text), *expected, "{cells:?} from {input}");
        }
    }
}

#[test]
fn values_read_the_same_from_every_input_but_csv() {
    for (cells, declared, expected, from_csv) in VALUES {
        let cells: Vec<Value> = serde_json::from_str(cells).unwrap();
        for (input, text) in [
            ("a JSON array", json_array(&cells)),
            ("JSON Lines", json_lines(&cells)),
            ("the module", typed_json(&cells, *declared)),
        ] {
            assert_eq!(kind(&text), *expected, "{cells:?} from {input}");
        }
        assert_eq!(kind(&csv(&cells)), *from_csv, "{cells:?} from CSV");
    }
}

#[test]
fn declared_types_are_kept() {
    for (declared, cells, expected) in DECLARED {
        let cells: Vec<Value> = serde_json::from_str(cells).unwrap();
        let text = typed_json(&cells, Some(declared));
        assert_eq!(kind(&text), *expected, "{cells:?} declared {declared}");
    }
}
