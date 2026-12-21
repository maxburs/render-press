//! Everything `render` prints that a change to how the source is organized
//! mustn't change: the help, each fixture's whole plan and explanation for
//! each chart, and the whole output of errors and warnings.

use std::fmt::Write as _;
use std::io::Write as _;
use std::process::{Command, Stdio};

use serde_json::Value;

const CHARTS: [&str; 3] = ["linechart", "timeline", "flamechart"];

const FIXTURES: [&str; 11] = [
    "derived/ci-daily-median.json",
    "derived/ci-daily.json",
    "derived/ha-sensors.json",
    "derived/ha-states.json",
    "home-assistant/history.json",
    "seattle/drawbridges.csv",
    "seattle/fremont-bridge.csv",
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

/// JSON with an item a line, except that lists of plain values stay on one
/// line, so long plans stay short enough to read in a diff.
fn json(value: &Value) -> String {
    fn write(out: &mut String, value: &Value, indent: usize) {
        let pad = "  ".repeat(indent + 1);
        let end = "  ".repeat(indent);
        match value {
            Value::Array(items)
                if !items.is_empty() && items.iter().any(|v| v.is_array() || v.is_object()) =>
            {
                out.push_str("[\n");
                for (i, item) in items.iter().enumerate() {
                    out.push_str(&pad);
                    write(out, item, indent + 1);
                    out.push_str(if i + 1 < items.len() { ",\n" } else { "\n" });
                }
                write!(out, "{end}]").unwrap();
            }
            Value::Object(fields) if !fields.is_empty() => {
                out.push_str("{\n");
                for (i, (key, item)) in fields.iter().enumerate() {
                    write!(out, "{pad}{}: ", Value::from(key.as_str())).unwrap();
                    write(out, item, indent + 1);
                    out.push_str(if i + 1 < fields.len() { ",\n" } else { "\n" });
                }
                write!(out, "{end}}}").unwrap();
            }
            _ => out.push_str(&value.to_string()),
        }
    }
    let mut out = String::new();
    write(&mut out, value, 0);
    out
}

/// What a run printed, with `--plan`'s output unpacked so its plan reads as
/// JSON rather than as one long string.
fn transcript(args: &[&str], stdin: &[u8]) -> String {
    let (code, stdout, stderr) = render(args, stdin);
    let stdout = match serde_json::from_str::<Value>(&stdout) {
        Ok(mut value) => {
            if let Some(plan) = value.get("plan").and_then(Value::as_str) {
                value["plan"] = serde_json::from_str(plan).unwrap();
            }
            json(&value) + "\n"
        }
        Err(_) => stdout,
    };
    format!("exit: {code}\n--- stdout\n{stdout}--- stderr\n{stderr}")
}

#[test]
fn help() {
    let mut out = String::new();
    for command in ["", "linechart", "timeline", "flamechart", "draw", "init"] {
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

#[test]
fn plans() {
    for chart in CHARTS {
        for path in FIXTURES {
            let file = fixture(path);
            let mut out = transcript(&[chart, "--plan", &file], b"");
            writeln!(out, "=== --explain").unwrap();
            out.push_str(&transcript(&[chart, "--explain", &file], b""));
            let name = format!("{chart}__{}", path.replace(['/', '.'], "_"));
            insta::assert_snapshot!(name, out);
        }
    }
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
