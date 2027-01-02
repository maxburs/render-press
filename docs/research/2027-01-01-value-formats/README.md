# Research: how to hold a column's values

`render` keeps every number as a 64-bit float, which holds 15 to 17 digits.
Which values does that draw wrongly, and what could hold them instead? This
compares seven formats in a small program, then tries the best of them in
`render` itself, as a throwaway patch. It also tries giving each column its own
type without the charts knowing, and measures a smaller type for the cells that
values are read from. It was done for the
[Exact numbers RFC](../../rfc/2027-01-01-value-formats/README.md), on
2027-01-01.

## Summary

- **Floats draw some numbers in the wrong place.** Three times 200 to 800 ns
  apart are drawn as one, 64-bit integers past 2⁵³ are drawn at their
  neighbors' places, and JSON numbers of more than 17 digits are rounded as
  they're read.
- **We haven't seen it in a real table.** The cases here are made up. In our
  [research on traces](../2026-12-28-starts-and-ends-in-traces/README.md#8-lengths-of-spans),
  times under a microsecond came only as offsets, which floats hold.
- **An exact decimal for each value handles everything but 256-bit
  integers:** up to 38 digits, times a power of ten. It covers 64-bit
  integers, 128-bit decimals, 64-bit floats and 128-bit floats, so `render`
  needn't keep which of them a value came as.
- **It fits the real code.** The patch draws every case in the
  [table below](#what-goes-wrong-today) correctly, and leaves every picture in
  the tests as it is. It adds 939 lines and removes 171, in 25 files, and
  [some cases are left](#in-the-real-code).
- **A type for each column can be hidden from the charts.** With types given,
  as in Parquet, it takes a third of the memory and skips converting. From CSV
  and JSON, it saves memory but [not time](#a-hidden-type-for-each-column).
- **Small charts take as long as before.** With the patch, a million rows of
  four columns take 19% longer from CSV and 29% longer from JSON.
- **Exact values aren't enough on their own.** Drawing still needs floats, so
  an axis far from 0 has to count from an origin near its values, as
  [Perfetto](#other-tools) does.
- **The format of the values has little to do with memory.** They're about
  48 MB of the 595 MB that a million rows take. The cells they're read from
  take about 350 MB. A [cell type of our own](#smaller-cells) takes 137 MB, and
  reads JSON in half the time.

## What goes wrong today

On main at 5becfba. Each command was run on the rows shown.

| Input | Today | With the patch |
|---|---|---|
| A line chart of ISO times 100, 300 and 900 ns after 10:00 | One place for all three, with the warning "3 rows have the same time as another in their line, such as 2026-12-20 02:00, and are drawn as dots: combine them" | Three places |
| The same as Unix times in ns, `1797760800000000100` and so on | The same | Three places |
| `timeline --type start_ns=unix-ns,end_ns=unix-ns` of a 1 µs request with steps of 200, 500 and 300 ns | [Two full-width bars](pictures/ns-before.png), without the steps, as times are kept in whole microseconds | [The steps](pictures/ns-after.png) |
| `--x t`, a plain number column of 1797760800000000001, …002 and …003 | [One place](pictures/nst-before.png), "such as 1.7977608e18" | [Three places](pictures/nst-after.png), labeled in full |
| 9007199254740992 to …995, with `--y-min` and `--y-max` close to them | [The first two are equal, and the last is at …996](pictures/big53-before.png) | [A straight line](pictures/big53-after.png) |
| JSON integers of 30 digits, or decimals with 20 places, that differ in the last | One place for all | A place each |

Neither draws labels on the timeline's axis, as `render` has no ticks below a
second yet. "Offsets and ticks", in the [backlog](../../backlog.md), adds them
down to 1 ms, and the RFC proposes labels for shorter times.

## The seven formats

Each reads the same text and answers the same questions: are two rows in the
same place, how far apart are they, what's the total, and what are the digits?
The code is in [spikes/formats](spikes/formats/).

| Case | Floats, as today | Floats, and the cells | Floats from the lowest | A type per column | Our exact decimal | fastnum's `D128` | Arrow |
|---|---|---|---|---|---|---|---|
| Plain decimals | Yes | Yes | Yes | Yes | Yes | Yes | Yes |
| Integers past 2⁵³, Unix times in ns, unsigned 64-bit IDs, 30-digit integers, 25-place decimals | **No** | Yes | Yes | Yes | Yes | Yes | Yes |
| Totals: 0.1 + 0.2, and 10¹⁶ + 0.01 + 0.02 | **No** | Yes | **No** | Yes | Yes | Yes | Yes |
| 128-bit floats near 1 | **No** | Yes | Yes | Yes | Yes | Yes | Yes |
| 128-bit floats past 10³⁰⁸ | **No** | Yes | Wrong digits | **No** | Yes | Yes | **No** |
| 256-bit integers, of 78 digits | **No** | Same place | **No** | **No** | Rounded to 38 digits | Rounded | **No** |

- **Floats, and the cells:** floats to draw with, going back to the cell it
  was read from to compare or add. It works by making an exact decimal each
  time, so every use has to remember to, and has to read the cell again with
  its column's unit and `--type`.
- **Floats from the lowest:** each value as a float counted from the column's
  lowest. It adds up in floats, so totals are still off.
- **A type per column:** `i64`, a 128-bit decimal with one scale, or floats,
  whichever is the narrowest that fits. Each use needs a branch for each type.
- **Our exact decimal:** an `i128` of up to 38 digits and a power of ten,
  reduced so that equal numbers have equal bits. It rounds longer numbers to
  38 digits.
- **[fastnum](https://docs.rs/fastnum/0.7.5/fastnum/)'s `D128`:** the same
  idea from a crate. It refuses longer numbers, so the spike rounds them to
  a float. Its floats matched Rust's parser on all 3 million numbers tried.
- **Arrow:** `Int64`, `UInt64`, `Decimal128`, `Decimal256` or `Float64`
  arrays. The last two rows fail because the spike reads those columns as
  `Float64`: Arrow has no 128-bit float, and `Decimal256` holds 76 digits.

Quantities come out exact too: 48.2 °F is 9 °C, not 9.000000000000002; 1.001 GB
is 1,001,000,000 B, not 1,000,999,999.9999999; and an `f32` of 0.1 is 0.1, not
0.10000000149011612.

### Speed and size

In ms, for a million values. "Floats" is every value converted, to draw.

| Unix times in ns, in order | Read | Sort | Distinct | Total | Floats | MB |
|---|---:|---:|---:|---:|---:|---:|
| Floats, as today | 12 | 1 | 52 | 1.6 | 0.3 | 16 |
| Floats, and the cells | 34 | 79 | 114 | 46.8 | 0.3 | 16 |
| Floats from the lowest | 48 | 1 | 51 | 1.8 | 0.5 | 16 |
| A type per column | 24 | 2 | 56 | 0.6 | 0.5 | 17 |
| Our exact decimal | 36 | 5 | 94 | 14.1 | 110.4 | 24 |
| fastnum's `D128` | 18 | 13 | 113 | 10.1 | 5.3 | 32 |
| Arrow | 28 | 2 | 46 | 0.3 | 2.1 | 8 |

| Decimals such as 21.537 | Read | Sort | Distinct | Total | Floats | MB |
|---|---:|---:|---:|---:|---:|---:|
| Floats, as today | 8 | 38 | 17 | 1.6 | 0.3 | 16 |
| Floats, and the cells | 29 | 355 | 37 | 16.5 | 0.3 | 16 |
| Floats from the lowest | 141 | 40 | 17 | 1.8 | 0.5 | 16 |
| A type per column | 51 | 80 | 26 | 0.7 | 7.3 | 34 |
| Our exact decimal | 12 | 210 | 30 | 11.5 | 5.8 | 24 |
| fastnum's `D128` | 10 | 411 | 90 | 10.3 | 2.6 | 32 |
| Arrow | 56 | 64 | 17 | 0.7 | 8.9 | 16 |

- **Our decimal converts slowly past 2⁵³,** as it writes the number out for
  Rust to parse. Subtracting an axis's origin first avoids most of that.
- **A spike's size:** it is 572 KB without either crate, 646 KB with
  fastnum and 670 KB with Arrow. Arrow brings about 30 crates, including
  chrono; fastnum brings one, bnum.

## In the real code

[spikes/exact.patch](spikes/exact.patch) applies to 5becfba. It was made in
three steps:

1. **Values are kept as exact decimals,** and compared, sorted, counted and
   added as them. Every picture in the tests stays the same.
2. **An axis far from 0 counts from an origin.** If its numbers are about a
   billion times its length or more, the origin is its lowest value rounded
   down to a power of ten no smaller than its length, so that ticks stay
   round; for times, it's a whole second. Each value has the origin subtracted
   exactly, and only then becomes a float. Any other axis counts from 0 as
   before, so its plan doesn't change either.
3. **JSON numbers keep their digits.** The reader takes each field's raw text,
   with serde_json's
   [`RawValue`](https://docs.rs/serde_json/latest/serde_json/value/struct.RawValue.html),
   and keeps a number as text if a float would round it, as CSV's are.

**Tests:** 402 pass and three fail. Two read a plan's points without adding
its origin. The third is a flame chart exactly one second long, at the
threshold in step 2, which gains an origin. A slightly higher
threshold would leave it as it was.

**Not covered,** or wrong in the patch:

- **Order is still decided in floats in some places.** In a timeline over 10 s
  with states that start 1 and 2 ns after a second, only one is drawn, as on
  main: the one later in the table, even if it's the earlier state.
- **The origin comes from every row,** so `0` in a row with no measure stops the
  axis from having one.
- **The plan saves floats and an origin,** so a point's digits are lost if its
  axis counts from 0.
- `--y-min` and `--y-max` are still floats, so `--y-max 9007199254740995` rounds.
  Bar charts' value axes, log scales, and y axes of percents and durations don't
  count from an origin.
- A JSON number kept as text is no longer a number with `--no-detect-types`.
- A number past 10³⁰⁸ is still text, as today.

The first three and the fifth came from a review by another model, which also
found a crash. An `i128` holds some numbers of 39 digits, and a total that long
couldn't be compared. It's now rounded to 38, in the patch and the spike, with a
test. The times below were taken before the fix.

| Whole program | main | Patch |
|---|---:|---:|
| `daily-users.csv`, 355 rows, to a PNG | 27.5 ms | 27.7 ms |
| CSV, 100,000 rows of 2 columns, to a PNG | 323 ms | 356 ms |
| CSV, 1,000,000 rows of 4 columns, `--explain` | 1.15 s, 595 MB | 1.37 s, 627 MB |
| JSON, 1,000,000 rows of 4 columns, `--explain` | 1.20 s, 1,580 MB | 1.55 s, 1,613 MB |
| Size of `render` | 6.21 MB | 6.27 MB |

The first two are means of 200 and 30 runs, and the next two medians of 9,
alternating between the programs.

**serde_json's `arbitrary_precision` doesn't work here.** It keeps every digit,
but with it on, main fails 21 tests: a saved plan can't be read back, with
"invalid type: map, expected f64", because of how it meets serde's tagged
enums. `raw_value` changes nothing else.

**Found later,** by three reviewers on different models, and confirmed by
running them:

- **A column chart of four times 1 ns apart crashes.** They're compared exactly,
  but spaced in whole microseconds, so the step between them is 0. On main
  they're one time, and it asks for them to be added up.
- **A line of 13 times 1.25 µs apart is said to have 3 gaps,** on main too, for
  the same reason. Main also breaks the line at them.
- **Long sums can be off in the last two digits.** Each number is rounded before
  it's added, so 9 × 10³⁷ + 5, twice, ends in 20, not 10.
- **`10e2147483647` is drawn as 0,** as its exponent overflows. The spike now
  refuses it; the patch doesn't.

## A hidden type for each column

In the [seven formats](#the-seven-formats), a type per column was fast, but every
use had to handle every type. This hides the type in the column instead: callers
ask for a row's value, and get an exact decimal. Whole-column work, such as
sorting, uses the type directly. It was added after the rest, in
[columns.rs](spikes/formats/src/columns.rs), with three types: whole numbers of
64 or 128 bits times one power of ten, and `f64`. Anything else is stored as
exact decimals. It passes the same cases as they do, and gives the same answers
for random values, typed floats among them. Those needed care: −0 and 0 have
different bits, but are one value.

In ms, for a million values with no gaps. "Take in" is from an array that
already has the type, or from text.

| | Take in | Sort | Distinct | Total | MB |
|---|---:|---:|---:|---:|---:|
| **Unix times in ns, as `i64`** | | | | | |
| Exact decimals | 2 | 5 | 99 | 13.7 | 24 |
| Hidden type | 0 | 2 | 62 | 0.3 | 8 |
| Exact decimals, from text | 36 | 5 | 98 | 13.8 | 24 |
| Hidden type, from text | 45 | 2 | 63 | 0.3 | 8 |
| **Decimals of 3 places, as 128-bit decimals** | | | | | |
| Exact decimals | 2 | 221 | 34 | 11.7 | 24 |
| Hidden type | 0 | 68 | 27 | 11.4 | 16 |
| Exact decimals, from text | 12 | 210 | 30 | 11.6 | 24 |
| Hidden type, from text | 20 | 48 | 18 | 0.3 | 8 |
| **Floats, as `f64`** | | | | | |
| Exact decimals | 207 | 389 | 100 | 12.1 | 24 |
| Hidden type | 1 | 56 | 53 | 217.6 | 8 |
| Exact decimals, from text | 32 | 385 | 97 | 12.1 | 24 |
| Hidden type, from text | 43 | 74 | 67 | 94.3 | 17 |

Medians of 5 runs.

- **Typed floats gain the most.** Making an exact decimal of each takes 207 ms,
  as it writes the float out and reads it back. Adding floats up exactly needs
  that either way.
- **From text, finding the type costs 8 to 11 ms,** and a faster sort wins that
  back only if the rows aren't in order.
- **Asking for one value at a time can be very slow.** Sorting the `f64`s that
  way took 8.8 s, so sorting has to be the column's own work.

[spikes/columns.patch](spikes/columns.patch) does it in `render`, on top of
exact.patch, with two types: `i64` times a power of ten, and exact decimals. The
type is 102 lines in a file of its own. The other changes, about 75 lines in 10
files, are to ask the column for values instead of indexing a list, and would be
the same for any number of types. The same 402 tests pass.

| A million rows of 4 columns, to an SVG | main | Exact decimals | Hidden type |
|---|---:|---:|---:|
| CSV | 1.24 s, 595 MB | 1.44 s, 627 MB | 1.49 s, 580 MB |
| JSON | 1.29 s, 1,616 MB | 1.68 s, 1,648 MB | 1.78 s, 1,601 MB |

Medians of 15 runs, in CPU time, alternating between the programs. So a hidden
type takes 3% longer than exact decimals from CSV and 6% longer from JSON, and
saves 48 MB. The patch uses the type only to store and read values. Sorting and
adding up still ask for one value at a time.

## Smaller cells

For a million rows of four columns, main's values take 48 MB, but the cells
they're read from take about 350 MB. Each is a serde_json `Value` of 72 bytes,
plus its text, and is kept for labels and lists. Reading JSON also makes a map
of every record before it makes the columns.

[spikes/cells](spikes/cells/) reads the same files into a type with null, a bool,
a number's text, text, or a nested value, which takes 24 bytes plus the text. It
reads JSON fields straight into their columns.

| Reading alone | Time | Cells | Peak, without the input |
|---|---:|---:|---:|
| CSV, main | 293 ms | 352 MB | 370 MB |
| CSV, smaller cells | 208 ms | 137 MB | 166 MB |
| JSON, main | 771 ms | 315 MB | 1,211 MB |
| JSON, smaller cells | 393 ms | 135 MB | 164 MB |

Medians of 3 runs. It wasn't tried in `render` itself. It doesn't count lines, as
main does for CSV, which takes 8 MB, and keeps JSON numbers as text, so they're
still to be parsed.

## Other tools

| Tool | What it holds | What it draws with |
|---|---|---|
| [Perfetto](https://github.com/google/perfetto/blob/main/ui/src/base/time_scale.ts) | Nanoseconds as `bigint` | Subtracts the start of the view first, then converts to a float |
| [Grafana](https://github.com/grafana/grafana/blob/main/packages/grafana-data/src/types/dataFrame.ts) | Milliseconds as floats, with an optional `nanos` beside each | Not checked whether panels use `nanos` |
| [D3](https://github.com/d3/d3-scale/blob/main/src/continuous.js), Vega, Observable Plot, uPlot, gnuplot, Matplotlib, ggplot2 | 64-bit floats | The same |
| ECharts | 64-bit floats; a [request for `BigInt`](https://github.com/apache/echarts/issues/19237) is open | The same |
| [Kusto](https://learn.microsoft.com/en-us/kusto/query/scalar-data-types/decimal) | 64-bit integers, 128-bit decimals, times to 100 ns | Microsoft's ADX charts library converts to JavaScript's numbers and milliseconds |
| [DuckDB](https://duckdb.org/docs/stable/sql/data_types/numeric) | Integers up to 128 bits, decimals of up to 38 digits, floats | Not a charting tool |
| [Arrow](https://github.com/apache/arrow/blob/main/format/Schema.fbs) | Integers up to 64 bits, decimals up to 256, floats of 16, 32 and 64 | Not a charting tool |

- **Few charting tools hold more than a float,** and the one that draws the
  same kind of data as our timelines and flame charts does.
- **Nanoseconds are the likeliest way to meet it.** OpenTelemetry writes every
  span's start and end as
  [Unix times in ns](https://github.com/open-telemetry/opentelemetry-proto/blob/main/opentelemetry/proto/trace/v1/trace.proto),
  which are 19 digits. In our
  [research on traces](../2026-12-28-starts-and-ends-in-traces/README.md#8-lengths-of-spans),
  the shortest span given as datetimes was 8 µs, which today's whole
  microseconds can show. Spans down to 2 ns were given as offsets.
- **128-bit floats are rare in files.** Neither Arrow nor
  [Parquet](https://github.com/apache/parquet-format/blob/master/LogicalTypes.md)
  has them. HDF5 can hold them, and NumPy's
  [`float128`](https://numpy.org/doc/stable/user/basics.types.html) is usually
  an 80-bit float. One needs 36 digits to keep every bit.

[rust_decimal](https://docs.rs/rust_decimal/latest/rust_decimal/struct.Decimal.html)
was left out: it holds 28 digits, and exponents only down to −28.

## Versions

Rust 1.99.1, serde_json 1.0.157 (1.0.158 for the cells), arrow-array 60.3.0 and
fastnum 0.7.5, on an M1 Max with macOS 27.2.1. Other programs were open while
timing, with a load average of about 7, and of 8 to 125 for the hidden types.
