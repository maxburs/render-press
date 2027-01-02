//! Flame chart plans: what `render flamechart` picks for the pipeline
//! fixture, how spans are laid out in rows and bands, and what it does with
//! data that doesn't nest cleanly.

mod explained;

use explained::{explain, used};
use render_press::charts::{self, Plan, Request, flamechart};
use render_press::input;
use render_press::plan::{Error, Options};
use serde_json::{Value, json};

fn read(path: &str) -> input::Table {
    let bytes = std::fs::read(format!(
        "{}/tests/fixtures/{path}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    input::read(&bytes).unwrap()
}

fn run_steps() -> Plan {
    let table = read("synthetic/run-steps.json");
    charts::plan(table, &flamechart(""), Options::default()).unwrap()
}

/// `n` copies of the pipeline run at the same time, as when runs overlap,
/// each with ids of its own.
fn overlapping_runs(n: u64) -> Plan {
    let bytes = std::fs::read(format!(
        "{}/tests/fixtures/synthetic/run-steps.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let steps: Vec<Value> = serde_json::from_slice(&bytes).unwrap();
    let mut rows = Vec::new();
    for run in 0..n {
        for step in &steps {
            let mut step = step.clone();
            step["id"] = json!(step["id"].as_u64().unwrap() + run * 100);
            match step["parent_id"].as_u64() {
                Some(parent) => step["parent_id"] = json!(parent + run * 100),
                None => step["name"] = json!(format!("release #{}", 482 + run)),
            }
            rows.push(step);
        }
    }
    let table = input::read(&serde_json::to_vec(&rows).unwrap()).unwrap();
    charts::plan(table, &flamechart(""), Options::default()).unwrap()
}

/// A flame chart request from flags as typed: `--name step --path stack`.
fn flamechart(flags: &str) -> Request {
    let words: Vec<&str> = flags.split_whitespace().collect();
    let flag = |name: &str| {
        words
            .iter()
            .position(|w| *w == format!("--{name}"))
            .map(|i| words[i + 1].to_owned())
    };
    Request::Flamechart(flamechart::Flags {
        start: flag("start"),
        end: flag("end"),
        duration: flag("duration"),
        name: flag("name"),
        color: flag("color"),
        id: flag("id"),
        parent: flag("parent"),
        path: flag("path"),
        ..Default::default()
    })
}

/// The plan of a table with these flags, `--type` last if it's among them.
fn plan_text(text: &str, flags: &str) -> Result<Plan, Error> {
    let table = input::read(text.as_bytes()).unwrap();
    let types = flags
        .split_once("--type ")
        .map(|(_, types)| types.to_owned());
    let options = Options {
        types: types.into_iter().collect(),
        ..Default::default()
    };
    charts::plan(table, &flamechart(flags), options)
}

/// A time `hours` after midnight on 2026-01-01, or empty for `-`.
fn at(hours: &str) -> String {
    if hours == "-" {
        return String::new();
    }
    let minutes = (hours.parse::<f64>().unwrap() * 60.0).round() as u32;
    format!("2026-01-01T{:02}:{:02}", minutes / 60, minutes % 60)
}

/// A table of spans from `id parent name start end` rows separated by `;`,
/// with times in hours and `-` for empty: `1 - run 0 9; 2 1 build 0 4`.
fn spans(rows: &str) -> String {
    let mut csv = String::from("id,parent_id,name,started_at,finished_at\n");
    for row in rows.split(';') {
        let f: Vec<&str> = row.split_whitespace().collect();
        let parent = if f[1] == "-" { "" } else { f[1] };
        csv += &format!("{},{parent},{},{},{}\n", f[0], f[2], at(f[3]), at(f[4]));
    }
    csv
}

/// A table of spans from `path start end` rows separated by `,`.
fn paths(rows: &str) -> String {
    let mut csv = String::from("stack,start,end\n");
    for row in rows.split(',') {
        let f: Vec<&str> = row.split_whitespace().collect();
        csv += &format!("{},{},{}\n", f[0], at(f[1]), at(f[2]));
    }
    csv
}

fn auto(text: &str) -> Plan {
    plan_text(text, "").unwrap()
}

fn full(plan: &Plan) -> Value {
    serde_json::to_value(plan).unwrap()
}

/// The spans on each row, by start: `["run", "build test"]`.
fn rows(plan: &Plan) -> Vec<String> {
    let full = full(plan);
    let spans = full["spans"].as_array().unwrap();
    let count = full["chart_rows"].as_u64().unwrap() as usize;
    (0..count)
        .map(|row| {
            let mut on: Vec<&Value> = spans.iter().filter(|s| s["row"] == row).collect();
            on.sort_by(|a, b| {
                a["start"]
                    .as_f64()
                    .unwrap()
                    .total_cmp(&b["start"].as_f64().unwrap())
            });
            let names: Vec<&str> = on.iter().map(|s| s["name"].as_str().unwrap()).collect();
            names.join(" ")
        })
        .collect()
}

/// Each span's parent's name, `-` for a root: `["run: -", "build: run"]`.
fn parents(plan: &Plan) -> Vec<String> {
    let full = full(plan);
    let spans = full["spans"].as_array().unwrap();
    spans
        .iter()
        .map(|s| {
            let parent = s["parent"]
                .as_u64()
                .map_or("-", |p| spans[p as usize]["name"].as_str().unwrap());
            format!("{}: {parent}", s["name"].as_str().unwrap())
        })
        .collect()
}

/// The rules the layout keeps, whatever the data: no two spans on a row
/// overlap; each span is below its parent; a span is only pushed down a
/// band by a sibling it overlaps; and each span's subtree has rows of its
/// own over its time.
fn assert_laid_out(plan: &Plan) {
    let full = full(plan);
    let spans: Vec<(f64, f64, usize, Option<usize>)> = full["spans"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            (
                s["start"].as_f64().unwrap(),
                s["end"].as_f64().unwrap(),
                s["row"].as_u64().unwrap() as usize,
                s["parent"].as_u64().map(|p| p as usize),
            )
        })
        .collect();
    let overlap = |a: (f64, f64), b: (f64, f64)| a.0 < b.1 && b.0 < a.1;
    let n = spans.len();
    assert!(full["chart_rows"].as_u64().unwrap() <= 64);
    // Each span's subtree: its time and rows.
    let mut extent: Vec<(f64, f64)> = spans.iter().map(|s| (s.0, s.1)).collect();
    let mut deepest: Vec<usize> = spans.iter().map(|s| s.2).collect();
    for i in (0..n).rev() {
        if let Some(p) = spans[i].3 {
            assert!(p < i, "parents come first");
            extent[p] = (extent[p].0.min(extent[i].0), extent[p].1.max(extent[i].1));
            deepest[p] = deepest[p].max(deepest[i]);
        }
    }
    let inside = |i: usize, mut j: usize| loop {
        if i == j {
            return true;
        }
        match spans[j].3 {
            Some(p) => j = p,
            None => return false,
        }
    };
    for i in 0..n {
        let (start, end, row, parent) = spans[i];
        for (j, other) in spans.iter().enumerate().skip(i + 1) {
            if other.2 == row {
                assert!(
                    !overlap((start, end), (other.0, other.1)),
                    "{i} and {j} overlap on row {row}"
                );
            }
        }
        if let Some(p) = parent {
            assert!(row > spans[p].2, "{i} is below its parent");
            if row > spans[p].2 + 1 {
                let pushed = (0..n).any(|s| {
                    s != i
                        && spans[s].3 == Some(p)
                        && spans[s].2 < row
                        && overlap(extent[s], extent[i])
                });
                assert!(pushed, "{i} is pushed down only by a sibling it overlaps");
            }
        }
        for (j, other) in spans.iter().enumerate() {
            let on_rows = (row..=deepest[i]).contains(&other.2);
            if on_rows && !inside(i, j) && !inside(j, i) {
                assert!(
                    !overlap(extent[i], (other.0, other.1)),
                    "{j} is inside {i}'s band"
                );
            }
        }
    }
}

/// A random tree of `n` spans, each under an earlier one, mostly inside
/// its parent's time.
fn random_spans(n: usize, mut seed: u64) -> String {
    let mut next = |below: u64| {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) % below
    };
    let mut rows = vec![(String::from("1 - s0 0 20"), 0, 1200)];
    for i in 1..n {
        let parent = next(i as u64) as usize;
        let (_, from, to) = rows[parent];
        let start = from + next(u64::from((to - from).max(1) + 30)) as u32;
        let end = (start + 1 + next(200) as u32).min(1439);
        let start = start.min(end - 1);
        rows.push((
            format!(
                "{} {} s{i} {} {}",
                i + 1,
                parent + 1,
                f64::from(start) / 60.0,
                f64::from(end) / 60.0
            ),
            start,
            end,
        ));
    }
    let rows: Vec<String> = rows.into_iter().map(|r| r.0).collect();
    spans(&rows.join(";"))
}

fn snapshot(plan: &Plan) -> Value {
    json!({
        "summary": plan.summary(),
        "explain": explain(plan),
        "rows": rows(plan),
    })
}

#[test]
fn pipeline_run_steps() {
    insta::assert_json_snapshot!(snapshot(&run_steps()));
}

#[test]
fn plans_round_trip_through_json() {
    let plan = run_steps();
    let json = serde_json::to_string(&plan).unwrap();
    assert_eq!(serde_json::from_str::<Plan>(&json).unwrap(), plan);
}

#[test]
fn parallel_jobs_get_bands_and_sequential_stages_share_a_row() {
    let plan = run_steps();
    assert_eq!(
        rows(&plan)[..5],
        [
            "release #482",
            "Build Test Deploy",
            "Linux Integration Staging",
            "checkout restore build unit tests publish artifacts start services integration tests stop services download artifacts deploy smoke tests",
            "macOS Lint",
        ]
    );
    assert_laid_out(&plan);
    let full = full(&plan);
    let bands: Vec<(String, u64, u64)> = full["bands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| {
            let parent = &full["spans"][b["parent"].as_u64().unwrap() as usize]["name"];
            (
                parent.as_str().unwrap().to_owned(),
                b["row"].as_u64().unwrap(),
                b["rows"].as_u64().unwrap(),
            )
        })
        .collect();
    let band = |name: &str, row, rows| (name.to_owned(), row, rows);
    assert_eq!(
        bands,
        [
            band("Build", 2, 2),
            band("Build", 4, 2),
            band("Build", 6, 2),
            band("Test", 2, 2),
            band("Test", 4, 2)
        ]
    );
}

#[test]
fn random_trees_keep_the_layout_rules() {
    for seed in 0..40 {
        let plan = auto(&random_spans(60, seed));
        assert_laid_out(&plan);
    }
}

#[test]
fn a_band_is_as_tall_as_its_tallest_span_and_the_next_fits_below() {
    // b's subtree is 3 rows deep, so c, which overlaps it, starts 3 rows down.
    let plan = auto(&spans(
        "1 - a 0 10; 2 1 b 0 5; 3 2 b1 0 4; 4 3 b2 0 3; 5 1 c 1 6; 6 1 d 6 9",
    ));
    assert_eq!(rows(&plan), ["a", "b d", "b1", "b2", "c"]);
    assert_laid_out(&plan);
}

#[test]
fn spans_without_times_are_left_out_and_their_children_move_up() {
    let plan = auto(&spans(
        "1 - run 0 9; 2 1 skipped - -; 3 2 orphan 1 2; 4 1 late 5 3",
    ));
    assert_eq!(parents(&plan), ["run: -", "orphan: run"]);
    assert_eq!(
        plan.warnings(),
        [
            "left out 1 span with no started_at: skipped",
            "left out 1 span that ends before it starts, on line 5: late",
            "moved 1 span up past a parent that was left out: orphan"
        ]
    );
}

#[test]
fn spans_with_a_time_that_doesnt_fit_are_left_out() {
    let csv = "id,parent_id,name,start,took\n\
               1,,run,2026-01-01T00:00,9\n\
               2,1,build,2026-01-01T00:01,error\n\
               3,2,compile,2026-01-01T00:02,1\n\
               4,1,test,2026-01-01T00:04,\n";
    let plan = plan_text(csv, "--type took=min").unwrap();
    assert_eq!(parents(&plan), ["run: -", "compile: run", "test: run"]);
    assert_eq!(
        plan.warnings(),
        [
            "left out 1 row where took isn't a duration, on line 3: error",
            "moved 1 span up past a parent that was left out: compile"
        ]
    );
    assert_eq!(explain(&plan)["left_out"], json!(["build"]));
    let none = plan_text(
        "id,parent_id,start,end\n1,,2026-01-01T00:00,soon\n2,1,later,2026-01-01T00:00\n",
        "--type start=datetime,end=datetime",
    )
    .unwrap_err();
    assert_eq!(
        none.message,
        "nothing to draw: every row has a start or end that can't be read"
    );
}

#[test]
fn leaving_out_every_span_is_an_error_that_says_why() {
    let error = |table: &str| plan_text(table, "").unwrap_err();
    assert_eq!(
        error(&spans("1 - run 9 0; 2 1 build 4 2")).message,
        "nothing to draw: every row ends before it starts"
    );
    let placeholders = error(
        "id,parent_id,start,end\n\
         1,,0001-01-01T00:00:00Z,2026-01-01T00:01:00Z\n\
         2,1,0001-01-01T00:00:00Z,2026-01-01T00:02:00Z\n",
    );
    assert_eq!(placeholders.message, "nothing to draw: no row has a start");
    assert_eq!(
        placeholders.warnings,
        ["start has 2 placeholder dates, read as empty: 0001-01-01T00:00:00Z"]
    );
    let no_path = r#"[{"path": [], "start": "2026-01-01T00:00", "end": "2026-01-01T00:01"}]"#;
    assert_eq!(error(no_path).message, "nothing to draw: no row has a path");
    let each_for_its_own = plan_text(
        "path,start,end\n,0s,1s\nbuild,,1s\ntest,2s,1s\nlint,3s,soon\n",
        "--type end=duration",
    );
    assert_eq!(
        each_for_its_own.unwrap_err().message,
        "nothing to draw: every row has a start or end that can't be read, has no start, \
         has no path, or ends before it starts"
    );
}

#[test]
fn a_parent_id_on_no_row_makes_a_root() {
    let plan = auto(&spans("1 - run 0 9; 2 7 stray 0 2; 3 1 job 1 3"));
    assert_eq!(rows(&plan), ["run", "job", "stray"]);
    assert_eq!(
        plan.warnings(),
        ["drew 1 span as a root, as no id matches its parent_id: stray"]
    );
}

#[test]
fn roots_share_a_row_unless_they_overlap() {
    let plan = auto(&spans(
        "1 - first 0 2; 2 - second 3 5; 3 1 a 0 1; 4 2 b 3 4",
    ));
    assert_eq!(rows(&plan), ["first second", "a b"]);
    let plan = auto(&spans(
        "1 - first 0 4; 2 - second 3 5; 3 1 a 0 1; 4 2 b 3 4",
    ));
    assert_eq!(rows(&plan), ["first", "a", "second", "b"]);
    let full = full(&plan);
    assert_eq!(
        full["bands"],
        json!([{"row": 0, "rows": 2}, {"row": 2, "rows": 2}])
    );
}

#[test]
fn loops_of_parents_are_broken_at_their_first_row() {
    let plan = auto(&spans("1 3 a 0 9; 2 1 b 1 8; 3 2 c 2 7; 4 4 self 0 1"));
    assert_eq!(parents(&plan), ["a: -", "b: a", "c: b", "self: -"]);
    assert_eq!(
        plan.warnings(),
        ["drew 2 spans as roots to break loops in parent_id: a, self"]
    );
}

#[test]
fn children_outside_their_parent_are_drawn_where_they_are() {
    let plan = auto(&spans(
        "1 - run 1 5; 2 1 early 0 2; 3 1 late 4 7; 4 - next 6 8",
    ));
    assert_eq!(rows(&plan), ["run", "early late", "next"]);
    assert_eq!(
        plan.warnings(),
        ["2 spans start before or end after their parent: early, late"]
    );
    assert_laid_out(&plan);
}

#[test]
fn a_duplicate_id_parents_the_children_that_start_after_it() {
    let plan = auto(&spans(
        "1 - first 0 4; 1 - again 5 9; 2 1 a 1 2; 3 1 b 6 7; 4 1 c - -",
    ));
    assert_eq!(
        parents(&plan),
        ["first: -", "a: first", "again: -", "b: again"]
    );
    assert_eq!(
        plan.warnings().last().unwrap(),
        "1 id is on more than one row: 1; each child goes under the last of them to start by its start"
    );
}

#[test]
fn spans_open_at_the_end_of_the_data_fade_out() {
    let plan = auto(&spans(
        "1 - run 0 -; 2 1 done 0 2; 3 1 going 2 -; 4 - other 0 5",
    ));
    let full = full(&plan);
    let open: Vec<&str> = full["spans"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["open"] == true)
        .map(|s| s["name"].as_str().unwrap())
        .collect();
    assert_eq!(open, ["run", "going"]);
    assert_eq!(full["spans"][0]["end"], full["domain"][1]);
}

#[test]
fn only_added_spans_that_are_drawn_are_listed() {
    let plan = auto("path,start,end\nold/a,,13:00\nnew/b,12:00,13:00\n");
    assert_eq!(rows(&plan), ["new", "b"]);
    assert_eq!(plan.info(), ["added 1 span for paths with no row: new"]);
}

#[test]
fn folded_stacks_add_spans_for_paths_with_no_row() {
    let plan = auto(&paths(
        "main;parse;lex 0 1,main;parse;tree 1 3,main;eval 3 7,main;eval 7 9",
    ));
    assert_eq!(rows(&plan), ["main", "parse eval eval", "lex tree"]);
    assert_eq!(
        parents(&plan)[..3],
        ["main: -", "parse: main", "lex: parse"]
    );
    let full = full(&plan);
    let main = &full["spans"][0];
    assert_eq!(main["added"], true);
    assert_eq!(
        main["end"].as_f64().unwrap() - main["start"].as_f64().unwrap(),
        9.0 * 3_600_000.0
    );
    assert_eq!(plan.summary(), "start=start, end=end, path=stack, 4 rows");
    assert_eq!(
        plan.info(),
        ["added 2 spans for paths with no row: main, main;parse"]
    );
    assert_eq!(
        plan.warnings(),
        [
            "1 stack is on more than one row: main;eval; each child goes under the last of them to start by its start"
        ]
    );
}

#[test]
fn paths_split_on_slashes_or_come_as_lists() {
    let slashes = auto(&format!(
        "span_path,start,end\n/a,{},{}\n/a/b,{},{}\n",
        at("0"),
        at("4"),
        at("1"),
        at("2")
    ));
    assert_eq!(rows(&slashes), ["a", "b"]);
    assert_eq!(explain(&slashes)["split_on"], "/");
    let lists = auto(&format!(
        r#"[{{"path": ["a"], "start": "{}", "end": "{}"}}, {{"path": ["a", "b"], "start": "{}", "end": "{}"}}]"#,
        at("0"),
        at("4"),
        at("1"),
        at("2")
    ));
    assert_eq!(rows(&lists), ["a", "b"]);
    assert_eq!(explain(&lists)["split_on"], "lists");
}

#[test]
fn paths_and_names_that_are_mostly_numbers_are_read_as_text() {
    let stacks = paths("101 0 1,102 1 2,103 2 3,101/build 0.5 0.75");
    for flags in ["", "--path stack"] {
        let plan = plan_text(&stacks, flags).unwrap();
        assert_eq!(rows(&plan), ["101 102 103", "build"], "{flags}");
        assert!(plan.warnings().is_empty());
    }
    let plan = auto(&spans("1 - 7 0 9; 2 1 101 0 4; 3 1 102 4 5; 4 1 push 5 6"));
    assert_eq!(rows(&plan), ["7", "101 102 push"]);
}

#[test]
fn names_ids_and_paths_that_look_like_quantities_are_read_as_text() {
    let table = spans("1d - 10m 0 9; 2d 1d 5m 0 4; 3d 1d 1m 4 5");
    assert_eq!(rows(&auto(&table)), ["10m", "5m 1m"]);
    assert_eq!(rows(&auto(&paths("50% 0 1,75% 1 2"))), ["50% 75%"]);

    // Nor are they how long the spans took.
    let lengths = "id,parent,name,start,took_ms\n\
                   1d,,10m,2026-01-01T00:00,9\n\
                   2d,1d,5m,2026-01-01T00:00,4\n";
    assert_eq!(
        auto(lengths).summary(),
        "start=start, duration=took_ms, name=name, id=id, parent=parent, 2 rows"
    );
}

#[test]
fn quantities_arent_ids_or_paths_if_other_columns_nest_the_spans() {
    for other in ["parent_duration", "parent_name", "parent_cost"] {
        let table =
            format!("id,duration,{other},parent_id,start,end\n1,2s,,,0s,2s\n2,1s,2s,1,0s,1s\n");
        let plan = auto(&table);
        assert_eq!(used(&plan, "parent"), "parent_id", "{other}");
        // A parent's name isn't the span's.
        assert_eq!(used(&plan, "name"), "", "{other}");
    }
    let named = "id,name,parent_name,parent_id,start,end\n\
                 1,5m,,,0s,9s\n2,5m,,,1s,5s\n3,fetch,5m,1,2s,8s\n";
    assert_eq!(used(&auto(named), "parent"), "parent_id");
    let trace = "spanID,name,parentName,parentSpanID,start,end\n\
                 a,5m,,,0s,10s\nb,5m,,,1s,5s\nc,fetch,5m,a,2s,8s\n";
    assert_eq!(used(&auto(trace), "parent"), "parentSpanID");
    let share = "id,path,start,end,percent_of_parent\n\
                 1,build,0s,9s,\n2,build/test,0s,5s,50%\n3,build/package,5s,9s,50%\n";
    assert_eq!(rows(&auto(share)), ["build", "test package"]);
    let usage = "stack,path,start,end\n60%,main,0s,9s\n75%,main/read,1s,4s\n";
    assert_eq!(used(&auto(usage), "path"), "path");
    let mixed = "id,parent_span_id,start,end\n1d,,0s,9s\nchild,1d,0s,6s\nleft,child,0s,2s\n";
    assert_eq!(explain(&auto(mixed))["levels"], 3);
    let error = plan_text("id,parent_duration,start,end\n1,,0s,2s\n2,2s,0s,1s\n", "");
    assert!(
        error
            .unwrap_err()
            .message
            .starts_with("nothing to nest the spans by")
    );
}

#[test]
fn quantities_are_names_only_if_no_text_is_and_their_column_is_named_like_one() {
    let table = "id,parent_id,task,pool,step_time,start,end\n\
                 1,,50%,a,9h,2026-01-01T00:00,2026-01-01T09:00\n\
                 2,1,75%,b,4h,2026-01-01T00:00,2026-01-01T04:00\n";
    assert_eq!(used(&auto(table), "name"), "task");
    let other = table.replace("pool", "operation_name");
    assert_eq!(used(&auto(&other), "name"), "operation_name");
    let only_time = table.replace("task", "progress");
    assert_eq!(used(&auto(&only_time), "name"), "pool");
    for other in ["group_name", "bytes_per_frame"] {
        let table = format!("path,{other},start,end\nbuild,5m,0s,4s\nbuild/fetch,5m,0s,2s\n");
        assert_eq!(rows(&auto(&table)), ["build", "fetch"], "{other}");
    }
    for length in ["time_to_first_frame", "time_per_step", "span_in_seconds"] {
        let plan = auto(&format!("path,start,{length}\nrender,0s,2s\n"));
        assert_eq!(used(&plan, "duration"), length);
    }
    let some = "id,parent_id,task_description,start,end\n1,,build,0s,9s\n2,1,5m,0s,5s\n";
    assert_eq!(used(&auto(some), "name"), "task_description");
}

#[test]
fn overlapping_runs_get_taller_and_keep_every_level() {
    let plan = overlapping_runs(4);
    assert_eq!(explain(&plan)["levels"], 4);
    assert_eq!(full(&plan)["chart_rows"], 32);
    let warnings = plan.warnings();
    assert!(
        !warnings.iter().any(|w| w.contains("to fit")),
        "{warnings:?}"
    );
    assert_laid_out(&plan);
}

#[test]
fn too_many_levels_are_cut_to_fit() {
    let chain: Vec<String> = (1..=70)
        .map(|i| {
            format!(
                "{i} {} n{i} 0 9",
                if i == 1 {
                    "-".to_owned()
                } else {
                    (i - 1).to_string()
                }
            )
        })
        .collect();
    let plan = auto(&spans(&chain.join(";")));
    assert_eq!(rows(&plan).len(), 64);
    assert_eq!(
        plan.warnings(),
        ["drew 64 of 70 levels to fit 64 rows, leaving out 6 deeper spans"]
    );
}

#[test]
fn too_many_overlapping_roots_are_cut_to_fit() {
    let roots: Vec<String> = (1..=70).map(|i| format!("{i} - r{i} 0 9")).collect();
    let plan = auto(&spans(&roots.join(";")));
    assert_eq!(rows(&plan).len(), 64);
    assert_eq!(
        plan.warnings(),
        ["left out 6 roots that overlap others, to fit 64 rows: r65, r66, r67, r68, r69, …"]
    );
}

#[test]
fn opentelemetry_spans_nest_by_span_id() {
    let plan = auto(&format!(
        "trace_id,span_id,parent_span_id,service_name,operation_name,start_time,end_time,status_code
t1,a,,web,GET /,{},{},OK
t1,b,a,web,query,{},{},ERROR
t1,c,a,db,select,{},{},OK
",
        at("0"),
        at("3"),
        at("1"),
        at("2"),
        at("1"),
        at("1.5")
    ));
    assert_eq!(
        plan.summary(),
        "start=start_time, end=end_time, name=operation_name, id=span_id, parent=parent_span_id, color=status_code, 3 rows"
    );
    assert_eq!(rows(&plan), ["GET /", "query", "select"]);
}

#[test]
fn starts_ends_and_lengths_are_read_by_their_names() {
    // As OpenTelemetry writes its spans in JSON.
    let otel = r#"[
      {"spanId": "a", "parentSpanId": "", "name": "GET /",
       "startTimeUnixNano": "1767225600000000000", "endTimeUnixNano": "1767225603000000000"},
      {"spanId": "b", "parentSpanId": "a", "name": "query",
       "startTimeUnixNano": "1767225601000000000", "endTimeUnixNano": "1767225602000000000"}]"#;
    let lengths = r#"[
      {"spanId": "a", "parentSpanId": "", "name": "GET /", "ts_ms": 1767225600000, "took_ms": 3000},
      {"spanId": "b", "parentSpanId": "a", "name": "query", "ts_ms": 1767225601000, "took_ms": 1000}]"#;
    let (otel, lengths) = (auto(otel), auto(lengths));
    let ids = "name=name, id=spanId, parent=parentSpanId, 2 rows";
    assert_eq!(
        otel.summary(),
        format!("start=startTimeUnixNano, end=endTimeUnixNano, {ids}")
    );
    assert_eq!(
        lengths.summary(),
        format!("start=ts_ms, duration=took_ms, {ids}")
    );
    assert_eq!(rows(&otel), ["GET /", "query"]);
    assert_eq!(full(&otel)["spans"], full(&lengths)["spans"]);
}

#[test]
fn starts_and_ends_can_count_from_the_start_of_a_trace() {
    // As a browser's trace has them, in microseconds since it was launched.
    let trace = "id,parent_id,name,ts_us,dur_us\n\
                 1,,load,8134299000,6000\n\
                 2,1,parse,8134300000,2000\n\
                 3,1,paint,8134303000,1500\n";
    let plan = auto(trace);
    assert_eq!(
        plan.summary(),
        "start=ts_us, duration=dur_us, name=name, id=id, parent=parent_id, 3 rows"
    );
    assert_eq!(rows(&plan), ["load", "parse paint"]);
    assert_eq!(explain(&plan).get("time_zone"), None);
    let times = |plan: &Plan| -> Vec<(f64, f64)> {
        let time = |span: &Value, key: &str| span[key].as_f64().unwrap();
        let spans = full(plan)["spans"].as_array().unwrap().clone();
        let times = spans.iter().map(|s| (time(s, "start"), time(s, "end")));
        times.collect()
    };
    let (from, to) = (8_134_299.0, 8_134_305.0);
    assert_eq!(times(&plan)[0], (from, to));

    let ends = trace
        .replace("dur_us", "end_us")
        .replace(",6000", ",8134305000")
        .replace(",2000", ",8134302000")
        .replace(",1500", ",8134304500")
        .replace("ts_us", "start_us");
    assert_eq!(times(&auto(&ends)), times(&plan));
}

#[test]
fn without_a_state_column_spans_are_colored_by_name() {
    let plan = auto(&spans(
        "1 - run 0 9; 2 1 build 0 2; 3 1 test 2 4; 4 1 build 4 6",
    ));
    assert_eq!(used(&plan, "color"), "");
    let full = full(&plan);
    let key = |i: usize| full["spans"][i]["key"].clone();
    assert_eq!(key(1), key(3));
    assert_ne!(key(1), key(2));
}

#[test]
fn a_column_used_twice_has_both_uses() {
    let table = spans("1 - run 0 9; 2 1 build 0 2; 3 1 test 2 4");
    let plan = plan_text(&table, "--color name").unwrap();
    let columns = explain(&plan)["columns"].clone();
    let name = columns.as_array().unwrap().iter();
    let name = name.clone().find(|c| c["name"] == "name").unwrap();
    assert_eq!(
        name["use"],
        serde_json::json!({"name": "text named like a name", "color": "from --color"})
    );
}

#[test]
fn the_name_is_a_name_column_never_a_category() {
    let table = "id,parent_id,kind,step,start,end\n1,,run,all,2026-01-01T00:00,2026-01-01T01:00\n2,1,task,one,2026-01-01T00:00,2026-01-01T00:30\n";
    assert_eq!(used(&auto(table), "name"), "step");
    let ids_only = "id,parent_id,type,start,end\n1,,run,2026-01-01T00:00,2026-01-01T01:00\n2,1,task,2026-01-01T00:00,2026-01-01T00:30\n";
    let plan = auto(ids_only);
    assert_eq!(used(&plan, "name"), "");
    assert_eq!(rows(&plan), ["1", "2"]);
}

#[test]
fn flags_win() {
    let table = "key,up,label,other,from,to,took_s,state\na,,x,p,2026-01-01T00:00,2026-01-01T02:00,60,ok\nb,a,y,q,2026-01-01T00:00,2026-01-01T01:00,60,ok\n";
    let plan = plan_text(
        table,
        "--id key --parent up --name other --duration took_s --color label",
    )
    .unwrap();
    assert_eq!(
        plan.summary(),
        "start=from, duration=took_s, name=other, id=key, parent=up, color=label, 2 rows"
    );
}

#[test]
fn misspelled_and_conflicting_columns_are_errors_with_help() {
    let err = plan_text(&spans("1 - a 0 1"), "--parent parnt_id").unwrap_err();
    assert_eq!(err.message, "no column named 'parnt_id'");
    assert_eq!(
        err.help.unwrap(),
        "columns: id (number), parent_id (empty), name (string), started_at (datetime), finished_at (datetime)"
    );
    let err = plan_text(&spans("1 - a 0 1"), "--path name --id id").unwrap_err();
    assert_eq!(err.message, "give --path, or --id and --parent, not both");
    let err = plan_text(&spans("1 - a 0 1"), "--path id").unwrap_err();
    assert_eq!(
        err.message,
        "--path id is a number column, not a list or text"
    );
}

#[test]
fn without_nesting_or_an_end_theres_nothing_to_draw() {
    let flat = "name,start,end\na,2026-01-01T00:00,2026-01-01T01:00\n";
    let err = plan_text(flat, "").unwrap_err();
    assert!(
        err.message.starts_with("nothing to nest the spans by"),
        "{}",
        err.message
    );
    let no_end = "id,parent_id,name,at\n1,,a,2026-01-01T00:00\n";
    let err = plan_text(no_end, "").unwrap_err();
    assert_eq!(
        err.message,
        "nothing to draw: no end or duration column; use --end or --duration"
    );
}
