# RFC: Reading durations, sizes and other types from data

**Status:** accepted, 2026-12-22. See [Outcome](#outcome).

`render` reads numbers, bools and ISO 8601 dates from text, and takes
Nushell's durations, file sizes and datetimes as they are. Everything else
stays text. So `1.5s`, `12 MB` or `45%` in a CSV column can't be drawn, and
a number named `took_ms` is a duration in a timeline but a plain number in a
line chart. This RFC reads more of what real data holds, adds a flag to
correct what's read wrongly, and fills the gaps in the tests of types.

Accepting this RFC means:

1. **Durations and sizes written as text are read as them,** in Nushell's,
   Go's and ISO 8601's formats, in words and as clock text, such as
   `1sec 500ms`, `1m30s`, `PT1M30S`, `150 ms`, `00:01:30` and `12 MB`, by
   the parser the [options RFC](../2026-12-20-chart-options/README.md) adds
   for `--y-min` and `--y-max`.
2. **A number named with a unit is a duration or a size in every chart,**
   such as `took_ms` or `size_bytes`, not only as a span's duration.
   Names that end in `min`, `h` or `hr` warn, since `temp_min` may be a
   minimum. Numbers named as Unix times, such as `created_unix`,
   `timestamp_ms` or `startTimeUnixNano`, are datetimes.
3. **Percents, thousands separators, words for missing values and spaces
   around values are read too,** such as `45%`, `1,234`, `NA` and ` 2`.
4. **Values with more than one likely meaning are read as the likeliest,**
   with a warning that gives the flags that keep or change that, unless
   the rest of the column settles it: `5m` as minutes, `12K` as 12 kB and
   `10:30:00` as a duration.
5. **`--type` says what a column holds,** when `render` reads it wrongly or
   can't tell, such as `--type dist=number` or `--type took=ms`.
6. **Malformed data is never drawn without a word,** as the
   [principles](../../principles.md#surface-anything-odd) ask. A column
   with a value that doesn't fit the kind of the rest, such as
   `2026-13-45` among dates, is left out with a warning that names the
   value, if `render` would otherwise have picked it; a flag naming the
   column fails, as today, but names the value too. `--type day=datetime`
   then draws the rest. A CSV row with too few fields warns,
   as rows with too many and spans that end before they start do today.
7. **Timelines and flame charts take offsets** from the start of a run as
   spans' starts and ends, such as `start_ms` and `end_ms` or Nushell
   durations, and draw them on a duration axis. Datetime axes tick below a
   second.
8. **[Less common formats](#less-common-formats) come last,** in a pull
   request of their own, each only with an example of real data that has
   it: `1-02:03:04`, `P1Y`, `1960s`, `7B`, `100Mb`, `1,5`, and `yes` and
   `no`.
9. **Tests cover each type from each input,** from one table of cases,
   written before the changes so each change shows as a diff to it, with
   round trips of random values and comparisons with Nushell's own reader.
   The polars plugin and proptest are added for them.

Charts of Nushell values and ISO dates change only in their axes: new
units, such as `µs` and `day`, and ticks below a second. Charts of numbers
named with a unit change more: in their panels, axes and titles, and in
what bare numbers mean in `--y-min` and `--y-max`. Charts with malformed
values or short CSV rows, which draw today without a word, warn.
`--no-detect-types` turns off names too, and dataframes are read as other
tables are. See [Costs](#costs). More date formats are left to a
[later RFC](#room-for-later).

## Why

- **Common tools write durations and sizes as text.** Nushell's own `to csv`
  writes `1sec 500ms` and `1.5 kB`, so a table saved as CSV doesn't read back
  as it was. Go programs log durations as `1.5s` or `1m30s`,
  `docker images --format json` gives sizes as `"187MB"`, and Kubernetes
  gives memory as `128Mi`.
- **Numbers written as `45%` or `1,234` stay text.**
  `docker stats` writes CPU use as `0.50%`, and spreadsheets save numbers
  formatted as `1,234` in CSV as they show them. Today a column of either
  stays text.
- **Naming the unit works in only some charts.** The
  [skill](../../../skills/render-press/SKILL.md) tells agents to turn `150ms`
  into a number and name the column `took_ms`. A timeline then reads it as a
  duration, but a line chart draws it as a plain number, with no unit on its
  axis, sharing a panel with any count within 10 times its size. Prometheus
  names its metrics with their units, such as `_seconds` and `_bytes`.
- **Unix times must be converted first.** OpenTelemetry's JSON writes
  `startTimeUnixNano`, and many logs and APIs write seconds or milliseconds
  since 1970. The skill says to convert them to ISO 8601, which takes a jq
  or Nushell expression the user has to get right. The
  [architecture RFC](../2026-12-13-render-architecture/README.md) rules out
  guessing a Unix time from an integer's size, but not reading the column's
  name.
- **A wrong guess is hard to correct.** Flags choose which columns are
  drawn, but not what they hold. The only ways to say so are to turn off
  detection for every column, or to rewrite or rename the column first in
  Nushell, or in bash with whatever is at hand. The more `render` reads,
  the more it needs a fix that takes one step.
- **Build tools and traces time spans from the start of a run,** not by the
  clock: Chrome's trace events in microseconds, ninja's build log and
  browsers' performance entries in milliseconds. Timelines and flame charts
  need datetimes, so today each value needs a made-up date added to it.
  With offsets, a unit in the columns' names or one `into duration` is
  enough. And datetime axes tick at 1 second at the finest, so a trace a
  few seconds long gets few ticks.
- **One word keeps a column of numbers as text.** Home Assistant writes
  `unavailable` when a sensor drops out, SQL tools `NULL`, R `NA`, and
  Excel `#N/A` or `#DIV/0!`. `render` reads the column as text, so it
  isn't drawn, or even splits a line chart's lines as text does, with a
  hint only when the words have no digits, so none for `#DIV/0!`. Our own
  [fixture script](../../../tests/fixtures/derived/make.nu) turns Home
  Assistant's words into nulls before charting.
- **One bad value changes a chart without a word.** One `2026-13-45` among
  dates makes the column text, so a line chart draws against row numbers,
  with no warning, and `--x day` fails without naming the value. A CSV row
  with too few fields draws with gaps, and a span `-1ns` long draws,
  though it ends before it starts, with no warning either.
- **The tests miss whole types and inputs.** No test reads a file size
  from Nushell end to end, a bool from JSON, or a duration as a line chart's
  x. Dataframes have no tests at all, and the thresholds that pick a
  duration's unit are tested only through one chart.

## What other tools do

[Research](../../research/2026-12-21-reading-types/README.md) into how
other tools read types found:

- **None of them reads durations with units, or sizes, from text,** or
  units from columns' names.
  [pandas](https://pandas.pydata.org/docs/reference/api/pandas.read_csv.html),
  [polars](https://docs.pola.rs/api/python/stable/reference/api/polars.read_csv.html),
  [DuckDB](https://duckdb.org/docs/2.0/data/csv/auto_detection.html),
  ClickHouse, Vega, agate and qsv read numbers, bools and dates;
  [agate](https://github.com/wireservice/agate/blob/master/tests/test_type_tester.py)
  also reads clock text such as `1:42`, and strips `%` from numbers. So
  this RFC goes further than they do, and leans on its tests.
- **Text with more than one meaning is read one way:** Go,
  [Kusto](https://learn.microsoft.com/en-us/kusto/query/scalar-data-types/timespan),
  Prometheus and humantime read `5m` as minutes. Nushell's `into filesize`
  reads `12K` as 12,000 bytes, and its `into duration` reads `10:30:00` as
  a duration, which DuckDB reads as a time of day, as polars does when
  asked to read dates.
- **Most let the user give a column's type.** DuckDB takes
  [`types = {'FlightDate': 'DATE'}`](https://duckdb.org/docs/2.0/data/csv/tips.html)
  for only the columns that need it, pandas `dtype` and polars
  `schema_overrides`, in their `read_csv` pages linked above, and Vega-Lite
  [`format.parse`](https://vega.github.io/vega-lite/docs/data.html#format),
  each from a column's name to its type.
- **DuckDB, pandas and polars give a column the first kind every value
  fits.** When a value doesn't fit, pandas keeps the column as text, as
  `render` does today. DuckDB and polars do so too when the value is among
  the rows they sample to pick a type, but fail on one past them; DuckDB's
  error gives its line, column and value. All three fail when the type is
  given, unless told to go on: DuckDB's and polars' `ignore_errors` and
  pandas'
  [`to_numeric(errors='coerce')`](https://pandas.pydata.org/docs/reference/api/pandas.to_numeric.html).
  DuckDB
  [doesn't convert columns a query doesn't read](https://duckdb.org/docs/2.0/data/csv/reading_faulty_csv_files.html),
  so their bad values don't fail it. Kusto's
  [`todouble`](https://learn.microsoft.com/en-us/kusto/query/toreal-function)
  makes a bad value null instead.
- **Rows with more fields than the header fail** in
  [DuckDB](https://duckdb.org/docs/2.0/data/csv/reading_faulty_csv_files.html),
  pandas and polars by default; pandas' `on_bad_lines` and polars'
  `truncate_ragged_lines` change it, and pandas reads the extra fields as
  an index when the first row has them too. Rows with fewer fields fail in
  DuckDB; pandas and polars fill their missing fields with nulls.
- **Spaces around a number,** as in ` 2`, are skipped by
  [DuckDB's](https://github.com/duckdb/duckdb/blob/main/src/include/duckdb/common/operator/integer_cast_operator.hpp)
  and
  [pandas'](https://github.com/pandas-dev/pandas/blob/main/pandas/_libs/src/parser/tokenizer.cpp)
  number parsers; polars'
  [patterns](https://github.com/pola-rs/polars/blob/main/crates/polars-io/src/utils/other.rs)
  allow none, so it keeps the column as text.
- **Words for missing values:** pandas and agate read lists of them, such as
  `NA`, `null` and `n/a`; polars and DuckDB read only empty cells. This
  RFC's list takes the common words from theirs, and adds more, such as
  `-`, Home Assistant's `unavailable` and `unknown`, and Excel's errors.
- **Units in names are a convention, not a feature:** Prometheus
  [names metrics](https://prometheus.io/docs/practices/naming/) `_seconds`
  and `_bytes`, and Unix times `_timestamp_seconds`; OpenTelemetry names
  them `timeUnixNano`.
- **Parsers:** jiff, which `render` already uses, reads most of the
  duration formats below. Go's
  [`ParseDuration`](https://pkg.go.dev/time#ParseDuration) reads a
  fraction on any part of a duration.
- **Tests:** Go and jiff test their duration parsers with round trips of
  random values, jiff also by fuzzing, and DuckDB its CSV reader with real
  files. Nushell's tables of cases missed its sign bug.

## Proposal

### What text is read as

Detection stays per column: a column is a kind, the type `render` charts
it as, if every value in it that isn't empty or a
[word for a missing value](#other-text) reads as that kind. The kinds are
tried in this order, so a column of only `0` is numbers, not durations:
datetime, number, percent, duration, size, bool. Percents are numbers in
percent, kept apart from plain numbers. When no kind fits every value, a
column is *mostly* the kind that more than half of those values read as,
and its other values are [malformed](#malformed-data). If two kinds do, as
`0` fits several, it's the one more values read as, or the first in the
order above on a tie. Otherwise it's text.

- **Spaces and tabs around a value are ignored when reading it,** as
  DuckDB and pandas do, so ` 2` in hand-written CSV such as `1, 2` is a
  number, and a cell of only spaces is empty, in any column. Other text
  keeps its spaces.
- **A bare `0` fits a column of durations, sizes or percents,** as in `0`,
  `1.5s`, `2s`.
- **Some values have more than one likely meaning,** such as `5m`, which
  may be minutes or meters. They're read as the likeliest, with a warning,
  unless another value in the column settles it, as `45s` beside `5m`
  does. See
  [Values with more than one likely meaning](#values-with-more-than-one-likely-meaning).
- **Values with units win over names:** a column named `took_ms` holding
  `1.5s` is 1.5 seconds, as a Nushell duration in it is today.
- **Native values mix with text as they do today,** so `[1, "2"]` is
  numbers and `[true, "false"]` bools, and with
  [words for missing values](#other-text), so `[21.5, "unavailable"]` is a
  number with a gap. A native `0` also fits a column of text durations,
  sizes or percents, since Nushell's `from csv` turns a `0` into an int
  beside `"1.5s"`. Any other bare number beside text with a unit doesn't
  fit: `[150, "1.5s"]` is mixed, and isn't drawn, as today; a CSV's `150`
  beside `1.5s` is text; and `150` beside `1.5s` and `2s`, native or in
  CSV, is malformed. A bare number beside text with a unit is never read
  through the column's name.
- **The Nushell module declares a column's type from its values that
  aren't text,** so `[2sec, "unavailable"]` is a duration with a gap.
  Today such a column has no type in the JSON the module sends, and its
  durations are bare nanoseconds, which a name such as `elapsed_ms` would
  read as milliseconds. A Nushell number gives way to text beside it, as
  in `[1, "2"]`: its numbers are read as bare numbers in text are, so
  `[0, "1.5s"]` is durations and `[512, "1.5M"]` sizes, as they are from
  CSV, where Nushell's `from csv` makes the `0` and the `512` ints. A
  column that mixes durations, sizes or datetimes with each other or with
  numbers or bools, such as `[2sec, 150]`, is declared mixed, so it isn't
  drawn; today its `2sec` becomes 2,000,000,000.

### Durations

A duration is one or more parts, each a number and a unit, each unit once,
from the largest to the smallest, with or without spaces, as in `1m30s`,
`1m 30s` and `150 ms`. Any part may have a fraction, as in Nushell's
`1.5hr 30min` and Go's `1.5h30m`. Any part may also have
[thousands separators](#other-text), as in `1,234 ms`, except in ISO 8601.
No part may have a `+` or an exponent.
A `-` before the first part makes the whole duration negative, as Nushell
before 0.118 writes `-1sec 500ms` for −1.5 seconds, and Go and jiff read
it. A `-` before every part does too, as Nushell 0.118's `into string`
writes `-1min -59sec` for −1 minute 59 seconds. Any other `-` isn't read,
so `1min -59sec`, `-1min 59sec -3ms`, `1s-5s`, `5ms10h`, `1s 1s`, `+1s`
and `1e3ms` aren't read.

| Format | Examples | Written by |
|---|---|---|
| Nushell's | `1sec 500ms`, `1hr 30min`, `-2sec`, `1wk 1day` | Nushell's `to csv` and `to text` |
| Go's | `1.5s`, `1m30s`, `2h0m0s`, `150ms`, `1.25µs` | Go's `time.Duration`, and tools written in Go |
| Words | `150 ms`, `1.5 s`, `2 hours`, `3 days` | People, and test runners such as Jest |
| ISO 8601 | `PT1M30S`, `PT0.5S`, `P1DT2H`, `P2W` | YouTube's and Azure's APIs, Java's `Duration` |
| Clock text | `00:01:30`, `1:02:03.5` | ffmpeg, Python's `timedelta`, Postgres's intervals, Kusto's timespans |

Units are lowercase, as Nushell takes them in values and the options RFC
in flags. A day is 24 hours and a week 7 days. One table of duration units
serves values, flags and [names](#units-from-names), though names match it
in any case:

| Unit | Written |
|---|---|
| Nanoseconds | `ns`, `nsec`, `nanos`, `nanosecond`, `nanoseconds` |
| Microseconds | `us`, `µs`, `μs`, `usec`, `micros`, `microsecond`, `microseconds` |
| Milliseconds | `ms`, `msec`, `millis`, `millisecond`, `milliseconds` |
| Seconds | `s`, `sec`, `secs`, `second`, `seconds` |
| Minutes | `m`, `min`, `mins`, `minute`, `minutes` |
| Hours | `h`, `hr`, `hrs`, `hour`, `hours` |
| Days | `d`, `day`, `days` |
| Weeks | `wk`, `wks`, `week`, `weeks` |

- **`m` alone is minutes,** as Go, Kusto, Prometheus and humantime read
  it, so `5m` is 5 minutes. It's also meters, millicores in Kubernetes,
  or months, so a column with `m` alone warns, unless another value in it
  has another unit, as `45s` or `1h30m` does.
- **ISO 8601 durations are read without a sign,** and start with a `P`.
  Their letters may be in either case, as jiff reads them. `M` is minutes
  after the `T`, so `PT5M` is 5 minutes. Before it, `M` is months, which
  are a [less common format](#less-common-formats), as years are.
- **Clock text** is hours, minutes and seconds, as in `00:01:30`,
  `1:02:03.5` and `25:00:00`. Minutes and seconds have two digits and are
  under 60, hours have one or more, and only the seconds have a fraction.
  It has no sign. Nushell's `into duration` reads it too. Since `10:30:00`
  is also a time of day, a column of clock text warns, unless a value is
  24 hours or more.
- **Not read:** month and year units outside ISO 8601, as in `3 months`;
  durations longer than about 292 years, which Nushell's can't hold; and
  text around the duration, as in docker's `Up 3 hours`.

A column may mix formats and units, as Go's output does (`950ms`, then
`1.2s`). The numbers in a duration are read in decimal and rounded to the
nearest nanosecond, so `1.001sec` is 1,001,000,000 ns; Nushell, which reads
them as floats, makes it 1,000,999,999.

Nushell's `into duration` reads `-1hr 30min` as −30 minutes, since it
negates only the first part, so a negative duration Nushell writes in CSV,
text or a table doesn't read back correctly in Nushell. `render` reads it
as written. Since 0.118.0, Nushell's `into string` writes a `-` on every
part instead, as in `-1min -59sec`
([nushell/nushell#19834](https://github.com/nushell/nushell/pull/19834)),
which `render` reads too.

`render` has its own parser, rather than jiff's friendly format, though it
already uses jiff. jiff reads days and weeks only as a calendar span, a
fraction only on the last part, and no bare `0`. It also reads more than
this RFC does: a comma as the decimal point in any value, so `1,500ms` is
1.5 ms, commas between parts, as in `1h, 30m`, a leading `+`, and a
trailing `ago`. Checking
text against this RFC's rules before jiff reads it would take most of a
parser. The parser's tests compare it with jiff where the two should
agree.

### Sizes

A size is an optional `-`, a number with an optional fraction and
thousands separators, as in a duration's part, an optional space, and a
unit: `B`; decimal `kB` to `EB`; binary `KiB` to `EiB`; or, as described
below, a bare suffix such as the `K` in `12K`, or `Ki` to `Ei`. Size units
are in any case, unless said otherwise below, as in Nushell and the
options RFC, so `12 MB`, `12MB`,
`12mb`, `1.5 GiB` and Nushell's `-5.0 kB` are read, and `KB` is 1000
bytes, as Nushell takes it. Values take only these units, not words such
as `bytes`, which [names](#units-from-names) take. Sizes are rounded to
the nearest byte, so `1.001kB` is 1001
bytes, where Nushell makes it 1000. They're kept in bytes and labeled in
decimal units up to `PB`, as `render` labels Nushell's sizes today,
whichever unit they're written in.

- **Bare suffixes are decimal sizes,** as Nushell reads them: `12K` and
  `12k` are 12 kB, `1.5M` is 1.5 MB and `2G` 2 GB, and so on up to `E`,
  in any case, except that a lowercase `m` is always minutes, so `5m` is
  never 5 MB. Bare numbers beside them are bytes, as `ls -h` writes sizes
  under 1 KiB. They may be counts too, as in `12.5k` views,
  so a column of them warns, unless a value has a size unit, as `1.5GB`
  does. GNU's `ls -h` and `du -h` write binary sizes this way, so their
  `1.5G` reads 7% small; the skill suggests sizes in bytes for them, from
  `du -b` or `df -B1`, or Nushell's `ls` and `du`.
- **`B` needs a space before it to be bytes alone,** as in Nushell's
  `999 B`. Without one, it's bytes only beside a size unit, as in `648B`
  beside `1.2kB`, or Elasticsearch's `208b` beside `5.1kb`; a bare suffix,
  such as `350M`, isn't one. A column of only `0B`, as docker's build cache
  can show, is zero bytes. Otherwise it may mean
  [billions](#less-common-formats), so `7B` stays text for now.
- **`Ki` to `Ei` are binary sizes,** with no warning, as Kubernetes's
  `128Mi` and `free -h`'s `1.5Gi` write them. They need a capital, since
  `5mi` is also 5 miles.
- **Not read:** a unit of a capital and a lowercase `b`, such as `100Mb`,
  which may be [megabits](#less-common-formats), for now; pairs such as
  docker's `10.5MiB / 1.94GiB`; and sizes over about 9.2 EB, which
  Nushell's can't hold.

### One parser for flags and cells

The options RFC adds a parser for `--y-min 2sec` and `--y-max 10MB`. Cells
use the same parser and tables of duration and size units, extended with
the formats above. Flags take every duration, size and percent cells do,
such as `--y-max 1m30s` and `--y-max 100%`, which sets the percents'
panel. They also keep what the options RFC's parser takes and cells
don't: `B` without a space as bytes, as in `--y-max 500B`, `100Mb` as
megabytes, and a `+` or an exponent, as in `--y-max 1e3ms`. They don't take
thousands separators or words for missing values. A value with more than
one likely meaning is read as it would be alone in a cell, so
`--y-max 5m` is 5 minutes and `--y-max 12K` is 12 kB, with no warning when
the chart has a panel of that kind; otherwise the options RFC's warning
for a range that matches no panel says how the value was read. In Nushell,
flags take Nushell's values, such as `90sec`, as the options RFC says, and
text, such as `"100%"`, passed on as written, since Nushell has no
percents. So nothing the options RFC's flags take changes.

### Other text

- **Percents:** a column whose every value ends in `%`, such as `45%`,
  `-3.5%` or `45 %`, reads as numbers in percent. A percent's number may
  have a `-`, a fraction and thousands separators, and a space before the
  `%`, and is kept as written: `45%` is 45, not 0.45. A bare number
  doesn't fit a column of percents, so `0.5` beside `45%` and `12%` is
  [malformed](#malformed-data). Percents share a panel only with percents,
  titled `(%)` as durations are titled with their unit, and percents more
  than 10 times apart, such as CPU at 80% and errors at 0.5%, get panels of
  their own, as plain numbers do. Grafana likewise gives each
  [unit an axis](https://grafana.com/docs/grafana/latest/panels-visualizations/visualizations/time-series/)
  of its own. When a chart has too many lines to draw,
  it keeps those with the largest totals only if every line adds up, as
  durations, sizes and counts do. Percents don't, so beside them it keeps
  the first lines in column order. As a line chart's x, percents are
  numbers, titled with `(%)`.
- **Thousands separators:** commas in groups of three, after a first group
  that doesn't start with 0, as in `1,234` and `-12,345,678.9`, so `1,2,3`
  and `1,5` aren't numbers. Nushell's `detect type` reads
  whole numbers such as `1,234` too, but reads `0,125` as 125 and keeps
  `-12,345,678.9` as text. Separators are read in durations, sizes and
  percents too, as in `1,234 ms`, `1,234 MB` and `1,234%`, so `1,500ms` is
  1500 ms. Spaces and dots as separators aren't read.
- **Words for missing values** are gaps, as empty cells are, in a column
  that's all or mostly one kind: `null`, `none`, `nil`,
  `undefined`, `na`, `n/a`, `nan`, `-`, `--`, `\N`, `(null)`, `unknown` and
  `unavailable`, in any case, and Excel's errors: `#N/A`, `#NULL!`,
  `#DIV/0!`, `#VALUE!`, `#REF!`, `#NAME?`, `#NUM!`, `#CALC!` and
  `#SPILL!`. A warning under the chart, one for each column it draws,
  counts them and lists the words, the three most common at most, as
  today's hint does, as in
  `temperature has 12 missing values: unavailable, unknown`. A column of
  only these words stays text, so a timeline still draws a sensor that was
  `unavailable` all day as a state. In a column of text, such as
  categories, the words are kept as written, so a category named `unknown`
  stays. Other words in a column that's mostly one kind are
  [malformed](#malformed-data).
- **A timeline's states are drawn as written,** words included, as today,
  so a sensor's `20`, `unavailable`, `21` shows its outage as a state of
  its own, with no warning.

Not read for now: dates in formats other than ISO 8601, which are left to
a [later RFC](#room-for-later), and currency.

Months with no day, such as `2026-01`, aren't read as dates either, though
ISO 8601 allows them, as case numbers can look the same. A column chart draws
them well as text, in input order. A line chart can't use them as its x, and
they're common: seven of nine public monthly tables we checked write months
this way. So a line chart with no `--x`, and no dates or times to use as x,
leaves out a column of different months, with a warning. It does so if the
months differ in every row, or if x is the row number or the same in every
row:

```text
month was left out: its months have no day, as in 2026-01.
For a time axis, add one, as in 2026-01-01
```

Months that repeat still name the lines over an x that varies, as in
`day,month,temp`, and `--by month` still works, both with no warning.

### Less common formats

These formats are real, but we know of few tables with them that someone
would chart, or of none. So they come in the last pull request, in a commit
each, and each commit adds a real file or a tool's output that has the
format to the tests. A format we find no example of is dropped from the
plan, and stays as it is until someone needs it. Until then `render` keeps
them as text, even where the parser it shares with flags takes them, as it
does `100Mb`; only decades read as seconds. [`--type`](#saying-what-a-column-holds)
reads the ones in its table from the start.

| Format | Read as | Warning | Seen in |
|---|---|---|---|
| `1-02:03:04`, `1.02:03:04` | Clock text after a number of days, with hours under 24 | None: days settle that the column's clock text is durations | `ps -o etime` and Slurm's `sacct`; Kusto |
| `05:23` beside `01:02:03` | Minutes and seconds. A column of only two parts stays text, since it may as well be times of day, unless `--type t=duration` says what it is | As for the rest of the column | `ps -o etime` |
| `P1Y`, `P6M` | 365.25 and 182.6 days, as humantime counts years and months | Always, giving the lengths used, since real ones vary, unless `--type age=duration` accepts them | None yet |
| `PT1,5S` | 1.5 seconds: ISO 8601 allows a comma as its decimal point | None | None yet |
| `1960s`, `2000s` | Text, in a column of only decades from `1700s` to `2090s`: eras, not timings. Beside other durations, such as `45s`, seconds | None | None yet |
| `7B`, `1.2B`, in a column with no size unit | Billions | May be bytes: `--type size=filesize` | Language models' sizes |
| `100Mb`, `5Gb` | Megabytes and gigabytes, as Nushell and the options RFC's flags read them. Rates such as `Mb/s` aren't read | May be megabits: `--type net=bits`. None for `mb` and `MB` | None yet |
| `1,5`, `12,34`, `0,125` | 1.5, 12.34 and 0.125: a comma that can't be a thousands separator is a decimal point | When a value reads both ways, as `1,234` does | None yet: spreadsheets that write them separate CSV fields with `;`, which `render` can't read |
| `yes` and `no`, `on` and `off` | Bools, in a column of only them, `true`, `false` and words for missing values; beside other words, text | None | Home Assistant's `on` and `off`, which timelines draw as written |

- **A `B` read as billions makes the column counts:** `k`, `M`, `B` and `T`
  are thousands to trillions, so `350M` beside `7B` is 350 million. Other
  suffixes, such as `G`, don't fit.
- **`bits` is a type for [`--type`](#saying-what-a-column-holds),** added
  with `100Mb`. It reads `100Mb` as 100 megabits, and draws it in bytes, as
  12.5 MB.
- **A decimal comma makes every comma in its column one,** so `1,234`
  beside `1,5` is 1.234, and `1,5s` is 1.5 seconds. A value whose commas
  can only be thousands separators, such as `1,234,567` or `1,234.5`,
  counts the other way, and the reading that more than half of the values
  fit decides, as for [kinds](#what-text-is-read-as).
- **A value that reads both ways warns,** as `1,234` does beside `1,5`. No
  flag settles it yet, so the warning gives a Nushell line that does:

  ```text
  price's commas were read as decimal points, as in 1,5, so 1,234 is 1.234.
  To always read them so: update price { into string | str replace ',' '.' }
  ```

  A script that draws the last few rows needs that line. On days when none
  of them is like `1,5`, `1,234` is [1234](#other-text), with no warning, so
  the same value is drawn 1,000 times larger. A flag, which would work in
  bash too, as DuckDB's
  [`decimal_separator`](https://duckdb.org/docs/2.0/data/csv/overview.html)
  and pandas'
  [`decimal`](https://pandas.pydata.org/docs/reference/api/pandas.read_csv.html)
  are, is in [ideas.md](../../ideas.md#inputs).

### Values with more than one likely meaning

Some values could mean more than one thing. As the
[principles](../../principles.md#when-a-value-or-unit-has-several-likely-meanings-pick-the-likeliest-and-say-so)
ask, `render` reads them as their likeliest meaning, rather than keeping
them as text, and says so: a right guess draws the chart in one command,
and the warning makes a wrong one quick to fix. A column with such values,
or such a name, gets one warning under the chart if the chart draws it,
unless another of its values settles the meaning. The warning names the
reading taken, the other likely one, and the
[flag](#saying-what-a-column-holds) for each, as in:

```text
dist was read as minutes, as in 5m, but may be meters, millicores or months.
If it's minutes, add --type dist=duration; if not, --type dist=number.
```

Either flag stops the warning, whichever rows are drawn. Without one, a
script that draws the last few rows warns only on the days when none of them
is like `45s`.

| Values | Read as | Other likely meaning | No warning when | The warning's flags |
|---|---|---|---|---|
| `5m`, `250m` | [Minutes](#durations) | Meters, millicores or months | Another value has another unit, as `45s` does | `--type dist=duration` or `dist=number` |
| `00:01:30`, `10:30:00` | [Durations](#durations) | Times of day | A value is 24 hours or more | `--type at=duration` or `at=datetime` |
| `12K`, `1.5M`, `12.5k` | [Decimal sizes](#sizes) | Counts | A value has a size unit, as `1.5GB` does | `--type views=filesize` or `views=number` |
| Names that end in `min`, `h` or `hr`, such as `temp_min` | [Minutes or hours](#units-from-names) | A minimum, a height or a heart rate | `--type` gives the type | `--type temp_min=min` or `temp_min=number` |

Values and names with one likely meaning get no warning, such as `45s`,
`128Mi` and `took_ms`. A value stays text when no meaning is clearly
likelier, as `05:23` alone may be minutes and seconds or a time of day.
Dates such as `01/02/2026`, which read two ways, are left to
the [later RFC](#room-for-later) on dates. Text that isn't likely to be
any kind stays text too: lists, such as `1,2,3`; pairs, such as
`1.2kB / 648B`; text around a value, such as `Up 3 hours` and
`5m ago`; units out of order or repeated, such as `5ms10h` and
`1s 1s`; mixed signs, such as `1min -59sec`; and `+1s`, `1e3ms` and
`1h, 30m`, which we haven't seen in data.

### Saying what a column holds

Every chart gets a flag that gives a column's type, for when `render` reads
it wrongly or can't tell:

```sh
render linechart runs.csv --type dist=number --type took=ms
```

| Type | Reads |
|---|---|
| `number` | Numbers, with commas read as they are without the flag. `k` or `K`, `M`, `G`, `B` or `T` multiplies the number if nothing follows it, so `12.5k` is 12,500. Any other text after the number is dropped whole, as in `5m`, `45%`, `21.5 °C` or `1.5GB`, if it's the same in more than half of the values that have any; a value with different text doesn't fit |
| `percent` | Percents, and bare numbers as percents, for a column such as `cpu_pct` |
| `duration` | [Durations](#durations). For bare numbers, give their unit instead |
| `filesize` | [Sizes](#sizes), with `7B` as 7 bytes and `100Mb` as megabytes, and bare numbers as bytes |
| A unit, such as `ms`, `min` or `KiB` | Bare numbers in that unit. A value with a unit of its own keeps it |
| `datetime` | ISO 8601 dates and times, and times of day, such as `10:30:00`, on today's date, as Nushell's `into datetime` reads them. (The [Outcome](#outcome) changes this for times with no date.) |
| `unix`, `unix-ms`, `unix-us` or `unix-ns` | Bare numbers as [Unix times](#unix-times), in seconds, milliseconds, microseconds or nanoseconds |
| `bool` | `true` and `false`, `yes` and `no`, `on` and `off`, and `1` and `0` |
| `string` | Text as written, so that a numeric code, such as an exit status, can name a color or a series |

`number`, `duration`, `filesize`, `datetime`, `bool` and `string` are the
names `--explain` prints, which are Nushell's. The others say how to read
the values: `percent` gives numbers, a unit gives durations or sizes, and
`unix` and the rest give datetimes. The units are the ones a column's
[name](#units-from-names) can end in, and `B`. They don't include `m`, since
`dist=m` may mean meters, so the error for it suggests `min` or `number`.

- **It takes several columns,** with commas between them, as `--y` does:
  `--type dist=number,took=ms`. In Nushell it also takes a list,
  `--type [dist=number took=ms]`, and in bash it can be repeated; Nushell
  keeps only the last of a repeated flag. The last `=` divides the column
  from its type. One spelling works in both, so a warning can print it, with
  quotes around a name with spaces: `--type 'Duration (ms)=number'`.
- **It decides alone.** The column's name and `--no-detect-types` don't
  change it, and the column gets no warning about its other meanings. The
  chart then picks columns as usual, by their new kinds, and `--explain`
  says where the kind came from: `took: duration (ms, from --type)`.
- **Every type but `number` reads a value the same way whatever the values
  beside it,** so a script gets the same readings from any rows it draws.
  `number` looks at the rest of the column for the text it drops and for
  [decimal commas](#less-common-formats), so its readings can change with
  the rows if the column mixes texts, such as `5m` and `10 km`, or has
  decimal commas.
- **Times of day drawn on today's date get a warning,** since the data
  doesn't say which day they're from. If two neighboring rows are more than
  12 hours apart, the times may pass midnight and come from two days, so the
  warning says that too:

  ```text
  at has times with no date, so they were drawn on today's, 2026-12-22.
  They may pass midnight on line 5, from 23:59:50 to 00:00:10: add dates if so.
  ```

  (The [Outcome](#outcome) keeps only the part about midnight.)
- **Values that don't fit are gaps.** If the chart draws the column, a
  warning names them and says where the first is, as for
  [malformed data](#malformed-data). So `--type day=datetime` is all it
  takes to draw a column with a bad value. With no value that fits, it
  fails.
- **A row that can't be drawn without the value is left out.** In a line
  chart, that's one whose x doesn't fit, just as a row with an empty x is
  left out today. In a timeline or flame chart, it's one whose start, end or
  length doesn't fit. An empty end still means the span is running.
- **It fails for a mistake in the flag:** a column that isn't in the table,
  one given two types, or a type that isn't one, with help that lists the
  columns or the types.
- **A column Nushell typed as a duration, a size or a datetime keeps its
  type.** Giving it another kind fails, with the Nushell line that converts
  it, such as `update took { into string }`. So does giving any type to a
  column the module declares [mixed](#what-text-is-read-as), such as
  `[2sec, 150]`. One of numbers and text, such as `[150, "1.5s"]`, can be
  given a type.

### Malformed data

As the [principles](../../principles.md#surface-anything-odd) ask,
`render` surfaces anything odd in the data it draws, rather than silently
guessing what the data meant, repairing it or leaving it out. A value is
*malformed* when it doesn't read as the kind its column
[mostly is](#what-text-is-read-as): `2026-13-45` among dates, `error`
among numbers, `150` beside `1.5s` and `2s`, a duration over about 292
years or a size over about 9.2 EB, which Nushell's can't hold, among
others of its kind, or a [Unix time](#unix-times) out of a datetime's
range. Text in a column the Nushell module declares a type for is
malformed the same way, unless it's a word for a missing value; today
`bad` in a column of durations is a gap, with no warning.

Empty cells, words for missing values, JSON records and Nushell rows
without a column, a timeline's states, and any value in a column of text
aren't malformed. A flag that takes text, such as `--by`, `--color` or
`--name`, reads its column as written, as a timeline's states are, so
that column has none either. A bar, column or pie chart's `--x` does too, but
with a warning if the column is mostly dates or numbers, since one bad value
then makes them all text, in the table's order.

What `render` does with a column with malformed values depends on how the
chart came to use it:

- **When `render` picks the columns,** it doesn't pick the column. If it
  would have picked it had those values fit, as a line chart would a
  column of numbers, a warning under the chart says why it left the
  column out. Otherwise the column is ignored, as columns the chart
  doesn't need are, and listed with `--verbose`. When the chart can't
  draw without the column, as a flame chart can't without an end, the
  error names the column and its values too, rather than only saying
  there's no end. Today such a column is text, so it's left out, or splits
  a line chart's lines as text does, with a warning only when a few words
  without digits are all that keep it so. (A few such columns still split
  lines: see the [Outcome](#outcome).)
- **When a flag names the column,** such as `--x day` or `--start`,
  `render` fails, as today, but names the values. A flag naming a column
  of text, which isn't mostly any kind, fails as today.

The warning or error names the column, counts its malformed values and
lists the three most common at most, and says where the first is: its
line in CSV and JSON Lines, counted from 1 as editors count them, the
header included, or its row in a JSON array or a Nushell table, counted
from 0 as Nushell counts them. Then it gives the
[flag](#saying-what-a-column-holds) that draws the rest, in place of the
Nushell cleanup today's hint suggests, as in:

```text
day was left out: 1 value isn't a datetime, on line 4: 2026-13-45.
To draw the rest: --type day=datetime
```

Rows and spans that don't fit are drawn without what doesn't fit, with a
warning, rather than failing:

- **A CSV row with more fields than the header** keeps its first fields
  and leaves out the rest, as today.
- **A CSV row with fewer fields than the header** has gaps in its missing
  fields, as in pandas and polars, now with a warning, since a comma left
  out would also shift the fields after it. Today there's none.
- **A span that ends before it starts,** by its end or by a negative
  length, is left out, as today. A negative length is checked before
  it's added to the start, so a span `-1ns` long is left out too; today
  it's too short to move the end, and draws with no warning.

Each warning counts the rows and gives the line or row of the first, as
today's for long rows does. JSON that's cut off and CSV that can't be read
fail, as today.

When a flag such as `--x` names a column, `render` fails as DuckDB, pandas
and polars do when a column's type is given, and like DuckDB names the
value and its line. `--type` then does what their options to go on past
errors do. DuckDB doesn't convert columns a query doesn't read, as
`render` ignores those a chart doesn't use. pandas keeps a column with a
bad value as text, as `render` does today, and Kusto makes the value null.
None of them picks columns, so none needs the warning. With rows, `render`
differs from all three, which fail on long rows by default: like polars'
`truncate_ragged_lines`, it keeps a long row's first fields, but says so.

### Units from names

Today, a number named with a duration unit is a duration only as a span's
duration. This RFC reads names when detecting types, so the column is a
duration or a size in every chart, and in `--explain`, as `took_ms:
duration (ms, from its name)`. Names apply to numbers from any input: JSON
numbers, Nushell's ints and floats, dataframes, and text read as numbers.
They're kept as floats, as every number is today, so the 292-year and
9.2 EB limits of text don't apply to them.

A name has a unit when it ends in one, in any case, and the unit starts a
word of the name: after `_`, `-`, `.` or a space, or at a capital letter,
as in `took_ms`, `durationSeconds`, `rss_kB` and `heapMiB`. The end is
matched before the name is split into words, so `heapMiB` ends in `MiB`,
not `b`. A unit in brackets at the end counts too, as in `Duration (ms)`,
`Size [MB]` and `time (s)`, as spreadsheets' headers write it and spans
read it today. Durations take every unit in the table above but `m`, `d`
and `week`, which more often name meters, a diameter or a week of the
year, as in `iso_week`; that adds `nsec`, `usec`, `μs`, `msec`, `wk`, `wks`
and `weeks` to the units spans read today. Sizes take `bytes`, `kb` to `eb`
and `kib` to `eib`, where `kb` is 1000 bytes, as in values. A name has no
unit when:

- **It's only the unit,** except for `ms`, `ns`, `bytes`, `nanoseconds`,
  `microseconds`, `milliseconds`, `seconds`, `minutes`, `hours`, `days`
  and `weeks`. Shorter words alone may be something else, such as `us`.
- **It's a rate:** the word before the unit is `per`, another unit of time
  or size that values take, such as `b` or `mb`, or a unit of length or
  volume: `mm`, `cm`, `m`, `km`, `ft`, `mi`, `ml` or `l`, as in
  `requests_per_s`, `read_mb_s` and `wind_m_s`. `in` before the unit
  isn't a rate: `duration_in_ms` is a duration. `/` doesn't start a word,
  so `rxpck/s` has no unit either.
- **It's a [Unix time](#unix-times),** which is checked first.

Some names end in a unit by chance. Those that end in `min`, `h` or `hr`
most often do: `temp_min` may be a minimum, `bbox_h` a height and
`avg_hr` a heart rate in fitness exports. They're read as minutes or
hours, as spans read them today, but with a
[warning](#values-with-more-than-one-likely-meaning), one for each column
the chart draws, that says so and gives the flags that settle it, as in:

```text
temp_min was read as minutes, from its name, but may be a minimum.
If it's minutes, add --type temp_min=min; if not, --type temp_min=number.
```

`took_min` and Unix times such as `ts_min` get the warning too. Other
units in names get none, since names such as `took_ms` and `size_bytes`
have one likely meaning, and a warning on each would bury the ones that
matter. So `hour_of_day` reads as days and `ops_s` as seconds, without a
warning, until the user gives their type, as with
`--type hour_of_day=number`.

The [Outcome](#outcome) changes this for some names: `temp_min` beside a
`temp_max`, and `hour_of_day`, are plain numbers, and a duration that's likely
to be a Unix time gets a warning.

#### Unix times

Numbers are Unix times, counted from 1970-01-01 in UTC, and so datetimes,
when their names have:

- the word `unix`, with nothing after it but an optional `time`, `ts`,
  `timestamp` or `epoch`, then an optional unit, as in `created_unix`,
  `ts_unix_ms` and `startTimeUnixNano`;
- `epoch` directly followed by a unit, as in `epoch_ms`; or
- `ts`, `timestamp`, `date` or `at` directly followed by a unit, as in
  `timestamp_ms`, `ts_ms` and `created_at_ms`. Prometheus names Unix
  times this way, as in `_timestamp_seconds`. Any unit counts, so
  `ts_min` is minutes since 1970, with the warning for names that end in
  `min`, and `date_day` days since 1970.

The [Outcome](#outcome) changes this, the `epoch` rule and the table's row for
these names: only seconds and shorter units make a Unix time, so `ts_min`,
`ts_hour`, `date_day` and `epoch_day` are plain numbers. And in a column named
like `ts_ms` or `start_ms`, the size of the numbers says whether they're Unix
times.

The units are those of names, and `nano`, as OpenTelemetry writes it. With
no unit, they're seconds. A value may have a fraction in any unit. `time`
alone doesn't make a Unix time, since `response_time_ms` and
`elapsed_time_ms` are durations.

Unix times are drawn in the local time zone, as ISO times with an offset
are, and kept to the microsecond. Integers, in JSON or in text, are
converted exactly, so nanoseconds since 1970, which are too large for a
float to hold to the nanosecond, keep their microseconds. A value out of a
datetime's range is [malformed](#malformed-data), so `render` doesn't pick
the column, and warns if it would have, and a flag naming the column
fails. That's most often a wrong unit: milliseconds in `ts_s` read as
seconds fall around the year 59,000, past `render`'s last year, 9999, so
the message asks whether the unit is right, and gives the flag to change
it, `--type ts_s=unix-ms`.

| Name | Read as |
|---|---|
| `created_unix`, `unix_time`, `ts_unix` | Seconds since 1970 |
| `ts_unix_ms`, `epoch_ms`, `epochMillis`, `timestamp_ms`, `created_at_ms` | Milliseconds since 1970 |
| `startTimeUnixNano`, `time_unix_nano` | Nanoseconds since 1970 |
| `ts_min`, `ts_hour`, `date_day` | Minutes, hours and days since 1970 |
| `unix_socket_count`, `epoch`, `epoch_time`, `timestamp` | Numbers |
| `response_time_ms`, `process_start_time_seconds` | Durations |

`epoch` alone is a training round in machine learning logs, and
`epoch_time` may be how long one took. This stays within the architecture
RFC's rule: the name gives the unit, never the size of the numbers.

### Offsets in timelines and flame charts

A span's start and end may be durations, which are offsets from the start
of a run, instead of datetimes, as trace viewers such as
[Perfetto](https://github.com/google/perfetto/blob/main/ui/src/core/timeline.ts)
and
[speedscope](https://github.com/jlfwong/speedscope/blob/main/src/lib/file-format-spec.ts)
show them. They can be Nushell durations, text
durations, or numbers named with a unit, as in `start_ms` and `end_ms`.
Clocks such as `00:01:30` are offsets too if they have seconds and the table's
first start is under `01:00:00`, and are otherwise
[times of day](#settled-while-building-offsets-and-ticks).
`--start` and `--end` take any of them, such as `offset_ms`. Start and end
words, which match anywhere in a name, as today, matter only when picking.
`started_at_ms` is a Unix time, so it's a datetime. (The [Outcome](#outcome)
changes that: the size of its numbers decides. It also changes where the axis
starts and which dates are read as empty, and adds start and end words.)

- **Start and end are both datetimes or both offsets;** a mix fails, saying
  which is which. A span's length, given with `--duration` or picked, works
  with either. A span that ends before it starts, in datetimes or in
  offsets, is left out with a warning, as [above](#malformed-data).
- **Picking columns:**
  - `--start`, `--end` and `--duration` come first, and `--start` and
    `--end` now take durations too. When only one of `--start` and `--end`
    is given, the other is picked of the same sort, a datetime or an
    offset.
  - A datetime named like a start, such as `started_at`, makes the times
    datetimes, as today.
  - Otherwise, a duration named like a start and one named like an end,
    such as `start_ms` and `end_ms`, make them offsets, ahead of other
    datetimes, such as `logged_at`. Beside a datetime, their names must
    [match](#settled-while-building-offsets-and-ticks).
  - With no datetimes, a duration named like a start makes them offsets
    too. Its end is another duration, the span's length; or else, in a
    timeline, as today, the next change of state.
  - Otherwise the times are datetimes, as today, so `cold_start_ms` beside
    a `timestamp` doesn't make them offsets.
  - A duration named like a start or an end isn't picked as a span's
    length, though `--duration` can still give one. The
    [exception](#settled-while-building-offsets-and-ticks) is an end, if no
    column named like an end has datetimes and no offset start goes with it.
- **The x axis is a duration axis,** like a line chart's when its x is a
  duration, from the earliest start to the latest end, labeled in a unit
  picked from its largest value, as a line chart's is. Its title has no
  time zone.

Chrome's complete events (`"ph": "X"`) have `ts` and `dur` in
microseconds, with no unit in their names, and `ts` isn't named like a
start. With `--start ts --type ts=us,dur=us`, or renamed `start_us` and
`dur_us`, they draw as a timeline. Flame charts need a path, or ids and
parents, which the events don't have.

### Ticks below a second

Datetime axes tick every second at the finest today, labeled like
`10:00:01`. They get steps of 1, 2, 5, 10, 20, 50, 100, 200 and 500 ms
too, picked for the chart's width as today, so a narrow chart of a few
seconds may still tick every second. With a step under a second, labels
show seconds with as many decimals as the step needs, as in
`10:00:00.25`. This applies to every datetime axis: timelines', flame
charts' and line charts'. Plans keep times in milliseconds, so ticks go
down to 1 ms; shorter traces are better drawn as offsets. d3's
[time scale](https://d3js.org/d3-scale/time) ticks below a second in the
same steps, labeled like `.250`.

### Units and axis titles

- **Linear axes get more units:** `ns` below 1 µs, `µs` below 1 ms, and
  `day` from 2 days, beside today's `ms`, `s`, `min` and `h`, so a latency
  of 300 µs isn't labeled `0.3 ms`. The options RFC already adds `µs` and
  `ns` to log axes' labels.
- **A unit read from a name is dropped from the name in titles and
  legends,** since the axis may use another unit: `took_ms` drawn in
  seconds is titled `took (s)`, not `took_ms (s)`. When a panel's measures
  are named in its legend instead, beside a title of `(s)`, the legend says
  `took`. The `_`, `-`, `.` or space before the unit goes too, and an `in`
  before that when a word comes before it, so `duration_in_ms` and
  `durationInMs` are titled `duration (s)`, and `in_ms` is titled
  `in (s)`. A unit in brackets goes with its brackets, so `Duration (ms)`
  is titled `Duration (s)`. A name that's only a unit, such as `ms`, and a
  Unix time's name are kept whole, and so are names that would read the
  same once their units are dropped, such as `latency_ms` and `latency_s`
  in one chart. `--y-title` and `--x-title`, from the options RFC, replace
  the title.

### Ranges on columns named with a unit

The options RFC sets ranges on numbers named with a unit, such as
`took_ms`, by bare numbers, as in `--y-max 2000`. Once they're durations, a
bare number other than `0` sets the numbers' panel instead. A bare `0`
still sets every kind not given a value of its own, as the options RFC
says, percents included, and never warns.

- **When the chart has no numbers,** the options RFC's warning for a range
  that matches no panel applies, and names the unit from the column's
  name, or else the panel's: `--y-max 2000 matches no panel; took_ms is in
  milliseconds, so try --y-max 2000ms`.
- **When the chart also has plain numbers,** the range sets their panel,
  as the user may mean, and `--verbose` gives the same hint, in case they
  meant the durations.

That paragraph of the options RFC is superseded, and says so.

### Opting out

`--no-detect-types` turns off names too, so text stays text and numbers
stay numbers, whatever they're named. That includes spans' durations,
which read names today. [`--type`](#saying-what-a-column-holds) gives one
column's type, with or without it.

The Nushell module sends `--no-detect-types` for dataframes today, so their
text stays text. It sends them as it does other tables instead, so their
names apply and the text they hold is read. `polars into-df` stores
Nushell's durations and sizes as integers, and `polars into-nu` gives them
back as integers, so a dataframe's duration column reaches `render` as a
number, and reads as a duration only if its name has a unit. Casting it
to a duration in polars, as with `polars cast duration<ns> took`, keeps it
a duration.

### In the plan

- **Line charts** already store each measure's kind and unit, with its
  values in that unit, so a duration read from text or a name plans as a
  Nushell duration does. Percents are numbers with a new unit, `%`, shown
  in `--explain` as `cpu: number (%)`.
- **Timelines and flame charts** store times as milliseconds since 1970,
  in floats, and a datetime format for their labels. With offsets, they
  store milliseconds from 0, still in floats so microseconds are kept, and
  a duration unit instead of a datetime format, with a field saying which.
  It defaults to datetimes, so plans saved by an older `render` draw the
  same.
- **New units and labels below a second** are new values of the plan's
  fields, which older plans don't use.

`--help`, the [skill](../../../skills/render-press/SKILL.md) and the README
say what's read, what warns, what's malformed, and what `--type` takes. The
skill's limits on `150ms` and Unix times, and its first step's advice to
convert them, go.

### In the code

Type detection is one file today, `src/plan/typed.rs`. It becomes a folder,
`src/plan/types/`, with a file for each kind's formats, one for names, one
for `--type` and one that decides each column's kind. Its interface stays
one function, from a table and the options to typed columns. The parsers for
durations and sizes are the ones flags use.

Charts see each column's kind and values, but not the format they were
written in, as the [picking RFC](../2026-12-22-picking-columns/README.md)
decided. So a new format is a change to one file here and new rows in the
table of test cases, and no chart changes. A typed column also marks which
gaps were values that didn't fit, for the rows a chart leaves out.

### For the charts that come next

The RFCs for
[bar, column and pie charts](../2026-12-21-bar-and-pie-charts/README.md)
and [area and scatter charts](../2026-12-22-area-and-scatter-charts/README.md)
rely on these rules:

- Strings stay strings; a column of numbers isn't a category because its
  values repeat.
- Words for missing values are gaps only in columns of another kind, so a
  category named `unknown` is kept.
- Durations and sizes read from text or names add up as Nushell's do,
  unless named like rates, ratios, averages, percentiles, minimums or
  maximums, such as `avg_ms`, `p95_ms` and `max_mem`, as the bar charts RFC
  says. A unit at the end of a name is a unit, not a minimum, so `took_min`
  is minutes, with the warning for names that end in `min`, and adds up,
  and `min_took_ms` doesn't. Percents don't add up, as ratios don't.
- Values with [more than one likely meaning](#values-with-more-than-one-likely-meaning)
  are read as the likeliest, with a warning, so a bar chart of views
  written `12.5k` draws them as sizes, with a warning whose fix,
  `--type views=number`, makes them counts.
- `--type` works for every chart, so a chart needs no flag of its own for
  how a column is read. `--type code=string` makes a number a category.
- Picking leaves a column with [malformed](#malformed-data) values out,
  with a warning if the chart would have picked it, and a flag naming it
  fails. A column of text has no malformed values, and a flag that takes
  text, such as a category's, reads its column as written, so a category
  is never malformed.

### Checking it

- **One table of cases, from every input.** A new `tests/types.rs` holds
  cases of cells and the kind and unit they read as, such as `["1.5s",
  "1m30s", ""]` as a duration, and `1,500ms` as 1500 ms. Each case is
  written as CSV, a JSON array, JSON Lines and the module's typed JSON,
  and `--explain` must give the same kind for all of them.
- **Flags and cells read alike:** the same table's durations, sizes and
  percents, passed as `--y-max`, set the same value. Flags also take
  `500B` as bytes, `100Mb`, `+1s` and `1e3ms`, which cells don't, and
  don't take thousands separators or words for missing values.
  `--y-max 5m` and `--y-max 12K` set the panel of durations and of sizes,
  with no warning when the chart has one, and the warning for a range
  that matches no panel, saying how they were read, when it doesn't.
- **Text that stays text,** in the same table, in columns of their own:
  `1,2,3`, `05:23`, `1h, 30m`, `5m ago`, `+1s`, `1s -5s`, `1min -59sec`,
  `1.2kB / 648B`, `45%` beside `0.5`, `5mi`, `720p`, a column of only
  `unavailable`, and RFC 2822 dates and `01/02/2026`, until a later RFC
  reads them. The [less common formats](#less-common-formats) are rows
  here too, as they're read today, until each one's commit changes its row.
  Read, by contrast: `-1min -59sec`, ` 1` beside `2`, and `128Mi`, with no
  warning.
- **Values with more than one likely meaning:** each in the table of
  [them](#values-with-more-than-one-likely-meaning), in a column alone,
  which warns once, and beside a value that settles it, which doesn't warn:
  `5m` beside `45s`, `10:30:00` beside `25:00:00`, and `12K` beside
  `1.5GB`. Also `5m` and `10m` beside `2` as minutes, with `2` malformed;
  `5m` beside `12K` and `2K` as sizes, with `5m` malformed; and `512`
  beside `1.5M` as bytes, from every input. Each flag a warning gives,
  run on the same column, gives the reading the warning says and stops the
  warning, and does on any one row whose value fits; only
  `--type at=datetime` brings one of its own, about today's date. `1,234`
  beside `1,5` warns, and the Nushell line it gives, run in
  `tests/nushell.nu`, stops that.
- **`--type`:** each type with values it reads, from every input;
  `12.5k`, `12K`, `5m`, `21.5 °C` and `45%` as `number`; `5m` beside
  `3s` as `number`, which fails, since neither text is in more than half;
  `0.5` beside `45%` as `percent`, which is 0.5%, and `512` beside `1.5GB`
  as `filesize`, which is 512 bytes; `1.5GB` as `number`, which is 1.5;
  times of day as `datetime`, with the warning, and past midnight with the
  newest row last and first; a unit with
  bare numbers and with values that have their own; values that don't fit, as
  gaps with the warning, and none that fit, which fails; a span's bad end,
  which is left out, beside an empty one, which is still running;
  `took_ms=number`, which isn't a span's length; each mistake in the flag; a
  name with spaces, commas between columns, and a `=` in a name; a Nushell
  list and a column Nushell typed, in `tests/nushell.nu`; with
  `--no-detect-types`; and `--type day=datetime` where `--x day` alone
  fails.
- **Misreads we accept** are cases too, so a change to them shows:
  `80,443` as a number, `100mb`, which may be megabits, as megabytes, and
  `du -h`'s binary `1.5G` as 1.5 GB.
- **Malformed data,** from each input, the Nushell module's declared
  types included: the table's text that stays text, among values of a
  kind, such as `5m ago` among numbers and `1min -59sec` among durations, and
  `2026-13-45` among dates, `0.5` among percents and `150` beside `1.5s`
  and `2s`; a duration over 292 years among durations; and Unix times out
  of range. Each in a column the chart would have picked, which warns and
  isn't picked; in one it wouldn't, such as when `--x` and `--y` name
  others, which is ignored; in a column named by a flag, which fails, naming the
  values and the line or row of the first; and in a column named by a
  flag that takes text, such as `--by`, which draws as written. A bad
  value first, as in `bad,1,2`; exactly half, as in `1,bad`, which is
  text; and two kinds over half, as in `0,1,2s`, numbers, and
  `0,0,0,1.5s,error`, durations. Words for missing values and cells of
  only spaces stay gaps. A timeline whose end column is left out draws
  state changes, with the warning, and a flame chart fails, naming the
  column.
- **Rows and spans that don't fit:** CSV rows with more fields than the
  header, and with fewer, which draw gaps; and spans that end before they
  start, by their end and by negative lengths down to `-1ns`, in
  timelines and flame charts. Each warns, giving the line or row of the
  first, counted in CSV with blank lines and quoted fields across lines,
  and in JSON Lines with blank lines.
- **Native values:** JSON numbers, bools and nulls; `[1, "2"]` as numbers,
  `[0, "1.5s"]` as durations, `[150, "1.5s"]` as mixed, and
  `[21.5, "unavailable"]` as a number with a gap; typed JSON with each
  declared type; and Nushell end to end, in `tests/nushell.nu`, with each
  of its types, including the sizes and bools missing today, durations
  beside `unavailable` under a name such as `elapsed_ms`, `[2sec, 150]` as
  mixed, and `--no-detect-types`.
- **Round trips through Nushell:** a Nushell table with each kind Nushell
  has but datetimes, written with `to csv` under Nushell's default
  settings, gives the same kinds, units and roles in `--explain` as the
  table itself, and the same values to within what `to csv` rounds off,
  such as sizes to one decimal. It includes negative durations of more
  than one part. Datetimes join it when their format is read.
- **Round trips of random values,** as Go's and jiff's tests do: a property
  test, with proptest as a new dev-dependency, writes random durations and
  sizes in each format and unit, reads them back, and checks they're the
  same to within what the format holds. Fixed cases cover the edges: `0`,
  the largest and smallest values, fractions on each part, and Unix times
  in nanoseconds a nanosecond apart across a microsecond.
- **Against other readers:** a test runs the dev shell's `nu` on a batch
  of the random values in Nushell's formats, three-part clock text
  and bare suffixes included, which must read as
  `into duration` and `into filesize` read them, to within Nushell's
  rounding of floats, except negative durations of more than one part,
  which Nushell reads wrongly, `B` without a space, which this RFC leaves
  as text, and a lowercase `m`, which Nushell reads as megabytes and this
  RFC as minutes. In the formats jiff reads, they must read
  as jiff reads them, except where this RFC differs from jiff on purpose.
- **Real files:** a few public or synthetic files in `tests/fixtures`, as
  DuckDB keeps, such as a Home Assistant history with `unavailable`, an
  OpenTelemetry trace with Unix times in nanoseconds, and Go and docker
  output with durations and sizes, each with the kinds it should read as.
- **Names:** a test in `names.rs` of names and the kind and unit each
  gives: those that give none, such as `hour`, `requests_per_s`,
  `rxpck/s`, `read_mb_s`, `unix_socket_count`, `epoch`, `timestamp`,
  `iso_week` and `s`; units in brackets,
  such as `Duration (ms)`, `Size [MB]` and `time (s)`; Unix times, such as
  `timestamp_ms`, `created_at_ms` and `ts_hour`; `temp_min`, `bbox_h`,
  `avg_hr` and `took_min` as durations, and `ts_min` as a Unix time, each
  with the warning for names that end in `min`, `h` or `hr`; the misreads
  we accept, `hour_of_day`, `ops_s` and `process_start_time_seconds`, as
  durations, and `took_hour`, all without it;
  those today's rule splits
  wrongly, such as `heapMiB` and `rss_kB`; and titles and legends of names
  that read the same without their units, such as `latency_ms` and
  `latency_s`.
- **Each kind in each role:** for each chart, a test of each kind in each
  role that takes it, and of the error for each kind that doesn't. Line
  charts: x as a datetime, number, duration (untested today), percent and
  Unix name; y as a number, duration, size, bool and percent. Timelines and
  flame charts: starts and ends as datetimes, offsets, Unix names and a
  mix; durations as durations, named numbers and text; offsets picked
  beside another datetime, but not `cold_start_ms` beside `timestamp`, and
  with only `--start` or `--end` given; and a sensor's states of numbers
  and `unavailable`, drawn as written.
- **Units and ticks:** tests of the thresholds that pick a duration's and a
  size's unit, at each boundary, and of datetime ticks and their labels for
  axes from under 1 ms to 10 seconds long, at several widths, including
  axes that cross a whole second.
- **Ranges, warnings and plans:** bare numbers, `0` and values with units
  in `--y-max` on a column named with a unit, with and without plain
  numbers beside it, giving the warning or the `--verbose` hint; the
  missing-value warning, one for each column drawn; percents'
  panels and their split at 10 times; and a plan saved before this RFC,
  which must draw the same.
- **Dataframes:** the polars plugin added to the dev shell, at the same
  version as Nushell, and tests that each of a dataframe's types plans as
  the Nushell value `polars into-nu` gives for it, text included.
  `polars into-df` stores Nushell's durations and sizes as integers, so
  tests cast them to a duration type first, and the docs say so.
- **Snapshots** of the CI runs line charts change, since `duration_s` and
  `median_s` become durations, and new ones of Nushell durations in
  microseconds and of ISO times a few seconds apart, with before and after
  screenshots in the pull request.

### Delivery

This builds on the options RFC's parser, and on the module that picks
columns, which the [picking RFC](../2026-12-22-picking-columns/README.md)
decided to build first. So it starts once both are merged. It comes in five
pull requests, in this order, each in commits that pass `tools/check.nu`,
with a GPT review of each:

1. **`--type`:** first the table of cases, from each input, with what
   `render` reads today, and the dataframe tests, so each later commit
   changes rows of the table. Then the flag, so that later warnings can name
   it. It has every type but two: `percent` comes with percents in the third
   pull request, and `bits` with `100Mb` in the fifth. It reads durations
   and sizes with the options RFC's parser as it is, and later formats as
   they're added. The readers keep each row's line, for the warning about
   values that don't fit; spans don't read a unit from the name of a column
   the flag gives a type; and the Nushell module declares a column's type
   from its values that aren't text.
2. **Malformed data and names:** malformed values in today's kinds, with
   words for missing values, so that `NA` among numbers is a gap rather than
   malformed, and spaces around values; and the warnings for short CSV rows
   and short negative lengths. Then names in every chart: the rule,
   Unix times, titles, the new axis units, the range warning,
   `--no-detect-types` and dataframes, with the warning for names that end
   in `min`, `h` or `hr`.
3. **Formats:** durations in ISO 8601, Go's and Nushell's formats, words and
   clock text, each with its round trips and comparisons with other readers;
   then sizes and bare suffixes, percents and thousands separators. Each
   value with more than one likely meaning gets its warning as it's added.
4. **Offsets and ticks:** offsets in timelines and flame charts, and ticks
   below a second.
5. **[Less common formats](#less-common-formats),** with a commit for each
   one we have real data for.

Each pull request updates `--help`, the skill and the docs for what it
changes.

## Room for later

- **Dates in more formats,** in their own RFC: RFC 2822, which Nushell's
  `to csv` writes, so that datetimes read back from CSV; Go's default
  format, which docker writes as `CreatedAt`; and formats whose order
  varies, such as `01/02/2026`. It needs tests across many real formats to
  find those that read two ways, and a decision on how such a column
  warns. The principles now lean towards reading the likeliest order with
  a warning, as this RFC reads `5m`, rather than failing. DuckDB, which
  settles the order from the data, is the model to start from. `--type`
  could then take an order, such as `dmy`.
- **CSV separated by `;`,** as spreadsheets write it where the decimal point
  is a comma. Decimal commas are of little use before it.
- **Fuzzing the parser,** parsing, writing and parsing again, as jiff does,
  if the property tests miss cases.
- **Kubernetes's CPU quantities,** such as `250m`, which this RFC reads as
  minutes, with a warning, and `--type cpu=number` as 250: a column named
  like `cpu` could read them as thousandths of a core instead.
- **Months and years in words,** such as `3 months`, read as ISO 8601's
  would be.
- **Prometheus names that end in `_total` or `_sum`,** such as
  `node_cpu_seconds_total`, whose unit is the word before.
- **Chrome's begin and end events,** `B` and `E`, paired into spans.
- **Percents named so,** such as `cpu_pct`, whose values may run from 0 to
  1 or from 0 to 100. For now, `--type cpu_pct=percent` reads the second.
- **Offset axes labeled from the first start,** when the origin is
  arbitrary, as in Chrome's traces.

## Alternatives

- **Reading only Nushell's formats,** as `into duration` does: simpler, but
  Go's `1.5s` is common in logs, and Nushell itself can't read it.
- **Building on jiff's friendly format,** with a check of this RFC's rules
  before it: jiff is well tested, but the check, which would reject what
  jiff reads but this RFC doesn't, such as `+1s` and `1h, 30m`, and catch
  what it reads differently, such as `1,500ms`, would
  take most of a parser, and the fractions and bare `0` jiff doesn't read
  would still need code of their own.
- **A fraction only on the last part,** as jiff reads: `1.5hr 30min` and
  `1.5h30m`, which Nushell and Go read, wouldn't be.
- **A `-` only before the first part,** as Go and jiff read it:
  `-1min -59sec`, as Nushell 0.118's `into string` writes it, would stay
  text, so newer Nushell's CSV wouldn't read back.
- **Correcting a column only by renaming or rewriting it,** as this RFC first
  said, in place of `--type`: no new flag, but the warnings gave long
  Nushell lines, none of them of use in bash, and a column named by chance,
  such as `temp_min`, had to be renamed to be drawn right.
- **The type beside the column, in the flags that name columns,** as in
  Altair's `x='name:Q'`: shorter when a flag already names the column, but
  most commands name none, and a `:` is common in names.
- **A flag for each question,** such as `--time-unit` for Unix times and
  `--no-units` for names: more flags to know, each for the whole table.
- **`--type` failing on a value that doesn't fit,** as DuckDB, pandas and
  polars do: a user who gives a type may want to know at once that it's
  wrong. But the warning says so too, and with a failure, drawing a column
  with one bad value would need a second flag or a cleanup.
- **`percent` and `filesize` reading bare numbers only when no value has a
  unit,** since `0.5` beside `45%` may be a fraction. But then the same
  `0.5` would be a gap or a percent, depending on the rows drawn.
- **All formats at once,** with the less common ones among the rest: the
  largest pull request would hold formats nobody has asked for.
- **Keeping values with more than one likely meaning as text,** such as
  `5m`, `12K` and `10:30:00`: nothing would be misread, but nothing would
  draw either, and the principles prefer a guess that says how to correct
  it.
- **Warning about every such value,** even when the column settles it:
  a column of timeouts written by hand, as Go and Prometheus read them,
  would warn whenever one is a whole number of minutes, though beside
  `45s`, `5m` can't be meters. A script that draws only some of the rows
  can settle it with the warning's flag.
- **Bare suffixes as binary sizes,** as GNU's `ls -h` and `du -h` write
  them: their sizes would read exactly, but Nushell reads them as decimal,
  as GNU's `--si` writes them.
- **Bare suffixes as counts,** as in `12.5k` views: as common, and either
  reading draws the same shape, but Nushell reads them as sizes, and the
  warning's flag makes them counts.
- **`7B` as bytes,** as Nushell reads it: the sizes of language models,
  and `1.2B`, would read as a few bytes.
- **Reading `Mb` as megabits,** as its `b` says: Nushell and the options
  RFC's flags read it as megabytes. Warning about `mb` and `kb` too would
  be noise, since those are more often bytes, as in Elasticsearch's `5.1kb`.
- **Clock text as times of day,** as DuckDB reads `10:30:00`: `render`
  has no time-of-day kind, and the durations `ps`, Slurm and Kusto write
  would stay text.
- **Two parts alone, such as `05:23`, as minutes and seconds:** a column
  of them may as well be times of day, and nothing in it would say which.
- **`mi` in any case as MiB,** as Nushell reads it: `5mi` is also 5 miles.
- **Reading only empty cells as missing,** as polars and DuckDB do: one
  `unavailable` would be malformed, so a sensor's column would be left out
  of the chart.
- **Reporting words for missing values only with `--verbose`:** they're a
  normal way to write a gap, and the chart shows it, but a warning says why
  a line breaks, and shows a word that wasn't meant as a gap.
- **Names only for spans, as today:** keeps line charts as they are, but
  the same column means different things in different charts, and the
  skill's advice to name units works only for timelines and flame charts.
- **Fewer units in names,** leaving out `second`, `minute`, `hour`, `day`,
  `min`, `h` and `hr`, which also name a part of a time, a minimum, a
  height and a heart rate: fewer misreads, such as `temp_min`, `bbox_h`
  and `avg_hr`, but names spans read today, such as `took_h` and
  `took_min`, would stop being durations. Today's units were kept, with a
  warning for `min`, `h` and `hr`.
- **No warning for names that end in `min`, `h` or `hr`:** `temp_min`,
  `bbox_h` and `avg_hr` would draw as durations, with nothing to say why
  or how to correct it.
- **A warning for every unit in a name:** `took_ms` and `size_bytes`, the
  most common, have one likely meaning, so most charts would warn for
  nothing, and the warnings that matter would get lost.
- **Requiring `unix` or `epoch` in a Unix time's name:** `timestamp_ms`
  and `created_at_ms` would stay numbers, since some such columns count
  from an arbitrary start, as Chrome's `ts` does, and a wrong guess draws
  1970. Instead, they're read as Unix times, as Prometheus names them.
- **Warning when a duration from a name is longer than 10 years, or a Unix
  time is before 1971,** as a sign the name is wrong: no tool we found
  does either.
- **Names staying on under `--no-detect-types`,** as spans' are today:
  dataframes could keep the flag and still read names, but the flag would
  no longer turn off all guessing.
- **Ranges in the unit of a column's name,** so `--y-max 2000` on `took_ms`
  stays 2000 ms: keeps the options RFC's meaning, but one bare number would
  mean different units for different columns in one panel.
- **Keeping the unit in axis titles,** as in `took_ms (s)`: keeps the
  column's name whole, but reads as milliseconds and seconds at once.
- **Picking the axis's unit from the name,** so `took_ms` is always labeled
  in milliseconds: a run of 90 seconds would be labeled `90000`.
- **Guessing Unix times from the size of numbers:** ruled out by the
  architecture RFC, since milliseconds since 1970 and other large counts
  look alike.
- **Keeping values as written,** as polars does, so ` 1` in hand-written
  CSV such as `1, 2` stays text: spaces that mean nothing would make a
  column text, or its values malformed.
- **Keeping a column with a bad value as text,** as today and as pandas
  does: one bad value would still change a chart without a word, as one
  `2026-13-45` switches a line chart to row numbers.
- **Making bad values gaps without a word,** as Kusto's conversions do:
  the chart would draw, but nothing would say data was left out.
- **Warning about malformed values in every column,** used or not: a
  warning about a column the chart doesn't draw would be noise, so it's
  listed with `--verbose` instead. DuckDB doesn't convert columns a query
  doesn't read either.
- **Failing when picking,** counting a column as needed when only its bad
  values keep it from being picked: it would stop a bad date from
  switching a line chart to row numbers, but would block a chart over a
  column the user never asked for. Picking is a guess already, so leaving
  the column out and saying why is enough.
- **Drawing without the malformed values when a flag names the column,**
  with a warning, as the principles usually ask: the rest of the column
  would draw. But the flag asks for that column, it fails today, and
  DuckDB, pandas and polars fail too when given a column's type. The error
  gives the `--type` that draws the rest.
- **Failing on short rows,** as DuckDB does: it would block rows that only
  leave off empty fields at the end.
- **Reading short rows as gaps without a word,** as pandas and polars do:
  a comma left out shifts the fields after it, which only a warning would
  show.
- **Failing on long rows, or on spans that end before they start,** as
  DuckDB, pandas and polars fail on long rows by default: the principles
  ask for a warning and a chart of the rest, and today's warnings already
  give the line of the first.
- **A share other than more than half,** such as nine in ten: fewer
  columns would be mostly one kind by chance, but a column with many bad
  values would be text, with no word. More than half is the share
  today's hint uses.
- **Only units of a second or shorter after `ts`, `timestamp`, `date` and
  `at`,** so `ts_min`, `ts_hour` and `date_day`, more often a minimum or
  a part of a time, would stay numbers: any unit is read, as in other
  names.

## Costs

- **Numbers named with a unit change in line charts.** They get panels of
  their own, units on their axes and new titles, so the CI runs snapshots
  change.
- **Names that end in a unit by chance are misread,** in every chart now,
  not only in spans: `temp_min` as minutes, and `bbox_h` and `avg_hr` as
  hours, with a warning that gives the flag to fix it; and `hour_of_day` as
  days, `ops_s` as seconds, and `sales_us`, for sales in the United
  States, as microseconds, without one. `took_min` and `took_h`, read
  rightly, warn too.
- **How a value reads, and whether it warns, can depend on the rows
  drawn:** `5m` warns only with nothing like `45s` beside it, and `1,234` is
  1.234 only beside the likes of `1,5`. `--type` settles all but the commas,
  which need a line of Nushell. Missing values and ones that don't fit still
  warn, but only when the rows drawn have some.
- **Unix times' names misread both ways:** a column that counts from an
  arbitrary start but is named like a time, such as Chrome's `ts` renamed
  `ts_us`, or a minimum or a part of a time, such as `ts_min` or
  `ts_hour` for an hour of the day, draws in 1970; and Prometheus's
  `process_start_time_seconds`, named with `time`, reads as a duration.
- **Some names spans read today stop being durations:** names that are
  only a short unit, such as `hour`, `min` and `us`; rates, such as
  `bytes_per_s`; and names of a time with a unit, such as `ts_ms`, which
  are now Unix times.
- **A crowded chart may keep different lines:** a column of `45%`, which
  today stays text and isn't drawn, is now a line, and a percent line
  doesn't add up, so the chart keeps lines in column order, not those with
  the largest totals.
- **Ranges set by bare numbers on columns named with a unit change
  meaning,** with a warning, or with only a note under `--verbose` when the
  chart also has plain numbers. `render` has no other users yet.
- **`--no-detect-types` now turns off spans' names,** and dataframes' text
  and names are now read, so a dataframe column of `"1.5s"`, or of numbers
  named `took_ms`, becomes a duration.
- **Text read as a kind by mistake, without a word:** lists of ports such
  as `80,443` as a number; `100mb`, if it's megabits, as megabytes; and
  `1,500` as 1,500 in a locale that writes 1.5 that way.
  `KB` and `kb` mean 1000 bytes, where Windows and
  JEDEC take `KB` as 1024, and Linux's `/proc` takes `kB` as 1024.
- **Some guesses are wrong, with a warning:** meters and millicores read
  as minutes, counts as sizes, and times of day as durations since
  midnight, until the user adds the warning's flag. `du -h`'s binary
  `1.5G` reads as 1.5 GB, 7% small, with a warning that it may be a count,
  but none that it may be binary.
- **One more flag on every chart,** with a small list of types to learn, and
  a name that could be taken for the type of chart. The warnings print it in
  full, so most users copy it.
- **Five pull requests, after two others,** before everything here works.
- **Charts of Nushell values and ISO dates change a little:** durations
  under a millisecond are labeled in `µs` or `ns`, those from 2 days in
  `day`, and axes of a few seconds may tick below a second.
- **Charts that drew without a word now warn:** those with a column that
  a bad value kept as text, such as one `2026-13-45` among dates, and
  those with CSV rows with too few fields. So do columns that are mostly
  one kind by chance, such as versions mostly like `1.2`, beside `1.2.3`,
  when a line chart would have picked them.
- **A column left out for a bad value can change a chart's shape,** with
  a warning: a timeline whose end column has one bad value draws state
  changes instead of spans with ends.
- **Missing values warn,** so a chart of a sensor that drops out often
  carries a warning.
- **More to try for each cell,** though a column stops trying a kind once
  half its values don't fit.
- **New dependencies for tests:** the polars plugin in the dev shell, and
  proptest.
- **One unit table for flags, cells and names,** larger than the options
  RFC's, to keep in step with Nushell's.

## Outcome

Accepted on 2026-12-22, after two reviews by a panel of models and rounds of
review by a fresh reader. The decisions, some of which changed later the
same day, as the notes after them say:

- **Durations in Nushell's, Go's and ISO 8601's formats and in words,**
  ISO 8601 without years, months or a sign; a fraction on any part; a
  leading `-` negating the whole duration, and no `-` on later parts, so
  `-1min -59sec`, as Nushell 0.118's `into string` writes it, stays text;
  a bare `0`; `m` as minutes only beside another part; and no clock text.
  (Changed below.)
- **Sizes as the panel recommended:** units in any case, `KB` as 1000
  bytes, `B` needing a space unless the column has a larger unit, no bare
  suffixes or `Mi`, and bits read as bytes with no warning. (Changed below.)
- **A parser of `render`'s own,** compared with jiff in tests, rather than
  a check before jiff.
- **Names in every chart,** keeping the units spans read today, `min`,
  `h`, `hr`, `hour` and `day` included, and accepting misreads such as
  `temp_min`, `bbox_h` and `avg_hr`. (Changed below.)
- **Unix times by name:** `unix` and `epoch`, and `ts`, `timestamp`, `date`
  and `at` followed by any unit, in seconds when there's none, with
  fractions; a value out of range keeps the column a number, with a
  warning. No warnings for durations over 10 years or times before 1971.
  (Changed below.)
- **`--no-detect-types` turns off names too,** and the module sends
  dataframes as other tables.
- **Offsets in timelines and flame charts, and ticks below a second,** in
  this RFC, as its third pull request.
- **Percents in a panel of their own,** titled `(%)`.
- **Thousands separators in groups of three only.** (Changed below.)
- **Dates in ISO 8601 only,** with other formats left to a later RFC.
- **Words for missing values as gaps,** with a warning that's always shown
  and that counts them and lists the most common, as today's hint does;
  other words keep a column text. (Changed below.)
- **Values kept as written,** without ignoring spaces around them.
  (Changed below.)
- **Bare numbers in ranges set only plain numbers' panel,** and the options
  RFC's paragraph on `took_ms` points here.
- **The polars plugin in the dev shell,** for the tests.
- **Three pull requests:** tests and names; text, with ISO 8601 durations
  first; then offsets and ticks.

The smaller choices the RFC makes were accepted too: names leaving out `m`,
`d` and `week`; ISO 8601 durations in either case and with a comma before
a fraction; offsets winning over a datetime only with both a start and an
end; `1,500ms` as 1500 ms, with no `+` or exponent in cells; timeline
states drawn as written; percents split at 10 times; units in brackets; a
unit at the end of a name as a unit, not a minimum; and a bare number
beside text with a unit never read through the column's name.

**Malformed data, decided later the same day.** The pull requests above also
follow the [principles](../../principles.md#surface-anything-odd), which ask
`render` to surface anything odd: usually with a warning and a chart of the
rest. A value is malformed when it doesn't read as the kind that more than
half of its column's values read as, not counting empty cells and words for
missing values, which stay gaps; more than half is the share today's hint
uses. The body's [Malformed data](#malformed-data) section has the details.
Two cases that drew without a word now warn, and two that warn today still do:

| Input | Before | Now |
|---|---|---|
| A value that doesn't read as the kind most of its column's values do, such as `2026-13-45` among dates | The column becomes text. One bad date can switch a line chart to row numbers with no warning, and `--x day` fails without naming the bad value | The column isn't picked, with a warning naming the value if the chart would have picked it. `--x day` still fails, and names the value |
| A CSV row with fewer fields than the header | Gaps, with no warning | Gaps, with a warning |
| A CSV row with more fields than the header | Its extra fields are left out, with a warning | The same |
| A span that ends before it starts | Left out, with a warning, unless its length is too short to move the end, as `-1ns` is | Left out, with a warning, however short its length |

Each message says where the bad data is: the line in CSV and JSON Lines, or
the row in a JSON array or a Nushell table. Words for missing values are
still gaps, with their warning, and timelines still draw states as written.

This changes four of the decisions above:

- **A Unix time out of a datetime's range is malformed,** rather than
  keeping the column a number, with a warning. So the column isn't picked,
  and a flag naming it fails.
- **Spaces and tabs around a value are ignored when reading it,** as DuckDB
  and pandas do, rather than keeping values as written. Other text keeps its
  spaces.
- **A `-` on every part of a duration is read,** so `-1min -59sec` is −1
  minute 59 seconds. Mixed signs, as in `1min -59sec`, aren't read.
- **Other words in a column that's mostly one kind are malformed,** rather
  than keeping the column text.

It also moves words for missing values into the first pull request, with
malformed values in today's kinds, so that `NA` among numbers is a gap
rather than malformed.

**Values with more than one likely meaning, decided later the same day.**
The [principles](../../principles.md#when-a-value-or-unit-has-several-likely-meanings-pick-the-likeliest-and-say-so)
now prefer a guess that might be right to a chart that leaves the column
out, as long as a warning says what was guessed and exactly how to correct
it. So a value with more than one likely meaning is read as the likeliest,
with one warning for each column the chart draws, unless the rest of the
column settles it; and a unit at the end of a name that could mean
something else warns. The body's
[Values with more than one likely meaning](#values-with-more-than-one-likely-meaning)
section has the details and the warnings' fixes.

| Input | As accepted | Now |
|---|---|---|
| `5m` alone | Text: `m` was minutes only beside another part | Minutes, with a warning that it may be meters, unless another value has another unit, such as `45s` |
| `--y-max 5m` | Not a duration | 5 minutes, with no warning when the chart has a panel of durations |
| Clock text: `00:01:30`, and with days, `1-02:03:04` and `1.02:03:04` | Text | Durations, with a warning that they may be times of day, unless a value has days or is 24 hours or more |
| `12K`, `1.5M` and `12.5k` | Text | Decimal sizes, as Nushell reads them, with a warning that they may be counts |
| `7B` and `1.2B`, with no space, in a column with no size unit | Text | Counts, in billions, with a warning that they may be bytes |
| `100Mb` | Megabytes, with no warning | Megabytes, with a warning that it may be megabits; `mb` and `MB` don't warn |
| `128Mi` and `1.5Gi` | Text | Binary sizes, with no warning |
| `1,5` | Text | 1.5, and the column's commas are decimal points unless more than half of its values have commas that can only be thousands separators, with a warning only when a value such as `1,234` reads both ways |
| `yes`, `no`, `on` and `off` | Text | Bools, in a column of only them, `true`, `false` and words for missing values |
| ISO 8601 years and months, such as `P1Y` | Text | 365.25 and 30.44 days, with a warning |
| Decades, such as `1960s` | Seconds | Text, in a column of only decades; seconds beside other durations |
| Names that end in `min`, `h` or `hr`, such as `temp_min` | Minutes or hours, with no warning | The same, with a warning that says how to rename the column |

Other units in names, such as `took_ms`, still have no warning, and text
that isn't likely to be any kind, such as `5m ago`, still stays text.
`01/02/2026` stays text, for the later dates RFC, which now leans towards
reading the likeliest order with a warning rather than failing. Both
changes go in the pull requests above: the names' warning in the first,
the values in the second.

**`--type`, and less common formats last, decided 2026-12-22.** A warning
that says how to correct a guess needs a fix that works in one step, in bash
as in Nushell. And several formats added above are ones we've seen in few
real tables, or in none.

| Subject | As decided above | Now |
|---|---|---|
| Correcting how a column is read | A Nushell line that rewrites it, or `rename` | `--type`, a flag on every chart. Values that don't fit are gaps, with a warning, and rows that need them are left out |
| Messages about malformed values | Suggest a Nushell cleanup | Give `--type`, which draws the rest |
| Days in clock text, and clock text of two parts; ISO 8601 years, months and comma fractions; decades; `7B`; `100Mb`; decimal commas; `yes`, `no`, `on` and `off` | In the pull request with the other formats | In [one of their own](#less-common-formats), last, each only with a real example. Until then they stay text, apart from decades, which read as seconds |
| Warnings about another likely meaning | Give the fix for a wrong guess | Also give the flag that keeps the guess, so that a script gets the same reading, with no warning, from any rows it draws |
| Times of day | Durations, with a warning that gives a Nushell line for datetimes | The warning gives `--type at=datetime`, which draws them on today's date, with a warning that says so. [Changed again](#outcome) on 2026-12-27 |
| `1,234` beside `1,5` | 1.234, with a warning | The same. The warning gives a Nushell line, and a flag that settles it for any rows is in [ideas.md](../../ideas.md#inputs) |
| Pull requests | Three | Five, after the [picking RFC's](../2026-12-22-picking-columns/README.md): `--type`; malformed data and names; formats; offsets and ticks; less common formats |

**Times with no date, changed 2026-12-27.** `--type at=datetime` put `10:30`
on today's date, as Nushell does. So the same table could give a different
chart the next day, and where only some values had a date, the others stretched
the axis to today. A value's meaning should
[come from the data, not the computer](../../principles.md#take-a-values-meaning-from-the-data-not-the-computer),
so this changed, with details settled
[while building it](#settled-while-building-times-with-no-date):

- **A column of times with no date gets a clock axis,** which never shows a
  date, even for a job that starts at 23:50 and takes 20 minutes. The warning
  about today's date goes. The one about passing midnight stays.
- **Clock times in a column named like a time get that axis without
  `--type`,** such as `10:30` or `10:30:00` in `time`, `start_time` or
  `createdAt`, but not in `response_time`. They could be durations, such as
  race times, so a warning gives the flag for each reading:
  `--type time=duration` or `time=datetime`. If another value settles it, there's
  no such warning: `25:00:00` makes them durations, and `10:30 AM` or `10:30Z`
  times. In other columns, `10:30:00` is a duration if the name says a
  length, such as `took`, and is otherwise left out, with a warning that gives
  the flag for durations. `10:30` is still text in both.
- **`--type time=duration` reads `10:30` as minutes and seconds,** so that the
  warning's fix works. Only the flag comes forward from the
  [less common formats](#less-common-formats), not reading `05:23` beside
  `01:02:03` without it.
- **If any value in the column has a date, those without one don't fit,** and
  are left out with a warning. So `datetime`, like `number`, will depend on
  the rest of the column.
- **Times with an offset but no date, such as `10:30Z`, are drawn as written,**
  and the axis names the offset, as in "(UTC)". Converting them to local time
  would need a date, because of daylight saving. Those that don't match the
  first one's offset, or its lack of one, don't fit.
- **A start and end have to match.** If only one of the two columns has dates,
  or neither does and their offsets differ, that's an error that says to add
  dates.
- **A row from 23:50 to 00:10 is still left out,** as it ends before it starts,
  but the warning will say to add dates.
- **In the code, times with no date are still datetimes,** all counted from
  1970-01-01, in a column marked as having no date. A type of their own, like
  DuckDB's `TIME`, would have to be handled everywhere datetimes are, though
  only the axis and the checks above treat these times differently.

**Unix times, offsets and placeholder dates, changed 2026-12-30.**
[Research](../../research/2026-12-28-starts-and-ends-in-traces/README.md) on
how real traces, logs and recordings write starts and ends found that `render`
often draws them wrong. The pull request for offsets and ticks will make four
changes:

- **The size of the numbers says whether they're Unix times.** The name still
  gives the unit, but it can't say what the numbers count from. Of 205 GitHub
  accounts with columns like `ts_ms` in public CSV files, 150 had something
  other than Unix times in them. Of 204 with columns like `start_ms`, 29 had
  Unix times. So the numbers decide if a column's name has a unit of a second or
  less and one of these:
  - `ts`, `timestamp`, `date` or `at` right before the unit, as in `ts_ms` and
    `started_at_ms`. The name says Unix times.
  - Otherwise, a start or end word, as in `start_ms`. The name says offsets.

  | More than half of the numbers, not counting any that could be placeholders (below), are | Read as |
  |---|---|
  | From 10^9 up to 10^10 seconds, which is September 2001 to 2286 | Unix times |
  | Closer to 0, on either side | Durations, which are offsets in a start or an end |
  | Anything else, or no one size has more than half | What the name says, as today |

  So milliseconds in `ts_s` are still left out, with a warning that asks if the
  unit is right. When the size overrides the name of a column the chart draws, a
  warning gives both flags, such as `--type ts_ms=ms` and `ts_ms=unix-ms`. Some
  names keep their meaning whatever the numbers: those that say Unix times with
  `unix` or `epoch`, and those that say a length, such as `uptime_s` and
  `time_to_complete_ms`. `--type` always wins.

  Two things get worse. Unix times before September 2001 in `timestamp_s` become
  offsets, with the warning. And a `ts_ms` read as a duration is picked for a
  line chart's x only if it's sorted, as any duration is. One thing stays wrong,
  but now with a warning: Unix seconds in `ts_ms`, drawn in January 1970 today,
  become offsets. The warning's flags don't include the right one,
  `ts_ms=unix`.
- **An x axis of durations counts from the lowest value drawn if that's far from
  0.** Some clocks count from when the computer started, so a run of 6 ms may
  begin at 2h 15m 34.299s, and every tick would repeat that. If the lowest value
  drawn is further from 0 than 100 times the distance from it to the highest,
  ticks count from the lowest, in timelines, flame charts and line charts. The
  title gives it as precisely as the ticks, as in "from 2h 15m 34.299s", even if
  `--x-title` replaces or removes the rest. The axis stays as it is if all its
  values are the same, or with `--x-log`. 100 is a judgment: clocks like these
  fall on both sides of it.
- **Placeholder dates in a start or an end are empty,** with a warning that
  counts them. They're any time in year 1 or on 9999-12-31, midnight UTC on
  1970-01-01, 0 and −1 as Unix times, and `infinity` and `-infinity`. They're
  recognized as written, before rounding or time zones, and don't help decide
  the column's type. Docker, for example, writes `0001-01-01T00:00:00Z` as the
  end of a container that's still running. Today, that row is left out as ending
  before it starts, and if its start is the same, the axis runs from year 1.
  With this change, a span with no end is still going, and one with no start is
  left out, as with empty cells.

  Midnight on 1970-01-01 is a real date, though, if more of the table's other
  dates are before 2001-09-09 than after, the date that tells Unix times from
  durations above. That keeps historical dates, and offsets written as dates from
  1970-01-01 for tools that only draw dates. Of 15 public scripts that give
  Plotly's timelines that date, about 10 use it as time zero.

  A start or an end whose values could all be placeholders is read as the other
  one is. So if every end is `infinity`, every span is still going, and a `ts_ms`
  of 0 beside an `end_ms` of 500 is an offset. If the other one can't settle it
  either, the name does. In offsets and in times with no date, 0, −1 and `00:00`
  are real times.
- **`completion` is an end word,** as in Kubernetes's `completionTime`, and a
  start or end word can
  [run into `time`, `date` or `datetime`](#settled-while-building-offsets-and-ticks),
  as in `starttime`. A `completion_time_ms` that's really a length is read as
  [one](#settled-while-building-offsets-and-ticks) beside datetimes, but as an
  end beside an offset start such as `start_ms`, unless `--duration` names it.
  The research found no such column.

The unit still never comes from the size of the numbers, as the architecture
RFC says. The research's
[summary](../../research/2026-12-28-starts-and-ends-in-traces/README.md#summary)
gives four more rules that it considered, and why they're left out.

**Settled while building malformed data and names.** These change the body's
rules:

- **A unit in a name makes a Unix time only if it's seconds, milliseconds,
  microseconds or nanoseconds,** decided 2026-12-22. Names that would give a
  Unix time but have a longer unit, such as `ts_min`, `ts_hour`, `date_day`
  and `epoch_day`, give plain numbers, not durations, with no warning.
  `epoch_day` is included so that one rule covers every such name. Durations
  such as `took_min` are unchanged.

  The body read these names as minutes, hours and days since 1970, and
  accepted that a minimum or a part of a time would be drawn in 1970. Trying
  it showed how easily that misleads: `ts_hour` with hours of the day was
  drawn around 1 January 1970, and `date_day` with days of the month as dates
  in January 1970, both with no warning. `ts_min` with the minimum of a Unix
  time in seconds did warn, but was drawn over 3,000 years from now, and
  `--type` had no way to say that a column really was minutes since 1970.

  The cost is that real counts of minutes, hours, days or weeks since 1970 are
  drawn as plain numbers, such as 20440 for a day in December 2025, until
  they're converted to seconds. That's easier to notice than a wrong date.
- **`Is the unit right?` is asked only when most of the numbers in a column
  named like a Unix time are out of a datetime's range.** The body asks it for
  any value out of range. One bad value among good ones isn't a wrong unit, so
  its warning gives `--type ts_s=unix`, which draws the rest.
- **A column of numbers with a few words can still split lines.** The body
  leaves every such column out. But a column of device IDs such as `1`, `2` and
  `A`, HTTP statuses with the odd `timeout`, or Prometheus's `le`, whose last
  bucket is `+Inf`, says which line a row belongs to. Without it, one line ran
  through every device's points. So in a line chart, such a column splits the
  lines if it's named like an ID and its values repeat, or if it both tells
  apart all the rows that share an x and has no more different values than the
  busiest x has rows. In a timeline, only one named like an ID makes lanes.
  Others, such as a `load` with the odd `error`, are left out as the body says,
  with a warning if they'd have been picked had every value fit. Columns of
  durations or dates with a few words follow the same rule.
- **`temp_min` is a plain number, with no warning, in a table that also has
  `temp_max`,** as `min` then means minimum. Weather data has such pairs, as
  in Vega's `seattle-weather.csv`. Without a `temp_max`, it's still minutes,
  with a warning.
- **`hour_of_day` and `minuteOfHour` are plain numbers.** Each is a position in
  one day or hour, not a length of time. Looker names columns this way. The
  sign is a singular unit after `of`: `number_of_days` counts days, so it's
  still a duration.
- **A duration that's likely to be a Unix time gets a warning.** Prometheus's
  `process_start_time_seconds` and Google Fit's `startTimeNanos` are Unix times,
  but their names read as durations, so they were drawn as over 50 years long.
  They're still durations, since the unit comes from the name, never from how
  large the numbers are. (Changed on 2026-12-30, above: with a start or end
  word, numbers of the right size are Unix times.) But if more than half of the
  values are 10^18 ns, about 32 years, or more, the warning says the column may
  be a Unix time, and gives both flags that settle it. The body warns only about
  names that end in `min`, `h` or `hr`.

The body doesn't say these:

- **Duration measures get separate panels if their largest values are more than
  10 times apart, and so do sizes,** as plain numbers do. The panels are
  stacked, and share the x axis.
  Durations used to share one panel whatever their size, so once `db_ms` and
  `job_s` were both durations, 40 ms was a flat line below 90 s. This also
  splits durations and sizes that Nushell gives, which shared a panel before.
  `--y-max 2min` puts every duration in one panel, and `--y-max 2GB` every
  size. `--y-log` gives each kind one panel.
- **A duration named like a start or an end isn't picked as a span's length.**
  `end_ms` is when a span ended, counted from some start, not how long it took.
  `--duration end_ms` still uses it.
- **In a column named with a unit, the warning says that a value that doesn't fit
  "isn't a number",** not "isn't a duration": `1.5s` is a duration, but doesn't
  fit in `took_ms`.
- **Unix times in seconds, in a column named `ts_ms`, are drawn in January 1970,
  with no warning.** We found no tool that writes them, so there's no check for
  it. (Changed on 2026-12-30, above: as milliseconds they're only about 20 days,
  so they'll be offsets, with a warning.)
- **A `--type` that repeats the name's unit doesn't change the title.**
  `--type took_min=min`, which the warning about `took_min` suggests, still
  gives `took (min)`. With another unit, as in `took_min=s`, the title keeps
  the whole name, since its `min` isn't the unit.
- **A unit can't start inside a word in capitals, or come from an acronym's
  plural.** Otherwise `STATUS` would end in `US`, microseconds, and `GPUs` in
  `Us`. A longer unit after an acronym still counts, as in `TTLSeconds` and
  `RSSKiB`.
- **A column that mixes Nushell's types,** such as `[2sec, 150]`, is left
  out, with a warning that gives a Nushell line, `update value { into string
  }`, and the `--type` to use with it.
- **CSV rows with too few fields get one warning,** which counts them and
  gives the first one's line.
- **A column of numbers named with a unit,** such as `status_s`, doesn't color
  a timeline's spans, even though it's named like a state, since it's a
  duration.

**Settled while building main formats.**

- **A range bound can fall between whole nanoseconds or bytes.** Text cells
  round to the nearest nanosecond or byte. Single-unit bounds aren't rounded:
  `--y-max 0.0015kB` and `--y-max 0.0015K` both set a bound of 1.5 bytes.
  Nor are bare numbers given a unit by `--type`, which are kept as floats as
  with a unit from a name: `--type heap_kB=kB` draws `0.0015` as 1.5 bytes.
- **The size warning doesn't change what `--type number` multiplies.** It
  still reads `45g` as 45, not 45 billion. If `--type number` would
  multiply some of a column's suffixes and drop others, or can't read them,
  as with `1.5k` beside `1.5g`, the warning offers `--type string` to keep
  the labels instead.
- **`B` without a space is bytes beside a binary suffix too,** as in
  `free -h`'s `0B` beside `1.5Gi`, or `512B` beside `1Ki`. This adds `Ki`
  to `Ei` to the size units that make it bytes.
- **The fix a warning suggests reads the other values as they were read.**
  In a column named with a unit, a value with a unit of its own gets that
  unit's flag, as `--type took_ms=ms` for `1.5s` among bare numbers. A
  resolution such as `720p` gets no flag, even in a column whose name gives
  a unit, such as `heap_MiB`.
- **A `B` without a space, beside suffixes such as `k` and `M`, is
  billions if it has a fraction, and bytes if it's whole and the column is
  named like sizes.** A fraction, as with `1.2B` among `900k` and `1.1M`
  views, is billions even in a column named like sizes, since `--type
  filesize` would round it to whole bytes: the warning suggests `--type
  views=number` if that reads every value alike, and no flag otherwise. A
  whole one may be either, as `ls -lh` writes `569B` beside `8.4K`. In a
  column named like sizes, such as `size`, `bytes`, `mem` or
  `disk_used`, `render` reads it as bytes; other columns are left out.
  Either way the warning gives both flags, `--type out=filesize` if B is
  bytes and `--type out=number` if billions, unless the column's name gives
  a unit, such as `out_MiB`. Then it gives that unit's flag, which reads a
  whole B as bytes, and no flag for a fraction.
- **Clocks are left out, with a warning, unless the column is named like a
  length of time,** since a `time` or `event_time` of `23:59:50` and
  `00:00:10` is more likely times of day. A name is like a length if it has
  a word such as `took`, `elapsed`, `duration`, `latency`, `wait`,
  `uptime` or `ttl`, or ends in `_time` after what's timed, as
  `response_time` and `cpu_time` do, and doesn't name a start or an end, as
  `wait_started` does. The warning says to add the dates, or `--type
  time=duration` for durations. `--y time` draws them as durations, and
  warns that they may be times of day. By itself, `render` doesn't put a
  time with no date on today's date, so that a chart doesn't change with
  the day it's drawn. The change to times with no date, decided 2026-12-27,
  replaced most of this: clocks in a `time` column are times of day.
- **A lowercase `p` alone isn't petabytes,** unless a flag says so. `render`
  reads `720p` and `1080p` as text, since they're far likelier resolutions,
  which changes the rule above that bare suffixes are read in any case.
  `1.5P` is still 1.5 PB, and `--type size=filesize` and `--y-max 5p` still
  read `p` as petabytes.
- **Repeated quantities written as text split lines as text does.** A
  column of durations, sizes or percents read from text with two or more
  values, each in two rows on average, such as `5s` and `1m`, `4G` and
  `5G`, or `50%` and `99%`, splits the lines after text columns have,
  while another measure is left for y. Where at least half the rows with an
  x share it with another row in their line, the column splits the lines
  only if it varies within more than half of those groups of rows, since
  one that changes only with x is a measure. Several can split together,
  such as a quantile and a window. Otherwise, as when each row has its own
  x, a repeating quantity may as well be a measure, so it splits the lines
  only if nothing has split them yet, it has at most five values, and no
  other measure left for y is of its kind, as a second duration would be
  beside a duration. The chart then warns, giving the `--y` that draws it
  as a measure. Percents don't split lines there, since a `cpu` and `mem`
  in percents are likelier measures. Timeline states and flame-chart paths
  still use the text as written.
- **A sorted number or duration is x only if it isn't a repeating quantity
  and it leaves a measure for y.** A repeating duration or size written as
  text isn't counted as a measure, since it may name the lines, unless
  it's sorted or `--y` names it; a repeating percent is. So `epoch` is
  x beside an `accuracy` of `90%`, `90%`, `91%` and `91%`; `step` is x beside
  a `window` of `5m`, `1h`, `5m` and `1h` only with `--y window`; and beside
  an `interval` of `5s`, `5s`, `1m` and `1m`, `step` is x, `interval`
  splits the lines and `load` is y.

### Settled while building times with no date

- **`start` and `end` count as named like a time,** as well as names such as
  `start_time`, so `task,start,end` with `09:00` draws a timeline with no
  flags. They can also hold offsets from the start of a recording. In 142
  different public CSVs with clocks in columns of those names, 104 held times
  of day. That was nearly all of those written `09:00` (89 of 94), about half
  written `09:00:00` (14 of 29), and almost none with a fraction, as in
  `00:00:13.590` (1 of 19). Without this rule, 87 of the 104 were errors and
  the other 17 drew something else; with it, 98 draw from `start`.

  Most of the 38 recordings are read as durations, by a rule
  [settled later](#settled-while-building-offsets-and-ticks).

  These are the only two names added: `shift_start`, `stop` and `finish` don't
  count. Times with no date in an `end` or `end_time` are never picked as the
  start.
- **Timelines and flame charts don't warn that times of day may be durations.**
  Of the 108 CSVs above whose clocks they read as times of day, 103 hold times of
  day. They do warn about clocks they read as
  [durations](#settled-while-building-offsets-and-ticks).
- **A timeline or flame chart warns if it leaves out dates,** as in "date's 2
  dates are drawn over one day, as start has no date". Of the 98 tables, 30
  had several dates in another column, and 22 of their charts said nothing
  about it. The warning now appears for 24 tables; in the other 6, the dates
  are read as text or used as lanes. It only counts a column of dates with no
  times, or whose times are all midnight, so a `created_at` with times doesn't
  set it off. Having `render` combine the two columns is an idea in
  [ideas.md](../../ideas.md#inputs).
- **The warning about passing midnight appears only when a time goes against
  the column's order,** such as `00:10` after `23:50` in a rising column, and
  is given once per chart. A bar or column chart is an error if rows share a
  time and no other column tells them apart, and that error mentions midnight
  too.
- **If a value doesn't fit its column but could be a time of day or a
  duration,** such as `45:10` beside `12:30`, the message gives both flags:
  `--type at=datetime` and `--type at=duration`.
- **`--y time` on times of day is an error** that suggests
  `--type time=duration`, rather than durations with a warning.
- **Dated columns are picked before undated ones.** Beside a `date` column,
  times of day aren't used as the x. They're used as a start only if the end is
  a time of day too. Repeated times of day split a line chart's lines only
  where rows would otherwise share an x.
- **In bar and column charts, times of day are the categories if they repeat
  or are evenly spaced,** as with the hours of a day, unless a text column has
  a different value in every row. Otherwise text comes first.
- **A lone time of day gets an axis an hour wide,** not a day. An axis longer
  than a day still shows only clock times, so its labels can all be `00:00`.
  That's in [bugs.md](../../bugs.md#rare-or-minor).
- **`opening_time` and `closing_time`, and `open_time` and `close_time`,
  count as a start and an end.**
- **Bar charts show the zone or offset in their categories' title,** as column
  charts did, so `10:30Z` isn't mistaken for a local time.

### Settled while building offsets and ticks

- **Clocks in a start and an end can count from the start of a recording,**
  decided 2027-01-01. If they have seconds, as in `00:01:30`, and the table's first
  start is under `01:00:00`, they're durations, with a warning
  that gives a `--type` for either reading. If the first start is later, they're
  times of day, with no warning. So are all clocks with no seconds, such as
  `09:30`.

  This is from the same 142 public CSVs as
  [above](#settled-while-building-times-with-no-date):

  | | First start in the first hour | Later |
  |---|---|---|
  | With seconds | 33 recordings, 1 schedule | 13 schedules |
  | `09:30` | 4 recordings, 3 schedules | 1 recording, 87 schedules |

  The first start decides, not the lowest, as one of the schedules is sorted by
  date and has a later shift that starts at `00:00:00`. The one schedule with
  seconds that starts in the first hour counts traffic from `00:00:00` to
  `24:00:00`. Its last end makes it durations whatever the first start, and it was
  an error before.

  A start with no end follows the same rule. If clocks would be durations by it,
  but another start and end have dates, the chart draws the two with dates,
  unless `--type` says what the clocks are.

  If the clocks have seconds, a type given for the start or the end settles both.
  An end of `24:00:00` or later makes both durations, with no warning.
  Clocks in a `time` or `timestamp` column stay times of day, as logs often start
  at midnight. `began` and `finish` aren't names that `render` is sure of, so
  their clocks are read only if each is given a type.
- **Any start or end word can run into `time`, `date` or `datetime`,** decided
  2027-01-01, as in `startdate`, `enddatetime` and `opentime`, rather than only
  `starttime` and `endtime`, as first accepted. Before, a table of `startdate` and `enddate`
  drew state changes, with no warning about the end. GitHub's code search finds
  about 11,000 CSVs with both.
- **Beside a datetime, the names of a start and end that are offsets must
  match,** decided 2027-01-01: they're the same apart from the start or end word,
  words such as `time`, and the unit, as in `fwd_start_ns` and `fwd_end_ns`.
  Without this rule, a table of `timestamp`, `cold_start_ms`, `end_to_end_ms`
  and `duration_ms` would be drawn from `cold_start_ms` to `end_to_end_ms`, with
  no warning. With it, each span starts at `timestamp` and lasts `duration_ms`.
  With no datetime, or with `--start` or `--end`, any start and end that are
  durations are used. Clocks such as `00:00:10` needn't match, as counting them
  from a start always gives a warning.
- **A duration named like an end is a length if nothing else ends the spans,**
  decided 2027-01-01. So `started_at` and `completion_time_s` draw spans of that
  many seconds. Without this rule, a table with a `status` would draw each one
  until the next row, with no warning. A column that's a length by its own name,
  such as `duration_ms`, is picked first. An end isn't a length if another end
  has datetimes, or if it goes with a start that's an offset, as `end_ms` does
  with `start_ms`. Starts can be times of day too, such as `09:00:00`.
- **A column with a value that doesn't fit doesn't decide what the starts are,**
  if other columns can. If `started` has dates and one `bad`, and `start_ms` and
  `end_ms` all fit, the chart draws the offsets, with a warning that `started`
  was left out.
- **A stamp such as `ts_ms` can be a start of offsets** if there are no
  datetimes, but `time_ms` needs `--start time_ms`, as it may be a length.
  A name that says a length, such as `time_to_start_ms`, is never a start.
- **An end is picked to match the starts:** one with no date if they have none,
  and otherwise one with dates. So `enddatetime` beside `start` and `end` clocks
  isn't picked. If a `start` and an `end` show that times are offsets, the chart
  draws those two, even if `cold_start_ms` comes first.
- **Dates and times in separate columns get a warning.** If `startdate` has only
  dates, it says that `starttime`'s times aren't drawn. If `start` has clocks read
  as durations without a `--type`, it says that `date`'s dates are drawn over one
  day if the clocks are times of day. None of the 33 recordings above get that
  one.
- **A bare 0 among ISO dates doesn't fit,** nor does `infinity` among durations
  written as text. A 0 counts as empty only among Unix times, and `infinity` only
  among dates or Unix times.
