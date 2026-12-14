//! The `render` program as a script sees it: what it prints, what it
//! writes, and how it fails, with stdout captured rather than a terminal.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

fn fixture(path: &str) -> String {
    format!("{}/tests/fixtures/{path}", env!("CARGO_MANIFEST_DIR"))
}

fn render(args: &[&str], stdin: Option<&[u8]>) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_render"))
        .args(args)
        .env("TERM_PROGRAM", "vscode")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    if let Some(bytes) = stdin {
        input.write_all(bytes).unwrap();
    }
    drop(input);
    let output = child.wait_with_output().unwrap();
    for stream in [&output.stdout, &output.stderr] {
        assert!(!stream.contains(&0x1b), "an escape in {args:?}'s output");
    }
    output
}

fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).unwrap()
}

fn is_png(path: &Path) -> bool {
    std::fs::read(path)
        .unwrap()
        .starts_with(b"\x89PNG\r\n\x1a\n")
}

#[test]
fn without_a_terminal_it_says_how_to_get_a_chart() {
    let out = render(&["linechart", &fixture("synthetic/daily-users.csv")], None);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert_eq!(
        text(&out.stderr),
        "render: didn't draw a linechart (x=date, y=release,active_users, by=platform, 355 rows): \
         output isn't a terminal. Use --out chart.png or --out chart.md to write a file, or --explain.\n"
    );
}

#[test]
fn out_png_writes_a_png_and_says_what_it_drew() {
    let dir = tempfile::tempdir().unwrap();
    let png = dir.path().join("chart.png");
    let out = render(
        &[
            "linechart",
            "--out",
            png.to_str().unwrap(),
            &fixture("synthetic/daily-users-wide.json"),
        ],
        None,
    );
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert_eq!(
        text(&out.stdout),
        format!(
            "wrote {} (linechart: x=date, y=web,mobile,desktop,tablet, 89 rows)\n",
            png.display()
        )
    );
    assert!(is_png(&png));
}

#[test]
fn out_md_writes_markdown_and_the_png_beside_it() {
    let dir = tempfile::tempdir().unwrap();
    let md = dir.path().join("chart.md");
    let csv = std::fs::read(fixture("synthetic/daily-users.csv")).unwrap();
    let out = render(
        &[
            "linechart",
            "--y",
            "active_users",
            "--out",
            md.to_str().unwrap(),
        ],
        Some(&csv),
    );
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(is_png(&dir.path().join("chart.png")));
    assert_eq!(
        std::fs::read_to_string(&md).unwrap(),
        "![linechart: x=date, y=active_users, by=platform, 355 rows](chart.png)\n"
    );
}

#[test]
fn notes_go_to_stderr() {
    let dir = tempfile::tempdir().unwrap();
    let png = dir.path().join("chart.png");
    let out = render(
        &[
            "linechart",
            "--out",
            png.to_str().unwrap(),
            &fixture("synthetic/ci-runs.json"),
        ],
        None,
    );
    assert!(out.status.success());
    let stderr = text(&out.stderr);
    assert!(
        stderr.starts_with("render linechart: ignored: run_id, finished_at; left out 23 lines: "),
        "{stderr}"
    );
}

#[test]
fn explain_prints_the_choices_as_json() {
    let out = render(
        &[
            "linechart",
            "--explain",
            &fixture("seattle/fremont-bridge.csv"),
        ],
        None,
    );
    assert!(out.status.success());
    let explain: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(explain["x"], "date");
    assert_eq!(explain["lines"].as_array().unwrap().len(), 3);
}

#[test]
fn a_plan_draws_the_same_through_render_draw() {
    let file = fixture("derived/ha-sensors.json");
    let made = render(&["linechart", "--plan", &file], None);
    assert!(made.status.success());
    let made: serde_json::Value = serde_json::from_slice(&made.stdout).unwrap();
    assert!(
        made["summary"]
            .as_str()
            .unwrap()
            .starts_with("x=last_changed")
    );
    let plan = made["plan"].as_str().unwrap();
    let svg = render(&["draw", "--to", "svg"], Some(plan.as_bytes()));
    assert!(svg.status.success());

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chart.svg");
    render(&["linechart", "--out", path.to_str().unwrap(), &file], None);
    assert_eq!(std::fs::read(&path).unwrap(), svg.stdout);
}

#[test]
fn a_misspelled_column_lists_the_columns() {
    let out = render(
        &[
            "linechart",
            "--x",
            "datee",
            &fixture("synthetic/daily-users.csv"),
        ],
        None,
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert_eq!(
        text(&out.stderr),
        "render linechart: no column named 'datee'\n\
         help: columns: date (datetime), platform (string), release (number), active_users (number)\n"
    );
}

#[test]
fn a_timeline_without_a_terminal_says_what_it_would_draw() {
    let out = render(&["timeline", &fixture("derived/ha-states.json")], None);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert_eq!(
        text(&out.stderr),
        "render timeline: ignored: attributes, last_updated\n\
         render: didn't draw a timeline (start=last_changed, by=entity_id, color=state, 270 rows): \
         output isn't a terminal. Use --out chart.png or --out chart.md to write a file, or --explain.\n"
    );
}

#[test]
fn a_timeline_out_png_says_what_it_drew() {
    let dir = tempfile::tempdir().unwrap();
    let png = dir.path().join("runs.png");
    let out = render(
        &[
            "timeline",
            "--by",
            "pipeline,branch",
            "--color",
            "trigger",
            "--out",
            png.to_str().unwrap(),
            &fixture("synthetic/ci-runs.json"),
        ],
        None,
    );
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert_eq!(
        text(&out.stdout),
        format!(
            "wrote {} (timeline: start=started_at, end=finished_at, by=pipeline · branch, color=trigger, 1363 rows)\n",
            png.display()
        )
    );
    assert_eq!(
        text(&out.stderr),
        "render timeline: ignored: run_id, duration_s, result\n"
    );
    assert!(is_png(&png));
}

#[test]
fn a_timeline_plan_draws_the_same_through_render_draw() {
    let file = fixture("synthetic/ci-runs.json");
    let made = render(
        &["timeline", "--duration", "duration_s", "--plan", &file],
        None,
    );
    assert!(made.status.success(), "{}", text(&made.stderr));
    let made: serde_json::Value = serde_json::from_slice(&made.stdout).unwrap();
    assert_eq!(
        made["summary"],
        "start=started_at, duration=duration_s, by=pipeline, color=result, 1363 rows"
    );
    assert_eq!(
        made["notes"],
        "ignored: run_id, branch, finished_at, trigger"
    );
    let plan = made["plan"].as_str().unwrap();
    let svg = render(&["draw", "--to", "svg"], Some(plan.as_bytes()));
    assert!(svg.status.success());

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chart.svg");
    render(
        &[
            "timeline",
            "--duration",
            "duration_s",
            "--out",
            path.to_str().unwrap(),
            &file,
        ],
        None,
    );
    assert_eq!(std::fs::read(&path).unwrap(), svg.stdout);
}

#[test]
fn a_timeline_takes_an_end_or_a_duration_not_both() {
    let out = render(
        &[
            "timeline",
            "--end",
            "finished_at",
            "--duration",
            "duration_s",
            &fixture("synthetic/ci-runs.json"),
        ],
        None,
    );
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    assert!(
        text(&out.stderr).contains("'--end <END>' cannot be used with '--duration <DURATION>'")
    );
}
