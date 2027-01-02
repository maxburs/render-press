//! Everything `render` prints that a change to how the source is organized
//! mustn't change: the help, each fixture's whole plan, explanation, picture
//! and warnings for each chart, and the whole output of errors and warnings.

mod pictures;

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

const CHARTS: [&str; 5] = [
    "linechart",
    "timeline",
    "flamechart",
    "barchart",
    "columnchart",
];

const FIXTURES: [&str; 12] = [
    "derived/ci-daily-median.json",
    "derived/ci-daily.json",
    "derived/ha-sensors.json",
    "derived/ha-states.json",
    "home-assistant/history.json",
    "seattle/drawbridges.csv",
    "seattle/fremont-bridge.csv",
    "synthetic/build-telemetry.csv",
    "synthetic/ci-runs.json",
    "synthetic/daily-users-wide.json",
    "synthetic/daily-users.csv",
    "synthetic/run-steps.json",
];

/// Runs `render` in a fresh folder, in a zone with daylight saving time
/// unless the first argument sets `TZ=`, and returns its exit code, stdout
/// and stderr.
fn render(args: &[&str], stdin: &[u8]) -> (i32, String, String) {
    let (tz, args) = match args.split_first() {
        Some((first, rest)) if first.starts_with("TZ=") => (&first[3..], rest),
        _ => ("America/Los_Angeles", args),
    };
    let dir = tempfile::tempdir().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_render"))
        .args(args)
        .current_dir(dir.path())
        .env("TERM_PROGRAM", "vscode")
        .env("TZ", tz)
        .env("NO_COLOR", "1")
        .env_remove("CLICOLOR_FORCE")
        .env("RENDER_NO_QUERIES", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(stdin).unwrap();
    let out = child.wait_with_output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

fn fixture(path: &str) -> String {
    format!("{}/tests/fixtures/{path}", env!("CARGO_MANIFEST_DIR"))
}

/// JSON with an item a line, except that lists of plain values, and anything
/// `levels` deep, stay on one line, so long plans stay short enough to read
/// in a diff.
fn json(value: &Value, levels: usize) -> String {
    fn write(out: &mut String, value: &Value, indent: usize, levels: usize) {
        let pad = "  ".repeat(indent + 1);
        let end = "  ".repeat(indent);
        match value {
            _ if indent == levels => out.push_str(&value.to_string()),
            Value::Array(items)
                if !items.is_empty() && items.iter().any(|v| v.is_array() || v.is_object()) =>
            {
                out.push_str("[\n");
                for (i, item) in items.iter().enumerate() {
                    out.push_str(&pad);
                    write(out, item, indent + 1, levels);
                    out.push_str(if i + 1 < items.len() { ",\n" } else { "\n" });
                }
                write!(out, "{end}]").unwrap();
            }
            Value::Object(fields) if !fields.is_empty() => {
                out.push_str("{\n");
                for (i, (key, item)) in fields.iter().enumerate() {
                    write!(out, "{pad}{}: ", Value::from(key.as_str())).unwrap();
                    write(out, item, indent + 1, levels);
                    out.push_str(if i + 1 < fields.len() { ",\n" } else { "\n" });
                }
                write!(out, "{end}}}").unwrap();
            }
            _ => out.push_str(&value.to_string()),
        }
    }
    let mut out = String::new();
    write(&mut out, value, 0, levels);
    out
}

/// What a run printed, with `--plan`'s output unpacked so its plan reads as
/// JSON rather than as one long string.
fn transcript(args: &[&str], stdin: &[u8]) -> String {
    transcript_to(args, stdin, usize::MAX)
}

/// The same, with a plan's JSON `levels` deep on one line.
fn transcript_to(args: &[&str], stdin: &[u8], levels: usize) -> String {
    let (code, stdout, stderr) = render(args, stdin);
    let made = serde_json::from_str::<Value>(&stdout).ok();
    let stdout = match made.filter(|made| made.get("plan").is_some()) {
        Some(mut made) => {
            made["plan"] = serde_json::from_str(made["plan"].as_str().unwrap()).unwrap();
            json(&made, levels) + "\n"
        }
        None => stdout,
    };
    format!("exit: {code}\n--- stdout\n{stdout}--- stderr\n{stderr}")
}

#[test]
fn help() {
    let mut out = String::new();
    for command in [
        "",
        "linechart",
        "timeline",
        "flamechart",
        "barchart",
        "columnchart",
        "draw",
        "init",
    ] {
        for flag in ["--help", "-h"] {
            let args: Vec<&str> = [command, flag]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect();
            writeln!(
                out,
                "=== render {}\n{}",
                args.join(" "),
                transcript(&args, b"")
            )
            .unwrap();
        }
    }
    insta::assert_snapshot!(out);
}

/// What the snapshots of a fixture and chart are called.
fn name(chart: &str, path: &str) -> String {
    format!("{chart}__{}", path.replace(['/', '.'], "_"))
}

#[test]
fn plans() {
    for chart in CHARTS {
        for path in FIXTURES {
            let file = fixture(path);
            let mut out = transcript(&[chart, "--plan", &file], b"");
            writeln!(out, "=== --explain").unwrap();
            out.push_str(&transcript(&[chart, "--explain", &file], b""));
            let name = name(chart, path);
            insta::assert_snapshot!(name, out);
        }
    }
}

/// A picture of each chart each fixture draws. Where a fixture can't draw a
/// chart, `plans` has the error. The charts are drawn in parallel, so one
/// changed picture doesn't stop this test from checking the rest.
#[test]
fn drawn() {
    let dir = tempfile::tempdir().unwrap();
    let draw = |chart: &str, path: &str| {
        let name = name(chart, path);
        let png = dir.path().join(format!("{name}.png"));
        let file = fixture(path);
        let (planned, ..) = render(&[chart, "--plan", &file], b"");
        let (drawn, _, stderr) = render(&[chart, "--out", png.to_str().unwrap(), &file], b"");
        assert_eq!(drawn, planned, "{name}: {stderr}");
        if drawn == 0 {
            pictures::assert_picture(&name, std::fs::read(png).unwrap());
        } else {
            let old = Path::new(pictures::FOLDER).join(format!("{name}.snap.png"));
            assert!(
                !old.exists(),
                "{name}: the fixture no longer draws this chart. If that's intended, \
                 delete its .snap and .snap.png in tests/snapshots/charts/"
            );
        }
    };
    each_chart(draw);
}

/// Calls `run` with every chart and fixture, and returns what it returned.
/// It runs the fixtures at the same time but each one's charts in turn, as a
/// process for every chart at once can need more open files than macOS allows.
fn each_chart<T: Send>(run: impl Fn(&str, &str) -> T + Sync) -> Vec<T> {
    let run = &run;
    std::thread::scope(|threads| {
        let fixtures = FIXTURES.map(|path| threads.spawn(move || CHARTS.map(|c| run(c, path))));
        fixtures
            .into_iter()
            .flat_map(|fixture| fixture.join().unwrap())
            .collect()
    })
}

/// What `render` prints beside each chart each fixture draws, in each way it
/// can draw one: to a file, with no terminal to draw in, and from a saved plan.
/// The last should warn only about drawing, such as what doesn't fit in a narrow
/// chart, as the rest was printed when the plan was made. Runs that print
/// nothing and succeed are left out.
#[test]
fn messages() {
    let messages = |chart: &str, path: &str| {
        let file = fixture(path);
        let (code, plan, planned) = render(&[chart, "--plan", &file], b"");
        if code != 0 {
            return String::new();
        }
        let plan: Value = serde_json::from_str(&plan).unwrap();
        let plan = plan["plan"].as_str().unwrap().as_bytes();
        let runs = [
            (
                "--out chart.svg",
                render(&[chart, "--out", "chart.svg", &file], b""),
            ),
            ("no terminal", render(&[chart, &file], b"")),
            ("--plan", (code, String::new(), planned)),
            (
                "draw --width 240",
                render(&["draw", "--to", "svg", "--width", "240"], plan),
            ),
        ];
        let mut out = format!("=== {chart} {path}\n");
        for (run, (code, _, stderr)) in runs {
            if code == 0 && stderr.is_empty() {
                continue;
            }
            write!(out, "--- {run}, exit: {code}\n{stderr}").unwrap();
        }
        out
    };
    insta::assert_snapshot!(each_chart(messages).concat());
}

/// Errors, and runs that warn, with what they print in full.
#[test]
fn errors_and_warnings() {
    let users = fixture("synthetic/daily-users.csv");
    let steps = fixture("synthetic/run-steps.json");
    let runs = fixture("synthetic/ci-runs.json");
    let sensors = fixture("derived/ha-sensors.json");
    let states = fixture("derived/ha-states.json");
    let flat = b"key,up,start,end\n1,,2026-01-01T00:00:00Z,2026-01-01T00:01:00Z\n";
    let nested =
        br#"[{"a": [1], "n": 2, "start": "2026-01-01T00:00:00Z", "end": "2026-01-01T00:00:01Z"}]"#;
    let backwards = b"start,end,state\n2026-01-01T00:00:01Z,2026-01-01T00:00:00Z,on\n";
    let long_rows = b"date,v\n2026-01-01,1,extra\n2026-01-02,2\n2026-01-03,3,4,5\n";
    let local = b"time,v\n2026-11-01T00:30:00-07:00,1\n2026-11-01 02:30:00,2\n";
    let cases: Vec<(Vec<&str>, &[u8])> = vec![
        (vec!["linechart", "--x", "nope", &users], b""),
        (vec!["linechart", "--y", "nope", &users], b""),
        (vec!["linechart", "--by", "nope", &users], b""),
        (vec!["linechart", "--x", "platform", &users], b""),
        (vec!["linechart", "--y", "platform", &users], b""),
        (
            vec!["linechart", "--y", "active_users,active_users", &users],
            b"",
        ),
        (vec!["linechart", "--out", "chart.txt", &users], b""),
        (vec!["linechart", "--legend", "left", &users], b""),
        (vec!["linechart", "--y-min", "1,000", &users], b""),
        (vec!["linechart", "--y-max", "2parsecs", &users], b""),
        (
            vec!["linechart", "--y-max", "5", "--y-max", "6", &users],
            b"",
        ),
        (
            vec!["linechart", "--y-min", "1sec", "--y-max", "0", &users],
            b"",
        ),
        (
            vec![
                "linechart",
                "--y-min",
                "-5",
                "--y-max",
                "2sec",
                "--y-title",
                "Users",
                "--explain",
                &users,
            ],
            b"",
        ),
        (
            vec![
                "linechart",
                "--verbose",
                "--y-min",
                "10000",
                "--y-max",
                "14000",
                "--out",
                "chart.svg",
                &users,
            ],
            b"",
        ),
        (
            vec!["linechart", "--verbose", "--out", "chart.svg", &runs],
            b"",
        ),
        (vec!["linechart", "--x-log", &users], b""),
        (vec!["linechart", "--y-log", "--y-min", "0", &users], b""),
        (
            vec![
                "linechart",
                "--verbose",
                "--y-log",
                "--x-log",
                "--y-max",
                "100",
                "--out",
                "chart.svg",
            ],
            b"x,v\n-1,2\n1,0\n2,5\n3,2000\n",
        ),
        (
            vec!["linechart", "--no-detect-types", "--explain", &users],
            b"",
        ),
        (vec!["linechart", "--explain"], long_rows),
        (vec!["linechart", "--explain"], local),
        (vec!["linechart", "--explain"], b""),
        (vec!["linechart", "--explain"], b"[1, 2]"),
        (vec!["linechart", "--explain"], b"{\"a\": 1"),
        (vec!["linechart", "--explain"], b"\xff"),
        (
            vec!["linechart", "--explain"],
            "╭───┬───╮\n│ # │ a │\n".as_bytes(),
        ),
        (
            vec!["linechart", "--explain"],
            b"{\"render-press\": \"table\", \"rows\": []}",
        ),
        (vec!["linechart", "--explain"], b"name\nweb\n"),
        (vec!["linechart", "--explain"], b"date,users\n"),
        (vec!["timeline", "--explain"], b"[]"),
        (
            vec!["TZ=America/Los_Angels", "linechart", "--explain"],
            local,
        ),
        (vec!["linechart", "--out", "chart.svg", &runs], b""),
        (vec!["timeline", &states], b""),
        (
            vec!["flamechart", "--id", "id", "--parent", "id", &steps],
            b"",
        ),
        (vec!["flamechart", "--id", "a", "--explain"], nested),
        (vec!["linechart"], b"date,v\n2026-01-01,1\n"),
        (vec!["timeline", "--start", "nope", &steps], b""),
        (vec!["timeline", "--end", "nope", &steps], b""),
        (vec!["timeline", "--duration", "nope", &steps], b""),
        (vec!["timeline", "--by", "nope", &steps], b""),
        (vec!["timeline", "--color", "nope", &steps], b""),
        (vec!["timeline", "--start", "name", &steps], b""),
        (vec!["timeline", "--duration", "name", &steps], b""),
        (
            vec![
                "timeline",
                "--start",
                "started_at",
                "--end",
                "started_at",
                &steps,
            ],
            b"",
        ),
        (
            vec![
                "timeline",
                "--end",
                "finished_at",
                "--duration",
                "x",
                &steps,
            ],
            b"",
        ),
        (vec!["timeline", "--by", "a", "--explain"], nested),
        (vec!["timeline", "--duration", "n", "--explain"], nested),
        (vec!["timeline", "--explain"], backwards),
        (vec!["timeline", "--explain"], b"name\nweb\n"),
        (vec!["timeline", "--explain"], b"t\n2026-01-01T00:00:00Z\n"),
        (vec!["timeline", "--explain"], local),
        (
            vec!["timeline", "--verbose", "--out", "chart.svg", &sensors],
            b"",
        ),
        (vec!["flamechart", "--start", "nope", &steps], b""),
        (vec!["flamechart", "--end", "nope", &steps], b""),
        (vec!["flamechart", "--duration", "nope", &steps], b""),
        (vec!["flamechart", "--name", "nope", &steps], b""),
        (vec!["flamechart", "--color", "nope", &steps], b""),
        (vec!["flamechart", "--id", "nope", &steps], b""),
        (vec!["flamechart", "--parent", "nope", &steps], b""),
        (vec!["flamechart", "--path", "nope", &steps], b""),
        (vec!["flamechart", "--path", "started_at", &steps], b""),
        (vec!["flamechart", "--id", "id", "--explain", &steps], b""),
        (
            vec!["flamechart", "--parent", "parent_id", "--explain", &steps],
            b"",
        ),
        (
            vec![
                "flamechart",
                "--path",
                "name",
                "--parent",
                "parent_id",
                &steps,
            ],
            b"",
        ),
        (vec!["flamechart", "--name", "a", "--explain"], nested),
        (vec!["flamechart", "--id", "key", "--explain"], flat),
        (vec!["flamechart", "--parent", "up", "--explain"], flat),
        (
            vec!["flamechart", "--explain"],
            b"name,start,end\na,2026-01-01T00:00:00Z,2026-01-01T00:01:00Z\n",
        ),
        (
            vec!["flamechart", "--explain"],
            b"path,start\na;b,2026-01-01T00:00:00Z\n",
        ),
        (vec!["flamechart", "--explain"], b"path,n\na;b,1\n"),
        (
            vec!["flamechart", "--verbose", "--out", "chart.svg", &steps],
            b"",
        ),
        (vec!["draw", "--to", "svg"], b"{}"),
    ];
    let mut out = String::new();
    for (args, stdin) in cases {
        let shown: Vec<&str> = args
            .iter()
            .map(|a| a.rsplit_once("/tests/fixtures/").map_or(*a, |(_, f)| f))
            .collect();
        let piped = match stdin {
            b"" => String::new(),
            bytes => format!(" < {:?}", String::from_utf8_lossy(bytes)),
        };
        writeln!(
            out,
            "=== render {}{piped}\n{}",
            shown.join(" "),
            transcript(&args, stdin)
        )
        .unwrap();
    }
    insta::assert_snapshot!(out);
}

/// A table written as CSV. If any name in the header has a type after a
/// colon, as in `took:duration`, it's passed as the Nushell module would,
/// with every other column as text.
fn table(csv: &str) -> Vec<u8> {
    let table = render_press::kit::table::read(csv.as_bytes()).unwrap();
    if table.columns.iter().all(|c| !c.name.contains(':')) {
        return csv.as_bytes().to_vec();
    }
    let mut columns = Vec::new();
    let mut rows = vec![serde_json::Map::new(); table.rows];
    for column in table.columns {
        let typed = column.name.split_once(':');
        let (name, kind) = typed.unwrap_or((&column.name, "string"));
        columns.push(json!({"name": name, "type": kind}));
        for (row, cell) in rows.iter_mut().zip(column.cells) {
            let cell = match (typed, cell.as_str().unwrap()) {
                (Some(_), "") => Value::Null,
                (Some(_), text) => serde_json::from_str(text).unwrap(),
                (None, _) => cell,
            };
            row.insert(name.to_owned(), cell);
        }
    }
    json!({"render-press": "table", "columns": columns, "rows": rows})
        .to_string()
        .into_bytes()
}

/// What `--plan` and `--explain` print for each case: what it checks, the
/// flags given, and a table. Each of a plan's columns and lines is on one line.
fn picks(chart: &str, cases: &[(&str, &str, &str)]) -> String {
    let mut out = String::new();
    for (what, flags, csv) in cases {
        let flags: Vec<&str> = flags.split_whitespace().collect();
        let input = match csv.as_bytes() {
            json @ [b'[', ..] => json.to_vec(),
            _ => table(csv),
        };
        writeln!(out, "=== {what}\n{csv}").unwrap();
        for output in ["--plan", "--explain"] {
            let args = [&[chart, output], flags.as_slice()].concat();
            writeln!(
                out,
                "--- render {}\n{}",
                args.join(" "),
                transcript_to(&args, &input, 3)
            )
            .unwrap();
        }
    }
    out
}

#[test]
fn linechart_picks() {
    let text = "date,region,zone,host,env,v\n\
        2026-01-01,eu,a,h1,prod,3\n2026-01-01,us,b,h2,prod,1\n\
        2026-01-02,eu,a,h3,prod,2\n2026-01-02,us,b,h4,prod,4";
    let kinds = r#"[{"date": "2026-01-01", "tags": ["a"], "code": 1, "note": null, "run_id": 1, "due": "2026-02-01", "up": true, "v": 1},
 {"date": "2026-01-02", "tags": ["b"], "code": "x", "note": null, "run_id": 2, "due": "2026-02-01", "up": true, "v": 2}]"#;
    let gaps = "a,b,t:duration,key_id,env\n1,1,1,k,x\n1,2,2,,\n,3,3,,x\n2,4,4,,x";
    let values = "date,t:duration,n:filesize,b\n2026-01-01,1000000000,1024,true";
    let wide = "date,a,b,c,d,e,f,g,h,i,j,k,l\n\
        2026-01-01,1,2,3,4,5,6,7,8,9,10,11,12\n2026-01-02,1,2,3,4,5,6,7,8,9,10,11,12";
    let cases = [
        (
            "x: a datetime named like a time, before an earlier one",
            "",
            "seen,date,v\n2026-02-01,2026-01-01,1\n2026-02-02,2026-01-02,2",
        ),
        (
            "x: the first datetime, when none is named like a time",
            "",
            "v,seen,due\n1,2026-02-01,2026-01-01\n2,2026-02-02,2026-01-02",
        ),
        (
            "x: a datetime, before an earlier sorted number",
            "",
            "step,v,seen\n1,5,2026-02-01\n2,4,2026-02-02",
        ),
        (
            "x: the first sorted number",
            "",
            "load,step,v\n5,1,2\n4,2,3\n6,3,1",
        ),
        (
            "x: a sorted duration",
            "",
            "v,elapsed:duration\n5,1000000000\n4,2000000000\n6,3000000000",
        ),
        (
            "x: the row number, as no number is sorted",
            "",
            "a,b\n1,2\n3,1\n2,3",
        ),
        (
            "x: the row number, as a file size isn't x",
            "",
            "size:filesize,v\n1000,2\n2000,1\n3000,3",
        ),
        (
            "x: the row number, as the only measure is left for y",
            "",
            "step\n1\n2\n3",
        ),
        (
            "x: the row number, as an ID isn't a measure left for y",
            "",
            "step,run_id\n1,7\n2,8\n3,9",
        ),
        (
            "x and y: no number named like an ID",
            "",
            "run_id,step,v\n1,1,2\n2,2,1\n3,3,3",
        ),
        (
            "x: the row number, and y the only measure, before a bool",
            "",
            "step,up\n1,true\n2,false\n3,true",
        ),
        (
            "x and y: a datetime or a bool can be named like an ID",
            "",
            "when_id,up,ready_id\n2026-01-01,true,false\n2026-01-02,true,true",
        ),
        ("x: a number that's sorted but for ties and gaps", "", gaps),
        (
            "--by: the first sorted number, so x is the next",
            "--by a",
            gaps,
        ),
        (
            "y: every bool, when nothing else is left",
            "",
            "date,run_id,up,ready\n2026-01-01,1,true,false\n2026-01-02,2,false,false",
        ),
        ("y: a bool against the row number", "", "up\ntrue\nfalse"),
        (
            "--x: the only measure, beside a bool",
            "--x step",
            "step,up\n1,true\n2,false\n3,true",
        ),
        (
            "--x: the only measure, with nothing left for y",
            "--x step",
            "step\n1\n2",
        ),
        (
            "--x: an ID, not sorted",
            "--x run_id",
            "run_id,v\n3,1\n1,2\n2,3",
        ),
        (
            "--y: another measure is ignored",
            "--y v",
            "step,v,w\n1,5,2\n2,4,3\n3,6,1",
        ),
        (
            "--y: the only sorted number",
            "--y step",
            "step,v\n1,5\n2,4\n3,6",
        ),
        (
            "--y: the first of two sorted numbers",
            "--y step",
            "step,v\n1,4\n2,5\n3,6",
        ),
        (
            "--y: an ID isn't a measure left for y",
            "--y run_id",
            "step,run_id\n1,7\n2,8\n3,9",
        ),
        (
            "--y: a bool, beside another measure",
            "--y up",
            "step,v,up\n1,5,true\n2,4,false\n3,6,true",
        ),
        (
            "--y: a bool, beside the only measure",
            "--y up",
            "step,up\n1,true\n2,false\n3,true",
        ),
        (
            "--y: a bool and a file size, in the order given",
            "--x t --y b,n",
            values,
        ),
        ("--y: a file size and a duration", "--y n,t", values),
        (
            "--by: a number, beside the only other measure",
            "--by status",
            "step,status\n1,200\n2,500\n3,200",
        ),
        (
            "--by: a number, beside two measures",
            "--by status",
            "step,status,v\n1,200,5\n2,500,4\n3,200,6",
        ),
        (
            "--by: a number, beside a measure and a bool",
            "--by status",
            "step,status,up\n1,200,true\n2,500,false\n3,200,true",
        ),
        (
            "--by: a number, with --y naming a bool",
            "--by status --y up",
            "step,status,up\n1,200,true\n2,500,false\n3,200,true",
        ),
        (
            "--by: an ID, beside the only measure",
            "--by run_id",
            "step,run_id\n1,7\n2,8\n3,7",
        ),
        (
            "--by: a datetime named like a time",
            "--by date",
            "date,seen,v\n2026-01-01,2026-02-01,1\n2026-01-01,2026-02-02,2",
        ),
        ("by: text that splits the lines", "", text),
        (
            "by: text named like an ID",
            "",
            "date,device_id,v\n2026-01-01,a,1\n2026-01-01,b,2\n2026-01-02,a,3",
        ),
        ("--by: other text is ignored", "--by zone", text),
        ("--by: two columns", "--by region --by env", text),
        ("--y: text still splits the lines", "--y v", text),
        ("columns ignored for their kind or name", "", kinds),
        (
            "columns ignored with every flag given",
            "--x date --y v --by note",
            kinds,
        ),
        ("--by: a list", "--by tags", kinds),
        ("measures over the line limit", "", wide),
        (
            "measures over the line limit, given",
            "--y a --y b,c,d,e,f,g,h,i,j,k",
            wide,
        ),
        ("--x: empty", "--x note", kinds),
        ("--x: a file size", "--x n", values),
        ("--y: a mix of kinds", "--y code", kinds),
        ("--y: a file size and a datetime", "--y n,date", values),
        (
            "the first of two columns given twice",
            "--x v --by v,date --y date",
            kinds,
        ),
    ];
    insta::assert_snapshot!(picks("linechart", &cases));
}

#[test]
fn timeline_picks() {
    let kinds = r#"[{"at": "2026-01-01T00:00", "took_ms": 60000, "tags": ["a"], "code": 1, "note": null, "run_id": 1, "due": "2026-02-01", "up": true, "host": "h1", "env": "prod", "task": "a", "mode": "x", "n": 5},
 {"at": "2026-01-01T00:01", "took_ms": 60000, "tags": ["b"], "code": "x", "note": null, "run_id": 2, "due": "2026-02-01", "up": true, "host": "h2", "env": "prod", "task": "b", "mode": "x", "n": 5},
 {"at": "2026-01-01T00:02", "took_ms": 60000, "tags": ["b"], "code": "x", "note": null, "run_id": 3, "due": "2026-02-01", "up": false, "host": "h3", "env": "prod", "task": "a", "mode": "y", "n": 6}]"#;
    let both = "started_at,ended_at,took_ms,task\n\
        2026-01-01T00:00,2026-01-01T00:02,60000,a\n\
        2026-01-01T00:01,2026-01-01T00:03,60000,b\n\
        2026-01-01T00:04,2026-01-01T00:05,60000,a";
    let ends = "path,took_s,end_id,seen,end\n\
        a,2,2026-01-03,2026-01-01,2026-01-04\na,2,2026-01-03,2026-01-01,2026-01-04";
    let durations = "path,at,t:duration,result:filesize,status_s,d_id:duration\n\
        a,2026-01-01,1000000000,1,2,3000000000\na,2026-01-02,1000000000,1,3,3000000000";
    let labels = "at,device,mode\n2026-01-01T00:00,a,x\n2026-01-01T00:01,b,x\n\
        2026-01-01T00:02,a,y\n2026-01-01T00:03,b,x";
    let states = "at,device,state\n2026-01-01T00:00,a,on\n2026-01-01T00:01,b,on\n\
        2026-01-01T00:02,a,off\n2026-01-01T00:03,b,on";
    let state_ids = "at,device,status_id\n2026-01-01,a,x\n2026-01-02,a,y\n2026-01-03,b,x";
    let intervals = "start,end,status\n\
        2026-01-01T00:00,2026-01-01T00:02,ok\n2026-01-01T00:01,2026-01-01T00:02,failed";
    let cases = [
        (
            "end: named like an end, before the start",
            "",
            "ended_at,started_at\n2026-01-01T00:02,2026-01-01T00:00\n\
          2026-01-01T00:03,2026-01-01T00:01",
        ),
        (
            "end: none, as the only datetime is left for the start",
            "",
            "ended_at,state\n2026-01-01T00:00,on\n2026-01-01T00:01,off",
        ),
        (
            "end: a duration, as the only datetime is left for the start",
            "",
            "ended_at,took_ms\n2026-01-01T00:00,60000\n2026-01-01T00:01,60000",
        ),
        (
            "end: a datetime named like an end, before a duration",
            "",
            both,
        ),
        (
            "end: a datetime named like an end and an ID, after a duration",
            "",
            ends,
        ),
        ("--end: another datetime is the start", "--end end", ends),
        (
            "end: a duration, before a later number with a unit",
            "",
            "at,n,spent:duration,took_ms\n2026-01-01T00:00,1,60000000000,5\n\
          2026-01-01T00:01,2,60000000000,5",
        ),
        (
            "end: a number with a unit, before a later duration",
            "",
            "at,took_ms,spent:duration\n2026-01-01T00:00,60000,5\n2026-01-01T00:01,60000,5",
        ),
        (
            "end: no duration named like an ID",
            "",
            "at,wait_id:duration,took_ms\n2026-01-01T00:00,5,60000\n2026-01-01T00:01,5,60000",
        ),
        (
            "--duration: named like an ID, leaving a number for the color",
            "--duration d_id",
            durations,
        ),
        (
            "--by: a duration, so a number is the interval's",
            "--by t",
            durations,
        ),
        (
            "--color: a duration, so a number is the interval's",
            "--color t",
            durations,
        ),
        (
            "--duration: a datetime named like an end is ignored",
            "--duration took_ms",
            both,
        ),
        (
            "--end: a datetime not named like an end",
            "--end due",
            "due,at\n2026-01-01T00:02,2026-01-01T00:00\n2026-01-01T00:03,2026-01-01T00:01",
        ),
        (
            "--start: the only other datetime can be the end",
            "--start seen",
            "ended_at,seen\n2026-01-01T00:02,2026-01-01T00:00\n2026-01-01T00:03,2026-01-01T00:01",
        ),
        ("--start: named like an end", "--start ended_at", both),
        (
            "start of a change: named like a change",
            "",
            "created_at,last_changed,state\n2026-01-01T00:00,2026-01-01T00:02,on\n\
          2026-01-01T00:01,2026-01-01T00:03,off",
        ),
        (
            "start of a change: named like a start",
            "",
            "time,created,state\n2026-01-01T00:00,2026-01-01T00:02,on\n\
          2026-01-01T00:01,2026-01-01T00:03,off",
        ),
        (
            "start of a change: named like a time",
            "",
            "seen,time,state\n2026-01-01T00:00,2026-01-01T00:02,on\n\
          2026-01-01T00:01,2026-01-01T00:03,off",
        ),
        (
            "start of a change: the first datetime",
            "",
            "seen,due,state\n2026-01-01T00:00,2026-01-01T00:02,on\n\
          2026-01-01T00:01,2026-01-01T00:03,off",
        ),
        (
            "start with an end: named like a start, not a change",
            "",
            "changed,time,started,ended\n\
          2026-01-01T00:00,2026-01-01T00:00,2026-01-01T00:01,2026-01-01T00:02\n\
          2026-01-01T00:00,2026-01-01T00:00,2026-01-01T00:02,2026-01-01T00:03",
        ),
        (
            "start with an end: named like a time",
            "",
            "seen,time,ended\n2026-01-01T00:00,2026-01-01T00:01,2026-01-01T00:02\n\
          2026-01-01T00:00,2026-01-01T00:02,2026-01-01T00:03",
        ),
        (
            "start with an end: the first datetime",
            "",
            "changed,seen,ended\n2026-01-01T00:00,2026-01-01T00:01,2026-01-01T00:02\n\
          2026-01-01T00:00,2026-01-01T00:02,2026-01-01T00:03",
        ),
        (
            "--by: the end, leaving only the start",
            "--by end",
            intervals,
        ),
        (
            "--by: the start, leaving only the end",
            "--by start",
            intervals,
        ),
        (
            "color: text named like a state, though no value repeats",
            "",
            "at,device,state\n2026-01-01T00:00,a,on\n2026-01-01T00:01,a,off",
        ),
        (
            "color: a number named like a state",
            "",
            "at,took_ms,task,status\n2026-01-01T00:00,60000,a,200\n\
          2026-01-01T00:01,60000,a,500",
        ),
        (
            "color: a bool named like a state",
            "",
            "at,task,state\n2026-01-01T00:00,a,true\n2026-01-01T00:01,a,false",
        ),
        (
            "color: not an ID named like a state",
            "",
            "at,took_ms,task,status_id\n2026-01-01T00:00,60000,a,1\n\
          2026-01-01T00:01,60000,a,2",
        ),
        (
            "color: text named like a state's ID, as a last resort",
            "",
            "at,took_ms,task,status_id\n2026-01-01T00:00,60000,a,x\n\
          2026-01-01T00:01,60000,a,y\n2026-01-01T00:02,60000,a,x",
        ),
        (
            "color: the only text",
            "",
            "at,mode\n2026-01-01T00:00,x\n2026-01-01T00:01,y\n2026-01-01T00:02,x",
        ),
        (
            "color: the only bool",
            "",
            "at,up\n2026-01-01T00:00,true\n2026-01-01T00:01,false\n2026-01-01T00:02,true",
        ),
        (
            "color: a bool, as the only text is the lane of an interval",
            "",
            "at,took_ms,up,task\n2026-01-01T00:00,60000,true,a\n\
          2026-01-01T00:01,60000,false,a\n2026-01-01T00:02,60000,true,b",
        ),
        (
            "color: text that splits the lanes, before a bool",
            "",
            "at,up,device,mode\n2026-01-01T00:00,true,a,x\n2026-01-01T00:01,false,b,x\n\
          2026-01-01T00:02,true,a,y\n2026-01-01T00:03,true,b,x",
        ),
        (
            "color: a bool, as other text doesn't split the lanes",
            "",
            "at,device,room,up\n2026-01-01T00:00,a,x,true\n2026-01-01T00:01,b,y,false\n\
          2026-01-01T00:02,a,x,false\n2026-01-01T00:03,b,y,true",
        ),
        (
            "color: other text, as text named like a state's ID isn't preferred",
            "",
            state_ids,
        ),
        (
            "--by: the other text, leaving the state's ID for the color",
            "--by device",
            state_ids,
        ),
        (
            "color: none for changes, as the bool doesn't repeat",
            "",
            "at,mode,up\n2026-01-01,x,true\n2026-01-02,x,false\n2026-01-03,x,\n2026-01-04,x,",
        ),
        (
            "color: none for changes, as nothing repeats",
            "",
            "at,mode,n\n2026-01-01T00:00,x,1\n2026-01-01T00:01,y,2",
        ),
        ("color: none for intervals", "", both),
        (
            "by: text with more than one value, before an earlier one",
            "",
            "at,took_ms,env,task\n2026-01-01T00:00,60000,prod,a\n\
          2026-01-01T00:01,60000,prod,b\n2026-01-01T00:02,60000,prod,a",
        ),
        (
            "by: text with one value, when there's no other",
            "",
            "at,took_ms,env\n2026-01-01T00:00,60000,prod\n2026-01-01T00:01,60000,prod",
        ),
        (
            "by: none, as no value repeats",
            "",
            "at,took_ms,task\n2026-01-01T00:00,60000,a\n2026-01-01T00:01,60000,b",
        ),
        (
            "by: none, as all the text is named like a state",
            "",
            "at,took_ms,result,status\n2026-01-01T00:00,60000,x,ok\n\
          2026-01-01T00:01,60000,y,ok\n2026-01-01T00:02,60000,x,ok",
        ),
        (
            "--by: the state, so another label is the color",
            "--by state",
            states,
        ),
        (
            "--by: two columns",
            "--by device --by mode --duration took_ms",
            "at,took_ms,device,mode\n2026-01-01T00:00,60000,a,x\n2026-01-01T00:01,60000,a,y",
        ),
        (
            "--by: two columns, and a color that splits their lanes",
            "--by b,a",
            "at,a,b,c,d\n2026-01-01,x,u,m,p\n2026-01-02,x,v,m,p\n\
          2026-01-03,y,v,n,p\n2026-01-04,y,v,n,q",
        ),
        (
            "--by: one label, leaving the other for the color",
            "--by mode",
            labels,
        ),
        (
            "--color: a label, leaving the state unused",
            "--color device",
            states,
        ),
        (
            "--color: a label, leaving the other for the lanes",
            "--color device",
            labels,
        ),
        (
            "--color: a number with a unit",
            "--color took_ms --end ended_at",
            both,
        ),
        ("columns ignored for their kind or name", "", kinds),
        (
            "columns ignored with every flag given",
            "--start at --duration took_ms --by note --color code",
            kinds,
        ),
        ("--end: empty", "--end note", kinds),
        ("--duration: a mix of kinds", "--duration code", kinds),
        ("--color: a list", "--color tags", kinds),
        ("a column given twice", "--by task --color task", kinds),
    ];
    insta::assert_snapshot!(picks("timeline", &cases));
}

#[test]
fn flamechart_picks() {
    let ids = "id,parent_id,name,started_at,ended_at,status\n\
        1,,build,2026-01-01T00:00,2026-01-01T00:03,ok\n\
        2,1,test,2026-01-01T00:01,2026-01-01T00:02,failed";
    let path = "path,started_at,took_ms,kind,detail\n\
        a,2026-01-01T00:00,180000,x,p\na;b,2026-01-01T00:01,60000,x,q";
    let spans = "id,parent_id,span_id,parent_span_id,start,end\n\
        7,,1,,2026-01-01T00:00,2026-01-01T00:03\n7,,2,1,2026-01-01T00:01,2026-01-01T00:02";
    let kinds = r#"[{"id": 1, "parent": null, "start": "2026-01-01T00:00", "end": "2026-01-01T00:03", "tags": ["a"], "code": 1, "note": null, "run_id": 1, "due": "2026-02-01", "up": true, "host": "h1", "env": "prod", "type": "x", "n": 5, "path": ["a"]},
 {"id": 2, "parent": 1, "start": "2026-01-01T00:01", "end": "2026-01-01T00:02", "tags": ["b"], "code": "x", "note": null, "run_id": 2, "due": "2026-02-01", "up": true, "host": "h2", "env": "prod", "type": "y", "n": 5, "path": ["a", "b"]},
 {"id": 3, "parent": 1, "start": "2026-01-01T00:02", "end": "2026-01-01T00:03", "tags": ["b"], "code": "x", "note": null, "run_id": 3, "due": "2026-02-01", "up": true, "host": "h3", "env": "prod", "type": "y", "n": 5, "path": ["a", "c"]}]"#;
    let lists = r#"[{"stack": ["a"], "start": "2026-01-01T00:00", "took_ms": 180000},
 {"stack": ["a", "b"], "start": "2026-01-01T00:01", "took_ms": 60000}]"#;
    let mixed = r#"[{"where": ["a"], "start": "2026-01-01T00:00", "took_ms": 180000},
 {"where": "a;b", "start": "2026-01-01T00:01", "took_ms": 60000}]"#;
    let ends = "path,took_s,end_id,seen,end\n\
        a,2,2026-01-03,2026-01-01,2026-01-04\na,2,2026-01-03,2026-01-01,2026-01-04";
    let durations = "path,at,t:duration,result:filesize,status_s,d_id:duration\n\
        a,2026-01-01,1000000000,1,2,3000000000\na,2026-01-02,1000000000,1,3,3000000000";
    let odd = r#"[{"path": 1, "at": "2026-01-01", "took_s": 1, "tags": [1]},
 {"path": true, "at": "2026-01-02", "took_s": 1, "tags": [2]}]"#;
    let bool_id = "id,parent_id,log_path,call_stack,team,start,end\n\
        true,,a,r,t,2026-01-01,2026-01-02";
    let names = "task_type,detail,operation_name,span_path,status,at,took_s\n\
        x,p,z,a,ok,2026-01-01,1\ny,q,z,b,bad,2026-01-02,1";
    let parents = "id,parent_job,parent,at,took_s\n1,,,2026-01-01,1\n2,1,1,2026-01-01,1";
    let cases = [
        (
            "nested by a parent and its ID, with a state for the color",
            "",
            ids,
        ),
        (
            "nested by the ID its parent's name says",
            "",
            "id,span_id,parent_span_id,start,end\n\
          7,1,,2026-01-01T00:00,2026-01-01T00:03\n7,2,1,2026-01-01T00:01,2026-01-01T00:02",
        ),
        (
            "nested by a plain ID, when none has the parent's name",
            "",
            "id,parent_span_id,start,end\n\
          1,,2026-01-01T00:00,2026-01-01T00:03\n2,1,2026-01-01T00:01,2026-01-01T00:02",
        ),
        ("nested by the first of two parents", "", spans),
        (
            "nested by the second parent, as the first has no ID",
            "",
            "parent_job,parent_step,step,start,end\n\
          x,,a,2026-01-01T00:00,2026-01-01T00:03\nx,a,b,2026-01-01T00:01,2026-01-01T00:02",
        ),
        ("nested by text named like a path", "", path),
        ("nested by a list named like a path", "", lists),
        ("nested by IDs, before a path", "", kinds),
        (
            "not nested by a bool named like a parent",
            "",
            "id,parent,start,end\n1,true,2026-01-01T00:00,2026-01-01T00:03\n\
          2,false,2026-01-01T00:01,2026-01-01T00:02",
        ),
        ("not nested by a mix of kinds named like a path", "", odd),
        ("nested by a path, not a bool named like an ID", "", bool_id),
        ("nested by any parent, as one ID fits both", "", parents),
        (
            "--id: a plain parent, before an earlier one",
            "--id id",
            parents,
        ),
        ("--id: a bool", "--id id", bool_id),
        ("--id: its parent has its name", "--id span_id", spans),
        (
            "--id: any parent, when none has its name",
            "--id key",
            "key,parent_id,start,end\n1,,2026-01-01T00:00,2026-01-01T00:03\n\
          2,1,2026-01-01T00:01,2026-01-01T00:02",
        ),
        (
            "--parent: its ID has its name",
            "--parent parent_span_id",
            spans,
        ),
        (
            "--parent: a plain ID",
            "--parent up",
            "id,up,start,end\n1,,2026-01-01T00:00,2026-01-01T00:03\n\
          2,1,2026-01-01T00:01,2026-01-01T00:02",
        ),
        (
            "--id and --parent: neither named like one",
            "--id key --parent up",
            "key,up,start,end\n1,,2026-01-01T00:00,2026-01-01T00:03\n\
          2,1,2026-01-01T00:01,2026-01-01T00:02",
        ),
        (
            "--path: text, beside a parent and its ID",
            "--path name",
            ids,
        ),
        ("--path: lists and text", "--path where", mixed),
        ("--path: a mix of kinds", "--path path", odd),
        ("--path: a number", "--path n", kinds),
        ("--path: empty", "--path note", kinds),
        (
            "--color: a duration, which is the interval's too",
            "--color t",
            durations,
        ),
        ("--color: the start", "--color started_at", ids),
        ("--color: the end", "--color ended_at", ids),
        ("--color: the name", "--color name", ids),
        (
            "--color: the name, given too",
            "--color name --name name",
            ids,
        ),
        ("--color: the parent", "--color parent_id", ids),
        ("--color: the path", "--color path", path),
        (
            "--color: text that is then picked as the name",
            "--color detail",
            path,
        ),
        ("--color: a column with no other role", "--color kind", path),
        (
            "color: a number named like a state",
            "",
            "path,start,took_ms,status\na,2026-01-01T00:00,180000,200\n\
          a;b,2026-01-01T00:01,60000,500",
        ),
        (
            "color: a bool named like a state, not an ID",
            "",
            "path,start,took_ms,status_id,state\na,2026-01-01T00:00,180000,1,true\n\
          a;b,2026-01-01T00:01,60000,2,false",
        ),
        (
            "name: the plainest, before one with more values",
            "",
            "path,start,took_ms,operation_name,name\na,2026-01-01T00:00,180000,x,p\n\
          a;b,2026-01-01T00:01,60000,y,p",
        ),
        (
            "name: the one with the most values",
            "",
            "path,start,took_ms,service_name,operation_name\na,2026-01-01T00:00,180000,x,p\n\
          a;b,2026-01-01T00:01,60000,x,q",
        ),
        (
            "name: the first of two with as many values",
            "",
            "path,start,took_ms,service_name,operation_name\na,2026-01-01T00:00,180000,x,p\n\
          a;b,2026-01-01T00:01,60000,y,q",
        ),
        (
            "name: other text with the most values, not a category",
            "",
            "path,start,took_ms,kind,team,detail\na,2026-01-01T00:00,180000,x,t,p\n\
          a;b,2026-01-01T00:01,60000,y,t,q",
        ),
        (
            "name: none, as text named like a category, state, ID or path isn't",
            "",
            "path,start,took_ms,kind,status,result,run_id,call_stack\n\
          a,2026-01-01T00:00,180000,x,ok,r,k,a\na;b,2026-01-01T00:01,60000,y,ok,s,l,b",
        ),
        (
            "name: named like one, before one with more values",
            "",
            names,
        ),
        (
            "--name: the state, leaving no color",
            "--name status",
            names,
        ),
        (
            "--name: the only path, leaving nothing to nest by",
            "--name call_stack",
            bool_id,
        ),
        (
            "--name: a duration, so a number is the interval's",
            "--name t",
            durations,
        ),
        (
            "--name: a number",
            "--name status --color id",
            "id,parent_id,start,end,status\n1,,2026-01-01T00:00,2026-01-01T00:03,200\n\
          2,1,2026-01-01T00:01,2026-01-01T00:02,500",
        ),
        (
            "--start: named like an end, leaving no end",
            "--start ended_at",
            ids,
        ),
        (
            "--end: before a duration",
            "--end due",
            "path,start,due,took_ms\na,2026-01-01T00:00,2026-01-01T00:03,5\n\
          a;b,2026-01-01T00:01,2026-01-01T00:02,5",
        ),
        (
            "end: a datetime named like an end and an ID, after a duration",
            "",
            ends,
        ),
        ("--end: another datetime is the start", "--end end", ends),
        (
            "--duration: named like an ID, leaving a number for the color",
            "--duration d_id",
            durations,
        ),
        ("--duration: no unit in its name", "--duration n", kinds),
        ("--id: a list", "--id tags", kinds),
        ("--parent: a list", "--parent tags", odd),
        ("--color: a list", "--color tags", odd),
        ("columns ignored for their kind or name", "", kinds),
        (
            "columns ignored with every flag given",
            "--start start --end end --id id --parent parent --name host --color note",
            kinds,
        ),
        ("a column given twice", "--id id --name id", kinds),
    ];
    insta::assert_snapshot!(picks("flamechart", &cases));
}
