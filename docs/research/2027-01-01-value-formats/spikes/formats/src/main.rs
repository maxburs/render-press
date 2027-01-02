//! Asks each candidate the same questions: see ../../README.md.

mod columns;
mod exact;
mod stores;

use std::time::Instant;

use columns::{Column, Given};
use exact::Exact;
use stores::*;

/// A column, and what each question about it should give.
struct Case {
    name: &'static str,
    cells: Vec<String>,
    /// How far the second row is from the first.
    apart: f64,
    total: Option<&'static str>,
    /// The digits of the last row, if they aren't those written.
    digits: Option<&'static str>,
}

fn case(name: &'static str, cells: &[&str], apart: f64) -> Case {
    Case {
        name,
        cells: cells.iter().map(|c| c.to_string()).collect(),
        apart,
        total: None,
        digits: None,
    }
}

fn cases() -> Vec<Case> {
    vec![
        case("Plain decimals", &["21.5", "22", "19.25"], 0.5),
        case(
            "Integers past 2^53",
            &["9007199254740992", "9007199254740993"],
            1.0,
        ),
        case(
            "The same, in a column from 0",
            &["9007199254740992", "9007199254740993", "0"],
            1.0,
        ),
        case(
            "Unix times in ns",
            &["1797760800000000000", "1797760800000000100"],
            100.0,
        ),
        case(
            "Unsigned 64-bit IDs",
            &["18446744073709551614", "18446744073709551615"],
            1.0,
        ),
        case(
            "30-digit integers",
            &[
                "123456789012345678901234567890",
                "123456789012345678901234567891",
            ],
            1.0,
        ),
        case(
            "25-place decimals",
            &["0.1234567890123456789012345", "0.1234567890123456789012346"],
            1e-25,
        ),
        Case {
            total: Some("0.3"),
            ..case("A total: 0.1 + 0.2", &["0.1", "0.2"], 0.1)
        },
        Case {
            total: Some("10000000000000000.03"),
            ..case(
                "A total: 1e16 + 0.01 + 0.02",
                &["10000000000000000", "0.01", "0.02"],
                -9999999999999999.99,
            )
        },
        case(
            "128-bit floats near 1",
            &["1", "1.00000000000000000000000000000000019"],
            1.9e-34,
        ),
        Case {
            digits: Some("2e4000"),
            ..case(
                "128-bit floats past 1e308",
                &["1e4000", "2e4000"],
                f64::INFINITY,
            )
        },
        case(
            "256-bit integers",
            &[
                "115792089237316195423570985008687907853269984665640564039457584007913129639934",
                "115792089237316195423570985008687907853269984665640564039457584007913129639935",
            ],
            1.0,
        ),
    ]
}

/// What a candidate gets wrong, or "yes".
fn ask<S: Store>(case: &Case) -> String {
    let store = S::read(&case.cells);
    let mut wrong = Vec::new();
    if store.same(0, 1) || store.order(0, 1).is_eq() {
        wrong.push("same place".to_string());
    } else {
        let apart = store.from(1, 0);
        if apart != case.apart {
            wrong.push(format!("{apart:e} apart"));
        }
    }
    if let Some(total) = case.total {
        let got = store.total();
        if got != total {
            wrong.push(format!("total {got}"));
        }
    }
    let last = case.cells.len() - 1;
    if store.digits(last) != case.digits.unwrap_or(&case.cells[last]) {
        wrong.push("digits".into());
    }
    if wrong.is_empty() {
        "yes".into()
    } else {
        wrong.join(", ")
    }
}

/// Runs something for every candidate.
macro_rules! each {
    ($f:ident($($arg:expr),*)) => {{
        #[allow(unused_mut)]
        let mut all = vec![
            (Floats::NAME, $f::<Floats>($($arg),*)),
            (FloatsAndCells::NAME, $f::<FloatsAndCells>($($arg),*)),
            (Offsets::NAME, $f::<Offsets>($($arg),*)),
            (Typed::NAME, $f::<Typed>($($arg),*)),
            (Exacts::NAME, $f::<Exacts>($($arg),*)),
            (Column::<true>::NAME, $f::<Column<true>>($($arg),*)),
            (Column::<false>::NAME, $f::<Column<false>>($($arg),*)),
        ];
        #[cfg(feature = "fastnum")]
        all.push((Decimals::NAME, $f::<Decimals>($($arg),*)));
        #[cfg(feature = "arrow")]
        all.push((Arrow::NAME, $f::<Arrow>($($arg),*)));
        all
    }};
}

/// The fastest of five runs, in milliseconds.
fn best(f: &mut dyn FnMut()) -> f64 {
    let runs = (0..5).map(|_| {
        let start = Instant::now();
        f();
        start.elapsed().as_secs_f64() * 1e3
    });
    runs.fold(f64::INFINITY, f64::min)
}

/// Milliseconds to read a column, and to do with it what a chart does, and
/// the megabytes its values take.
fn time<S: Store>(cells: &[String]) -> String {
    let read = best(&mut || drop(std::hint::black_box(S::read(cells))));
    use_of(read, &S::read(cells), cells.len())
}

fn use_of<S: Store>(read: f64, store: &S, rows: usize) -> String {
    let sort = best(&mut || {
        let mut rows: Vec<usize> = (0..rows).collect();
        rows.sort_by(|&a, &b| store.order(a, b));
        std::hint::black_box(rows);
    });
    let distinct = best(&mut || {
        std::hint::black_box(store.distinct());
    });
    let total = best(&mut || drop(std::hint::black_box(store.total())));
    let floats = best(&mut || drop(std::hint::black_box(store.floats())));
    format!(
        "{read:.0} | {sort:.0} | {distinct:.0} | {total:.1} | {floats:.1} | {:.0}",
        store.heap() as f64 / 1e6
    )
}

/// The same for columns that come with a type, as from Parquet.
fn typed(rows: usize) {
    let mut state = 1u64;
    let mut next = || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        state >> 33
    };
    let columns = [
        (
            "Times in ns, in order",
            Given::Times(
                (0..rows as i64)
                    .map(|i| 1797760800000000000 + i * 1_000_000 + next() as i64 % 1000)
                    .collect(),
            ),
        ),
        (
            "64-bit floats",
            Given::Floats((0..rows).map(|_| next() as f64 / 7e9).collect()),
        ),
        (
            "128-bit decimals with 3 places",
            Given::Decimals(
                (0..rows).map(|_| i128::from(next() % 100_000)).collect(),
                -3,
            ),
        ),
    ];
    for (name, given) in columns {
        println!("\n{name}, {rows} rows\n");
        println!("| Format | Take (ms) | Sort | Distinct | Total | To floats | Values (MB) |");
        println!("|---|---|---|---|---|---|---|");
        let take = best(&mut || drop(std::hint::black_box(given.exacts())));
        let row = use_of(take, &Exacts(given.exacts()), rows);
        println!("| {} | {row} |", Exacts::NAME);
        let take = best(&mut || drop(std::hint::black_box(given.values())));
        let row = use_of(take, &Column::<true>(given.values()), rows);
        println!("| {} | {row} |", Column::<true>::NAME);
        let row = use_of(take, &Column::<false>(given.values()), rows);
        println!("| {} | {row} |", Column::<false>::NAME);
    }
}

fn speed(rows: usize) {
    // A fixed sequence of varied numbers, rather than a crate for them.
    let mut state = 1u64;
    let mut next = || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        state >> 33
    };
    let columns = [
        (
            "Unix times in ns, in order",
            (0..rows as u64)
                .map(|i| (1797760800000000000 + i * 1_000_000 + next() % 1000).to_string())
                .collect::<Vec<_>>(),
        ),
        (
            "Decimals such as 21.537",
            (0..rows)
                .map(|_| format!("{:.3}", next() as f64 % 1e5 / 1e3))
                .collect(),
        ),
        (
            "Floats of 17 digits",
            (0..rows)
                .map(|_| format!("{}", next() as f64 / 7e9))
                .collect(),
        ),
    ];
    for (name, cells) in columns {
        println!("\n{name}, {rows} rows\n");
        println!("| Format | Read (ms) | Sort | Distinct | Total | To floats | Values (MB) |");
        println!("|---|---|---|---|---|---|---|");
        for (format, row) in each!(time(&cells)) {
            println!("| {format} | {row} |");
        }
    }
}

/// The quantities RFC's own conversions, which every candidate but `Exacts`
/// would do in floats or not at all.
fn quantities() {
    let read = |s: &str| Exact::parse(s).unwrap();
    let celsius = |f: &str| read(f).minus(read("32")).scaled(5, 9).unwrap();
    println!(
        "\n48.2 °F: {} °C in floats, {} exactly",
        (48.2 - 32.0) * 5.0 / 9.0,
        celsius("48.2").text()
    );
    println!(
        "1500 ms and 1.5 s: same is {}",
        read("1500").scaled(1_000_000, 1) == read("1.5").scaled(1_000_000_000, 1)
    );
    println!(
        "1.001 GB: {} B in floats, {} B exactly",
        1.001 * 1e9,
        read("1.001").scaled(1_000_000_000, 1).unwrap().text()
    );
    println!(
        "0.1 as an f32: {} in floats, {} exactly",
        f64::from(0.1f32),
        Exact::from_f32(0.1).unwrap().text()
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "speed") {
        speed(args.get(1).map_or(1_000_000, |n| n.parse().unwrap()));
        return;
    }
    if args.first().is_some_and(|a| a == "typed") {
        typed(args.get(1).map_or(1_000_000, |n| n.parse().unwrap()));
        return;
    }
    let cases = cases();
    let columns: Vec<_> = cases.iter().map(|c| each!(ask(c))).collect();
    let names: Vec<&str> = columns[0].iter().map(|(name, _)| *name).collect();
    println!("| Case | {} |", names.join(" | "));
    println!("|---{}|", "|---".repeat(names.len()));
    for (case, answers) in cases.iter().zip(columns) {
        let answers: Vec<String> = answers.into_iter().map(|(_, a)| a).collect();
        println!("| {} | {} |", case.name, answers.join(" | "));
    }
    quantities();
}
