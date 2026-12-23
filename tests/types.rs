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
    ("mixed", "[2000000000, 150]", "mixed"),
];

/// The kind `--explain` gives a column of these cells, in a table with
/// numbers to draw beside it.
fn kind(input: &str, options: Options) -> String {
    let plan = drawn(input, "x", "y", options).unwrap();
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
        "- - - - 5",
    ),
    (
        "duration",
        r#"["90s", "5min", 0, null, 7, "2GB", "5m", "1m30s"]"#,
        "duration (from --type)",
        "1.5 5 0 - - - - - min",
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
        "2026-12-22T10:30:00 2026-12-22T09:05:00 2026-12-22T23:30:00 - 2026-01-02T10:00:00",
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

/// The options for `--type`, with today a fixed date.
fn typed(types: &[&str]) -> Options {
    Options {
        types: types.iter().map(|t| t.to_string()).collect(),
        today: jiff::civil::date(2026, 12, 22),
        ..Default::default()
    }
}

fn drawn(input: &str, x: &str, y: &str, options: Options) -> Result<Plan, Error> {
    let table = input::read(input.as_bytes()).unwrap();
    let request = Request::Linechart(linechart::Flags {
        x: Some(x.to_owned()),
        y: vec![y.to_owned()],
        ..Default::default()
    });
    charts::plan(table, &request, options)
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

/// The values drawn for the column `value` of `rows` rows.
fn values(input: &str, rows: usize, given: &str) -> String {
    let options = typed(&[&format!("value={given}")]);
    let datetimes = given.starts_with("unix") || given == "datetime";
    let (texts, unit) = if datetimes {
        let plan = drawn(input, "value", "y", options).unwrap();
        let time = |ms: f64| {
            let micros = (ms * 1000.0).round() as i64;
            let time = jiff::Timestamp::from_microsecond(micros).unwrap();
            jiff::tz::TimeZone::UTC.to_datetime(time).to_string()
        };
        let points = points(&plan).into_iter();
        let texts: Vec<_> = points.map(|(x, y)| (y as usize, time(x))).collect();
        (texts, None)
    } else {
        let plan = drawn(input, "x", "value", options).unwrap();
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
            assert_eq!(
                kind(&text, typed(&[&format!("value={given}")])),
                *explained,
                "{case}"
            );
            if !expected.is_empty() {
                assert_eq!(values(&text, cells.len(), given), *expected, "{case}");
            }
        }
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
        "columns: day (string), took (number), at (number), load (string), spread (string)",
    ),
    (
        "my col=ms",
        "--type 'my col=ms': no column named 'my col'",
        "columns: day (string), took (number), at (number), load (string), spread (string)",
    ),
    (
        "took=ms,took=s",
        "--type: took is given two types, ms and s",
        "",
    ),
    (
        "took=meters",
        "--type took=meters: no type named 'meters'",
        "types: number, duration, filesize, datetime, bool or string; the unit of bare numbers, \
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
         1767348000000, 1767348001000",
        "for Unix times in milliseconds, use --type at=unix-ms",
    ),
    (
        "at=unix",
        "--type at=unix: none of its 5 values is a datetime, first on line 2: \
         1767348000000, 1767348001000",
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
               never,6,1767348001000,,\n";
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
        given("duration", json!("unavailable"), "datetime"),
        "--type value=datetime: value is a duration in Nushell\n\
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
    // Without `--type`, the bad date makes `day` text.
    let error = drawn(csv, "day", "spare", Options::default()).unwrap_err();
    assert_eq!(
        error.message,
        "--x day is a string column, not a datetime, number or duration"
    );
    // `spare` isn't drawn, so its misfit isn't mentioned.
    let types = typed(&["day=datetime,load=number,spare=number"]);
    let plan = drawn(csv, "day", "load", types).unwrap();
    assert_eq!(
        plan.warnings(),
        [
            "left out 1 row where day isn't a datetime, on line 4: 2026-13-45",
            "left out 5 values of load that aren't numbers, first on line 3: error, n/a, \
             \"off, idle\", …",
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
    let plan = drawn(&text, "x", "value", Options::default()).unwrap();
    assert_eq!(points(&plan), [(0.0, 2.0)]);
    assert_eq!(
        plan.warnings(),
        ["left out 2 values of value that aren't durations, first in row 1: 150, bad"]
    );
}

#[test]
fn times_of_day_are_drawn_on_todays_date_with_a_warning() {
    let warnings = |times: &str| {
        let rows = times.split(' ').enumerate();
        let rows: Vec<String> = rows.map(|(i, time)| format!("{time},{i}\n")).collect();
        let csv = format!("at,load\n{}", rows.concat());
        let plan = drawn(&csv, "at", "load", typed(&["at=datetime"])).unwrap();
        plan.warnings().join("\n")
    };
    let today = "at has times with no date, so they were drawn on today's, 2026-12-22";
    assert_eq!(warnings("10:00 11:00 22:00"), today);
    // The newest row last, then first.
    assert_eq!(
        warnings("10:00:00 21:00:00 23:59:50 00:00:10"),
        format!(
            "{today}. They may pass midnight on line 5, from 23:59:50 to 00:00:10: \
             add dates if so."
        )
    );
    assert_eq!(
        warnings("00:00:10 23:59:50 23:59:40"),
        format!(
            "{today}. They may pass midnight on line 3, from 00:00:10 to 23:59:50: \
             add dates if so."
        )
    );
}
