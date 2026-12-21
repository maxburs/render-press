# RFC: Reading durations, sizes and other types from data

**Status:** proposed

`render` reads numbers, bools and ISO 8601 dates from text, and takes
Nushell's durations, file sizes and datetimes as they are. Everything else
stays text. So `1.5s`, `12 MB` or `45%` in a CSV column can't be drawn, and
a number named `took_ms` is a duration in a timeline but a plain number in a
line chart. This RFC reads more of what real data holds, and fills the gaps
in the tests of types.

Accepting this RFC means:

1. **Durations and sizes written as text are read as them,** in Nushell's,
   Go's and ISO 8601's formats, such as `1sec 500ms`, `1m30s`, `PT1M30S` and
   `12 MB`, by the parser the [options RFC](../2026-12-20-chart-options/README.md)
   adds for `--y-min` and `--y-max`.
2. **A number named with a unit is a duration or a size in every chart,**
   such as `took_ms` or `size_bytes`, not only as a span's duration, under a
   stricter rule for names. Numbers named as Unix times, such as
   `created_unix` or `startTimeUnixNano`, are datetimes.
3. **Timelines and flame charts take offsets** from the start of a run as
   spans' starts and ends, such as `start_ms` and `end_ms` or Nushell
   durations, and draw them on a duration axis.
4. **Percents, thousands separators, two more date formats and words for
   missing values are read too,** such as `45%`, `1,234`, the dates
   Nushell's `to csv` and Go programs write, and `NA`.
5. **Tests cover each type from each input,** from one table of cases,
   written before the changes so each change shows as a diff to it.

Charts of Nushell values, ISO dates, and numbers whose names have no unit
stay the same. Charts of numbers named with a unit change; see
[Costs](#costs).

## Why

- **Common tools write durations and sizes as text.** Nushell's own `to csv`
  writes `1sec 500ms` and `1.5 kB`, so a table saved as CSV doesn't read back
  as it was. Go programs log durations as `1.5s` or `1m30s`, and
  `docker images --format json` gives sizes as `"187MB"`.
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
  enough.
- **One word keeps a column of numbers as text.** Home Assistant writes
  `unavailable` when a sensor drops out, SQL tools `NULL`, R `NA`, and
  Excel `#N/A` or `#DIV/0!`. `render` warns and leaves the column out, so
  our own [fixture script](../../../tests/fixtures/derived/make.nu) turns
  Home Assistant's words into nulls before charting.
- **The tests miss whole types and inputs.** No test reads a file size
  from Nushell end to end, a bool from JSON, or a duration as a line chart's
  x. Dataframes have no tests at all, and the thresholds that pick a
  duration's unit are tested only through one chart.

## Proposal

### What text is read as

Detection stays per column: a column is a kind only if every value in it
that isn't empty reads as that kind. The kinds are tried in this order,
since some columns read as more than one: datetime, number, percent,
duration, size, bool. A column that reads as none of them stays text, with
today's warning when a few words are all that keep it so.

- **Spaces around a value are ignored,** so hand-written CSV such as `1, 2`
  reads as numbers, and a cell of only spaces is empty. Column names are
  kept as they are.
- **A bare `0` fits a column of durations, sizes or percents,** as in `0`,
  `1.5s`, `2s`.
- **Values with units win over names:** a column named `took_ms` holding
  `1.5s` is 1.5 seconds, as a Nushell duration in it is today.
- **Text and native values don't mix,** except for
  [words for missing values](#other-text): a JSON column of `150` and
  `"1.5s"` stays mixed, but one of `21.5` and `"unavailable"` is a number
  with a gap.

`--no-detect-types` keeps text as text, as today.

### Durations

A duration is one or more parts, each a number and a unit, with or without
a space between them, each unit once, from the largest to the smallest.
Any part may have a fraction, but not a sign or an exponent; a `-` before
the first part makes the whole duration negative, as in Nushell's
`-1sec 500ms`. So `1s-5s`, `5ms10h` and `1s 1s` aren't read.

| Format | Examples | Written by |
|---|---|---|
| Nushell's | `1sec 500ms`, `1hr 30min`, `-2sec`, `1wk 1day` | Nushell's `to csv` and `to text` |
| Go's | `1.5s`, `1m30s`, `2h0m0s`, `150ms`, `1.25µs` | Go's `time.Duration`, and tools written in Go |
| Words | `150 ms`, `1.5 s`, `2 hours`, `3 days` | People, and test runners such as Jest |
| ISO 8601 | `PT1M30S`, `PT0.5S`, `P1DT2H`, `P2W` | YouTube's and Azure's APIs, Java's `Duration` |

Units are lowercase, except in ISO 8601. One table of them serves values,
flags and [names](#units-from-names), though names take fewer:

| Unit | In values | In names |
|---|---|---|
| Nanoseconds | `ns`, `nsec`, `nanos`, `nanosecond`, `nanoseconds` | The same |
| Microseconds | `us`, `µs`, `μs`, `usec`, `micros`, `microsecond`, `microseconds` | The same |
| Milliseconds | `ms`, `msec`, `millis`, `millisecond`, `milliseconds` | The same |
| Seconds | `s`, `sec`, `secs`, `second`, `seconds` | All but `second` |
| Minutes | `m`, `min`, `mins`, `minute`, `minutes` | `mins`, `minutes` |
| Hours | `h`, `hr`, `hrs`, `hour`, `hours` | `hrs`, `hours` |
| Days | `d`, `day`, `days` | `days` |
| Weeks | `wk`, `wks`, `week`, `weeks` | `weeks` |

- **`m` is minutes only beside another part,** as in `1m30s`, `1m 30s` or
  `2h5m`. Alone, as in `5m`, it's also meters, millicores in Kubernetes, or
  months, so it isn't read.
- **ISO 8601 durations are read without years, months or a sign,** since
  the length of a year or a month depends on the date. Their letters are
  uppercase, after a `P`.
- **Not read:** clock text such as `00:01:30`, since `10:30:00` is also a
  time of day; month and year units; durations longer than about 292
  years, which Nushell's can't hold, so text reads as it would in Nushell;
  and text around the duration, as in docker's `Up 3 hours`.

A column may mix formats and units, as Go's output does (`950ms`, then
`1.2s`).

### Sizes

A size is a number, an optional space, and a unit: `B`; decimal `kB` to
`EB`; or binary `KiB` to `EiB`. Units are in any case, as in Nushell and
the options RFC, so `12 MB`, `12MB`, `12mb`, `1.5 GiB` and Nushell's
`-5.0 kB` are read, and `KB` is 1000 bytes, as Nushell takes it. Sizes are
kept in bytes and labeled in decimal units up to `PB`, as Nushell's sizes
are today, whichever unit they're written in.

- **`B` needs a space before it,** as in Nushell's `999 B`, unless another
  value in the column has a longer unit, as in `648B` beside `1.2kB`. `7B`
  and `70B` are sizes of language models, and `1.2B` is often a billion.
- **Not read:** bare suffixes such as `12K`, `1.5G` or `12.5k`, since GNU's
  `ls -h` and `du -h` mean binary units by them, Nushell reads `12.5k` as
  12,500 bytes, and elsewhere they're counts, such as `12.5k` views.
  Kubernetes's `128Mi`, pairs such as docker's `10.5MiB / 1.94GiB`, and
  sizes over about 9.2 EB, which Nushell's can't hold, aren't read either.

### One parser for flags and cells

The options RFC adds a parser for `--y-min 2sec` and `--y-max 10MB`; it's
being built now. Cells use the same parser and unit table, extended with
the formats above. Flags take every duration and size cells do, such as
`--y-max 1m30s`, and `B` without a space, as in `--y-max 500B`, as the
options RFC does. They take percents too, such as `--y-max 100%`, which
sets the percents' panel, but not thousands separators or words for
missing values. In Nushell, flags take Nushell's values, such as `90sec`,
as the options RFC says, and text, such as `"100%"`, passed on as written,
since Nushell has no percents. The options RFC's units are a subset of the
table above, so nothing it accepts changes.

### Other text

- **Percents:** a column whose every value ends in `%`, such as `45%`,
  `-3.5%` or `45 %`, reads as numbers in percent: 45, -3.5 and 45. A
  column mixing `45%` and `0.5` stays text. Percents share a panel only
  with percents, titled `(%)` as durations are titled with their unit. When
  a chart has too many lines to draw, percents aren't ranked by their
  totals, as counts and durations are. As a line chart's x, they're
  numbers, titled with `(%)`.
- **Thousands separators:** commas in groups of three, after a first group
  that doesn't start with 0, as in `1,234` and `-12,345,678.9`, so `1,5`,
  `12,34` and `0,125` stay text. Nushell's `detect type`
  reads `1,234` the same way. Spaces and dots as separators aren't read.
- **Two more date formats** are read as datetimes:
  - RFC 2822, such as `Fri, 2 Jan 2026 10:00:00 +0000`, which Nushell's
    `to csv` writes, with a note in brackets after it, such as
    `(a year ago)`, which jiff's parser skips. Email headers and RSS feeds
    use the format too.
  - Go's, such as `2026-01-02 10:00:00 +0000 UTC` or
    `2026-01-02 10:00:00.25 +0000 UTC`, which Go programs print by
    default, and docker writes as `CreatedAt`. The zone's name after the
    offset is ignored, and so is a reading of Go's monotonic clock after
    that, such as `m=+0.001`.
- **Words for missing values** are gaps, as empty cells are, in a column
  whose other values read as one kind: `null`, `none`, `nil`, `undefined`,
  `na`, `n/a`, `nan`, `-`, `--`, `\N`, `(null)`, `unknown` and
  `unavailable`, in any case, and Excel's errors: `#N/A`, `#NULL!`,
  `#DIV/0!`, `#VALUE!`, `#REF!`, `#NAME?`, `#NUM!`, `#CALC!` and
  `#SPILL!`. They're reported as info, shown with
  `--verbose`, as in `12 cells of temperature were "unavailable"`. A column
  with no other values stays text, so a timeline still draws a sensor that
  was `unavailable` all day as a state, and a category named `unknown` is
  kept.
- **The hint for a column that's almost one kind** drops its words, as the
  hint for dates does today, rather than suggesting `into float`, which
  can't read `1.5s`, `45%` or `1,234`.

Not read for now: `yes`, `no`, `on` and `off` as bools, since they're also
states; other date formats, such as `01/02/2026`, whose order varies; and
currency.

### Units from names

Today, a number named with a duration unit is a duration only as a span's
duration. This RFC reads names when detecting types, so the column is a
duration or a size in every chart, and in `--explain`, as `took_ms:
duration (ms, from its name)`. Names apply to numbers from any input: JSON
numbers, Nushell's ints and floats, dataframes, and text read as numbers.
They're kept as floats, as every number is today, so they don't have the
limits that text takes from Nushell.

A name has a unit when it ends in one, in any case, and the unit starts a
word of the name: after `_`, `-`, `.` or a space, or at a camelCase hump,
as in `took_ms`, `durationSeconds`, `rss_kB` and `heapMiB`. The end is
matched before the name is split into words, so `heapMiB` ends in `MiB`,
not `b`. Durations take the units in the table's last column above; sizes
take `bytes`, `kb` to `eb` and `kib` to `eib`, where `kb` is 1000 bytes, as
in values. A name has no unit when:

- **It's only the unit,** except for `ms`, `ns`, `bytes`, `nanoseconds`,
  `microseconds`, `milliseconds`, `seconds`, `minutes`, `hours`, `days`
  and `weeks`. Shorter words alone may be something else, such as `us`.
- **It's a rate:** the word before the unit is `per`, another unit of time
  or size that values take, such as `b` or `mb`, or a unit of length or
  volume: `mm`, `cm`, `m`, `km`, `ft`, `mi`, `ml` or `l`, as in
  `requests_per_s`, `read_mb_s` and `wind_m_s`; not `in`, as in
  `duration_in_ms`. `/` doesn't start a word, so `rxpck/s` has no unit
  either.
- **It's named like a time:** the word before the unit is `ts`,
  `timestamp`, `date` or `at`, as in `timestamp_ms` and `created_at_ms`.
  These stay numbers, and `--verbose` suggests a
  [Unix time's name](#unix-times).

Names take fewer units than values, since some words name other things:
`second`, `minute`, `hour` and `day` name a part of a time, as in `hour`
from 0 to 23, or `hour_of_day`, which a timeline today takes as spans'
lengths in days; `min` is a minimum, as in `temp_min`; `h` is a height, as
in `bbox_h`; and `hr` is a heart rate, as in `avg_hr` in fitness exports.

A duration from a name that's longer than 10 years warns that it may be a
Unix time: `event_time_ms reads as 54 years; if it's a Unix time, name it
event_time_unix_ms`. `time` alone doesn't make a Unix time, since
`response_time_ms` and `elapsed_time_ms` are durations. The warning doesn't
change how the column is read.

#### Unix times

Numbers are Unix times, datetimes in UTC, when their names have `unix`
followed by nothing but `time`, `ts`, `timestamp` or `epoch`, then a unit,
each optional; or `epoch` directly followed by a unit. The units are those
of names, and `nano`, as OpenTelemetry writes it. With no unit, they're
seconds. Any of them may have a fraction. Unix names are checked before
durations' names, so `epoch_ms` is a time.

Unix times are drawn in the local time zone, and kept to the microsecond,
as ISO times with an offset are. A column with a value out of a datetime's
range stays a number, with a warning. Datetime axes tick at 1 second at
the finest, so a trace shorter than a few seconds gets few ticks; it's
better drawn as offsets, until [later](#room-for-later).

| Name | Read as |
|---|---|
| `created_unix`, `unix_time`, `ts_unix` | Seconds since 1970 |
| `ts_unix_ms`, `epoch_ms`, `epochMillis` | Milliseconds since 1970 |
| `startTimeUnixNano`, `time_unix_nano` | Nanoseconds since 1970 |
| `unix_socket_count`, `epoch`, `epoch_time`, `timestamp` | Numbers, as today |

`epoch` alone is a training round in machine learning logs, and
`epoch_time` may be how long one took. This stays within the architecture
RFC's rule: the name gives the unit, never the size of the numbers.

### Offsets in timelines and flame charts

A span's start and end may be durations, which are offsets from the start
of a run, instead of datetimes. They can be Nushell durations, text
durations, or numbers named with a unit, as in `start_ms` and `end_ms`.
`--start` and `--end` take any of them, such as `offset_ms`; start and end
words matter only when picking. `started_at_ms` is named like a time, so
it stays a number.

- **Start and end are both datetimes or both offsets;** a mix fails, saying
  which is which. A span's length, given with `--duration` or picked, works
  with either.
- **Picking columns:**
  - `--start`, `--end` and `--duration` come first, and `--start` and
    `--end` now take durations too.
  - A datetime named like a start, such as `started_at`, makes the times
    datetimes, as today.
  - Otherwise, a duration named like a start, such as `start_ms`, makes them
    offsets, ahead of other datetimes, such as `logged_at`. Its end is a
    duration named like an end, such as `end_ms`; or else another duration,
    the span's length; or else, as today, the next change of state.
  - A duration named like a start or an end is never a span's length.
- **The x axis is a duration axis,** like a line chart's when its x is a
  duration, from the earliest start to the latest end, labeled in a unit
  picked from its range. Its title has no time zone.

Chrome's complete events (`"ph": "X"`) have `ts` and `dur` in
microseconds, with no unit in their names. Renamed `start_us` and
`dur_us`, or made Nushell durations, they draw as a timeline. Flame charts
need a path, or ids and parents, which the events don't have.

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
  `in (s)`. A name that's only a unit, such as `ms`, and a Unix time's
  name are kept whole. `--y-title` and `--x-title`, from the options RFC,
  replace the title.

### Ranges on columns named with a unit

The options RFC sets ranges on numbers named with a unit, such as
`took_ms`, by bare numbers, as in `--y-max 2000`. Once they're durations, a
bare number sets the numbers' panel instead:

- **When the chart has no numbers,** the options RFC's warning for a range
  that matches no panel applies, and names the unit from the column's
  name, or else the panel's: `--y-max 2000 matches no panel; took_ms is in
  milliseconds, so try --y-max 2000ms`.
- **When the chart also has plain numbers,** the range sets their panel,
  as the user may mean, and `--verbose` gives the same hint, in case they
  meant the durations.

That paragraph of the options RFC is superseded.

### Opting out

Names always apply, as they do for spans today, and `--no-detect-types`
keeps only text as text, as its help says. To keep a number named with a
unit as a number, rename it. Dataframes, which the Nushell module sends with
`--no-detect-types`, then read names as tables do, and their text stays
text.

### In the plan

- **Line charts** already store each measure's kind and unit, with its
  values in that unit, so a duration read from text or a name plans as a
  Nushell duration does. Percents are numbers with a new unit, `%`.
- **Timelines and flame charts** store times as milliseconds since 1970,
  in floats, and a datetime format for their labels. With offsets, they
  store milliseconds from 0, still in floats so microseconds are kept, and
  a duration unit instead, with a field saying
  which. It defaults to datetimes, so plans saved by an older `render` draw
  the same.
- **New units** are new values of the plan's unit, which older plans don't
  use.

`--help`, the [skill](../../../skills/render-press/SKILL.md) and the README
say what's read. The skill's limits on `150ms` and Unix times, and its
first step's advice to convert them, go.

### For the charts that come next

The RFCs for [bar, column and pie charts](../2026-12-21-bar-and-pie-charts/README.md),
and later area and scatter charts, rely on these rules:

- Strings stay strings; a column of numbers isn't a category because its
  values repeat.
- Words for missing values are gaps only in columns of another kind, so a
  category named `unknown` is kept.
- Durations and sizes read from text or names add up as Nushell's do,
  unless named like averages, rates or percentiles, such as `avg_ms` and
  `p95_ms`, as the bar charts RFC says. Percents don't add up, as ratios
  don't.

### Checking it

- **One table of cases, from every input.** A new `tests/types.rs` holds
  cases of cells and the kind and unit they read as, such as `["1.5s",
  "1m30s", ""]` as a duration. Each case is written as CSV, a JSON array,
  JSON Lines and the module's typed JSON, and `--explain` must give the
  same kind for all of them.
- **Text that stays text,** in the same table: `5m`, `12k`, `7B`, `1,5`,
  `00:01:30`, `P1Y`, `1.2kB / 648B`, `45%` beside `0.5`, and a column of
  only `unavailable`. **Misreads we accept** are cases too, so a change to
  them shows: `1960s` as seconds, `80,443` as a number, and `100Mb`, which
  is megabits, as megabytes.
- **Native values:** JSON numbers, bools and nulls; `[150, "1.5s"]` as
  mixed, and `[21.5, "unavailable"]` as a number with a gap; typed JSON
  with each declared type; and Nushell end to end, in
  `tests/nushell.nu`, with each of its types, including the sizes and bools
  missing today, and the module's `--no-detect-types`.
- **Round trips:** a Nushell table with each kind, written with `to csv`,
  gives the same kinds, units and roles in `--explain` as the table itself,
  and the same values to within what `to csv` rounds off: sizes to one
  decimal, and datetimes to the second.
- **Names:** a test in `names.rs` of names and the kind and unit each
  gives, including those that give none: `hour`, `hour_of_day`, `avg_hr`,
  `bbox_h`, `temp_min`, `requests_per_s`, `rxpck/s`, `read_mb_s`,
  `timestamp_ms`, `unix_socket_count`, `epoch` and `s`; and those today's
  rule splits wrongly, such as `heapMiB` and `rss_kB`.
- **Each kind in each role:** for each chart, a test of each kind in each
  role that takes it, and of the error for each kind that doesn't. Line
  charts: x as a datetime, number, duration (untested today), percent and
  Unix name; y as a number, duration, size, bool and percent. Timelines and
  flame charts: starts and ends as datetimes, offsets, Unix names and a
  mix; durations as durations, named numbers and text; and offsets picked
  beside another datetime.
- **Units:** tests of the thresholds that pick a duration's and a size's
  unit, at each boundary.
- **Dataframes:** the polars plugin added to the dev shell, at the same
  version as Nushell, and tests that each type a dataframe holds, other
  than text, plans the same as in the table it came from. Text in a
  dataframe stays text, since the module sends `--no-detect-types`.
- **Snapshots** of the CI runs line charts change, since `duration_s` and
  `median_s` become durations, with before and after screenshots in the
  pull request.

### Delivery

After the options pull request is merged, since this builds on its parser:
one branch and pull request, in four commits, each passing `tools/check.nu`,
with a GPT review of each:

1. **Tests of today's types:** the table of cases, from each input, with
   what `render` reads today, and the dataframe tests. Each later commit then
   changes rows of the table.
2. **Text:** durations, sizes, percents, thousands separators, the two date
   formats, spaces, words for missing values, and the new units, so text
   such as `300µs` plans in its final unit from the start.
3. **Names:** durations and sizes in every chart, the stricter rule, Unix
   times, titles and the range warning.
4. **Offsets** in timelines and flame charts.

Each commit updates `--help`, the skill and the docs for what it changes.

## Room for later

- **Clock text,** such as `00:01:30` from `ps` and `sacct`, read when the
  column is given with `--duration`, or named like a duration.
- **Kubernetes quantities,** such as `128Mi` and `250m`, and kubectl's
  ages, of which `5d3h` is read but `10m` isn't.
- **Prometheus names that end in `_total` or `_sum`,** such as
  `node_cpu_seconds_total`, whose unit is the word before.
- **A flag giving numbers' unit,** such as `--time-unit us` for Chrome's
  `ts` and `dur`, when renaming is awkward.
- **Chrome's begin and end events,** `B` and `E`, paired into spans.
- **Ticks below a second on datetime axes,** which tick at 1 second at the
  finest today, so traces shorter than a few seconds are better drawn as
  offsets.
- **Percents named so,** such as `cpu_pct`, whose values may run from 0 to
  1 or from 0 to 100.
- **Offset axes labeled from the first start,** when the origin is
  arbitrary, as in Chrome's traces.
- **More bool words** and **more date formats,** if real data asks for
  them.

## Alternatives

- **Reading only Nushell's formats,** as `into duration` does: simpler, but
  Go's `1.5s` is common in logs, and Nushell itself can't read it.
- **Reading `5m` as minutes,** as Prometheus and kubectl do: it would read
  millicores and meters as minutes.
- **Reading bare `k`, `M` and `G` as sizes:** GNU means binary units by
  them, Nushell decimal ones, and much data means counts.
- **Names only for spans, as today:** keeps line charts as they are, but
  the same column means different things in different charts, and the
  skill's advice to name units works only for timelines and flame charts.
- **Reading `min` and `h` in names,** with `min` a minimum only when a
  column has `max` in its place, as in `temp_min` and `temp_max`: whether
  a column is a duration would depend on which others are selected, and
  `bbox_h` is a height.
- **Reading `timestamp_ms`, `ts_ms` and `created_at_ms` as Unix times:**
  usually right, but Chrome's `ts` counts from an arbitrary start, and a
  wrong guess draws 1970. `--verbose` suggests a name instead.
- **`--no-detect-types` turning off names too:** one switch to opt out of
  everything, but dataframes would then read names differently from the
  tables they came from, unless the module stopped sending the flag for
  them, and spans would lose a rule they have today.
- **A new flag to turn off names:** another flag for a rare case that
  renaming handles.
- **Keeping the unit in axis titles,** as in `took_ms (s)`: keeps the
  column's name whole, but reads as milliseconds and seconds at once.
- **Picking the axis's unit from the name,** so `took_ms` is always labeled
  in milliseconds: a run of 90 seconds would be labeled `90000`.
- **Guessing Unix times from the size of numbers:** ruled out by the
  architecture RFC, since milliseconds since 1970 and other large counts
  look alike.
- **Warning about words for missing values,** as for other words: they're
  a normal way to write a missing value, and the chart already shows the
  gap.
- **Trimming column names too,** so `--y b` finds ` b`: two names could
  then trim to the same one.

## Costs

- **Numbers named with a unit change in line charts.** They get panels of
  their own, units on their axes and new titles, so the CI runs snapshots
  change. A column named with a unit by chance, such as `sales_us` for
  sales in the United States, becomes microseconds, and must be renamed.
- **Ranges set by bare numbers on those columns change meaning,** with a
  warning, or with only a note under `--verbose` when the chart also has
  plain numbers. `render` has no other users yet.
- **The stricter rule for names stops some spans' durations being read,**
  such as `took_h` and `took_min`, which now fail as numbers with no unit,
  and must be renamed, as in `took_hours`. Names such as `hour` and
  `avg_hr`, which were read as durations by mistake, fail too.
- **Text read as a kind by mistake:** decades such as `1960s` read as
  seconds; lists of ports such as `80,443` as a number; `100Mb`, which is
  megabits, as megabytes; and `1,500` as 1,500 in a locale that writes 1.5
  that way. `kb` means 1000 bytes where Linux's `/proc` means 1024.
- **More to try for each cell,** though a column stops trying a kind at its
  first value that doesn't fit.
- **A new dependency in the dev shell,** the polars plugin, for tests only.
- **One unit table for flags, cells and names,** larger than the options
  RFC's, to keep in step with Nushell's.
