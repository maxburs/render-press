# RFC: Exact numbers

**Status:** accepted, 2027-01-01. See [Outcome](#outcome).

`render` keeps every number as a 64-bit float, which holds 15 to 17 digits.
Longer ones, such as Unix times in nanoseconds, 64-bit IDs and long decimals,
are rounded as they're read, so different values can be drawn as the same one.

This RFC proposes that charts see each value as an exact decimal, and convert it
to a float only to place it. One kind of number then stands for 64-bit integers,
128-bit decimals and 128-bit floats.

**Why not give each column a type, such as `i64`?** Charts mix columns, so they
need one common type anyway, and CSV and JSON don't say what type a column is.
But charts don't see how a column stores its values, so one read from Parquet or
a database can [keep its own type](#how-a-column-stores-them) later.

**What it costs:** a million rows of four columns take 19% longer than today from
CSV, and 29% longer from JSON, not counting the [time smaller cells
save](#costs). Small charts take as long as they do now.

The decimal was chosen from
[seven formats](../../research/2027-01-01-value-formats/README.md#the-seven-formats),
and both it and hidden types were tried in `render` itself.

Accepting this RFC means:

1. **Each value is an exact decimal** of up to 38 digits, times a power of ten.
   A float becomes the shortest decimal that reads back as it. This replaces the
   first decision of the [quantities RFC](../2026-12-28-quantities/README.md),
   that values stay floats. The rest of that RFC stands, except that datetimes
   are counted in nanoseconds, not microseconds.
2. **Each column hides how it stores its values.** They're exact decimals at
   first. Types such as `i64` come with the first input that has them, and
   change only the column's own code.
3. **Everything but drawing uses the exact values:** order, equal times, which
   span holds which, totals, and [saved plans](#saved-plans).
4. **An axis far from 0 counts from an origin near its values,** so that values
   a float can't tell apart are drawn apart.
5. **Cells get a small type of our own,** instead of serde_json's. It keeps
   every digit of a JSON number, and takes less than half the memory that cells
   do today.
6. **It's built in three pull requests,** after "Offsets and ticks" and before
   "Quantities and units" in the [backlog](../../backlog.md).
7. **Reading Parquet or Arrow files stays in the [ideas](../../ideas.md).**

## What we want

| Outcome | How we'd know | In the prototype |
|---|---|---|
| **Close values are drawn apart,** however far they are from 0 | 9007199254740992 to …995 draw a straight line when zoomed in; steps of 200–500 ns in a 1 µs request are visible | Yes, except on [some axes](#pull-request-3-axes-far-from-0), and for two states that start 1 ns apart in a long timeline |
| **Digits are shown as they were given** | A JSON ID of 30 digits keeps them all, in labels and on a web page | Yes in labels. Web pages aren't built yet |
| **Totals are exact,** up to 38 digits | 0.1 + 0.2 is 0.3, and 10¹⁶ + 0.01 + 0.02 keeps its cents | Yes |
| **Typed input fits without another change,** such as Parquet's | Every `i64`, `u64`, `f32`, `f64`, 128-bit decimal and time in ns has one exact value, and a column can keep the type it came in without any chart's code changing | Yes, from text, with [hidden types](#how-a-column-stores-them) tried too. Reading typed files is a feature of its own |
| **128-bit floats keep their digits** | 1.000000000000000000000000000000001 isn't 1 | Yes, but those past 10³⁰⁸ [aren't drawn](#limits) |
| **Large tables take less memory,** the least important | A million rows take less than today's 595 MB | [The smaller cells](#cells) save about 200 MB from CSV and about 1 GB from JSON. They were tried apart from the rest |

## Why

- **Different values are drawn as one.** These three rows are 200 and 600 ns
  apart:

  ```
  time,v
  2026-12-20T10:00:00.000000100Z,1
  2026-12-20T10:00:00.000000300Z,2
  2026-12-20T10:00:00.000000900Z,3
  ```

  `render linechart` draws them at one place, with a warning that's wrong: "3
  rows have the same time as another in their line, such as 2026-12-20 02:00,
  and are drawn as dots: combine them". (02:00 is 10:00 UTC in local time.)
- **Sometimes there's no warning.** A timeline of a 1 µs request and its three
  steps draws [only two full-width bars](../../research/2027-01-01-value-formats/pictures/ns-before.png).
  A line from 9007199254740992 to …995, zoomed in with `--y-min` and `--y-max`,
  [starts flat and ends at …996](../../research/2027-01-01-value-formats/pictures/big53-before.png).
- **The wrong one can win.** If two states start 1 ns apart, a timeline draws
  only the one that's later in the table, until the next change. In a table with
  the newest first, that's the older state, and it can cover ten seconds.
- **The quantities RFC's reason was wrong.** It says a float is off by "far less
  than a pixel". That holds when an axis starts at 0, but not when it covers a
  short range far from it, as axes of times do.
- **It's rare.** Every example here is made up. In our
  [research on traces](../../research/2026-12-28-starts-and-ends-in-traces/README.md#8-lengths-of-spans),
  the shortest span given as datetimes was 8 µs; shorter ones were offsets,
  which floats hold. Nanosecond traces, as OpenTelemetry writes them, are the
  likeliest real case.
- **It's cheaper now than later.** "Quantities and units" rewrites how every
  value is converted, compared and ranged. Changing the format after it would
  mean going through that code twice.

## What other tools do

| Tool | What it holds | What it draws with |
|---|---|---|
| [Perfetto](https://github.com/google/perfetto/blob/main/ui/src/base/time_scale.ts) | Nanoseconds as 64-bit integers or larger | Subtracts the start of the view, then converts to a float |
| [Kusto](https://learn.microsoft.com/en-us/kusto/query/scalar-data-types/decimal) | 64-bit integers, 128-bit decimals, times to 100 ns | Floats and milliseconds, in Microsoft's charts library |
| [Grafana](https://github.com/grafana/grafana/blob/main/packages/grafana-data/src/types/dataFrame.ts) | Milliseconds as floats, with an optional `nanos` beside each | Floats, as far as we know |
| [DuckDB](https://duckdb.org/docs/stable/sql/data_types/numeric) | Integers up to 128 bits, decimals up to 38 digits | Not a charting tool |
| D3, Vega, Observable Plot, gnuplot, Matplotlib, ggplot2 | 64-bit floats | The same |

Most tools that draw hold floats. This follows Perfetto, which draws the same
kind of data as our timelines and flame charts: exact values, with the start
subtracted before converting. 38 digits is also what DuckDB's and Arrow's
128-bit decimals hold.

## Proposal

### The format

A value is a whole number of up to 38 digits times a power of ten: 21.5 is
215 × 10⁻¹. It's always reduced, so 1.50 and 1.5 are the same bits, and
comparing and grouping values needs no tolerance. It's our own type, in
`src/kit/exact.rs`, and takes 24 bytes, or 8 more than a float does in a column
with gaps.

| Given as | Kept as |
|---|---|
| `i64`, `u64`, a 128-bit decimal, a time in ns | The same value |
| A float of 32, 64 or 128 bits | The shortest decimal that reads back as it: an `f32` of 0.1 is 0.1, not 0.10000000149011612. A 128-bit float needs at most 36 digits |
| Text | As written, up to 38 digits |

The width it came in isn't kept, since it doesn't change the chart. Whether a
column is all whole numbers is still known, as today: it tells counts from
other numbers.

Durations stay in nanoseconds and sizes in bytes. Datetimes change from
microseconds since 1970 to nanoseconds, because most of today's code expects
whole numbers, and would drop a fraction. The prototype kept microseconds and
gave them fractions. It said that a line of 13 times 1.25 µs apart has 3 gaps, as
`render` does today, and crashed on a column chart of four times 1 ns apart.

Converting a unit is exact if the result fits in 38 digits, as in 1.001 GB,
which is 1,001,000,000 B, and is rounded if not: 70 °F is 21.111… °C. So
temperatures still keep the unit they were written in, as the quantities RFC
decided.

### How a column stores them

Only a column's own code knows how its values are stored. The rest asks for:

- **one row's value,** as an exact decimal, if it has one;
- **a row to be left out,** as when it has no x to draw it at;
- **work on the whole column:** putting rows in order, counting distinct values,
  adding them up, and turning them into floats counted from an origin. Each
  skips the rows left out, and gives what the exact decimals would.

Charts mix columns: a timeline adds a column of durations to one of starts, and
a bar chart puts several measures in each group. If each column's type were
visible, those places would have to convert to a common type anyway. The exact
decimal is that type.

At first, every column stores exact decimals. Once an input has types, as
Parquet, Arrow and databases do, a column can keep what it was given. For a
million values that come with a type, that takes:

| | Take in | Sort | Add up | Memory |
|---|---:|---:|---:|---:|
| Unix times in ns, as exact decimals | 2 ms | 5 ms | 14 ms | 24 MB |
| The same, kept as `i64` | 0 ms | 2 ms | 0.3 ms | 8 MB |
| 64-bit floats, as exact decimals | 207 ms | 389 ms | 12 ms | 24 MB |
| The same, kept as `f64` | 1 ms | 56 ms | 218 ms | 8 MB |

- **It doesn't pay yet.** CSV and JSON columns have no type until all their
  values are read. In `render`, keeping a million rows of four columns as `i64`
  where they fit saved 48 MB, but took 3% longer than exact decimals from CSV
  and 6% longer from JSON. That trial still sorted and added one value at a
  time, so a full version might win the time back.
- **It's easy to add later.** That trial needed 102 lines in one new file, and
  about 75 in 10 others, to ask the column for values instead of indexing a
  list. Pull request 2 makes those 75 anyway. Sorting and adding up by type
  would take more, but still only in the column's file. No chart's code knew
  which type a column had, and the same tests passed.
- **The work on whole columns is there from the start,** since asking for one
  value at a time is slow for some types. Sorting a million `f64`s that way
  took 8.8 s, as every comparison made two decimals.
- **Totals of floats are still added as decimals,** so that they're exact
  whatever the type. Making the decimals is most of the 218 ms above.

### Placing a value on an axis

Pixels, ticks and scales stay floats. What changes is where an axis counts from.
If its values are more than 10¹⁰ times as far from 0 as the axis is long, it
counts from an **origin** near them. Each value has the origin subtracted
exactly before it becomes a float. Below 10¹⁰, a float still has at least
450,000 places along the axis, which is hundreds for each pixel. For times
today, 10¹⁰ means an axis shorter than about 0.2 s.

- **Usually, the origin is the lowest value, rounded down** to a multiple of a
  power of ten that's at least the axis's length. For 9007199254740992 to …995,
  that's 9007199254740990, and the points are at 2, 3, 4 and 5. For times, it's
  a whole second. Ticks found from it are as round as ticks found from 0.
- **If the labels count from the lowest value, the origin is that value
  itself,** so that they're round too. That's so for [short times](#labels), and
  for durations that "Offsets and ticks" labels that way.
- **The origin comes from what's drawn,** so a row at 0 with no measure doesn't
  stop an axis from having one.
- **Whether an axis includes 0, and where bars start, is decided first,** from
  the exact values, as 0 is no longer 0 once the origin is subtracted.
- **A log axis can count from one too.** A value's place is the log of its ratio
  to the origin. Within a factor of 2, that's worked out from their exact
  difference, so that close values stay apart, and beyond it from their two logs,
  as today. Over so short an axis, ticks are evenly spaced, as on a linear one.

Every other axis is placed from 0, whatever its labels count from, so its
picture doesn't change at all. The prototype used about 10⁹ instead, which gave
an origin to a flame chart in the tests that's exactly one second long.

### Labels

- **Numbers are written in full,** as in `9,007,199,254,740,992`, since
  shortened ones would all look alike. They're long, so an x axis may have room
  for only two.
- **Times too close for ticks of 1 ms** are labeled as time since the earliest
  one drawn, such as `200 ns`, and the title says when that was: "from
  2026-12-20 10:00:00.0000001". "Offsets and ticks" stops at 1 ms for datetimes,
  and will already do this for durations far from 0. The prototype draws no
  labels here.

### Cells

Each cell is kept as it was read, for labels, lists and, later, web pages. Today
it's a serde_json `Value`, which takes 72 bytes plus its text, and rounds
numbers to a float.

Our own type has null, a bool, a number's text, text, or a nested value, and
takes 24 bytes plus the text. Cells are hidden in the column like its values, so
that one with its own type can write a label when it's asked for, instead of
keeping a million of them. JSON is read straight into columns, using the
`raw_value` feature of serde_json, which we already use. Its other feature for
long numbers, `arbitrary_precision`, stops saved plans from being read back.

- **A JSON number's label stays as it is today,** unless that loses digits. So
  with `--by`, 1.10 and 1.1 are still one line named `1.1`.
- **A JSON number of any length is a number,** not text, as today.

For a million rows of four columns, reading alone takes:

| | Today | With our cells |
|---|---:|---:|
| CSV | 293 ms, 370 MB at its peak | 208 ms, 166 MB |
| JSON | 771 ms, 1,211 MB | 393 ms, 164 MB |

The exact values need something like this anyway. The prototype kept long JSON
numbers as text in today's cells, and with `--no-detect-types` their column was
then no longer numbers.

From Nushell, 64-bit integers and times in nanoseconds arrive whole. Its
decimals are 64-bit floats, so it has already rounded longer ones.

### Saved plans

A plan keeps exact values. One that a float holds is written as it is today, and
any other as text, such as `"9007199254740993"`. Points are still saved in their
axis's unit, such as minutes, unless one of them can't be written exactly in it
with 38 digits: 2,834 s is 47.2333… min. Then all of that axis's points are saved
in the base unit, such as ns, and the plan says which unit they're in.

So a chart drawn from a plan is the same as one drawn from the table. With
`--y-max 365day`, a point at 365 days plus 1 ns is past the limit in both. Saved
in days as a float, it would be rounded to 365, which isn't past it. The planned
`--describe`, which reads only the plan, gives the right digits too.

Older plans still draw, and most new ones are the same as today's. An older
`render` refuses one with points in a base unit or as text, instead of drawing
it wrongly. The origin isn't saved, as it's worked out while drawing. This part
wasn't tried. The prototype saved floats and an origin instead, which keeps
points apart but loses digits on an axis that starts at 0.

### What stays a float

Averages, which the planned `--describe` needs: an exact total, divided as a
float. So do logs.

### Limits

- **Values and totals of more than 38 digits are rounded to 38,** such as
  256-bit integers. Today, numbers of more than 15 digits can be rounded. Two
  such values that become the same are treated as equal.
- **Numbers past about 10³⁰⁸ aren't drawn,** as today. They're rare, but 128-bit
  floats, some databases' decimals and text such as `1e400` can reach them. They
  count as text, so one of them stops its column from being drawn, unless
  `--type v=number` leaves that value out, with a warning. That goes for any
  exponent, even one too long for the number type, as in `10e2147483647`.
- **Numbers closer to 0 than about 10⁻³²³ are drawn at 0,** as today, and ones
  that close to each other at one place. Drawing these or larger ones would take
  an axis with a power of ten as its unit, which is in the
  [ideas](../../ideas.md).
- **Times are rounded to a nanosecond,** instead of a microsecond.
- **Floats next to each other can be spaced unevenly,** as they're read from
  their shortest decimals. The three floats after 1 are really 2.2 × 10⁻¹⁶
  apart, but CSV and JSON write them as 1 plus 2, 4 and 7 × 10⁻¹⁶. Also, an
  `f32` and an `f64` of 0.1 are equal, though their bits aren't.
- **`NaN` and infinities** are read as they are today: `NaN` is an empty cell,
  and `inf` is text. An exact decimal has neither. What to do with infinities in
  a column of typed floats is for the change that reads them.

## Pull requests

### Pull request 1: smaller cells

Cells become our own type, and JSON is read straight into columns. Charts don't
change, except for JSON integers past 2⁶⁴ used as names, such as long IDs, which
keep all their digits. Large tables should take less time and memory. This comes
first because the next one needs it, and it's useful alone.

### Pull request 2: exact numbers

The number type comes first, with the two faults found in the prototype's fixed.
It refuses exponents that overflow. And it rounds a sum once, at the end, for
which it keeps up to about 700 digits while adding. That's enough for any
numbers from about 10⁻³²³ to 10³⁰⁸, and smaller ones count as 0, as they're
drawn. Values become exact where they're read, converted, compared, sorted,
nested, counted, added and saved, and are hidden in their column. Times are
counted in nanoseconds everywhere, including to find gaps and to space out
columns. Two states 1 ns apart are drawn in the right order.

Points are still placed from 0, so values that a float can't tell apart are
still drawn at one place. Until the next pull request, such rows keep the
warning they have today.

### Pull request 3: axes far from 0

Every kind of axis can count from an origin, and short times get labels. That
includes the ones the prototype doesn't cover: y axes of percents, durations and
sizes, the value axis of bar and column charts, `--y-min` and `--y-max`, which
it still rounds, and log scales.

All three are tested with the examples above, and the numbers with random ones,
against Rust's own parser and integers of any length. Every picture in the tests
stays the same. So does every saved plan but four, which have durations that
never end in minutes.

Line charts and charts of spans each have their own code for an axis of times:
its title, ticks, padding and `--explain`. As this pull request changes both,
try sharing one. That's tentative: keep both if sharing would change a chart or
make the code harder to follow. The
[research on the code's layout](../../research/2027-01-02-code-organization/README.md#the-two-time-axes)
lists how they differ.

### Order

- **After "Words from the glossary",** which renames the types these change.
- **After "Offsets and ticks",** which fixes three bugs that ordinary data hits,
  and adds the titles that short times use.
- **Before "Quantities and units",** so that it's written once, for exact
  values.

New charts can come before or after any of these. But every chart reads cells
and values, so nothing else can be open while one of these three is.

## Against the principles

| Principle | How this RFC fits |
|---|---|
| [A chart they can trust](../../principles.md#a-chart-they-can-trust) | The reason for it. Today, some charts put values in the wrong place without a warning, and some have a warning that's wrong |
| [Draw the table as it is](../../principles.md#draw-the-table-as-it-is) | Values of up to 38 digits are no longer rounded as they're read |
| [Say exactly what to change](../../principles.md#say-exactly-what-to-change) | The warning that says to combine rows with the same time no longer appears for rows with different times |

**What users will see:** charts of values closer together than a float can hold
become right, with long labels. JSON integers past 2⁶⁴ used as names keep all
their digits. Other charts don't change, though some saved plans hold durations
in nanoseconds.

## Costs

- **Exact values are slower on large tables,** but smaller cells should win back
  some of it from CSV, and most of it from JSON. They were measured apart, on a
  million rows of four columns. The JSON saving leaves out parsing the numbers,
  so the real one will be smaller:

  | | Today | With exact values | Time the smaller cells save |
  |---|---:|---:|---:|
  | CSV | 1.15 s | 1.37 s | 0.09 s |
  | JSON | 1.20 s | 1.55 s | 0.38 s |

  At 100,000 rows of two columns, exact values take 10% longer. At 355, they
  take the same 28 ms.
- **Exact values take about 32 MB more** for a million rows of four columns. The
  smaller cells save about 200 MB from CSV and 1 GB from JSON.
- **More code:** the prototype adds 939 lines, 450 of them the number type and
  its tests, and removes 171. Our own cells and exact saved plans aren't in
  that. The program grows by about 1%.
- **Arithmetic is no longer `a + b` on floats,** so code that adds or compares
  values has to use the type's own functions.
- **The number type is ours to get right.** The prototype's first version
  crashed on some long totals, as it kept a 39th digit that it couldn't compare.
  It's fixed, and has a test. Reviews found two more that the patch still has:
  `10e2147483647` is drawn as 0, as its exponent overflows, and some sums of
  more than 38 digits are off in the last two, as each number is rounded before
  they're added. Pull request 2 fixes both.
- **Three of 405 tests fail with the prototype.** One is the flame chart that
  gained an origin, which the higher threshold avoids. The other two will be
  updated, as they expect times cut to a microsecond, and every point to be a
  float.

## Alternatives

The [research](../../research/2027-01-01-value-formats/README.md) has the
results for each.

- **Keep floats, and warn** when two different values are the same float. Much
  less code, and honest, but those charts stay wrong, and nothing is added for
  exact digits, totals or 128-bit floats.
- **Keep floats, and go back to the cell for exact digits.** It passes the same
  cases, but every comparison has to read the cell again with its column's unit
  and `--type`, and forgetting to gives a wrong chart, not an error.
- **Whole nanoseconds for times, and floats for the rest,** with the same
  origins. It covers the likeliest real case, probably with much less code, for
  the years 1677 to 2262. But it meets only the first of the outcomes, and only
  for times. It wasn't tried.
- **Floats counted from the column's lowest value.** No more memory, but totals
  are still off, and so are short gaps in a long column.
- **A type for each column that every use can see,** such as `i64` or a decimal.
  Fast and compact, but each use needs a branch for each type, and ones that mix
  columns have to convert them. A missed branch is a wrong chart.
- **A hidden type for each column, now.** It would save 48 MB of a million rows,
  but for today's inputs it's more code, with no gain in speed shown yet.
- **Arrow.** The fastest to add up and the smallest, but it has no 128-bit
  float, brings about 30 crates, including chrono, which `render`
  [moved off](../2026-12-18-local-time-zones/README.md), and doesn't know our
  units. It could still be used to read files, and its arrays kept as one of a
  column's hidden types.
- **A crate for the decimal.** [fastnum](https://docs.rs/fastnum/0.7.5/fastnum/)'s
  `D128` passes the same cases and converts long numbers to floats 20 times as
  fast. It takes 32 bytes, sorts up to 2.6 times as slowly, and refuses numbers
  of more than 38 digits instead of rounding them. It would replace about 350
  lines of ours, so it's the one to switch to if they prove hard to keep right;
  only `src/kit/exact.rs` would change.

## Outcome

Accepted on 2027-01-01, after a review by three models (Claude, GPT, and Grok
standing in for Gemini, which wasn't available). These changes from the draft
are now part of the text above:

- **How a column stores its values is hidden,** so that typed input, such as
  Parquet's, can later keep types such as `i64` without changing any chart. All
  three models advised it. The types themselves wait for the first typed input.
- **Cells are hidden too,** so that typed input needn't be written out as text.
- **Datetimes are counted in nanoseconds,** not microseconds with fractions.
- **Saved plans are exact,** even for durations that can't be written exactly in
  their axis's unit.
- **A total is rounded once,** at the end.

Two choices were confirmed:

- **The number type is our own,** with fastnum as the one to switch to.
- **Numbers past 10³⁰⁸ still aren't drawn.** They're in the
  [ideas](../../ideas.md).
