//! Draws random tables as each kind of chart, half of them with options. The
//! options come from the program, so new options are tested too. Development
//! builds check each chart as they draw it, so this checks only the rest: a
//! saved plan draws the same chart, no chart is slow, and enough tables and
//! options are drawn.
//!
//! By default, the tables are the same on every run, so a failure comes from
//! the change being tested. To hunt for bugs in a change, set how many to draw,
//! which also makes them new ones. 100,000 takes about a minute for a kind of
//! chart:
//!
//! ```sh
//! PROPTEST_CASES=100000 nix develop -c cargo test --test random_tables barchart
//! ```
//!
//! If a table fails, proptest prints a small one that fails too. Make that a
//! test of its own.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::time::Duration;

use clap::{FromArgMatches, Subcommand};
use jiff::ToSpan;
use proptest::prelude::*;
use proptest::sample::{Index, select};
use proptest::test_runner::{Config, RngSeed, TestRunner};
use render_press::charts::{self, Command, Common, Plan};
use render_press::draw::{Height, Style, TerminalColors, Theme};
use render_press::input;
use render_press::plan::Options;
use rustix::time::{ClockId, clock_gettime};

const TABLES: u32 = 4000;

/// About ten times what the slowest of these charts takes.
const SLOW: Duration = Duration::from_secs(2);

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

/// Starts and ends under a second apart, counted from `start`: as durations,
/// or as times, some of them the dates that programs write for none.
fn close(rows: usize, start: i64) -> BoxedStrategy<Column> {
    const OFFSETS: &[&str] = &["start_ms", "end_ms", "ts_ms", "start_us", "end_us"];
    const TIMES: &[&str] = &["start", "end", "started_at", "finished_at"];
    const NONE: [&str; 3] = ["0001-01-01T00:00:00Z", "9999-12-31", "infinity"];
    let time = move |row, n| {
        let ms = start * 1000 + (row * 100 + n) as i64;
        jiff::Timestamp::from_millisecond(ms).unwrap().to_string()
    };
    prop_oneof![
        2 => column(OFFSETS, rows, |row, n| (row * 100 + n).to_string()),
        1 => column(OFFSETS, rows, move |row, n| (start + (row * 100 + n) as i64).to_string()),
        1 => column(TIMES, rows, time),
        1 => column(TIMES, rows, move |row, n| match NONE.get(n % 6) {
            Some(none) => (*none).to_owned(),
            None => time(row, n),
        }),
    ]
    .boxed()
}

/// Times, whole or in part: a date, a time of day, a clock from the start of a
/// recording, or seconds since 1970.
fn times(rows: usize, start: i64, step: i64) -> BoxedStrategy<Column> {
    const NAMES: &[&str] = &["time", "start", "end", "created_at", "finished_at", "date"];
    let midnight = start - start % 86_400;
    let part = |names, start, from: usize, to: usize| {
        instants(names, rows, start, step)
            .prop_map(move |(name, cells)| {
                let part = |cell: String| cell.get(from..to).unwrap_or("").to_owned();
                (name, cells.into_iter().map(part).collect())
            })
            .boxed()
    };
    prop_oneof![
        2 => instants(NAMES, rows, start, step),
        1 => part(NAMES, start, 0, 10),
        1 => part(&["start", "end", "time"], start, 11, 16),
        1 => part(&["start", "end", "time"], midnight, 11, 19),
        1 => column(&["ts", "time"], rows, move |row, _| (start + step * row as i64).to_string()),
        1 => months(rows, start),
    ]
    .boxed()
}

/// Dates months or years apart, on one day of the month or its last, or with
/// no day.
fn months(rows: usize, start: i64) -> BoxedStrategy<Column> {
    let first = jiff::civil::date(2026, 1, 1) + (start % 24).months();
    let days = select(&[Some(1), Some(15), Some(31), None][..]);
    (select(&[1, 3, 12][..]), days)
        .prop_flat_map(move |(every, day)| {
            column(&["month", "date"], rows, move |row, _| {
                let month = first + (every * row as i64).months();
                let Some(day) = day else {
                    return month.strftime("%Y-%m").to_string();
                };
                let day = day.min(month.days_in_month());
                (month + i64::from(day - 1).days()).to_string()
            })
        })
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

/// A path of one to three names, so that some rows are the parents of others.
fn path(n: usize) -> String {
    let path = ["main", &(n % 2).to_string(), &(n % 3).to_string()].join(";");
    path[..[4, 6, 8][n / 6 % 3]].to_owned()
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
        column(NAMES, rows, |_, n| path(n)),
        column(NAMES, rows, |_, n| ODD[n % ODD.len()].to_owned()),
    ]
    .boxed()
}

/// A table of one to five columns, as CSV: any at all, or those of a trace.
fn table() -> impl Strategy<Value = String> {
    let scales = select(&[1.0, 1000.0, 1e-7, 1e9, 1e15, 1e60, 1e300][..]);
    let steps = select(&[0i64, 1, 60, 3600, 86_400, 2_592_000, 31_536_000][..]);
    let rows = select(&[1usize, 2, 3, 5, 12, 40, 1000][..]);
    (rows, scales, steps, 0..40_000_000i64, 1..12usize)
        .prop_flat_map(|(rows, scale, step, after, different)| {
            let start = 1_767_225_600 + after;
            let kinds = prop_oneof![
                times(rows, start, step),
                close(rows, start),
                quantities(rows, scale),
                names(rows, different),
            ]
            .boxed();
            let trace = (
                prop_oneof![
                    instants(&["start", "started_at"], rows, start, step),
                    close(rows, after),
                ],
                prop_oneof![
                    column(&["duration"], rows, |_, n| format!("{n}s")),
                    instants(&["end", "finished_at"], rows, start + step, step),
                ],
                column(&["id"], rows, |row, _| row.to_string()),
                // Some of a later span, or of no span at all.
                column(&["parent_id"], rows, move |_, n| {
                    (n % (rows + 1)).to_string()
                }),
                column(&["stack"], rows, |_, n| path(n)),
                any::<bool>(),
                prop::collection::vec(kinds.clone(), 0..=2),
            );
            let trace = trace.prop_map(|(start, end, id, parent, stack, by_id, others)| {
                let nesting = if by_id { vec![id, parent] } else { vec![stack] };
                [vec![start, end], nesting, others].concat()
            });
            prop_oneof![2 => prop::collection::vec(kinds, 1..=5), 1 => trace]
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

/// The options only `chart` takes.
fn options_of(chart: &str) -> Vec<clap::Arg> {
    let shared = <Common as clap::Args>::augment_args(clap::Command::new(""));
    let render = Command::augment_subcommands(clap::Command::new("render"));
    let chart = render.find_subcommand(chart).unwrap();
    let own = |arg: &&clap::Arg| shared.get_arguments().all(|a| a.get_id() != arg.get_id());
    chart.get_arguments().filter(own).cloned().collect()
}

/// A table, with options half the time. An option that takes a column can get
/// any of the table's, so `render` refuses many.
fn table_and_options(chart: &str) -> impl Strategy<Value = (String, Vec<String>)> {
    const NUMBERS: [&str; 7] = ["0", "-5", "1000", "1e-9", "20ms", "50%", "300MB"];
    const TITLES: [&str; 2] = [
        "",
        "A title that's far too long for a narrow chart, so some of it is left out",
    ];
    let all = options_of(chart);
    let some = prop::collection::vec(any::<(Index, Index)>(), 1..=3);
    let options = prop_oneof![Just(Vec::new()), some];
    (table(), options).prop_map(move |(csv, options)| {
        let columns: Vec<&str> = csv.lines().next().unwrap().split(',').collect();
        let typed = |(option, value): &(Index, Index)| {
            let option = option.get(&all);
            let name = option.get_long().unwrap();
            if !option.get_action().takes_values() {
                return format!("--{name}");
            }
            let listed = option.get_possible_values();
            let listed: Vec<&str> = listed.iter().map(|v| v.get_name()).collect();
            let values = match option.get_value_names().unwrap()[0].as_str() {
                _ if !listed.is_empty() => &listed[..],
                "VALUE" => &NUMBERS,
                "TEXT" => &TITLES,
                _ => &columns,
            };
            format!("--{name}={}", value.get(values))
        };
        let options = options.iter().map(typed).collect();
        (csv, options)
    })
}

/// How long this thread has run for, leaving out when other programs had its
/// core.
fn cpu_time() -> Duration {
    let time = clock_gettime(ClockId::ThreadCPUTime);
    Duration::try_from(time).unwrap()
}

/// Draws random tables as `chart`. Without `PROPTEST_CASES`, every option must
/// be used at least once, and at least `least` tables must draw. Keep `least` a
/// bit under how many draw now, so that this fails if many stop.
fn check(chart: &str, least: u32) {
    let fixed = std::env::var_os("PROPTEST_CASES").is_none();
    let mut config = Config {
        failure_persistence: None,
        max_shrink_time: 60_000,
        ..Config::default()
    };
    if fixed {
        config.cases = TABLES;
        config.rng_seed = RngSeed::Fixed(1);
    }
    let sizes = (
        select(&[240, 400, 800, 1600][..]),
        select(&[Height::Auto, Height::AtMost(200), Height::Fill(300)][..]),
        select(&[Theme::Light, Theme::Dark, Theme::Terminal(SOLARIZED)][..]),
    );
    let render = Command::augment_subcommands(clap::Command::new("render").no_binary_name(true));
    let drawn = Cell::new(0);
    let unused = options_of(chart)
        .into_iter()
        .map(|o| format!("--{}", o.get_long().unwrap()));
    let unused = RefCell::new(unused.collect::<BTreeSet<String>>());
    let draw = |((csv, options), (width, height, theme)): ((String, Vec<String>), _)| {
        let style = Style {
            theme,
            width,
            height,
        };
        // `render` refuses an option with the wrong kind of value, and most
        // charts need a column that not every table has.
        let typed = [chart]
            .into_iter()
            .chain(options.iter().map(String::as_str));
        let Ok(matches) = render.clone().try_get_matches_from(typed) else {
            return Ok(());
        };
        let (request, _) = Command::from_arg_matches(&matches).unwrap().split();
        let table = input::read(csv.as_bytes()).unwrap();
        let start = cpu_time();
        let Ok(plan) = charts::plan(table, &request, Options::default()) else {
            return Ok(());
        };
        let scene = plan.scene(&style);
        let took = cpu_time() - start;
        prop_assert!(took < SLOW, "took {took:?}");
        let saved = serde_json::to_string(&plan).unwrap();
        let again: Plan = serde_json::from_str(&saved).unwrap();
        prop_assert_eq!(again.scene(&style), scene);
        drawn.set(drawn.get() + 1);
        let used = |name: &String| options.iter().any(|o| o.split('=').next() == Some(name));
        unused.borrow_mut().retain(|name| !used(name));
        Ok(())
    };
    if let Err(e) = TestRunner::new(config).run(&(table_and_options(chart), sizes), draw) {
        panic!("{e}");
    }
    if fixed {
        let (drawn, unused) = (drawn.get(), unused.into_inner());
        assert!(drawn >= least, "only {drawn} of {TABLES} tables drew");
        assert!(unused.is_empty(), "no table drew with {unused:?}");
    }
}

#[test]
fn linechart() {
    check("linechart", 1500);
}

#[test]
fn timeline() {
    check("timeline", 1000);
}

#[test]
fn flamechart() {
    check("flamechart", 400);
}

#[test]
fn barchart() {
    check("barchart", 600);
}

#[test]
fn columnchart() {
    check("columnchart", 600);
}
