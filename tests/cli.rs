//! The `render` program as a script sees it: what it prints, what it
//! writes, and how it fails, with stdout captured rather than a terminal.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

fn fixture(path: &str) -> String {
    format!("{}/tests/fixtures/{path}", env!("CARGO_MANIFEST_DIR"))
}

fn render(args: &[&str], stdin: Option<&[u8]>) -> Output {
    render_in("UTC", args, stdin)
}

/// Runs `render` with `TZ` set to `tz`.
fn render_in(tz: &str, args: &[&str], stdin: Option<&[u8]>) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_render"))
        .args(args)
        .env("TERM_PROGRAM", "vscode")
        .env("TZ", tz)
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
fn warnings_are_printed_when_inline_drawing_is_unavailable() {
    let out = render(&["linechart", &fixture("synthetic/ci-runs.json")], None);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    let stderr = text(&out.stderr);
    let warning = stderr
        .find("render linechart: warning: left out 23 lines:")
        .expect("the plan warning is printed");
    let couldnt_draw = stderr
        .find("render: didn't draw a linechart")
        .expect("the drawing failure is printed");
    assert!(warning < couldnt_draw, "{stderr}");
}

#[test]
fn a_saved_plan_doesnt_repeat_its_warnings_when_inline_drawing_is_unavailable() {
    let file = fixture("synthetic/ci-runs.json");
    let planned = render(&["linechart", &file, "--plan"], None);
    let planned: serde_json::Value = serde_json::from_slice(&planned.stdout).unwrap();
    let warning = planned["warnings"][0].as_str().unwrap();
    assert!(warning.contains("left out 23 lines"), "{warning}");
    let plan = planned["plan"].as_str().unwrap().as_bytes();
    let out = render(&["draw"], Some(plan));
    assert_eq!(out.status.code(), Some(1));
    let stderr = text(&out.stderr);
    assert!(
        stderr.starts_with("render: didn't draw a linechart"),
        "{stderr}"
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
fn misfit_category_warning_suggests_a_working_type_override() {
    let dir = tempfile::tempdir().unwrap();
    let png = dir.path().join("chart.png");
    let out = render(
        &[
            "barchart",
            "--x",
            "bucket",
            "--type",
            "bucket=duration",
            "--out",
            png.to_str().unwrap(),
        ],
        Some(b"bucket,count\n10ms,1\n100ms,2\n+Inf,3\n"),
    );
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(is_png(&png));
}

#[test]
fn draw_reports_width_warnings_only_when_the_saved_chart_is_narrow() {
    let mut csv = "day,status,count,retries\n".to_owned();
    for day in 1..=10 {
        for status in 0..5 {
            csv.push_str(&format!("2026-02-{day:02},s{status},200000000,300000000\n"));
        }
    }
    let planned = render(&["columnchart", "--plan"], Some(csv.as_bytes()));
    assert!(planned.status.success(), "{}", text(&planned.stderr));
    let planned: serde_json::Value = serde_json::from_slice(&planned.stdout).unwrap();
    let plan = planned["plan"].as_str().unwrap().as_bytes();
    let narrow = render(&["draw", "--to", "svg", "--width", "240"], Some(plan));
    assert!(narrow.status.success(), "{}", text(&narrow.stderr));
    assert!(text(&narrow.stderr).contains("left out"));
    assert!(text(&narrow.stdout).contains("left out"));
    let wide = render(&["draw", "--to", "svg", "--width", "800"], Some(plan));
    assert!(wide.status.success(), "{}", text(&wide.stderr));
    assert!(wide.stderr.is_empty());
}

#[test]
fn category_cap_warnings_add_planner_and_layout_omissions_once() {
    let mut csv = "group,status,users,sessions\n".to_owned();
    for group in 0..50 {
        for state in 0..5 {
            csv.push_str(&format!(
                "group-{group},state-{state},100000000,120000000\n"
            ));
        }
    }
    let planned = render(&["columnchart", "--plan"], Some(csv.as_bytes()));
    assert!(planned.status.success(), "{}", text(&planned.stderr));
    let planned: serde_json::Value = serde_json::from_slice(&planned.stdout).unwrap();
    let serialized: serde_json::Value =
        serde_json::from_str(planned["plan"].as_str().unwrap()).unwrap();
    assert_eq!(serialized["category_cap"]["count"], 40);
    assert!(
        planned["warnings"][0]
            .as_str()
            .unwrap()
            .contains("left out 40 categories")
    );
    let plan = planned["plan"].as_str().unwrap().as_bytes();

    let narrow = render(&["draw", "--to", "svg", "--width", "240"], Some(plan));
    assert!(narrow.status.success(), "{}", text(&narrow.stderr));
    assert_eq!(
        text(&narrow.stderr)
            .lines()
            .filter(|line| line.contains("categories to fit the chart"))
            .count(),
        1,
        "{}",
        text(&narrow.stderr)
    );
    assert!(
        text(&narrow.stderr).contains("left out 43 categories"),
        "{}",
        text(&narrow.stderr)
    );
    assert!(text(&narrow.stdout).contains("left out 43 categories"));
    assert!(!text(&narrow.stdout).contains("left out 40 categories"));
    assert!(!text(&narrow.stdout).contains("left out 3 categories"));

    let wide = render(&["draw", "--to", "svg", "--width", "800"], Some(plan));
    assert!(wide.status.success(), "{}", text(&wide.stderr));
    assert!(wide.stderr.is_empty(), "{}", text(&wide.stderr));
    assert!(!text(&wide.stderr).contains("left out 43 categories"));
    assert!(text(&wide.stdout).contains("left out 40 categories"));
}

#[test]
fn log_filesize_value_labels_trim_trailing_zeroes() {
    let dir = tempfile::tempdir().unwrap();
    let svg = dir.path().join("chart.svg");
    let out = render(
        &[
            "barchart",
            "--type",
            "size=filesize",
            "--y-log",
            "--out",
            svg.to_str().unwrap(),
        ],
        Some(b"job,size\na,1500\nb,2500000\n"),
    );
    assert!(out.status.success(), "{}", text(&out.stderr));
    let svg = std::fs::read_to_string(svg).unwrap();
    assert!(svg.contains("1.5kB"), "{svg}");
    assert!(svg.contains("2.5MB"), "{svg}");
    assert!(!svg.contains("1.500kB"), "{svg}");
    assert!(!svg.contains("2.500MB"), "{svg}");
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
fn warnings_go_to_stderr_and_info_only_with_verbose() {
    let dir = tempfile::tempdir().unwrap();
    let png = dir.path().join("chart.png");
    let file = fixture("synthetic/ci-runs.json");
    let args = ["linechart", "--out", png.to_str().unwrap(), &file];
    let out = render(&args, None);
    assert!(out.status.success());
    let stderr = text(&out.stderr);
    assert!(
        stderr.starts_with("render linechart: warning: left out 23 lines: "),
        "{stderr}"
    );
    assert_eq!(stderr.lines().count(), 1, "{stderr}");

    let out = render(&[&args[..], &["--verbose"]].concat(), None);
    assert!(out.status.success());
    let stderr = text(&out.stderr);
    assert!(
        stderr.starts_with(
            "render linechart: ignored: run_id, finished_at\nrender linechart: warning: left out 23 lines: "
        ),
        "{stderr}"
    );
}

#[test]
fn explain_has_the_warnings_and_the_info() {
    let out = render(
        &[
            "flamechart",
            "--explain",
            &fixture("synthetic/run-steps.json"),
        ],
        None,
    );
    assert!(out.status.success());
    assert!(out.stderr.is_empty(), "{}", text(&out.stderr));
    let explain: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        explain["warnings"],
        serde_json::json!(["left out 3 spans with no started_at: Docs, build, publish"])
    );
    assert_eq!(explain["info"], serde_json::json!([]));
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
    assert_eq!(
        explain["columns"][0],
        serde_json::json!({
            "name": "date",
            "type": "datetime",
            "use": {"x": "a datetime named like a time"},
        })
    );
    assert_eq!(explain["lines"].as_array().unwrap().len(), 3);
}

#[test]
fn explain_has_warnings_that_only_come_up_while_drawing() {
    let mut csv = "step,runs\n".to_owned();
    for i in 0..40 {
        let same = "the-same-long-words-on-both-sides";
        csv.push_str(&format!("{same}-{i}-{same},{i}\n"));
    }
    let warnings = |output: &str| {
        let out = render(&["columnchart", output], Some(csv.as_bytes()));
        assert!(out.status.success());
        assert!(out.stderr.is_empty(), "{}", text(&out.stderr));
        serde_json::from_slice::<serde_json::Value>(&out.stdout).unwrap()["warnings"].clone()
    };
    assert_eq!(warnings("--plan"), serde_json::json!([]));
    assert_eq!(
        warnings("--explain"),
        serde_json::json!([
            "some category labels repeat after shortening; use render barchart to read them"
        ])
    );
}

#[test]
fn explain_with_out_writes_the_same_files_and_prints_only_json() {
    let dir = tempfile::tempdir().unwrap();
    let path = |name: &str| dir.path().join(name).to_str().unwrap().to_owned();
    let read = |names: [&str; 2]| names.map(|name| std::fs::read(path(name)).unwrap());
    let file = fixture("synthetic/ci-runs.json");
    let (md, png) = (path("chart.md"), path("chart.png"));
    let args = ["linechart", "--out", &md, "--height", "20", &file];
    assert!(render(&args, None).status.success());
    let written = read(["chart.md", "chart.png"]);
    for name in [&md, &png] {
        std::fs::remove_file(name).unwrap();
    }

    let out = render(&[&args[..], &["--explain", "--verbose"]].concat(), None);
    assert!(out.status.success());
    assert!(out.stderr.is_empty(), "{}", text(&out.stderr));
    let explain: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(explain["wrote"], serde_json::json!([md, png]));
    assert_eq!(explain["warnings"].as_array().unwrap().len(), 1);
    assert!(read(["chart.md", "chart.png"]) == written);
}

#[test]
fn explain_says_what_was_written_before_a_write_failed() {
    let dir = tempfile::tempdir().unwrap();
    let md = dir.path().join("chart.md");
    std::fs::create_dir(&md).unwrap();
    let out = render(
        &[
            "linechart",
            "--explain",
            "--out",
            md.to_str().unwrap(),
            &fixture("synthetic/ci-runs.json"),
        ],
        None,
    );
    assert_eq!(out.status.code(), Some(1));
    let explain: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        explain["wrote"],
        serde_json::json!([dir.path().join("chart.png")])
    );
    let warning = explain["warnings"][0].as_str().unwrap();
    let error = explain["error"].as_str().unwrap();
    assert!(error.starts_with("can't write "), "{error}");
    assert_eq!(
        text(&out.stderr),
        format!("render linechart: warning: {warning}\nrender: {error}\n")
    );
}

#[test]
fn a_title_names_what_out_wrote() {
    let dir = tempfile::tempdir().unwrap();
    let md = dir.path().join("chart.md");
    let png = dir.path().join("chart.png");
    let file = fixture("synthetic/daily-users-wide.json");
    let out = render(
        &[
            "linechart",
            "--title=-5% [web]",
            "--out",
            md.to_str().unwrap(),
            &file,
        ],
        None,
    );
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert_eq!(
        text(&out.stdout),
        format!(
            "wrote {} and {} (linechart: -5% [web])\n",
            md.display(),
            png.display()
        )
    );
    assert_eq!(
        std::fs::read_to_string(&md).unwrap(),
        "![linechart: -5% \\[web\\]](chart.png)\n"
    );

    let out = render(
        &[
            "linechart",
            "--title",
            "",
            "--out",
            png.to_str().unwrap(),
            &file,
        ],
        None,
    );
    assert_eq!(
        text(&out.stdout),
        format!(
            "wrote {} (linechart: x=date, y=web,mobile,desktop,tablet, 89 rows)\n",
            png.display()
        )
    );
}

#[test]
fn a_plan_draws_the_same_through_render_draw() {
    let file = fixture("derived/ha-sensors.json");
    let options = [
        "--title",
        "Sensors",
        "--x-title",
        "Changed",
        "--legend",
        "none",
        "--y-title",
        "Reading",
        "--y-min",
        "-5",
        "--y-max",
        "20",
        "--y-max",
        "2sec",
    ];
    let svg = drawn_both_ways(Some(&file), &options, None);
    assert!(svg.contains("\nSensors\n</text>"));
    assert!(svg.contains("\nReading\n</text>"));

    // Values in a saved plan read back exactly, so ones that equal an end
    // given still do: here 218 s, which is 3.6333… minutes.
    let took = br#"{"render-press": "table",
      "columns": [{"name": "run", "type": "int"}, {"name": "took", "type": "duration"}],
      "rows": [{"run": 1, "took": 218000000000}, {"run": 2, "took": 218000000000}]}"#;
    drawn_both_ways(None, &["--y-min", "218sec"], Some(took));

    // And so do log scales, with the points they leave out.
    let csv = b"x,v,w\n0,1,1\n1,-2,3\n10,30,0\n100,400,5\n1000,2,6\n";
    let log = ["--x", "x", "--y-log", "--x-log", "--y-max", "100"];
    let svg = drawn_both_ways(None, &[&options[..6], &log].concat(), Some(csv));
    assert!(svg.contains("\n1,000\n</text>"));
}

/// The SVG of a line chart drawn from its saved plan, after checking it's
/// the one drawn directly.
fn drawn_both_ways(file: Option<&str>, options: &[&str], stdin: Option<&[u8]>) -> String {
    let file: Vec<&str> = file.into_iter().collect();
    let made = render(
        &[&["linechart", "--plan"], &file[..], options].concat(),
        stdin,
    );
    assert!(made.status.success());
    let made: serde_json::Value = serde_json::from_slice(&made.stdout).unwrap();
    let plan = made["plan"].as_str().unwrap();
    let svg = render(&["draw", "--to", "svg"], Some(plan.as_bytes()));
    assert!(svg.status.success());

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chart.svg");
    let out = ["linechart", "--out", path.to_str().unwrap()];
    render(&[&out[..], &file[..], options].concat(), stdin);
    assert_eq!(text(&std::fs::read(&path).unwrap()), text(&svg.stdout));
    text(&svg.stdout).to_owned()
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
        "render: didn't draw a timeline (start=last_changed, by=entity_id, color=state, 270 rows): \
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
    assert!(out.stderr.is_empty(), "{}", text(&out.stderr));
    assert!(is_png(&png));
}

#[test]
fn a_timeline_plan_draws_the_same_through_render_draw() {
    let file = fixture("synthetic/ci-runs.json");
    let options = ["--title", "Runs", "--x-title=", "--legend=none"];
    let made = render(
        &[
            &["timeline", "--duration", "duration_s", "--plan", &file],
            &options[..],
        ]
        .concat(),
        None,
    );
    assert!(made.status.success(), "{}", text(&made.stderr));
    let made: serde_json::Value = serde_json::from_slice(&made.stdout).unwrap();
    assert_eq!(
        made["summary"],
        "start=started_at, duration=duration_s, by=pipeline, color=result, 1363 rows"
    );
    assert_eq!(made["warnings"], serde_json::json!([]));
    assert_eq!(
        made["info"],
        serde_json::json!(["ignored: run_id, branch, finished_at, trigger"])
    );
    let plan = made["plan"].as_str().unwrap();
    let svg = render(&["draw", "--to", "svg"], Some(plan.as_bytes()));
    assert!(svg.status.success());

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chart.svg");
    render(
        &[
            &[
                "timeline",
                "--duration",
                "duration_s",
                "--out",
                path.to_str().unwrap(),
                &file,
            ],
            &options[..],
        ]
        .concat(),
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

#[test]
fn a_flamechart_out_png_says_what_it_drew() {
    let dir = tempfile::tempdir().unwrap();
    let png = dir.path().join("steps.png");
    let out = render(
        &[
            "flamechart",
            "--out",
            png.to_str().unwrap(),
            &fixture("synthetic/run-steps.json"),
        ],
        None,
    );
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert_eq!(
        text(&out.stdout),
        format!(
            "wrote {} (flamechart: start=started_at, end=finished_at, name=name, id=id, parent=parent_id, color=result, 36 rows)\n",
            png.display()
        )
    );
    assert_eq!(
        text(&out.stderr),
        "render flamechart: warning: left out 3 spans with no started_at: Docs, build, publish\n"
    );
    assert!(is_png(&png));
}

#[test]
fn a_flamechart_plan_draws_the_same_through_render_draw() {
    let csv = b"stack,start,end
main;load,2026-01-01T00:00:00Z,2026-01-01T00:00:02Z
main;run;step,2026-01-01T00:00:02Z,2026-01-01T00:00:05Z
";
    let made = render(&["flamechart", "--plan"], Some(csv));
    assert!(made.status.success(), "{}", text(&made.stderr));
    let made: serde_json::Value = serde_json::from_slice(&made.stdout).unwrap();
    assert_eq!(made["summary"], "start=start, end=end, path=stack, 2 rows");
    assert_eq!(
        made["info"],
        serde_json::json!(["added 2 spans for paths with no row: main, main;run"])
    );
    let plan = made["plan"].as_str().unwrap();
    let svg = render(&["draw", "--to", "svg"], Some(plan.as_bytes()));
    assert!(svg.status.success());

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chart.svg");
    render(&["flamechart", "--out", path.to_str().unwrap()], Some(csv));
    assert_eq!(std::fs::read(&path).unwrap(), svg.stdout);
}

#[test]
fn a_flamechart_nests_by_a_path_or_by_ids_not_both() {
    let out = render(
        &[
            "flamechart",
            "--path",
            "name",
            "--parent",
            "parent_id",
            &fixture("synthetic/run-steps.json"),
        ],
        None,
    );
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    assert!(
        text(&out.stderr).contains("'--path <PATH>' cannot be used with '--parent <PARENT>'"),
        "{}",
        text(&out.stderr)
    );
}

#[test]
fn a_table_with_no_rows_says_so() {
    for (chart, input) in [
        ("timeline", &b"[]"[..]),
        ("linechart", b"date,users\n"),
        ("flamechart", b"{\"render-press\": \"table\", \"columns\": [{\"name\": \"start\", \"type\": \"datetime\"}], \"rows\": []}"),
    ] {
        let out = render(&[chart, "--explain"], Some(input));
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(
            text(&out.stderr),
            format!("render {chart}: nothing to draw: the table has no rows\n")
        );
    }
}

#[test]
fn a_flat_table_says_how_to_nest_it() {
    let out = render(
        &["flamechart", "--explain"],
        Some(b"name,start,end\na,2026-01-01T00:00:00Z,2026-01-01T00:01:00Z\n"),
    );
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        text(&out.stderr),
        "render flamechart: nothing to nest the spans by: no id and parent id columns, and no path; use --id and --parent, or --path, or try render timeline\n\
         help: columns: name (string), start (datetime), end (datetime)\n"
    );
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&out.stdout).unwrap(),
        serde_json::json!({
            "chart": "flamechart",
            "wrote": [],
            "warnings": [],
            "error": "nothing to nest the spans by: no id and parent id columns, and no path; use --id and --parent, or --path, or try render timeline",
            "help": "columns: name (string), start (datetime), end (datetime)",
        })
    );
}

#[test]
fn times_are_shown_in_the_zone_tz_names() {
    let csv = b"time,v\n2026-11-01T00:00:00-07:00,1\n2026-11-01T06:00:00-08:00,2\n";
    let explain = |tz: &str| {
        let out = render_in(tz, &["linechart", "--explain"], Some(csv));
        serde_json::from_slice::<serde_json::Value>(&out.stdout).unwrap()
    };
    assert_eq!(
        explain("America/Los_Angeles")["time_zone"],
        "America/Los_Angeles"
    );
    let unknown = explain("America/Los_Angels");
    assert_eq!(unknown["time_zone"], "UTC");
    assert_eq!(
        unknown["warnings"],
        serde_json::json!([
            "TZ=America/Los_Angels isn't a known time zone; times are drawn in UTC"
        ])
    );
}
