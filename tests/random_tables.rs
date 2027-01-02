//! Draws random tables, each as every kind of chart that can draw it.
//! Development builds check each chart as they draw it, so this asserts only
//! what takes two drawings: that a saved plan draws the same chart.
//!
//! The tables are the same on every run, so a failure comes from the change
//! being tested. To try more, and new ones each time, use a release build for
//! speed, with the checks turned back on:
//!
//! ```sh
//! PROPTEST_CASES=20000 cargo test --release \
//!   --config profile.release.debug-assertions=true --test random_tables
//! ```
//!
//! Proptest prints a small table that fails. Turn it into a test of its own.

use std::cell::RefCell;
use std::collections::BTreeMap;

use proptest::prelude::*;
use proptest::sample::select;
use proptest::test_runner::{Config, RngSeed, TestRunner};
use render_press::charts::{self, Plan, Request};
use render_press::draw::{Height, Style, TerminalColors, Theme};
use render_press::input;
use render_press::plan::Options;

const TABLES: u32 = 200;

/// Solarized Light: its bright colors are mostly grays, so two colors of a
/// chart are likelier to come out alike.
const SOLARIZED: TerminalColors = TerminalColors {
    foreground: [0x65, 0x7b, 0x83],
    background: [0xfd, 0xf6, 0xe3],
    ansi: [
        Some([0x07, 0x36, 0x42]),
        Some([0xdc, 0x32, 0x2f]),
        Some([0x85, 0x99, 0x00]),
        Some([0xb5, 0x89, 0x00]),
        Some([0x26, 0x8b, 0xd2]),
        Some([0xd3, 0x36, 0x82]),
        Some([0x2a, 0xa1, 0x98]),
        Some([0xee, 0xe8, 0xd5]),
        Some([0x00, 0x2b, 0x36]),
        Some([0xcb, 0x4b, 0x16]),
        Some([0x58, 0x6e, 0x75]),
        Some([0x65, 0x7b, 0x83]),
        Some([0x83, 0x94, 0x96]),
        Some([0x6c, 0x71, 0xc4]),
        Some([0x93, 0xa1, 0xa1]),
        Some([0xfd, 0xf6, 0xe3]),
    ],
};

/// A column's name, and its cells as CSV writes them.
type Column = (String, Vec<String>);

/// A column of `rows` cells that are `cell` of their row and a random number,
/// under 1000, with some left empty.
fn column(
    names: &'static [&'static str],
    rows: usize,
    cell: impl Fn(usize, usize) -> String + Clone + 'static,
) -> BoxedStrategy<Column> {
    let numbers = prop::collection::vec((0..1000usize, 0..100), rows);
    (select(names), numbers, select(&[0, 0, 0, 10, 50, 100][..]))
        .prop_map(move |(name, numbers, empty)| {
            let cells = numbers.into_iter().enumerate().map(|(row, (n, chance))| {
                let blank = chance < empty;
                if blank { String::new() } else { cell(row, n) }
            });
            (name.to_owned(), cells.collect())
        })
        .boxed()
}

/// `names`, as columns of times from `start`, in steps of about `step`
/// seconds.
fn instants(
    names: &'static [&'static str],
    rows: usize,
    start: i64,
    step: i64,
) -> BoxedStrategy<Column> {
    column(names, rows, move |row, n| {
        let second = start + step * row as i64 + step * n as i64 / 1000;
        jiff::Timestamp::from_second(second).unwrap().to_string()
    })
}

/// Times, whole or in part: a date, a time of day, or seconds since 1970.
fn times(rows: usize, start: i64, step: i64) -> BoxedStrategy<Column> {
    const NAMES: &[&str] = &["time", "start", "end", "created_at", "finished_at", "date"];
    let part = |names, from: usize, to: usize| {
        instants(names, rows, start, step)
            .prop_map(move |(name, cells)| {
                let part = |cell: String| cell.get(from..to).unwrap_or("").to_owned();
                (name, cells.into_iter().map(part).collect())
            })
            .boxed()
    };
    prop_oneof![
        2 => instants(NAMES, rows, start, step),
        1 => part(NAMES, 0, 10),
        1 => part(&["start", "end", "time"], 11, 16),
        1 => column(&["ts", "time"], rows, move |row, _| (start + step * row as i64).to_string()),
    ]
    .boxed()
}

fn quantities(rows: usize, scale: f64) -> BoxedStrategy<Column> {
    const NUMBERS: &[&str] = &[
        "count", "value", "cpu", "users", "x", "id", "ts_ms", "depth",
    ];
    const LENGTHS: &[&str] = &["took", "duration", "elapsed_ms", "latency"];
    prop_oneof![
        column(NUMBERS, rows, |row, _| row.to_string()),
        column(NUMBERS, rows, |_, n| (n % 5).to_string()),
        column(NUMBERS, rows, move |_, n| (n as f64 * scale).to_string()),
        column(NUMBERS, rows, move |_, n| ((n as f64 - 500.0) * scale)
            .to_string()),
        column(NUMBERS, rows, |_, n| format!("{}%", n as f64 / 10.0)),
        column(&["size", "value"], rows, |_, n| format!("{n}MB")),
        column(LENGTHS, rows, |_, n| format!("{}m {}s", n / 60, n % 60)),
        column(LENGTHS, rows, |_, n| format!("{n}ms")),
    ]
    .boxed()
}

fn names(rows: usize, different: usize) -> BoxedStrategy<Column> {
    const NAMES: &[&str] = &["name", "service", "stack", "parent", "job", "id", "région"];
    const STATES: &[&str] = &["status", "state", "result", "conclusion"];
    const RESULTS: [&str; 7] = [
        "passed",
        "failed",
        "succeeded",
        "cancelled",
        "skipped",
        "running",
        "ok",
    ];
    const SWITCHES: [&str; 6] = ["on", "off", "unavailable", "unknown", "error", "warning"];
    const ODD: [&str; 9] = [
        "日本語",
        "עברית",
        "👩‍👩‍👧",
        "a\u{301}",
        "-",
        "N/A",
        "null",
        "true",
        "0",
    ];
    let long = "a-very-long-name-that-goes-on-and-on-and-on";
    prop_oneof![
        column(STATES, rows, |_, n| RESULTS[n % RESULTS.len()].to_owned()),
        column(STATES, rows, |_, n| SWITCHES[n % SWITCHES.len()].to_owned()),
        column(NAMES, rows, |row, _| format!("shard-{row}")),
        column(NAMES, rows, move |_, n| format!("name-{}", n % different)),
        column(NAMES, rows, move |_, n| format!("{long}-{}", n % different)),
        column(NAMES, rows, |_, n| format!("main;{};{}", n % 2, n % 3)),
        column(NAMES, rows, |_, n| ODD[n % ODD.len()].to_owned()),
    ]
    .boxed()
}

/// A table of one to five columns, as CSV: any at all, or those of a trace.
fn table() -> impl Strategy<Value = String> {
    let scales = select(&[1.0, 1000.0, 1e-7, 1e9, 1e15, 1e60, 1e300][..]);
    let steps = select(&[0i64, 1, 60, 3600, 86_400, 2_592_000, 31_536_000][..]);
    let rows = select(&[1usize, 2, 3, 5, 12, 40][..]);
    (rows, scales, steps, 0..40_000_000i64, 1..12usize)
        .prop_flat_map(|(rows, scale, step, after, different)| {
            let start = 1_767_225_600 + after;
            let kinds = prop_oneof![
                times(rows, start, step),
                quantities(rows, scale),
                names(rows, different),
            ]
            .boxed();
            let trace = (
                instants(&["start", "started_at"], rows, start, step),
                column(&["duration"], rows, |_, n| format!("{n}s")),
                column(&["id"], rows, |row, _| row.to_string()),
                // Some of a later span, or of no span at all.
                column(&["parent_id"], rows, move |_, n| {
                    (n % (rows + 1)).to_string()
                }),
                column(&["stack"], rows, |_, n| format!("main;{};{}", n % 2, n % 3)),
                any::<bool>(),
                prop::collection::vec(kinds.clone(), 0..=2),
            );
            let trace = trace.prop_map(|(start, duration, id, parent, stack, by_id, others)| {
                let nesting = if by_id { vec![id, parent] } else { vec![stack] };
                [vec![start, duration], nesting, others].concat()
            });
            prop_oneof![3 => prop::collection::vec(kinds, 1..=5), 1 => trace]
        })
        .prop_map(|columns| {
            let head: Vec<String> = (columns.iter().enumerate())
                .map(
                    |(i, (name, _))| match columns[..i].iter().any(|c| c.0 == *name) {
                        true => format!("{name}_{i}"),
                        false => name.clone(),
                    },
                )
                .collect();
            let row = |r: usize| -> Vec<&str> { columns.iter().map(|c| c.1[r].as_str()).collect() };
            let rows = (0..columns[0].1.len()).map(|r| row(r).join(",") + "\n");
            head.join(",") + "\n" + &rows.collect::<String>()
        })
}

#[test]
fn random_tables_keep_the_rules_and_redraw_the_same() {
    let mut config = Config {
        failure_persistence: None,
        ..Config::default()
    };
    if std::env::var_os("PROPTEST_CASES").is_none() {
        config.cases = TABLES;
        config.rng_seed = RngSeed::Fixed(1);
    }
    let sizes = (
        select(&[240, 400, 800, 1600][..]),
        select(&[Height::Auto, Height::AtMost(200), Height::Fill(300)][..]),
        select(&[Theme::Light, Theme::Dark, Theme::Terminal(SOLARIZED)][..]),
    );
    let charts = [
        Request::Linechart(Default::default()),
        Request::Timeline(Default::default()),
        Request::Flamechart(Default::default()),
        Request::Barchart(Default::default()),
        Request::Columnchart(Default::default()),
    ];
    let drawn = RefCell::new(BTreeMap::new());
    let result = TestRunner::new(config).run(&(table(), sizes), |(csv, (width, height, theme))| {
        let style = Style {
            theme,
            width,
            height,
        };
        for request in &charts {
            let table = input::read(csv.as_bytes()).unwrap();
            // Most charts need a column that not every table has.
            let Ok(plan) = charts::plan(table, request, Options::default()) else {
                continue;
            };
            let scene = plan.scene(&style);
            let saved = serde_json::to_string(&plan).unwrap();
            let again: Plan = serde_json::from_str(&saved).unwrap();
            prop_assert_eq!(&again.scene(&style), &scene, "{}", request.chart());
            *drawn.borrow_mut().entry(request.chart()).or_insert(0) += 1;
        }
        Ok(())
    });
    if let Err(e) = result {
        panic!("{e}");
    }
    let drawn = drawn.into_inner();
    assert!(
        drawn.len() == charts.len() && drawn.values().all(|&n| n >= TABLES / 20),
        "too few tables can be drawn to check much: {drawn:?}"
    );
}
