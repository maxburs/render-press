# RFC: Reading durations, sizes and other types from data

**Status:** accepted, 2026-12-22. See [Outcome](#outcome).

`render` reads numbers, bools and ISO 8601 dates from text, and takes
Nushell's durations, file sizes and datetimes as they are. Everything else
stays text. So `1.5s`, `12 MB` or `45%` in a CSV column can't be drawn, and
a number named `took_ms` is a duration in a timeline but a plain number in a
line chart. This RFC reads more of what real data holds, and fills the gaps
in the tests of types.

Accepting this RFC means:

1. **Durations and sizes written as text are read as them,** in Nushell's,
   Go's and ISO 8601's formats and in words, such as `1sec 500ms`, `1m30s`,
   `PT1M30S`, `150 ms` and `12 MB`, by the parser the
   [options RFC](../2026-12-20-chart-options/README.md) adds for `--y-min`
   and `--y-max`.
2. **A number named with a unit is a duration or a size in every chart,**
   such as `took_ms` or `size_bytes`, not only as a span's duration.
   Numbers named as Unix times, such as `created_unix`, `timestamp_ms` or
   `startTimeUnixNano`, are datetimes.
3. **Timelines and flame charts take offsets** from the start of a run as
   spans' starts and ends, such as `start_ms` and `end_ms` or Nushell
   durations, and draw them on a duration axis. Datetime axes tick below a
   second.
4. **Percents, thousands separators and words for missing values are read
   too,** such as `45%`, `1,234` and `NA`.
5. **Tests cover each type from each input,** from one table of cases,
   written before the changes so each change shows as a diff to it, with
   round trips of random values and comparisons with Nushell's own reader.
   The polars plugin and proptest are added for them.

Charts of Nushell values and ISO dates change only in their axes: new
units, such as `µs` and `day`, and ticks below a second. Charts of numbers
named with a unit change more: in their panels, axes and titles, and in
what bare numbers mean in `--y-min` and `--y-max`. `--no-detect-types`
turns off names too, and dataframes are read as other tables are. See
[Costs](#costs). More date formats are left to a
[later RFC](#room-for-later).

## Why

- **Common tools write durations and sizes as text.** Nushell's own `to csv`
  writes `1sec 500ms` and `1.5 kB`, so a table saved as CSV doesn't read back
  as it was. Go programs log durations as `1.5s` or `1m30s`, and
  `docker images --format json` gives sizes as `"187MB"`.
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
- **Build tools and traces time spans from the start of a run,** not by the
  clock: Chrome's trace events in microseconds, ninja's build log and
  browsers' performance entries in milliseconds. Timelines and flame charts
  need datetimes, so today each value needs a made-up date added to it.
  With offsets, a unit in the columns' names or one `into duration` is
  enough. And datetime axes tick at 1 second at the finest, so a trace a
  few seconds long gets few ticks.
- **One word keeps a column of numbers as text.** Home Assistant writes
  `unavailable` when a sensor drops out, SQL tools `NULL`, R `NA`, and
  Excel `#N/A` or `#DIV/0!`. `render` warns and leaves the column out, so
  our own [fixture script](../../../tests/fixtures/derived/make.nu) turns
  Home Assistant's words into nulls before charting.
- **The tests miss whole types and inputs.** No test reads a file size
  from Nushell end to end, a bool from JSON, or a duration as a line chart's
  x. Dataframes have no tests at all, and the thresholds that pick a
  duration's unit are tested only through one chart.

## What other tools do

[Research](../../research/2026-12-21-reading-types/README.md) into how
other tools read types found:

- **None of them reads durations with units, or sizes, from text,** or
  units from columns' names. pandas, polars, DuckDB, ClickHouse, Vega,
  agate and qsv read numbers, bools and dates; agate also reads clock text
  such as `1:42`, and strips `%` from numbers. So this RFC goes further
  than they do, and leans on its tests.
- **They all give a column the first kind every value fits,** and keep it
  text otherwise, as `render` does.
- **Words for missing values:** pandas and agate read lists of them, such as
  `NA`, `null` and `n/a`; polars and DuckDB read only empty cells. This
  RFC's list takes the common words from theirs, and adds more, such as
  `-`, Home Assistant's `unavailable` and `unknown`, and Excel's errors.
- **Units in names are a convention, not a feature:** Prometheus names
  metrics `_seconds` and `_bytes`, and Unix times `_timestamp_seconds`;
  OpenTelemetry names them `timeUnixNano`.
- **Parsers:** jiff, which `render` already uses, reads most of the
  duration formats below. Go reads a fraction on any part of a duration.
- **Tests:** Go and jiff test their duration parsers with round trips of
  random values, jiff also by fuzzing, and DuckDB its CSV reader with real
  files. Nushell's tables of cases missed its sign bug.

## Proposal

### What text is read as

Detection stays per column: a column is a kind, the type `render` charts
it as, only if every value in it that isn't empty reads as that kind. The
kinds are tried in this order, so a column of only `0` is numbers, not
durations: datetime, number, percent, duration, size, bool. Percents are
numbers in percent, kept apart from plain numbers. A column that reads as
none of them stays text, with today's warning when a few words are all
that keep it so.

- **A bare `0` fits a column of durations, sizes or percents,** as in `0`,
  `1.5s`, `2s`.
- **Values with units win over names:** a column named `took_ms` holding
  `1.5s` is 1.5 seconds, as a Nushell duration in it is today.
- **Native values mix with text as they do today,** so `[1, "2"]` is
  numbers and `[true, "false"]` bools, and with
  [words for missing values](#other-text), so `[21.5, "unavailable"]` is a
  number with a gap. A native `0` also fits a column of text durations,
  sizes or percents, since Nushell's `from csv` turns a `0` into an int
  beside `"1.5s"`. Any other bare number beside text with a unit keeps the
  column mixed, as `[150, "1.5s"]` does, and a CSV's `150` beside `1.5s`
  keeps it text: a bare number beside text with a unit is never read
  through the column's name.
- **The Nushell module declares a column's type from its values that
  aren't text,** so `[2sec, "unavailable"]` is a duration with a gap.
  Today such a column has no type in the JSON the module sends, and its
  durations are bare nanoseconds, which a name such as `elapsed_ms` would
  read as milliseconds.

### Durations

A duration is one or more parts, each a number and a unit, each unit once,
from the largest to the smallest, with or without spaces, as in `1m30s`,
`1m 30s` and `150 ms`. Any part may have a fraction, as in Nushell's
`1.5hr 30min` and Go's `1.5h30m`. Any part may also have
[thousands separators](#other-text), as in `1,234 ms`, except in ISO 8601,
where a comma is a decimal point. No part may have a sign or an exponent.
A `-` before the first part makes the whole duration negative, as Nushell
writes `-1sec 500ms` for −1.5 seconds, and Go and jiff read it. So
`1s-5s`, `5ms10h`, `1s 1s`, `+1s` and `1e3ms` aren't read.

| Format | Examples | Written by |
|---|---|---|
| Nushell's | `1sec 500ms`, `1hr 30min`, `-2sec`, `1wk 1day` | Nushell's `to csv` and `to text` |
| Go's | `1.5s`, `1m30s`, `2h0m0s`, `150ms`, `1.25µs` | Go's `time.Duration`, and tools written in Go |
| Words | `150 ms`, `1.5 s`, `2 hours`, `3 days` | People, and test runners such as Jest |
| ISO 8601 | `PT1M30S`, `PT0.5S`, `P1DT2H`, `P2W` | YouTube's and Azure's APIs, Java's `Duration` |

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

- **`m` is minutes only beside another part,** as in `1m30s`, `1m 30s` or
  `2h5m`. Alone, as in `5m`, it's also meters, millicores in Kubernetes, or
  months, so it isn't read.
- **ISO 8601 durations are read without years, months or a sign,** since
  the length of a year or a month depends on the date. They start with a
  `P`, and their letters may be in either case, as jiff reads them. `M` is
  minutes after the `T` and months before it, so `PT5M` is 5 minutes and
  `P5M` isn't read. As ISO 8601 allows, a `,` may come before a fraction
  instead of a `.`, so in them, unlike other durations, `PT1,500S` is 1.5
  seconds.
- **Not read:** clock text such as `00:01:30`, since `10:30:00` is also a
  time of day; month and year units; durations longer than about 292
  years, which Nushell's can't hold, so they stay text, as they would in
  Nushell; and text around the duration, as in docker's `Up 3 hours`.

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
which stays text, since only the first part may have a sign.

`render` has its own parser, rather than jiff's friendly format, though it
already uses jiff. jiff reads days and weeks only as a calendar span, a
fraction only on the last part, and no bare `0`. It also reads more than
this RFC does: `5m` alone, clock text such as `10:30:00`, a comma as the
decimal point outside ISO 8601, so `1,500ms` is 1.5 ms, commas between
parts, as in `1h, 30m`, a leading `+`, and a trailing `ago`. Checking
text against this RFC's rules before jiff reads it would take most of a
parser. The parser's tests compare it with jiff where the two should
agree.

### Sizes

A size is an optional `-`, a number with an optional fraction and
thousands separators, as in a duration's part, an optional space, and a
unit: `B`; decimal `kB` to `EB`; or binary `KiB` to `EiB`. Size units are
in any case, as in Nushell and the options RFC, so `12 MB`, `12MB`,
`12mb`, `1.5 GiB` and Nushell's `-5.0 kB` are read, and `KB` is 1000
bytes, as Nushell takes it. Values take only these units, not words such
as `bytes`, which [names](#units-from-names) take. Sizes are rounded to the nearest byte, so `1.001kB` is 1001
bytes, where Nushell makes it 1000. They're kept in bytes and labeled in
decimal units up to `PB`, as `render` labels Nushell's sizes today,
whichever unit they're written in.

- **`B` needs a space before it,** as in Nushell's `999 B`, unless another
  value in the column has a larger unit, as in `648B` beside `1.2kB`, or
  Elasticsearch's `208b` beside `5.1kb`. Without a space, `7B` and `70B`
  are more often sizes of language models, and `1.2B` a billion. A column
  of only `0B`, as docker's build cache can show, stays text too.
- **Bits read as bytes,** as in Nushell and the options RFC's flags, with
  no warning: `100Mb` is 100 megabytes. Bits are nearly always written as
  rates, such as `Mb/s` and `Mbps`, which aren't read anyway.
- **Not read:** bare suffixes such as `12K`, `1.5G` or `12.5k`, since GNU's
  `ls -h` and `du -h` mean binary units by them, Nushell reads `12.5k` as
  12,500 bytes, and elsewhere they're counts, such as `12.5k` views.
  Kubernetes's `128Mi`, `free -h`'s `1.5Gi`, pairs such as docker's
  `10.5MiB / 1.94GiB`, and sizes over about 9.2 EB, which Nushell's can't
  hold, aren't read either. The skill suggests sizes in bytes instead, from
  `du -b` or `df -B1`, or Nushell's `ls` and `du`.

### One parser for flags and cells

The options RFC adds a parser for `--y-min 2sec` and `--y-max 10MB`. Cells
use the same parser and tables of duration and size units, extended with
the formats above. Flags take every duration, size and percent cells do,
such as `--y-max 1m30s` and `--y-max 100%`, which sets the percents'
panel. They also keep what the options RFC's parser takes and cells
don't: spaces around the value, `B` without a space, as in
`--y-max 500B`, and a `+` or an exponent, as in `--y-max 1e3ms`. They
don't take thousands separators or words for missing values, and, as in
cells, `5m` isn't read: `5min` is. In Nushell, flags
take Nushell's values, such as `90sec`, as the options RFC says, and text,
such as `"100%"`, passed on as written, since Nushell has no percents. So
nothing the options RFC's flags take changes.

### Other text

- **Percents:** a column whose every value ends in `%`, such as `45%`,
  `-3.5%` or `45 %`, reads as numbers in percent. A percent's number may
  have a `-`, a fraction and thousands separators, and a space before the
  `%`, and is kept as written: `45%` is 45, not 0.45. A column mixing
  `45%` and `0.5` stays text. Percents share a panel only with percents,
  titled `(%)` as durations are titled with their unit, and percents more
  than 10 times apart, such as CPU at 80% and errors at 0.5%, get panels of
  their own, as plain numbers do. When a chart has too many lines to draw,
  it keeps those with the largest totals only if every line adds up, as
  durations, sizes and counts do. Percents don't, so beside them it keeps
  the first lines in column order. As a line chart's x, percents are
  numbers, titled with `(%)`.
- **Thousands separators:** commas in groups of three, after a first group
  that doesn't start with 0, as in `1,234` and `-12,345,678.9`, so `1,5`,
  `12,34`, `0,125` and `1,2,3` stay text. Nushell's `detect type` reads
  whole numbers such as `1,234` too, but reads `0,125` as 125 and keeps
  `-12,345,678.9` as text. Separators are read in durations, sizes and
  percents too, as in `1,234 ms`, `1,234 MB` and `1,234%`, so `1,500ms` is
  1500 ms. In [ISO 8601 durations](#durations), a comma is a decimal point
  instead. Spaces and dots as separators aren't read.
- **Words for missing values** are gaps, as empty cells are, in a column
  whose other values all read as one kind: `null`, `none`, `nil`,
  `undefined`, `na`, `n/a`, `nan`, `-`, `--`, `\N`, `(null)`, `unknown` and
  `unavailable`, in any case, and Excel's errors: `#N/A`, `#NULL!`,
  `#DIV/0!`, `#VALUE!`, `#REF!`, `#NAME?`, `#NUM!`, `#CALC!` and
  `#SPILL!`. A warning under the chart, one for each column, counts them
  and lists the words, the three most common at most, as today's hint
  does, as in `temperature has 12 missing values: unavailable, unknown`.
  A column of
  only these words stays text, so a timeline still draws a sensor that was
  `unavailable` all day as a state. In a column of text, such as
  categories, the words are kept as written, so a category named `unknown`
  stays. Other words keep a column text, with today's hint.
- **A timeline's states are drawn as written,** words included, as today,
  so a sensor's `20`, `unavailable`, `21` shows its outage as a state of
  its own, with no warning.
- **The hint for a column that's almost one kind** suggests a Nushell
  cleanup that empties the words it lists, as the hint for dates does
  today, rather than `into float`, which can't read `1.5s`, `45%` or
  `1,234`.

Not read for now: `yes`, `no`, `on` and `off` as bools, since they're also
states; dates in formats other than ISO 8601, which are left to a
[later RFC](#room-for-later); currency; and values with spaces around
them, as today, so ` 1` in hand-written CSV such as `1, 2` stays text.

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

Some names end in a unit by chance: `temp_min` is a minimum, `bbox_h` a
height, `avg_hr` a heart rate in fitness exports, `hour_of_day` a part of
a time, and `ops_s` a rate, since `ops` isn't a unit. They're read as
durations, as spans read them today, and must be renamed to draw as
numbers.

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
  `ts_min` is minutes since 1970, not a minimum, and `date_day` days
  since 1970.

The units are those of names, and `nano`, as OpenTelemetry writes it. With
no unit, they're seconds. A value may have a fraction in any unit. `time`
alone doesn't make a Unix time, since `response_time_ms` and
`elapsed_time_ms` are durations.

Unix times are drawn in the local time zone, as ISO times with an offset
are, and kept to the microsecond. Integers, in JSON or in text, are
converted exactly, so nanoseconds since 1970, which are too large for a
float to hold to the nanosecond, keep their microseconds. A column with a
value out of a datetime's range stays a plain number, with a warning.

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
of a run, instead of datetimes. They can be Nushell durations, text
durations, or numbers named with a unit, as in `start_ms` and `end_ms`.
`--start` and `--end` take any of them, such as `offset_ms`. Start and end
words, which match anywhere in a name, as today, matter only when picking.
`started_at_ms` is a Unix time, so it's a datetime.

- **Start and end are both datetimes or both offsets;** a mix fails, saying
  which is which. A span's length, given with `--duration` or picked, works
  with either.
- **Picking columns:**
  - `--start`, `--end` and `--duration` come first, and `--start` and
    `--end` now take durations too. When only one of `--start` and `--end`
    is given, the other is picked of the same sort, a datetime or an
    offset.
  - A datetime named like a start, such as `started_at`, makes the times
    datetimes, as today.
  - Otherwise, a duration named like a start and one named like an end,
    such as `start_ms` and `end_ms`, make them offsets, ahead of other
    datetimes, such as `logged_at`.
  - With no datetimes, a duration named like a start makes them offsets
    too. Its end is another duration, the span's length; or else, in a
    timeline, as today, the next change of state.
  - Otherwise the times are datetimes, as today, so `cold_start_ms` beside
    a `timestamp` doesn't make them offsets.
  - A duration named like a start or an end is never picked as a span's
    length, though `--duration` can still give one.
- **The x axis is a duration axis,** like a line chart's when its x is a
  duration, from the earliest start to the latest end, labeled in a unit
  picked from its largest value, as a line chart's is. Its title has no
  time zone.

Chrome's complete events (`"ph": "X"`) have `ts` and `dur` in
microseconds, with no unit in their names. Renamed `start_us` and
`dur_us`, or made Nushell durations, they draw as a timeline. Flame charts
need a path, or ids and parents, which the events don't have.

### Ticks below a second

Datetime axes tick every second at the finest today, labeled like
`10:00:01`. They get steps of 1, 2, 5, 10, 20, 50, 100, 200 and 500 ms
too, picked for the chart's width as today, so a narrow chart of a few
seconds may still tick every second. With a step under a second, labels
show seconds with as many decimals as the step needs, as in
`10:00:00.25`. This applies to every datetime axis: timelines', flame
charts' and line charts'. Plans keep times in milliseconds, so ticks go
down to 1 ms; shorter traces are better drawn as offsets.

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
which read names today. To keep one number named with a unit as a number,
rename it.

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
say what's read. The skill's limits on `150ms` and Unix times, and its
first step's advice to convert them, go.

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
  is minutes and adds up, and `min_took_ms` doesn't. Percents don't add up,
  as ratios don't.

### Checking it

- **One table of cases, from every input.** A new `tests/types.rs` holds
  cases of cells and the kind and unit they read as, such as `["1.5s",
  "1m30s", ""]` as a duration, and `1,500ms` as 1500 ms. Each case is
  written as CSV, a JSON array, JSON Lines and the module's typed JSON,
  and `--explain` must give the same kind for all of them.
- **Flags and cells read alike:** the same table's durations, sizes and
  percents, passed as `--y-max`, set the same value. Flags also take
  `500B`, `+1s` and `1e3ms`, which cells don't, and don't take thousands
  separators or words for missing values.
- **Text that stays text,** in the same table: `5m`, `12k`, `7B`, `1,5`,
  `1,2,3`, `00:01:30`, `10:30:00`, `1,5s`, `1h, 30m`, `5m ago`, `+1s`,
  `P1Y`, `1.2kB / 648B`, `-1min -59sec`, `45%` beside `0.5`, ` 1` beside
  `2`, a column of only `unavailable`, and RFC 2822 dates, until a later
  RFC reads them.
- **Misreads we accept** are cases too, so a change to them shows: `1960s`
  as seconds, `80,443` as a number, and `100Mb`, which is megabits, as
  megabytes.
- **Native values:** JSON numbers, bools and nulls; `[1, "2"]` as numbers,
  `[0, "1.5s"]` as durations, `[150, "1.5s"]` as mixed, and
  `[21.5, "unavailable"]` as a number with a gap; typed JSON with each
  declared type; and Nushell end to end, in `tests/nushell.nu`, with each
  of its types, including the sizes and bools missing today, durations
  beside `unavailable` under a name such as `elapsed_ms`, and
  `--no-detect-types`.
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
  of the random values in Nushell's formats, which must read as
  `into duration` and `into filesize` read them, to within Nushell's
  rounding of floats, except negative durations of more than one part,
  which Nushell reads wrongly. In the formats jiff reads, they must read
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
  `timestamp_ms`, `created_at_ms` and `ts_hour`; the misreads we accept,
  `temp_min`, `bbox_h`, `avg_hr`, `hour_of_day`, `ops_s` and
  `process_start_time_seconds`, as durations, and `ts_min` as a Unix time;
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
  missing-value warning, one for each column; percents'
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

This builds on the options RFC's parser, so it starts once that's merged.
It comes in three pull requests, in this order, each in commits that pass
`tools/check.nu`, with a GPT review of each:

1. **Tests and names:** first the table of cases, from each input, with
   what `render` reads today, and the dataframe tests, so each later commit
   changes rows of the table. Then names in every chart: the rule, Unix
   times, titles, the new axis units, the range warning,
   `--no-detect-types` and dataframes.
2. **Text:** ISO 8601 durations first, then Nushell's, Go's and words, each
   with its round trips and comparisons with other readers; then sizes,
   percents, thousands separators and words for missing values.
3. **Offsets and ticks:** offsets in timelines and flame charts, and ticks
   below a second.

Each pull request updates `--help`, the skill and the docs for what it
changes.

## Room for later

- **Dates in more formats,** in their own RFC: RFC 2822, which Nushell's
  `to csv` writes, so that datetimes read back from CSV; Go's default
  format, which docker writes as `CreatedAt`; and formats whose order
  varies, such as `01/02/2026`. It needs tests across many real formats to
  find those that read two ways, and a decision on whether such a column
  warns or fails. DuckDB, which settles the order from the data, is the
  model to start from.
- **Fuzzing the parser,** parsing, writing and parsing again, as jiff does,
  if the property tests miss cases.
- **Clock text,** such as `00:01:30` from `ps` and `sacct`, read when the
  column is given with `--duration`, or named like a duration.
- **Kubernetes quantities,** such as `128Mi` and `250m`, `free -h`'s `Gi`
  and `Mi`, and kubectl's ages, of which `5d3h` is read but `10m` isn't.
- **Prometheus names that end in `_total` or `_sum`,** such as
  `node_cpu_seconds_total`, whose unit is the word before.
- **A flag giving numbers' unit,** such as `--time-unit us` for Chrome's
  `ts` and `dur`, when renaming is awkward.
- **Chrome's begin and end events,** `B` and `E`, paired into spans.
- **Percents named so,** such as `cpu_pct`, whose values may run from 0 to
  1 or from 0 to 100.
- **Offset axes labeled from the first start,** when the origin is
  arbitrary, as in Chrome's traces.
- **More bool words,** if real data asks for them.

## Alternatives

- **Reading only Nushell's formats,** as `into duration` does: simpler, but
  Go's `1.5s` is common in logs, and Nushell itself can't read it.
- **Building on jiff's friendly format,** with a check of this RFC's rules
  before it: jiff is well tested, but the check, which would reject what
  jiff reads differently, such as `1,500ms`, `5m` and `10:30:00`, would
  take most of a parser, and the fractions and bare `0` jiff doesn't read
  would still need code of their own.
- **A fraction only on the last part,** as jiff reads: `1.5hr 30min` and
  `1.5h30m`, which Nushell and Go read, wouldn't be.
- **A `-` on every part,** as Nushell 0.118's `into string` writes
  `-1min -59sec`: Max chose to read a sign only before the first part.
- **Reading `5m` as minutes,** as Prometheus and kubectl do: it would read
  millicores and meters as minutes.
- **Reading bare `k`, `M` and `G` as sizes:** GNU means binary units by
  them, Nushell decimal ones, and much data means counts.
- **Warning when a size is spelled as bits,** such as `100Mb`: it would
  catch megabits read as megabytes, but warn on every chart of a column
  that means megabytes, which Nushell and flags read without a warning.
- **Reading only empty cells as missing,** as polars and DuckDB do: one
  `unavailable` would keep a sensor's column as text.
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
  `took_min`, would stop being durations. Max chose to keep today's units.
- **Requiring `unix` or `epoch` in a Unix time's name:** `timestamp_ms`
  and `created_at_ms` would stay numbers, since some such columns count
  from an arbitrary start, as Chrome's `ts` does, and a wrong guess draws
  1970. Max chose to read them as Unix times, as Prometheus names them.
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
- **Ignoring spaces around values,** so ` 1` in hand-written CSV such as
  `1, 2` reads as a number: Max chose to keep values as written, as
  today.
- **Only units of a second or shorter after `ts`, `timestamp`, `date` and
  `at`,** so `ts_min`, `ts_hour` and `date_day`, more often a minimum or
  a part of a time, would stay numbers: Max chose to read any unit, as
  other names do.

## Costs

- **Numbers named with a unit change in line charts.** They get panels of
  their own, units on their axes and new titles, so the CI runs snapshots
  change.
- **Names that end in a unit by chance are misread,** in every chart now,
  not only in spans: `temp_min` as minutes, `bbox_h` as hours,
  `hour_of_day` as days, `avg_hr` as hours, `ops_s` as seconds, and
  `sales_us`, for sales in the United States, as microseconds. They must
  be renamed.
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
- **Text read as a kind by mistake:** decades such as `1960s` read as
  seconds; lists of ports such as `80,443` as a number; `100Mb`, which is
  megabits, as megabytes; and `1,500` as 1,500 in a locale that writes 1.5
  that way. `KB` and `kb` mean 1000 bytes, where Windows and
  JEDEC take `KB` as 1024, and Linux's `/proc` takes `kB` as 1024.
- **Some sizes stay text:** a column of sizes in bytes with no space, such
  as `648B`, and no larger unit beside them.
- **Charts of Nushell values and ISO dates change a little:** durations
  under a millisecond are labeled in `µs` or `ns`, those from 2 days in
  `day`, and axes of a few seconds may tick below a second.
- **Missing values warn,** so a chart of a sensor that drops out often
  carries a warning.
- **More to try for each cell,** though a column stops trying a kind at its
  first value that doesn't fit.
- **New dependencies for tests:** the polars plugin in the dev shell, and
  proptest.
- **One unit table for flags, cells and names,** larger than the options
  RFC's, to keep in step with Nushell's.

## Outcome

Max accepted this on 2026-12-22, after two reviews by a panel of models
and rounds of review by a fresh reader. He decided:

- **Durations in Nushell's, Go's and ISO 8601's formats and in words,**
  ISO 8601 without years, months or a sign; a fraction on any part; a
  leading `-` negating the whole duration, and no `-` on later parts, so
  `-1min -59sec`, as Nushell 0.118's `into string` writes it, stays text;
  a bare `0`; `m` as minutes only beside another part; and no clock text.
- **Sizes as the panel recommended:** units in any case, `KB` as 1000
  bytes, `B` needing a space unless the column has a larger unit, no bare
  suffixes or `Mi`, and bits read as bytes with no warning.
- **A parser of `render`'s own,** compared with jiff in tests, rather than
  a check before jiff.
- **Names in every chart,** keeping the units spans read today, `min`,
  `h`, `hr`, `hour` and `day` included, and accepting misreads such as
  `temp_min`, `bbox_h` and `avg_hr`.
- **Unix times by name:** `unix` and `epoch`, and `ts`, `timestamp`, `date`
  and `at` followed by any unit, in seconds when there's none, with
  fractions; a value out of range keeps the column a number, with a
  warning. No warnings for durations over 10 years or times before 1971.
- **`--no-detect-types` turns off names too,** and the module sends
  dataframes as other tables.
- **Offsets in timelines and flame charts, and ticks below a second,** in
  this RFC, as its third pull request.
- **Percents in a panel of their own,** titled `(%)`.
- **Thousands separators in groups of three only.**
- **Dates in ISO 8601 only,** with other formats left to a later RFC.
- **Words for missing values as gaps,** with a warning that's always shown
  and that counts them and lists the most common, as today's hint does;
  other words keep a column text.
- **Values kept as written,** without ignoring spaces around them.
- **Bare numbers in ranges set only plain numbers' panel,** and the options
  RFC's paragraph on `took_ms` points here.
- **The polars plugin in the dev shell,** for the tests.
- **Three pull requests:** tests and names; text, with ISO 8601 durations
  first; then offsets and ticks.

He also agreed to the smaller choices the RFC makes: names leaving out `m`,
`d` and `week`; ISO 8601 durations in either case and with a comma before
a fraction; offsets winning over a datetime only with both a start and an
end; `1,500ms` as 1500 ms, with no `+` or exponent in cells; timeline
states drawn as written; percents split at 10 times; units in brackets; a
unit at the end of a name as a unit, not a minimum; and a bare number
beside text with a unit never read through the column's name.

**Malformed data, decided later the same day.** The pull requests above also
follow the new [principles](../../principles.md): `render` fails when data the
chart needs is malformed, and ignores malformed values in columns the chart
doesn't use. That changes three cases:

| Input | Before | Now |
|---|---|---|
| A value that doesn't match the type the rest of its column, or a flag, calls for, such as `2026-13-45` among dates | The column becomes text. One bad date can switch a line chart to row numbers with no warning, and `--x day` fails without naming the bad value | Fails |
| A CSV row with more fields than the header | Leaves out the extra fields, with a warning | Fails |
| A span that ends before it starts | Leaves out the row, with a warning | Fails |

Each error says where the bad data is. Words for missing values are still
gaps, with their warning, and timelines still draw states as written.

For columns the chart needs, this replaces "other words keep a column text".
One question is still open, to settle with Max before building it: when
`render` picks the columns, does a column count as needed if only its bad
values keep it from being picked?
