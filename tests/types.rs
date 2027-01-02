//! What kind each column of values is read as. Each case is written as CSV,
//! a JSON array, JSON Lines and the Nushell module's typed JSON, which must
//! all read it the same way.

use render_press::charts::{self, Plan, Request, linechart};
use render_press::input;
use render_press::plan::{Error, Options};
use serde_json::{Value, json};

/// Cells of text, as every input can hold them, and the kind they're read as.
const TEXT: &[(&[&str], &str)] = &[
    (&["", ""], "empty"),
    // Numbers
    (&["41", "-1.5", "+.5", "2.", "1e3", ""], "number"),
    (&["0", "007"], "number"),
    (&[" 2", "1", "\t"], "number"),
    (&["1,234", "2,500,000", "-12,345,678.9", "80,443"], "number"),
    (&["1,2,3", "4,5,6"], "string"),
    (&["1.234,5", "2.000,1"], "string"),
    (&["0,125", "1,5", "1 234", "01,234"], "string"),
    (&["1_000", "2_000"], "string"),
    (&["$5", "$1.50"], "string"),
    (&["45%", "50%", "-3.5 %", "0"], "number (%)"),
    (&["45%", "0.5"], "string"),
    (&["45%", "50%", "0.5"], "number (%)"),
    (&["NaN", "1"], "number"),
    // Durations
    (&["1.5s", "1m30s", ""], "duration"),
    (&["150 ms", "1.5 s", "2 hours"], "duration"),
    (&["1,500ms", "1,234ms", "1,234s500ms"], "duration"),
    (&["1,234%", "1,345.6%"], "number (%)"),
    (&["1sec 500ms", "-2sec"], "duration"),
    (&["-1min -59sec", "2sec"], "duration"),
    (&["0", "1.5s", "2s"], "duration"),
    (&["150", "1.5s"], "string"),
    (&["PT1M30S", "P1DT2H", "p2w", "PT5M"], "duration"),
    (&["00:01:30", "25:00:00"], "duration"),
    (&["5m", "10m"], "duration"),
    (&["5m", "45s"], "duration"),
    (&["1h, 30m", "2h"], "string"),
    (&["+1s", "1s -5s"], "string"),
    (&["5m ago", "1h ago"], "string"),
    (&["1min -59sec", "5ms10h", "1s1s", "1e3ms"], "string"),
    (&["-1min 59sec -3ms", "1s-5ms", "--5ms"], "string"),
    (&["P1M", "P1Y", "1 day 01:02:03", "00:60:00"], "string"),
    (&["PT1,234S", "00:00:01,5"], "string"),
    (&["5m", "2", "10m"], "duration"),
    (&["0", "1", "2s"], "number"),
    (&["0", "0", "0", "1.5s", "error"], "duration"),
    // Sizes
    (&["1.5GB", "512 B"], "filesize"),
    (&["1,234 MB", "2,345kB"], "filesize"),
    (&["512", "1.5M"], "filesize"),
    (&["128Mi", "1Gi"], "filesize"),
    (&["0B", "128Mi", "1.5Gi"], "filesize"),
    (&["512B", "1Ki"], "filesize"),
    (&["12K", "2K"], "filesize"),
    (&["0B", "0B"], "filesize"),
    (&["1.2kB", "648B", "208b"], "filesize"),
    (&["648B", "350M"], "string"),
    (&["100mb"], "filesize"),
    (&["0", "12 MB"], "filesize"),
    (&["5m", "12K", "2K"], "filesize"),
    (&["7B", "1.2B"], "string"),
    (&["100mb", "100Mb"], "string"),
    (&["720p", "1080p"], "string"),
    (&["1.5P", "2P"], "filesize"),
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
    (&["10:30:00", "11:30:00"], "duration"),
    (&["05:23", "06:10"], "string"),
    (&["20260102", "20260103"], "number"),
    // Bools
    (&["true", "False", ""], "bool"),
    (&["yes", "no"], "string"),
    (&["on", "off"], "string"),
    // Text among values: a column is the kind more than half of them are.
    (&["5mi", "3mi"], "string"),
    (&["bad", "1", "2"], "number"),
    (&["1", "bad"], "string"),
    (&["2026-01-02", "2026-01-03", "1"], "datetime"),
    (&["true", "maybe", "false", " "], "bool"),
    // Words for missing values
    (&["unavailable", "unavailable"], "string"),
    (&["unknown", "a"], "string"),
    (&["21.5", "unavailable", " unknown "], "number"),
    (&["21.5", "NA", "bad"], "string"),
    (&["2026-01-02", "2026-01-03", "unknown"], "datetime"),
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
    (r#"[0, "1.5s"]"#, None, "duration", "duration"),
    (r#"[0, "45%"]"#, None, "number (%)", "number (%)"),
    (r#"[512, "1.5M"]"#, None, "filesize", "filesize"),
    (r#"[150, "1.5s"]"#, None, "mixed", "string"),
    (r#"[21.5, 22, "unavailable"]"#, None, "number", "number"),
    (r#"[1, 2, "bad"]"#, None, "number", "number"),
    (r#"["bad", 1, true, 2, 3]"#, None, "number", "number"),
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
    ("duration", r#"[2000000000, "unavailable"]"#, "duration"),
    ("duration", r#"["bad", 2000000000, "150"]"#, "duration"),
    ("float", "[1.5, 2]", "number"),
    ("mixed", "[2000000000, 150]", "mixed"),
];

/// The kind `--explain` gives a column of these cells, in a table with
/// numbers to draw beside it.
fn kind(input: &str, options: Options) -> String {
    kind_of("value", input, options)
}

fn kind_of(column: &str, input: &str, options: Options) -> String {
    let plan = drawn(input, "x", "y", options).unwrap();
    let explained = plan.explain();
    let types = explained["types"].as_str().unwrap();
    let kind = types.strip_prefix(&format!("x: number, y: number, {column}: "));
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
            assert_eq!(
                kind(&text, Options::default()),
                *expected,
                "{cells:?} from {input}"
            );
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
            assert_eq!(
                kind(&text, Options::default()),
                *expected,
                "{cells:?} from {input}"
            );
        }
        assert_eq!(
            kind(&csv(&cells), Options::default()),
            *from_csv,
            "{cells:?} from CSV"
        );
    }
}

#[test]
fn declared_types_are_kept() {
    for (declared, cells, expected) in DECLARED {
        let cells: Vec<Value> = serde_json::from_str(cells).unwrap();
        let text = typed_json(&cells, Some(declared));
        assert_eq!(
            kind(&text, Options::default()),
            *expected,
            "{cells:?} declared {declared}"
        );
    }
}

/// `--type`'s types: cells, as JSON; what `--explain` says of the column;
/// and the values drawn, in the axis's unit, with `-` for a gap.
const GIVEN: &[(&str, &str, &str, &str)] = &[
    (
        "percent",
        r#"[0.5, "45%"]"#,
        "number (%, from --type)",
        "0.5 45 %",
    ),
    (
        "number",
        r#"["12.5k", "12K", "3M", "1G", "2B", "1T", 7]"#,
        "number (from --type)",
        "12500 12000 3000000 1000000000 2000000000 1000000000000 7",
    ),
    (
        "number",
        r#"["5m", 7, null, "-5.5m"]"#,
        "number (from --type)",
        "5 7 - -5.5",
    ),
    (
        "number",
        r#"["21.5 °C", "22 °C", "unavailable"]"#,
        "number (from --type)",
        "21.5 22 -",
    ),
    (
        "number",
        r#"["45%", "0.5"]"#,
        "number (from --type)",
        "45 0.5",
    ),
    (
        "number",
        r#"["1.5GB", "2GB", "512 B", "3k"]"#,
        "number (from --type)",
        "1.5 2 - 3000",
    ),
    (
        "number",
        r#"["1,234", "2026-01-02", "1.2.3", true, 5]"#,
        "number (from --type)",
        "1234 - - - 5",
    ),
    (
        "duration",
        r#"["90s", "5min", 0, null, 7, "2GB", "5m", "1m30s"]"#,
        "duration (from --type)",
        "1.5 5 0 - - - 5 1.5 min",
    ),
    (
        "duration",
        r#"["10:30", "0:45.5", "90:00", "0:01:30", "10:60", "1:5", "10:30 AM"]"#,
        "duration (from --type)",
        "10.5 0.7583333333333333 90 1.5 - - - min",
    ),
    (
        "filesize",
        r#"[512, "1.5kB", "7B", "20Kb", "5s"]"#,
        "filesize (from --type)",
        "0.512 1.5 0.007 20 - kB",
    ),
    (
        "ms",
        r#"[500, "1.5s", "2000", "0.067", "x"]"#,
        "duration (ms, from --type)",
        "0.5 1.5 2 0.000067 - s",
    ),
    (
        "Minutes",
        r#"[90, "30s"]"#,
        "duration (Minutes, from --type)",
        "90 0.5 min",
    ),
    (
        "KiB",
        r#"[1000, "1MB"]"#,
        "filesize (KiB, from --type)",
        "1.024 1 MB",
    ),
    (
        "datetime",
        r#"["2026-01-02", "2026-01-02T10:00:00.5", "2026-13-45", 3]"#,
        "datetime (from --type)",
        "2026-01-02T00:00:00 2026-01-02T10:00:00.5 - -",
    ),
    (
        "datetime",
        r#"["10:30:00", "9:05", "11:30 PM", "24:00:00", "2026-01-02T10:00"]"#,
        "datetime (from --type)",
        "- - - - 2026-01-02T10:00:00",
    ),
    // Times of day with no date are counted from 1970-01-01.
    (
        "datetime",
        r#"["10:30:00", "9:05", "11:30 PM", "24:00:00", "009:05", "10:30Z"]"#,
        "datetime (from --type)",
        "1970-01-01T10:30:00 1970-01-01T09:05:00 1970-01-01T23:30:00 - - -",
    ),
    (
        "datetime",
        r#"["10:30Z", "9:05+00:00", "11:30+01:00", "11:45"]"#,
        "datetime (from --type)",
        "1970-01-01T10:30:00 1970-01-01T09:05:00 - -",
    ),
    (
        "unix",
        r#"[0, 1767348000, "1767348000.25", 1767348000000, "2026-01-02"]"#,
        "datetime (unix, from --type)",
        "1970-01-01T00:00:00 2026-01-02T10:00:00 2026-01-02T10:00:00.25 - -",
    ),
    (
        "unix-ms",
        "[1767348000001, -1]",
        "datetime (unix-ms, from --type)",
        "2026-01-02T10:00:00.001 1969-12-31T23:59:59.999",
    ),
    (
        "unix-us",
        "[1767348000000001]",
        "datetime (unix-us, from --type)",
        "2026-01-02T10:00:00.000001",
    ),
    (
        "unix-ns",
        r#"[1767348000123455999, "1767348000123456000"]"#,
        "datetime (unix-ns, from --type)",
        "2026-01-02T10:00:00.123455 2026-01-02T10:00:00.123456",
    ),
    (
        "bool",
        r#"["yes", "No", "on", "OFF", 1, "0", true, "false", 2]"#,
        "bool (from --type)",
        "1 0 1 0 1 0 1 0 -",
    ),
    ("ms", "[null, null]", "empty", ""),
];

/// The options for `--type`.
fn typed(types: &[&str]) -> Options {
    Options {
        types: types.iter().map(|t| t.to_string()).collect(),
        ..Default::default()
    }
}

fn drawn(input: &str, x: &str, y: &str, options: Options) -> Result<Plan, Error> {
    let flags = linechart::Flags {
        x: Some(x.to_owned()),
        y: vec![y.to_owned()],
        ..Default::default()
    };
    drawn_with(input, flags, options)
}

fn drawn_with(input: &str, flags: linechart::Flags, options: Options) -> Result<Plan, Error> {
    let table = input::read(input.as_bytes()).unwrap();
    charts::plan(table, &Request::Linechart(flags), options)
}

/// Every point of a chart's one line, in the order of its rows.
fn points(plan: &Plan) -> Vec<(f64, f64)> {
    let plan = serde_json::to_value(plan).unwrap();
    let line = &plan["lines"][0];
    let segments = line["segments"].as_array().unwrap().iter();
    let points = segments.chain([&line["dots"]]).flat_map(|s| s.as_array());
    points
        .flatten()
        .map(|p| (p[0].as_f64().unwrap(), p[1].as_f64().unwrap()))
        .collect()
}

/// The values drawn for a column of `rows` rows, which `--explain` says is
/// `explained`.
fn values(column: &str, explained: &str, input: &str, rows: usize, options: Options) -> String {
    let (texts, unit) = if explained.starts_with("datetime") {
        let plan = drawn(input, column, "y", options).unwrap();
        let time = |ms: f64| {
            let micros = (ms * 1000.0).round() as i64;
            let time = jiff::Timestamp::from_microsecond(micros).unwrap();
            jiff::tz::TimeZone::UTC.to_datetime(time).to_string()
        };
        let points = points(&plan).into_iter();
        let texts: Vec<_> = points.map(|(x, y)| (y as usize, time(x))).collect();
        (texts, None)
    } else {
        let plan = drawn(input, "x", column, options).unwrap();
        let points = points(&plan).into_iter();
        let texts = points.map(|(x, y)| (x as usize, y.to_string())).collect();
        let plan = serde_json::to_value(&plan).unwrap();
        (texts, plan["y"][0]["unit"].as_str().map(str::to_owned))
    };
    let mut all = vec!["-".to_owned(); rows];
    for (row, text) in texts {
        all[row] = text;
    }
    all.extend(unit);
    all.join(" ")
}

#[test]
fn given_types_read_the_same_from_every_input() {
    for (given, cells, explained, expected) in GIVEN {
        let cells: Vec<Value> = serde_json::from_str(cells).unwrap();
        for (input, text) in [
            ("CSV", csv(&cells)),
            ("a JSON array", json_array(&cells)),
            ("JSON Lines", json_lines(&cells)),
            ("the module", typed_json(&cells, None)),
        ] {
            let case = format!("{cells:?} as {given} from {input}");
            let options = || typed(&[&format!("value={given}")]);
            assert_eq!(kind(&text, options()), *explained, "{case}");
            if !expected.is_empty() {
                let values = values("value", explained, &text, cells.len(), options());
                assert_eq!(values, *expected, "{case}");
            }
        }
    }
}

/// Columns whose names give a unit: the name; cells, as JSON; what
/// `--explain` says of the column; and the values drawn, as for [`GIVEN`].
const NAMED: &[(&str, &str, &str, &str)] = &[
    (
        "createdAt",
        r#"["10:30", "9:05:30.5", null, "unknown", "11:30 PM"]"#,
        "datetime",
        "1970-01-01T10:30:00 1970-01-01T09:05:30.5 - - 1970-01-01T23:30:00",
    ),
    // An offset is kept, but doesn't move the time.
    (
        "start_time",
        r#"["10:30+02:00", "11:30+02:00"]"#,
        "datetime",
        "1970-01-01T10:30:00 1970-01-01T11:30:00",
    ),
    (
        "time",
        r#"["10:30:00", "25:00:00"]"#,
        "duration",
        "10.5 25 h",
    ),
    (
        "took_ms",
        r#"[500, "1500", null, "0.067", "unknown"]"#,
        "duration (ms, from its name)",
        "0.5 1.5 - 0.000067 - s",
    ),
    (
        "Duration (s)",
        "[90, 7.5]",
        "duration (s, from its name)",
        "90 7.5 s",
    ),
    (
        "heapMiB",
        "[1, 2]",
        "filesize (MiB, from its name)",
        "1.048576 2.097152 MB",
    ),
    (
        "created_unix",
        "[1767348000, 1767348000.25]",
        "datetime (s since 1970, from its name)",
        "2026-01-02T10:00:00 2026-01-02T10:00:00.25",
    ),
    (
        "startTimeUnixNano",
        r#"[1767348000123455999, "1767348000123456000"]"#,
        "datetime (ns since 1970, from its name)",
        "2026-01-02T10:00:00.123455 2026-01-02T10:00:00.123456",
    ),
    // More often a part of a time than a count from 1970.
    ("ts_hour", "[0, 23]", "number", "0 23"),
    ("date_day", "[1, 31]", "number", "1 31"),
    // More than 292 years, which Nushell's durations can't hold.
    (
        "age_days",
        "[200000, 100000]",
        "duration (day, from its name)",
        "200000 100000 day",
    ),
    ("read_mb_s", "[1, 2]", "number", "1 2"),
    // Only numbers take the unit.
    (
        "seen_ms",
        r#"["2026-01-02", "2026-01-03"]"#,
        "datetime",
        "2026-01-02T00:00:00 2026-01-03T00:00:00",
    ),
];

#[test]
fn a_name_gives_its_numbers_a_unit_from_every_input() {
    for (name, cells, explained, expected) in NAMED {
        let cells: Vec<Value> = serde_json::from_str(cells).unwrap();
        for (input, text) in [
            ("CSV", csv(&cells)),
            ("a JSON array", json_array(&cells)),
            ("JSON Lines", json_lines(&cells)),
            ("the module", typed_json(&cells, None)),
        ] {
            let text = text.replace("value", name);
            let case = format!("{name}: {cells:?} from {input}");
            let options = Options::default;
            assert_eq!(kind_of(name, &text, options()), *explained, "{case}");
            let values = values(name, explained, &text, cells.len(), options());
            assert_eq!(values, *expected, "{case}");
        }
    }
    let ints = typed_json(&[json!(1)], Some("int")).replace("value", "took_ms");
    let explained = "duration (ms, from its name)";
    assert_eq!(kind_of("took_ms", &ints, Options::default()), explained);
    // `--type` says otherwise, and `--no-detect-types` reads no names.
    let number = typed(&["took_ms=number"]);
    assert_eq!(kind_of("took_ms", &ints, number), "number (from --type)");
    let off = Options {
        detect_types: false,
        ..Default::default()
    };
    assert_eq!(kind_of("took_ms", &ints, off), "number");
}

/// The types in the `--type` flags a message gives for a column.
fn flags_in(message: &str) -> Vec<String> {
    let flags = message.split("--type ").skip(1);
    let ends = |c: char| c.is_whitespace() || matches!(c, ';' | '.');
    let flags = flags.map(|rest| rest.split(ends).next().unwrap().to_owned());
    flags.collect()
}

#[test]
fn duration_warnings_offer_working_readings() {
    for (sample, clear, other) in [
        ("5m", "45s", "number (from --type)"),
        ("10:30:00", "25:00:00", "datetime (from --type)"),
        ("10:30:00", "000:30:00", "datetime (from --type)"),
    ] {
        let text = csv(&[json!(sample)]);
        let plan = drawn(&text, "x", "value", typed(&[])).unwrap();
        let warnings = plan.warnings();
        let [warning] = warnings.as_slice() else {
            panic!("expected one warning for {sample}");
        };
        assert!(warning.contains(&format!("as in {sample}")), "{warning}");
        let flags = flags_in(warning);
        assert_eq!(flags.len(), 2, "{warning}");
        for (flag, expected) in flags.iter().zip(["duration (from --type)", other]) {
            assert_eq!(kind(&text, typed(&[flag])), expected);
            let (x, y) = match expected.starts_with("datetime") {
                true => ("value", "y"),
                false => ("x", "value"),
            };
            let plan = drawn(&text, x, y, typed(&[flag])).unwrap();
            assert!(plan.warnings().is_empty());
        }
        let text = csv(&[json!(sample), json!(clear)]);
        assert!(
            drawn(&text, "x", "value", typed(&[]))
                .unwrap()
                .warnings()
                .is_empty()
        );
    }
}

/// The chart `linechart` draws with no flags.
fn auto(input: &str) -> Plan {
    drawn_with(input, linechart::Flags::default(), Options::default()).unwrap()
}

#[test]
fn clocks_in_a_column_named_like_a_time_are_times_of_day() {
    let text = "time,cpu\n10:30,1\n10:31,2\n10:32,3\n";
    let plan = auto(text);
    let explained = plan.explain();
    assert_eq!(explained["x"], "time");
    assert_eq!(
        explained["time_zone"],
        "none, shown as written with no date"
    );
    let warnings = plan.warnings();
    assert_eq!(
        warnings,
        [
            "time was read as times of day, as in 10:30, but may be durations.\n\
          If they're times of day, add --type time=datetime; if not, --type time=duration."
        ]
    );
    for (flag, kind) in flags_in(&warnings[0]).iter().zip(["datetime", "duration"]) {
        let flags = linechart::Flags::default();
        let plan = drawn_with(text, flags, typed(&[flag])).unwrap();
        assert_eq!(plan.explain()["x"], "time");
        assert_eq!(plan.explain()["x_kind"], kind);
        assert!(plan.warnings().is_empty(), "{flag}");
    }
    // An offset, or AM or PM, settles it.
    for settled in ["Z", " AM"] {
        let plan = auto(
            &text
                .replace(',', &format!("{settled},"))
                .replacen(settled, "", 1),
        );
        assert_eq!(plan.explain()["x"], "time", "{settled}");
        assert!(plan.warnings().is_empty(), "{settled}");
    }
    let error = drawn(text, "cpu", "time", Options::default()).unwrap_err();
    assert_eq!(
        error.message,
        "--y time is a datetime column, not a number, percent, duration, file size or bool; \
         if its values are durations, add --type time=duration"
    );
    let help = error.help.unwrap();
    assert!(!help.contains("time=duration"), "said twice: {help}");
}

#[test]
fn clocks_in_other_columns_are_durations_or_left_out() {
    for text in [
        "event,cpu\n22:00:00,1\n23:00:00,2\n00:00:00,3\n01:00:00,4\n",
        "event,cpu\n00:00:00,1\n00:00:00,2\n",
    ] {
        let plan = auto(text);
        assert_eq!(plan.explain()["x"], "row");
        assert_eq!(plan.explain()["y"], "cpu");
        let [warning] = plan.warnings().try_into().unwrap();
        assert!(warning.starts_with("event was left out"), "{warning}");
        let [times, durations] = flags_in(&warning).try_into().unwrap();
        assert!(drawn(text, "event", "cpu", typed(&[&times])).is_ok());
        assert!(drawn(text, "cpu", "event", typed(&[&durations])).is_ok());
    }

    for (text, y) in [
        (
            "date,response_time\n2026-01-01,00:00:01\n2026-01-02,00:00:03\n",
            "response_time",
        ),
        (
            "date,latency_at,cpu\n2026-01-01,00:01:30,1\n2026-01-02,00:02:00,2\n",
            "latency_at, cpu",
        ),
    ] {
        let plan = auto(text);
        assert_eq!(plan.explain()["y"], y);
        assert!(plan.warnings().is_empty(), "{text}");
    }
}

#[test]
fn times_of_day_that_dont_match_the_rest_are_misfits() {
    for (times, why) in [
        (
            ["10:30", "2026-01-02T10:31", "10:32"],
            "2 values aren't datetimes with a date, first on line 2: 10:30, 10:32.\n\
             To draw the rest: --type time=datetime",
        ),
        (
            ["10:30Z", "10:31Z", "11:32+01:00"],
            "1 value isn't a datetime with the first one's offset, on line 4: 11:32+01:00.\n\
             To draw the rest: --type time=datetime",
        ),
        (
            ["10:30", "12:15", "45:10"],
            "1 value isn't a datetime, on line 4: 45:10.\n\
             If they're durations: --type time=duration; if times of day, --type time=datetime",
        ),
    ] {
        let [a, b, c] = times;
        let text = format!("time,cpu\n{a},1\n{b},2\n{c},3\n");
        let plan = auto(&text);
        assert_eq!(plan.explain()["x"], "row");
        assert_eq!(plan.warnings(), [format!("time was left out: {why}")]);
        for flag in flags_in(why) {
            assert!(
                drawn(&text, "time", "cpu", typed(&[&flag])).is_ok(),
                "{flag}"
            );
        }
    }
}

#[test]
fn dates_are_x_before_times_of_day() {
    let text = "start_time,date,cpu\n10:00:00,2026-01-01,1\n10:30:00,2026-01-02,2\n";
    let plan = auto(text);
    assert_eq!(plan.explain()["x"], "date");
    assert_eq!(plan.explain()["y"], "cpu");
    assert_eq!(plan.explain()["by"], "");

    // Each time of day is a line across days that repeat it.
    let text = "day,time,cpu\n2026-01-01,09:00,1\n2026-01-01,18:00,2\n\
                2026-01-02,09:00,3\n2026-01-02,18:00,4\n";
    let plan = auto(text);
    assert_eq!(plan.explain()["x"], "day");
    assert_eq!(plan.explain()["by"], "time");
}

#[test]
fn every_column_a_flag_names_is_checked_for_values_that_dont_fit() {
    let text = "date,took,cpu\n2026-01-01,10:00:00,1\n2026-01-02,10:30:00,error\n\
                2026-01-03,11:00:00,3\n";
    for names in [["took", "cpu"], ["cpu", "took"]] {
        let flags = linechart::Flags {
            y: names.map(str::to_owned).to_vec(),
            ..Default::default()
        };
        let error = drawn_with(text, flags, Options::default()).unwrap_err();
        assert!(
            error.message.starts_with("--y cpu has 1 value"),
            "{}",
            error.message
        );
    }
}

#[test]
fn repeated_intervals_that_separate_shared_times_name_lines() {
    let text = "time,interval,load\n2026-01-01,5s,1\n2026-01-01,1m,2\n\
                2026-01-02,5s,3\n2026-01-02,1m,4\n";
    let plan = drawn_with(text, linechart::Flags::default(), Options::default()).unwrap();
    assert_eq!(plan.explain()["by"], "interval");
    let text = text
        .replace("2026-01-02,5s", "2026-01-03,5s")
        .replace("2026-01-02,1m", "2026-01-04,1m")
        .replacen("2026-01-01,1m", "2026-01-02,1m", 1);
    let plan = drawn_with(&text, linechart::Flags::default(), Options::default()).unwrap();
    assert_eq!(plan.explain()["by"], "interval");

    let text = "time,took\n2026-01-01,10ms\n2026-01-01,20ms\n\
                2026-01-02,10ms\n2026-01-02,20ms\n";
    let plan = drawn_with(text, linechart::Flags::default(), Options::default()).unwrap();
    assert_eq!(plan.explain()["y"], "took");
}

#[test]
fn sizes_and_percents_that_separate_shared_times_name_lines() {
    for (column, a, b) in [("network", "4G", "5G"), ("quantile", "50%", "99%")] {
        let text = format!(
            "time,{column},load\n2026-01-01,{a},1\n2026-01-01,{b},2\n\
             2026-01-02,{a},3\n2026-01-02,{b},4\n"
        );
        let plan = drawn_with(&text, linechart::Flags::default(), Options::default()).unwrap();
        assert_eq!(plan.explain()["by"], column);
        assert_eq!(plan.explain()["y"], "load");
    }

    let text = "time,res,load\n2026-01-01,720p,1\n2026-01-02,1080p,2\n";
    let plan = drawn(text, "time", "res", typed(&["res=filesize"])).unwrap();
    assert_eq!(
        points(&plan),
        [(1767225600000.0, 720.0), (1767312000000.0, 1080.0)]
    );
}

#[test]
fn the_first_quantity_that_splits_the_lines_names_them() {
    let text = "time,took,interval,load\n2026-01-01,10ms,5s,1\n2026-01-01,20ms,5s,2\n\
                2026-01-02,10ms,1m,3\n2026-01-02,20ms,1m,4\n";
    let plan = drawn_with(text, linechart::Flags::default(), Options::default()).unwrap();
    assert_eq!(plan.explain()["by"], "took");
}

#[test]
fn repeating_quantities_split_lines_as_text_does() {
    // Where few rows share an x, the quantity may be a measure, so the chart
    // says how to draw it.
    for (text, x, by, warned) in [
        (
            "time,network,latency\n2026-01-01,4G,50\n2026-01-02,5G,20\n\
             2026-01-03,4G,55\n2026-01-04,5G,22\n",
            "time",
            "network",
            true,
        ),
        (
            "time,window,cpu\n2026-01-01,5m,1\n2026-01-02,1h,2\n2026-01-03,1d,3\n\
             2026-01-04,5m,1\n2026-01-05,1h,2\n2026-01-06,1d,3\n",
            "time",
            "window",
            true,
        ),
        (
            "time,quantile,latency\n2026-01-01,50%,1\n2026-01-01,90%,2\n\
             2026-01-02,50%,1\n2026-01-02,99%,3\n2026-01-03,90%,2\n2026-01-03,99%,3\n",
            "time",
            "quantile",
            false,
        ),
        (
            "time,quantile,window,latency\n2026-01-01,50%,5m,1\n2026-01-01,99%,5m,2\n\
             2026-01-01,50%,1h,3\n2026-01-01,99%,1h,4\n2026-01-02,50%,5m,1\n\
             2026-01-02,99%,5m,2\n2026-01-02,50%,1h,3\n2026-01-02,99%,1h,4\n",
            "time",
            "quantile, window",
            false,
        ),
        (
            "interval,load\n5s,1\n1m,2\n5s,3\n1m,4\n",
            "row",
            "interval",
            true,
        ),
    ] {
        let plan = drawn_with(text, linechart::Flags::default(), Options::default()).unwrap();
        assert_eq!(plan.explain()["x"], x, "{text}");
        assert_eq!(plan.explain()["by"], by, "{text}");
        let warnings = plan.warnings();
        if warned {
            let [warning] = warnings.try_into().unwrap();
            assert!(
                warning.starts_with(&format!("{by} names the lines")),
                "{warning}"
            );
        } else {
            assert!(warnings.is_empty(), "{text}");
        }
    }

    let text = "time,mobile network,latency\n2026-01-01,4G,50\n2026-01-02,5G,20\n\
                2026-01-03,4G,55\n2026-01-04,5G,22\n";
    let plan = drawn_with(text, linechart::Flags::default(), Options::default()).unwrap();
    let [warning] = plan.warnings().try_into().unwrap();
    assert!(
        warning.ends_with("pass --y 'mobile network,latency'"),
        "{warning}"
    );
    let flags = linechart::Flags {
        y: vec!["mobile network".to_owned(), "latency".to_owned()],
        ..Default::default()
    };
    let plan = drawn_with(text, flags, Options::default()).unwrap();
    assert_eq!(plan.explain()["y"], "mobile network, latency");
    assert_eq!(plan.explain()["by"], "");
}

#[test]
fn quantities_likely_to_be_measures_dont_split_rows_with_their_own_x() {
    for (text, y, by) in [
        // Percents.
        (
            "time,cpu,mem\n2026-01-01,45%,60%\n2026-01-02,50%,62%\n\
             2026-01-03,45%,60%\n2026-01-04,55%,61%\n",
            "cpu, mem",
            "",
        ),
        (
            "time,cpu,load\n2026-01-01,45%,1.2\n2026-01-02,50%,1.4\n\
             2026-01-03,45%,1.1\n2026-01-04,50%,1.5\n",
            "cpu, load",
            "",
        ),
        // Quantities beside a measure of their kind.
        (
            "time,p50,p99\n2026-01-01,10ms,50ms\n2026-01-02,12ms,50ms\n\
             2026-01-03,10ms,55ms\n2026-01-04,12ms,55ms\n",
            "p50, p99",
            "",
        ),
        // Quantities with more values than a chart has lines to tell apart.
        (
            "time,wait,load\n2026-01-01,1m,1\n2026-01-02,2m,2\n2026-01-03,3m,3\n\
             2026-01-04,4m,4\n2026-01-05,5m,5\n2026-01-06,6m,6\n2026-01-07,1m,7\n\
             2026-01-08,2m,8\n2026-01-09,3m,9\n2026-01-10,4m,1\n2026-01-11,5m,2\n\
             2026-01-12,6m,3\n",
            "wait, load",
            "",
        ),
        // Rows that text has split, where only a stray row shares an x.
        (
            "time,pod,cpu,mem\n2026-01-01T00:00Z,api,250m,128Mi\n\
             2026-01-01T00:00Z,web,100m,64Mi\n2026-01-01T01:00Z,api,260m,129Mi\n\
             2026-01-01T01:00Z,web,110m,65Mi\n2026-01-01T02:00Z,api,250m,130Mi\n\
             2026-01-01T02:00Z,web,100m,66Mi\n2026-01-01T03:00Z,api,260m,131Mi\n\
             2026-01-01T03:00Z,web,110m,67Mi\n2026-01-01T03:00Z,web,100m,70Mi\n",
            "cpu, mem",
            "pod",
        ),
    ] {
        let plan = drawn_with(text, linechart::Flags::default(), Options::default()).unwrap();
        assert_eq!(plan.explain()["y"], y, "{text}");
        assert_eq!(plan.explain()["by"], by, "{text}");
    }
}

#[test]
fn a_sorted_number_is_x_beside_repeating_quantities() {
    let y = |names: &[&str]| linechart::Flags {
        y: names.iter().map(|&n| n.to_owned()).collect(),
        ..Default::default()
    };
    for (text, flags, x, by) in [
        (
            "epoch,accuracy\n1,90%\n2,90%\n3,91%\n4,91%\n",
            y(&[]),
            "epoch",
            "",
        ),
        (
            "users,latency\n1,10ms\n2,10ms\n3,12ms\n4,12ms\n",
            y(&[]),
            "users",
            "",
        ),
        (
            "interval,step,load\n5s,1,40\n5s,2,35\n1m,3,60\n1m,4,55\n",
            y(&[]),
            "step",
            "interval",
        ),
        (
            "step,cpu\n1,20%\n2,30%\n4,20%\n8,30%\n",
            y(&["cpu"]),
            "step",
            "",
        ),
        (
            "step,window\n1,5m\n2,1h\n3,5m\n4,1h\n",
            y(&["window"]),
            "step",
            "",
        ),
    ] {
        let plan = drawn_with(text, flags, Options::default()).unwrap();
        assert_eq!(plan.explain()["x"], x, "{text}");
        assert_eq!(plan.explain()["by"], by, "{text}");
    }
}

#[test]
fn text_that_separates_shared_times_comes_before_quantities() {
    let text = "time,pod,cpu,mem\n2026-01-01,api,250m,128Mi\n2026-01-01,web,100m,64Mi\n\
                2026-01-02,api,250m,130Mi\n2026-01-02,web,100m,66Mi\n";
    let plan = drawn_with(text, linechart::Flags::default(), Options::default()).unwrap();
    assert_eq!(plan.explain()["by"], "pod");
    assert_eq!(plan.explain()["y"], "cpu, mem");

    let text = "time,job,took,load\n2026-01-01,a,1m,1\n2026-01-01,b,2m,2\n\
                2026-01-02,a,1m,3\n2026-01-02,b,2m,4\n";
    let plan = drawn_with(text, linechart::Flags::default(), Options::default()).unwrap();
    assert_eq!(plan.explain()["by"], "job");
}

#[test]
fn malformed_number_notation_is_not_a_unit_to_drop() {
    for cell in ["0xFF", "0b101", "0o17", "1e+", "1,234e,5"] {
        let text = csv(&[json!(cell)]);
        assert!(drawn(&text, "x", "value", typed(&["value=number"])).is_err());
    }
    // A unit after a 0 isn't a radix.
    for unit in ["B/s", "bps", "bytes"] {
        let text = csv(&[json!(format!("0{unit}")), json!(format!("5{unit}"))]);
        let plan = drawn(&text, "x", "value", typed(&["value=number"])).unwrap();
        assert_eq!(points(&plan), [(0.0, 0.0), (1.0, 5.0)], "{unit}");
    }
}

#[test]
fn a_unit_given_to_bare_numbers_keeps_them_as_its_name_does() {
    let input = |values: &[Value]| serde_json::to_string(&records(values)).unwrap();
    let bare = [json!(0.0015), json!("0.0015")];
    let named = input(&bare).replace("value", "value_kB");
    let named = drawn(&named, "x", "value_kB", Options::default()).unwrap();
    let given = input(&[bare[0].clone(), bare[1].clone(), json!("1.5 B")]);
    let given = drawn(&given, "x", "value", typed(&["value=kB"])).unwrap();
    // In bytes. A size written with its unit is still a whole number of them.
    let expected = [(0.0, 1.5), (1.0, 1.5), (2.0, 2.0)];
    assert_eq!(points(&given), expected);
    assert_eq!(points(&named), expected[..2]);
}

#[test]
fn duration_syntax_matches_between_cells_and_ranges() {
    use render_press::charts::linechart::Quantity;

    for text in ["1.001s", "1h30m", "PT5M", "00:01:30", "5m"] {
        let Quantity::Duration(nanos) = Quantity::parse(text).unwrap() else {
            panic!("range did not read {text} as duration");
        };
        let csv = csv(&[json!(text)]);
        let plan = drawn(&csv, "x", "value", Options::default()).unwrap();
        let serialized = serde_json::to_value(&plan).unwrap();
        let unit = serialized["y"][0]["unit"].as_str().unwrap();
        assert_eq!(
            Quantity::parse(&format!("{}{unit}", points(&plan)[0].1)).unwrap(),
            Quantity::Duration(nanos)
        );
    }
}

#[test]
fn size_warnings_offer_working_readings() {
    let text = csv(&[json!("12.5k"), json!("2G")]);
    let plan = drawn(&text, "x", "value", typed(&[])).unwrap();
    let warnings = plan.warnings();
    let [warning] = warnings.as_slice() else {
        panic!("expected one warning, got {warnings:?}");
    };
    let flags = flags_in(warning);
    assert_eq!(flags, ["value=filesize", "value=number"]);
    for (flag, expected) in flags
        .iter()
        .zip(["filesize (from --type)", "number (from --type)"])
    {
        let plan = drawn(&text, "x", "value", typed(&[flag])).unwrap();
        assert_eq!(kind(&text, typed(&[flag])), expected);
        assert!(plan.warnings().is_empty(), "{flag}");
    }
    let text = csv(&[json!("12K"), json!("1.5GB")]);
    assert!(
        drawn(&text, "x", "value", typed(&[]))
            .unwrap()
            .warnings()
            .is_empty()
    );
    let mass = csv(&[json!("45g"), json!("50g")]);
    assert_eq!(
        values("value", "number", &mass, 2, typed(&["value=number"])),
        "45 50"
    );
    let mixed = csv(&[json!("12g"), json!("12t")]);
    let plan = drawn(&mixed, "x", "value", typed(&[])).unwrap();
    assert!(plan.warnings()[0].contains("as in 12g"));
    assert_eq!(
        flags_in(&plan.warnings()[0]),
        ["value=filesize", "value=string"]
    );
    assert_eq!(
        kind(&mixed, typed(&["value=string"])),
        "string (from --type)"
    );
    let multiplied_or_not = csv(&[json!("1.5k"), json!("2.5k"), json!("1.5g")]);
    let plan = drawn(&multiplied_or_not, "x", "value", typed(&[])).unwrap();
    assert_eq!(
        flags_in(&plan.warnings()[0]),
        ["value=filesize", "value=string"]
    );
}

#[test]
fn size_misfits_suggest_a_type_only_if_it_reads_them_as_the_rest() {
    let auto = |text: &str| drawn_with(text, linechart::Flags::default(), Options::default());
    let text = csv(&[json!("1.5M"), json!("2.5M"), json!("1.2B")]);
    let [warning] = auto(&text).unwrap().warnings().try_into().unwrap();
    let [flag] = flags_in(&warning).try_into().unwrap();
    assert_eq!(flag, "value=number");
    let plan = drawn(&text, "x", "value", typed(&[&flag])).unwrap();
    assert_eq!(points(&plan), [(0.0, 1.5e6), (1.0, 2.5e6), (2.0, 1.2e9)]);

    for resolution in ["720p", "720 p"] {
        let text = csv(&[json!("1.5GB"), json!("2.5GB"), json!(resolution)]);
        let [warning] = auto(&text).unwrap().warnings().try_into().unwrap();
        assert!(flags_in(&warning).is_empty(), "{warning}");
    }
    // Nor does the unit a name gives.
    let text = "time,heap_MiB,cpu\n2026-01-01,100,1\n2026-01-02,115,2\n2026-01-03,150,3\n\
                2026-01-04,1.5GB,4\n2026-01-05,720p,5\n";
    let [warning] = auto(text).unwrap().warnings().try_into().unwrap();
    assert!(flags_in(&warning).is_empty(), "{warning}");

    // A fraction of a B is billions, which `filesize` would round to bytes.
    let text = csv(&[json!("900k"), json!("1.1M"), json!("0.4B")]);
    let [warning] = auto(&text).unwrap().warnings().try_into().unwrap();
    assert_eq!(flags_in(&warning), ["value=number"]);
    let text = "time,size,cpu\n2026-01-01,900k,1\n2026-01-02,1.1M,2\n2026-01-03,0.4B,3\n";
    let [warning] = auto(text).unwrap().warnings().try_into().unwrap();
    assert_eq!(flags_in(&warning), ["size=number"]);
    // A whole one may be bytes, as `ls -lh` writes them, or billions.
    let text = "time,out,cpu\n2026-01-01,8.4K,1\n2026-01-02,569B,2\n2026-01-03,12K,3\n";
    let second = |plan: &Plan| {
        let unit = serde_json::to_value(plan).unwrap()["y"][0]["unit"].clone();
        (points(plan)[1].1, unit)
    };
    let [warning] = auto(text).unwrap().warnings().try_into().unwrap();
    assert_eq!(flags_in(&warning), ["out=filesize", "out=number"]);
    let plan = drawn(text, "time", "out", typed(&["out=filesize"])).unwrap();
    assert_eq!(second(&plan), (0.569, json!("kB")));
    // Bytes, if the name says sizes, with a warning.
    let text = text.replace("out", "size");
    let plan = auto(&text).unwrap();
    assert_eq!(second(&plan), (0.569, json!("kB")));
    let [warning] = plan.warnings().try_into().unwrap();
    assert_eq!(flags_in(&warning), ["size=filesize", "size=number"]);
    // A unit from the name reads it as bytes, and the rest in the unit.
    let text = "time,out_MiB,cpu\n2026-01-01,100,1\n2026-01-02,569B,2\n2026-01-03,115,3\n";
    let [warning] = auto(text).unwrap().warnings().try_into().unwrap();
    assert_eq!(flags_in(&warning), ["out_MiB=MiB"]);

    // `filesize` reads 100Mb as megabytes, as the rest are written.
    let text = csv(&[json!("100Mb"), json!("1GB"), json!("2GB")]);
    let [warning] = auto(&text).unwrap().warnings().try_into().unwrap();
    assert_eq!(flags_in(&warning), ["value=filesize"]);
}

#[test]
fn sizes_from_text_and_ranges_use_the_same_units() {
    use render_press::charts::linechart::Quantity;

    for (text, bytes, shown) in [
        ("12.5k", 12_500.0, "12.5 kB"),
        ("128Mi", 134_217_728.0, "134.217728 MB"),
        ("1.001kB", 1001.0, "1.001 kB"),
    ] {
        assert_eq!(Quantity::parse(text), Ok(Quantity::Filesize(bytes)));
        assert_eq!(
            values("value", "filesize", &csv(&[json!(text)]), 1, typed(&[])),
            shown
        );
    }
    assert_eq!(Quantity::parse("500B"), Ok(Quantity::Filesize(500.0)));
    assert_eq!(
        Quantity::parse("100Mb"),
        Ok(Quantity::Filesize(100_000_000.0))
    );
    assert_eq!(Quantity::parse("0.0015K"), Quantity::parse("0.0015kB"));
}

#[test]
fn formatted_sizes_and_durations_override_names_but_do_not_convert_bare_numbers() {
    for (name, with_unit, kind) in [
        ("took_ms", "1.5s", "duration"),
        ("heap_MiB", "3GB", "filesize"),
    ] {
        let text = csv(&[json!("1"), json!("2"), json!(with_unit)]).replace("value", name);
        assert_eq!(kind_of(name, &text, typed(&[])), "number");
        let text = csv(&[json!(with_unit), json!(with_unit), json!("2")]).replace("value", name);
        assert_eq!(kind_of(name, &text, typed(&[])), kind);
        assert!(drawn(&text, "x", name, typed(&[])).is_err());
    }
}

#[test]
fn percents_keep_their_scale_and_share_only_comparable_percent_panels() {
    use render_press::charts::linechart::Quantity;

    let text = "x,raw,cpu,peer,errors\n0,80,40%,50%,2.5%\n1,90,80%,60%,0.5%\n";
    let plan = drawn_with(text, linechart::Flags::default(), Options::default()).unwrap();
    assert_eq!(plan.explain()["panels"], "raw | cpu, peer | errors");
    let ranged = linechart::Flags {
        y_max: vec![Quantity::parse("100%").unwrap()],
        ..Default::default()
    };
    let plan = drawn_with(text, ranged, Options::default()).unwrap();
    assert_eq!(plan.explain()["panels"], "raw | cpu, peer, errors");
    let serialized = serde_json::to_value(&plan).unwrap();
    assert_eq!(serialized["y"][1]["kind"], "number");
    assert_eq!(serialized["y"][1]["unit"], "%");
    assert_eq!(serialized["axes"]["y_max"]["percent"], 100.0);

    let plan = drawn(
        "cpu,load\n45%,3\n50%,4\n",
        "cpu",
        "load",
        Options::default(),
    )
    .unwrap();
    assert_eq!(plan.explain()["x_kind"], "number");
    assert_eq!(plan.explain()["units"], "cpu: %");
    assert_eq!(points(&plan), [(45.0, 3.0), (50.0, 4.0)]);
}

#[test]
fn lines_arent_ranked_by_total_when_one_is_a_percent() {
    let text = "x,cpu,a,b,c,d,e,f,g,h,i,j\n0,1%,1,2,3,4,5,6,7,8,9,10\n\
                1,2%,2,4,6,8,10,12,14,16,18,20\n";
    let plan = drawn_with(text, linechart::Flags::default(), Options::default()).unwrap();
    assert_eq!(plan.explain()["y"], "cpu, a, b, c, d, e, f, g, h, i");

    let text = "x,raw,cpu,label\n0,1,1%,a\n0,2,2%,b\n0,3,3%,c\n0,4,4%,d\n0,5,5%,e\n0,6,6%,f\n";
    let flags = linechart::Flags {
        x: Some("x".into()),
        by: vec!["label".into()],
        ..Default::default()
    };
    let plan = drawn_with(text, flags, Options::default()).unwrap();
    assert_eq!(plan.explain()["left_out"], "f");
}

#[test]
fn grouped_values_read_as_written_but_range_flags_require_plain_digits() {
    use render_press::charts::linechart::Quantity;

    for (text, kind, drawn) in [
        ("1,234", "number", "1234"),
        ("1,500ms", "duration", "1.5 s"),
        ("1,234 MB", "filesize", "1.234 GB"),
        ("1,234%", "number (%)", "1234 %"),
    ] {
        assert_eq!(
            values("value", kind, &csv(&[json!(text)]), 1, typed(&[])),
            drawn
        );
        assert!(
            Quantity::parse(text)
                .unwrap_err()
                .contains("without separators")
        );
    }

    let text = csv(&[json!("1,234"), json!("2,345"), json!("1,5")]);
    let plan = drawn_with(&text, linechart::Flags::default(), typed(&[])).unwrap();
    assert!(plan.warnings()[0].contains("1,5"));
    assert_eq!(
        values("value", "number", &text, 3, typed(&["value=number"])),
        "1234 2345 -"
    );
}

#[test]
fn a_name_that_may_not_end_in_a_unit_gets_a_warning_with_flags_that_settle_it() {
    for (name, warning, readings) in [
        (
            "temp_min",
            "temp_min was read as minutes, from its name, but may be a minimum.\n\
             If it's minutes, add --type temp_min=min; if not, --type temp_min=number.",
            &["duration (min, from --type)", "number (from --type)"][..],
        ),
        (
            "bbox_h",
            "bbox_h was read as hours, from its name, but may be a height.\n\
             If it's hours, add --type bbox_h=h; if not, --type bbox_h=number.",
            &["duration (h, from --type)", "number (from --type)"],
        ),
        (
            "avg_hr",
            "avg_hr was read as hours, from its name, but may be a heart rate.\n\
             If it's hours, add --type avg_hr=h; if not, --type avg_hr=number.",
            &["duration (h, from --type)", "number (from --type)"],
        ),
    ] {
        let text = csv(&[json!(60), json!(70)]).replace("value", name);
        let plan = drawn(&text, "x", name, Options::default()).unwrap();
        assert_eq!(plan.warnings(), [warning]);
        let flags = flags_in(warning);
        assert_eq!(flags.len(), readings.len(), "{warning}");
        for (flag, reading) in flags.iter().zip(readings) {
            assert_eq!(kind_of(name, &text, typed(&[flag])), *reading);
            let plan = drawn(&text, "x", name, typed(&[flag])).unwrap();
            assert!(plan.warnings().is_empty(), "{flag}");
        }
        // The chart doesn't draw it.
        let plan = drawn(&text, "x", "y", Options::default()).unwrap();
        assert!(plan.warnings().is_empty(), "{name}");
    }
}

#[test]
fn a_min_beside_a_max_is_a_minimum() {
    let text = "x,y,Temp_Min,temp_max,temp (min),temp (MAX),wait_min\n1,1,2,9,2,9,3\n";
    let plan = drawn(text, "x", "y", Options::default()).unwrap();
    assert_eq!(
        plan.explain()["types"],
        "x: number, y: number, Temp_Min: number, temp_max: number, temp (min): number, \
         temp (MAX): number, wait_min: duration (min, from its name)"
    );
}

#[test]
fn durations_of_over_30_years_may_be_unix_times() {
    let name = "last_reload_seconds";
    let warnings = |cells: [i64; 3]| {
        let text = csv(&cells.map(|n| json!(n))).replace("value", name);
        drawn(&text, "x", name, Options::default())
            .unwrap()
            .warnings()
    };
    assert_eq!(
        warnings([1_767_348_000, 1_767_348_060, 0]),
        [format!(
            "{name} was read as seconds, from its name, but may be a Unix time.\n\
             If it's seconds, add --type {name}=s; if not, --type {name}=unix."
        )]
    );
    // One may be a mistake.
    assert!(warnings([1_767_348_000, 60, 0]).is_empty());
}

#[test]
fn the_size_of_numbers_says_whether_they_count_from_1970() {
    const SAMPLE: i64 = 1_767_225_600_000;
    for (name, numbers, expected, warns) in [
        // The size bears out the name.
        (
            "ts_ms",
            vec![SAMPLE, SAMPLE + 60_000],
            "datetime (ms since 1970, from its name)",
            false,
        ),
        (
            "start_ms",
            vec![0, 420],
            "duration (ms, from its name)",
            false,
        ),
        // Or overrules it.
        (
            "ts_ms",
            vec![4932, 3932],
            "duration (ms, from the size of its numbers)",
            true,
        ),
        (
            "start_ms",
            vec![SAMPLE, SAMPLE + 60_000],
            "datetime (ms since 1970, from the size of its numbers)",
            true,
        ),
        // More than half decide, leaving out what may stand for no date.
        (
            "ts_ms",
            vec![SAMPLE, 5],
            "datetime (ms since 1970, from its name)",
            false,
        ),
        (
            "ts_ms",
            vec![SAMPLE, 5, 6],
            "duration (ms, from the size of its numbers)",
            true,
        ),
        (
            "start_ms",
            vec![0, -1, SAMPLE],
            "datetime (ms since 1970, from the size of its numbers)",
            true,
        ),
        (
            "ts_ms",
            vec![0, -1],
            "datetime (ms since 1970, from its name)",
            false,
        ),
        // Some names are sure.
        (
            "epoch_ms",
            vec![5, 6],
            "datetime (ms since 1970, from its name)",
            false,
        ),
        (
            "uptime_ms",
            vec![SAMPLE, SAMPLE + 1],
            "duration (ms, from its name)",
            true,
        ),
    ] {
        let cells: Vec<Value> = numbers.iter().map(|n| json!(n)).collect();
        let text = csv(&cells).replace("value", name);
        let plan = drawn(&text, name, "x", typed(&[])).unwrap();
        let explained = plan.explain();
        let types = explained["types"].as_str().unwrap();
        assert!(
            types.contains(&format!("{name}: {expected}")),
            "{numbers:?}: {types}"
        );
        let warnings = plan.warnings();
        assert_eq!(warnings.len(), usize::from(warns), "{name}: {warnings:?}");
        let Some(warning) = warnings.first() else {
            continue;
        };
        // The first flag keeps what it was read as, and the other changes it.
        let was = expected.split(' ').next().unwrap();
        let other = if was == "duration" {
            "datetime"
        } else {
            "duration"
        };
        let flags = flags_in(warning);
        assert_eq!(flags.len(), 2, "{warning}");
        for (flag, kind) in flags.iter().zip([was, other]) {
            let plan = drawn(&text, name, "x", typed(&[flag])).unwrap();
            assert_eq!(plan.explain()["x_kind"], kind, "{flag}");
            assert!(plan.warnings().is_empty(), "{flag}");
        }
    }
}

#[test]
fn malformed_values_in_a_column_named_with_a_unit_suggest_its_unit() {
    for (name, cells, why, fix) in [
        (
            "load_ms",
            r#"["1", "2", "error"]"#,
            "1 value isn't a number, on line 4: error",
            "To draw the rest: --type load_ms=ms",
        ),
        (
            "heap_MiB",
            r#"["1", "2", "3GB"]"#,
            "1 value isn't a number, on line 4: 3GB",
            "To draw the rest: --type heap_MiB=MiB",
        ),
        (
            "took_ms",
            r#"["1", "2", "1.5s"]"#,
            "1 value isn't a number, on line 4: 1.5s",
            "To draw the rest: --type took_ms=ms",
        ),
        (
            "seen_unix",
            r#"["1767348000", "1767348001", "error", 1767348002000]"#,
            "2 values aren't datetimes, first on line 4: error, 1767348002000",
            "To draw the rest: --type seen_unix=unix",
        ),
        (
            "ts_s",
            r#"["1767348000000", "1767348001000", "0"]"#,
            "2 values aren't datetimes, first on line 2: 1767348000000, 1767348001000",
            "Is the unit right? For milliseconds: --type ts_s=unix-ms",
        ),
        (
            "ts_s",
            r#"["1767348000000", "1767348001000", "1e18"]"#,
            "3 values aren't datetimes, first on line 2: 1767348000000, 1767348001000, 1e18",
            "Is the unit right? For milliseconds: --type ts_s=unix-ms",
        ),
    ] {
        let cells: Vec<Value> = serde_json::from_str(cells).unwrap();
        let text = csv(&cells).replace("value", name);
        let auto = |options| drawn_with(&text, linechart::Flags::default(), options);
        let left_out = format!("{name} was left out: {why}.\n{fix}");
        assert_eq!(auto(Options::default()).unwrap().warnings(), [left_out]);
        let datetimes = why.contains("datetime");
        let (x, y) = if datetimes { (name, "y") } else { ("x", name) };
        let error = drawn(&text, x, y, Options::default()).unwrap_err();
        let (what, flag) = fix.split_once(": ").unwrap();
        let what = what[..1].to_lowercase() + &what[1..];
        assert_eq!(error.help, Some(format!("{what}, add {flag}")));
        let plan = drawn(&text, x, y, typed(&[&flags_in(fix)[0]]));
        assert!(plan.is_ok(), "{name}");
    }
}

/// `string` keeps text as written, to name lines.
#[test]
fn a_number_given_as_a_string_names_lines() {
    let table = input::read(b"x,y,code\n1,1,0\n1,2,137\n2,1,0\n2,3,137\n".as_slice()).unwrap();
    let request = Request::Linechart(linechart::Flags::default());
    let plan = charts::plan(table, &request, typed(&["code=string"])).unwrap();
    assert_eq!(plan.summary(), "x=x, y=y, by=code, 4 rows");
}

#[test]
fn a_flag_gives_types_to_several_columns_whatever_their_names() {
    let csv = "n,Duration (ms),a=b,\"size, free\",took_ms\n1,2,3,4,5\n";
    let one = ["Duration (ms)=s,a=b=min,size, free=MB,took_ms=number,n=number"];
    let several = [
        "Duration (ms)=s",
        "a=b=min",
        "size, free=MB,took_ms=number",
        "n=number",
    ];
    for types in [&one[..], &several] {
        // `--no-detect-types` is only for columns with no type given.
        let options = Options {
            detect_types: false,
            ..typed(types)
        };
        let plan = drawn(csv, "n", "took_ms", options).unwrap();
        assert_eq!(
            plan.explain()["types"],
            "n: number (from --type), Duration (ms): duration (s, from --type), \
             a=b: duration (min, from --type), size, free: filesize (MB, from --type), \
             took_ms: number (from --type)"
        );
    }
    // A name can look like more of the flag, and a CSV header can repeat one.
    let csv = "n,\"up{job=\"\"a\"\",env=\"\"b\"\"}\",took,took\n1,2%,3,4\n";
    let types = typed(&["up{job=\"a\",env=\"b\"}=number,took=ms"]);
    let plan = drawn(csv, "n", "took", types).unwrap();
    assert_eq!(
        plan.explain()["types"],
        "n: number, up{job=\"a\",env=\"b\"}: number (from --type), \
         took: duration (ms, from --type), took: duration (ms, from --type)"
    );
}

/// Mistakes in the flag: the types given, the message and the help.
const MISTAKES: &[(&str, &str, &str)] = &[
    (
        "tok=ms",
        "--type tok=ms: no column named 'tok'",
        "columns: day (string), took (number), at (number), load (string), spread (duration)",
    ),
    (
        "my col=ms",
        "--type 'my col=ms': no column named 'my col'",
        "columns: day (string), took (number), at (number), load (string), spread (duration)",
    ),
    (
        "took=ms,took=s",
        "--type: took is given two types, ms and s",
        "",
    ),
    (
        "took=meters",
        "--type took=meters: no type named 'meters'",
        "types: number, percent, duration, filesize, datetime, bool or string; the unit of bare numbers, \
         such as ms, s, min, h, day, B, MB or MiB; or, for Unix times, unix, unix-ms, unix-us or \
         unix-ns",
    ),
    (
        "took=m",
        "--type took=m: m may be minutes, meters or millions",
        "use min for minutes, or number for any others",
    ),
    (
        "took=ms,at",
        "--type 'at' has no type",
        "give the type after an =, as in --type took=ms",
    ),
    (
        "day=datetime",
        "--type day=datetime: none of its 5 values is a datetime, first on line 2: later, soon, \
         \"by May, maybe\", …",
        "",
    ),
    (
        "load=number",
        "--type load=number: its only value isn't a number, on line 4: idle",
        "",
    ),
    (
        "took=duration",
        "--type took=duration: none of its 5 values is a duration, first on line 2: 6, 5",
        "for bare numbers, give their unit, as in --type took=ms",
    ),
    (
        "at=datetime",
        "--type at=datetime: none of its 5 values is a datetime, first on line 2: \
         1767348000000, 1767348001000, 1e18",
        "for Unix times in milliseconds, use --type at=unix-ms",
    ),
    (
        "at=unix",
        "--type at=unix: none of its 5 values is a datetime, first on line 2: \
         1767348000000, 1767348001000, 1e18",
        "is the unit right? For milliseconds, use --type at=unix-ms",
    ),
    (
        "spread=number",
        "--type spread=number: none of its 2 values is a number, first on line 2: 5m, 3s",
        "text after the numbers is dropped if it's the same in more than half of them",
    ),
];

#[test]
fn mistakes_in_the_flag_say_what_to_give() {
    let csv = "day,took,at,load,spread\n\
               soon,5,1767348000000,,5m\n\
               later,6,1767348000000,,3s\n\
               later,6,1767348000000,idle,\n\
               \"by May, maybe\",6,1767348001000,,\n\
               never,6,1e18,,\n";
    for (types, message, help) in MISTAKES {
        let error = drawn(csv, "at", "took", typed(&[types])).unwrap_err();
        assert_eq!(error.message, *message);
        assert_eq!(error.help.as_deref().unwrap_or(""), *help, "{types}");
    }
}

#[test]
fn a_type_nushell_gave_a_column_is_kept() {
    let given = |declared: &str, cell: Value, given: &str| {
        let text = typed_json(&[cell], Some(declared));
        match drawn(&text, "x", "y", typed(&[&format!("value={given}")])) {
            Ok(plan) => plan.explain()["types"].as_str().unwrap().to_owned(),
            Err(e) => format!("{}\n{}", e.message, e.help.unwrap_or_default()),
        }
    };
    assert_eq!(
        given("duration", json!(2_000_000_000), "ms"),
        "x: number, y: number, value: duration"
    );
    assert_eq!(
        given("datetime", json!("2026-01-02T10:00:00Z"), "unix"),
        "x: number, y: number, value: datetime"
    );
    assert_eq!(
        given("duration", json!(2_000_000_000), "number"),
        "--type value=number: value is a duration in Nushell\n\
         convert it first, for example with `update value { $in / 1sec }`"
    );
    assert_eq!(
        given("filesize", json!(2000), "string"),
        "--type value=string: value is a filesize in Nushell\n\
         convert it first, for example with `update value { into string }`"
    );
    // Whole numbers aren't durations until the flag gives their unit.
    assert_eq!(
        given("filesize", json!(2000), "duration"),
        "--type value=duration: value is a filesize in Nushell\n\
         convert it first, for example with `update value { into int }`, \
         then say what its numbers are, as in --type value=ms"
    );
    assert_eq!(
        given("datetime", json!("2026-01-02T10:00:00Z"), "duration"),
        "--type value=duration: value is a datetime in Nushell\n\
         convert it first, for example with `update value { into int }`, \
         then say what its numbers are, as in --type value=ns"
    );
    // Text beside durations would fail to convert.
    assert_eq!(
        given("duration", json!("unavailable"), "unix"),
        "--type value=unix: value is a duration in Nushell\n\
         convert it first, for example with `update value { try { into int } }`, \
         then say what its numbers are, as in --type value=unix-ns"
    );
    // A number has no unit, so the flag can say what it is.
    assert_eq!(
        given("int", json!(2), "ms"),
        "x: number, y: number, value: duration (ms, from --type)"
    );
}

#[test]
fn values_that_dont_fit_are_gaps_with_a_warning() {
    let csv = "day,load,spare\n\
               2026-01-01,1,x\n\
               2026-01-02,error,1\n\
               2026-13-45,2,2\n\
               2026-01-03,n/a,3\n\
               2026-01-04,error,3\n\
               2026-01-05,,3\n\
               2026-01-06,\"off, idle\",3\n\
               2026-01-07,?,3\n\
               2026-01-08,4,3\n";
    // `spare` isn't drawn, so its misfit isn't mentioned.
    let types = typed(&["day=datetime,load=number,spare=number"]);
    let plan = drawn(csv, "day", "load", types).unwrap();
    assert_eq!(
        plan.warnings(),
        [
            "left out 1 row where day isn't a datetime, on line 4: 2026-13-45",
            "left out 4 values of load that aren't numbers, first on line 3: error, \
             \"off, idle\", ?",
            "load has 1 missing value: n/a",
        ]
    );
    // Rows of a JSON array count from 0, as Nushell counts them.
    let json = r#"[{"x": 1, "y": 1}, {"x": 2, "y": "bad"}]"#;
    let plan = drawn(json, "x", "y", typed(&["y=number"])).unwrap();
    assert_eq!(
        plan.warnings(),
        ["left out 1 value of y that isn't a number, in row 1: bad"]
    );
    // Text in a column Nushell typed doesn't fit either, even a number,
    // which would be nanoseconds.
    let cells = [json!(2_000_000_000), json!("150"), json!("bad")];
    let text = typed_json(&cells, Some("duration"));
    let plan = drawn(&text, "x", "value", typed(&["value=duration"])).unwrap();
    assert_eq!(points(&plan), [(0.0, 2.0)]);
    assert_eq!(
        plan.warnings(),
        ["left out 2 values of value that aren't durations, first in row 1: 150, bad"]
    );
}

/// Cells, as JSON, with values that don't fit the kind most of them are;
/// that kind; and those values, in what's said of them.
const MALFORMED: &[(&str, &str, &str)] = &[
    (r#"["1", "2", "error"]"#, "number", "error"),
    (r#"["5m ago", "1", "2"]"#, "number", "5m ago"),
    (r#"["1", "2026-01-02", "2"]"#, "number", "2026-01-02"),
    (r#"["1,2,3", "1", "2"]"#, "number", "\"1,2,3\""),
    (
        r#"["2", "1", "3", "NaN", "a", "b", "", "4", "5"]"#,
        "number",
        "a, b",
    ),
    (
        r#"["2026-01-02", "2026-13-45", "2026-01-03"]"#,
        "datetime",
        "2026-13-45",
    ),
    (r#"["2026-01-02", "2026-01-03", "3"]"#, "datetime", "3"),
];

#[test]
fn a_column_with_malformed_values_is_left_out_unless_its_cells_are_text() {
    for (cells, kind, listed) in MALFORMED {
        let cells: Vec<Value> = serde_json::from_str(cells).unwrap();
        let bad: Vec<&str> = listed.split(", ").collect();
        let is_bad = |c: &&Value| bad.contains(&c.as_str().unwrap()) || c == &&json!("1,2,3");
        let first = cells.iter().position(|c| is_bad(&c)).unwrap();
        let many = cells.iter().filter(is_bad).count() > 1;
        for (text, place) in [
            (csv(&cells), format!("on line {}", first + 2)),
            (json_array(&cells), format!("in row {first}")),
            (json_lines(&cells), format!("on line {}", first + 1)),
            (
                typed_json(&cells, Some("string")),
                format!("in row {first}"),
            ),
        ] {
            let (arent, that, place) = if many {
                let place = format!("first {place}: {listed}");
                (
                    format!("2 values aren't {kind}s"),
                    format!("2 values that aren't {kind}s"),
                    place,
                )
            } else {
                let place = format!("{place}: {listed}");
                (
                    format!("1 value isn't a {kind}"),
                    format!("1 value that isn't a {kind}"),
                    place,
                )
            };
            // The chart would have picked it.
            let plan = drawn_with(&text, linechart::Flags::default(), Options::default()).unwrap();
            let left_out = format!(
                "value was left out: {arent}, {place}.\nTo draw the rest: --type value={kind}"
            );
            let gaps = |plan: &Plan| -> Vec<String> {
                let warnings = plan.warnings().into_iter();
                warnings.filter(|w| !w.contains("missing")).collect()
            };
            assert_eq!(gaps(&plan), [left_out], "{text}");
            assert!(plan.info().is_empty(), "{text}");
            // It has no need of it.
            let plan = drawn(&text, "x", "y", Options::default()).unwrap();
            assert!(plan.warnings().is_empty(), "{text}");
            let ignored = plan.explain()["ignored"].clone();
            assert_eq!(ignored, format!("value ({arent})"), "{text}");
            // A flag names it, for a value, then for text.
            let (x, y) = if *kind == "number" {
                ("x", "value")
            } else {
                ("value", "y")
            };
            let flag = if *kind == "number" { "y" } else { "x" };
            let error = drawn(&text, x, y, Options::default()).unwrap_err();
            assert_eq!(error.message, format!("--{flag} value has {that}, {place}"));
            let help = format!("to draw the rest, add --type value={kind}");
            assert_eq!(error.help, Some(help));
            let by = linechart::Flags {
                y: vec!["y".to_owned()],
                by: vec!["value".to_owned()],
                ..Default::default()
            };
            let plan = drawn_with(&text, by, Options::default()).unwrap();
            assert!(plan.warnings().is_empty(), "{text}");
            // The flag every message gives draws the rest. For numbers, it
            // reads text after one too.
            let gap = usize::from(*listed != "5m ago");
            let options = typed(&[&format!("value={kind}")]);
            let plan = drawn(&text, x, y, options).unwrap();
            assert_eq!(gaps(&plan).len(), gap, "{text}");
        }
    }
}

#[test]
fn a_malformed_column_isnt_picked_as_another_kind() {
    // `level` isn't text that splits the lines, nor is `ok` a measure, but
    // nothing would have picked them.
    let csv = "at,load,level,ok\n\
               2026-01-01,1,1,true\n2026-01-02,2,1,false\n2026-01-03,3,low,maybe\n";
    let auto = |csv: &str| drawn_with(csv, linechart::Flags::default(), Options::default());
    let plan = auto(csv).unwrap();
    assert_eq!(plan.summary(), "x=at, y=load, 3 rows");
    assert_eq!(plan.warnings().len(), 1);
    assert_eq!(
        plan.explain()["ignored"],
        "level (1 value isn't a number), ok (1 value isn't a bool)"
    );
    // With no other time, the x is the row, or a number in order.
    let plan = auto("at,load\n2026-01-01,3\n2026-13-45,2\n2026-01-03,1\n").unwrap();
    assert_eq!(plan.summary(), "x=row, y=load, 3 rows");
    // With nothing left to draw, the error says why.
    let error = auto("at,load\n2026-01-01,3\n2026-01-02,2\n2026-01-03,off\n").unwrap_err();
    assert_eq!(
        error.to_string(),
        "render linechart: nothing to plot: no number, percent, duration or file-size column; use --y\n\
         help: columns: at (datetime), load (number)\n\
         load was left out: 1 value isn't a number, on line 4: off.\n\
         To draw the rest: --type load=number"
    );
}

#[test]
fn words_for_missing_values_are_gaps() {
    let words = [
        "null",
        "None",
        "NIL",
        "undefined",
        "NA",
        "n/a",
        "NaN",
        "-",
        "--",
        "\\N",
        "(null)",
        "Unknown",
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
    for word in words {
        let text = csv(&[json!("1"), json!(word), json!("2")]);
        let plan = drawn(&text, "x", "value", Options::default()).unwrap();
        assert_eq!(points(&plan), [(0.0, 1.0), (2.0, 2.0)], "{word}");
        assert_eq!(
            plan.warnings(),
            [format!("value has 1 missing value: {word}")]
        );
    }
    let cells: Vec<Value> = ["unknown", "NA", "1", "-", "unknown", "--"]
        .map(Value::from)
        .to_vec();
    let warned = "value has 5 missing values: unknown, NA, -, …";
    let plan = drawn(&csv(&cells), "x", "value", Options::default()).unwrap();
    assert_eq!(plan.warnings(), [warned]);
    // With no value at all, `--type` has nothing to read.
    let error = drawn(
        &csv(&[json!("unknown"), json!("NA"), json!("")]),
        "x",
        "value",
        typed(&["value=number"]),
    );
    assert_eq!(
        error.unwrap_err().message,
        "--type value=number: none of its 2 values is a number, first on line 2: unknown, NA"
    );
    // A row with no x can't be drawn, and text keeps the words.
    let csv = "at,load,host\n2026-01-01,1,unknown\nunknown,2,a\n2026-01-02,3,unknown\n\
               2026-01-02,4,a\n";
    let plan = drawn_with(csv, linechart::Flags::default(), Options::default()).unwrap();
    assert_eq!(plan.summary(), "x=at, y=load, by=host, 4 rows");
    assert_eq!(
        plan.warnings(),
        [
            "at has 1 missing value: unknown",
            "left out 1 row with no at"
        ]
    );
    let lines = plan.explain()["lines"].clone();
    assert_eq!([&lines[0]["series"], &lines[1]["series"]], ["unknown", "a"]);
}

#[test]
fn a_mix_of_nushells_types_is_left_out_with_a_warning() {
    let text = typed_json(&[json!(2_000_000_000), json!(150)], Some("mixed"));
    let plan = drawn_with(&text, linechart::Flags::default(), Options::default()).unwrap();
    assert_eq!(
        plan.warnings(),
        ["value was left out: it has a mix of types in Nushell.\n\
          To draw it: `update value { into string }`, and give its type, as in --type value=ms"]
    );
    // The chart has no need of it.
    let plan = drawn(&text, "x", "y", Options::default()).unwrap();
    assert!(plan.warnings().is_empty());
    assert_eq!(plan.info(), ["ignored: value"]);
    // `into string` fails on null, and on a row without the column.
    let gaps = typed_json(
        &[json!(2_000_000_000), json!(null), json!(150)],
        Some("mixed"),
    );
    let plan = drawn_with(&gaps, linechart::Flags::default(), Options::default()).unwrap();
    let warnings = plan.warnings().join("\n");
    assert!(
        warnings.contains("`update value? { try { into string } }`"),
        "{warnings}"
    );
    // From JSON, numbers beside text have no types to lose.
    let text = json_array(&[json!(150), json!("1.5s")]);
    let plan = drawn_with(&text, linechart::Flags::default(), Options::default()).unwrap();
    assert!(plan.warnings().is_empty());
}

#[test]
fn times_of_day_that_may_pass_midnight_get_a_warning() {
    let warnings = |times: &str| {
        let rows = times.split(' ').enumerate();
        let rows: Vec<String> = rows.map(|(i, time)| format!("{time},{i}\n")).collect();
        let csv = format!("at,load\n{}", rows.concat());
        let plan = drawn(&csv, "at", "load", typed(&["at=datetime"])).unwrap();
        plan.warnings().join("\n")
    };
    assert_eq!(warnings("10:00 11:00 22:00"), "");
    // The newest row last, then first.
    assert_eq!(
        warnings("10:00:00 21:00:00 23:59:50 00:00:10"),
        "at's times may pass midnight on line 5, from 23:59:50 to 00:00:10: add dates if so"
    );
    assert_eq!(
        warnings("00:00:10 23:59:50 23:59:40"),
        "at's times may pass midnight on line 3, from 00:00:10 to 23:59:50: add dates if so"
    );
}
