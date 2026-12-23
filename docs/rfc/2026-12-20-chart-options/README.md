# RFC: Titles, y ranges, log scales and hiding the legend

**Status:** accepted, 2026-12-20. See [Outcome](#outcome).

`render` picks a chart's columns and draws it, but the user can't title it,
set its y axis's range, use a log scale, or hide its legend. Kusto's `render`
can, with `title`, `xtitle`, `ytitle`, `ymin`, `ymax`, `xaxis`, `yaxis` and
`legend`
([render operator](https://learn.microsoft.com/en-us/kusto/query/render-operator)).
This RFC adds those flags, the first chart options built on the
[scene RFC](../2026-12-20-scene/README.md).

Accepting this RFC means:

1. **Every chart takes `--title`, `--x-title` and `--legend`.**
2. **Line charts also take `--y-title`, `--y-min`, `--y-max`, `--y-log`
   and `--x-log`.**
3. **The options are stored in the plan,** as the columns given with `--x`
   or `--y` are, so a chart in Nushell carries them wherever it's drawn.

Charts drawn without these flags stay the same.

## Why

- **A chart that's shared needs a title.** A PNG saved with `--out` or
  `save` says nothing about what it shows, other than its column names.
- **A line chart's y axis always includes 0.** Values from 1,000 to 1,010
  draw as a flat line at the top of the plot, and there's no way to zoom in.
  Nor can two charts be drawn on the same range to compare them.
- **Data that spans orders of magnitude,** such as latencies or file sizes,
  needs a log scale: on a linear one, everything but the largest values
  lies along the bottom.
- **Column names make poor titles,** such as `p95_latency_ms` or
  `startTimeUnixNano`.
- **A legend can take more room than it's worth,** such as ten hosts' names
  over a short chart, when the user only wants the overall shape.

## Proposal

### The flags

| Flag | Charts | Kusto | Does |
|---|---|---|---|
| `--title TEXT` | all | `title` | A title above the chart |
| `--x-title TEXT` | all | `xtitle` | Names the x axis, in place of its column's name |
| `--legend top\|none` | all | `legend` | Where the legend goes: `top`, as now, or `none` to leave it out |
| `--y-title TEXT` | line chart | `ytitle` | Names the y axis, in place of its measures' names |
| `--y-min VALUE`, `--y-max VALUE` | line chart | `ymin`, `ymax` | The y axis's range |
| `--y-log` | line chart | `yaxis=log` | A log scale for y |
| `--x-log` | line chart | `xaxis=log` | A log scale for x, when x is a number or a duration |

The names follow ours, such as `--no-detect-types`, rather than Kusto's
`xtitle` or `legend=hidden`. `--legend` takes a place rather than being a
`--no-legend` switch, so that other places, such as `right`, can come later
without a second flag. Flags that only fit a line chart aren't offered
on timelines and flame charts: their y axis is lanes or depth, not a scale.

### Titles and the legend

- **`--title`** goes at the top of the image, above the legend, left-aligned
  as panel titles are, in 14-pixel text, a size up from labels. It gets the
  image's width less padding, and is shortened with "…" to fit. `--out`
  uses it in place of the summary in the "wrote" line and in a `.md`
  file's alt text.
- **`--x-title`** replaces the name under the x axis: a line chart's x
  column, or a timeline's or flame chart's `start → end`. What `render`
  adds that the user can't know is kept: the time zone after a datetime,
  such as `Started (PST)`, and the unit after a duration, such as
  `Elapsed (ms)`.
- **`--y-title`** replaces the panel title's measure names, keeping the
  axis's unit: `--y-title Latency` gives `Latency (ms)`. For now it's for
  charts with one panel. With more, it's a warning under the chart, and the
  panels keep their titles: how many panels there are depends on the data,
  so failing would break a script on tomorrow's data.
- **`--legend none`** leaves the legend out. When several measures share a
  panel without series, the legend is what names them, so `--legend none`
  puts their names back in the panel's title, unless `--y-title` replaces
  them.
- **An empty title,** such as `--x-title ""`, leaves that title out,
  unit and time zone included. `--title ""` is the same as no title, so
  `--out` keeps the summary.

On the command line, `--y-min` and `--y-max` take values starting with `-`,
such as `--y-min -5`, which clap reads as a flag by default. A title that
starts with `-` is given as `--title=-5%`. The Nushell module passes every
value as `--flag=value`.

### Y ranges

A line chart draws one panel for each kind of measure (numbers, durations,
file sizes and bools), and splits numbers more than 10 times apart into
panels of their own. `--y-min` and `--y-max` apply by kind:

- **A bare number,** such as `--y-max 100` or `--y-min -5`, sets the
  numbers' panel.
- **A duration or a size,** such as `--y-max 2sec` or `--y-max 10MB`, sets
  the durations' or the file sizes' panel. Durations take Nushell's units
  (`ns`, `us`, `µs`, `ms`, `sec`, `min`, `hr`, `day`, `wk`), and also `s`
  and `h`. Sizes take `B`, decimal units (`kB` to `EB`) and binary ones
  (`KiB` to `EiB`), in any case, as Nushell does.
- **`0`** sets every kind on the chart that isn't given a value of its
  own, so `--y-min 0 --y-min 1sec` starts numbers and sizes at 0 and
  durations at 1 second. It never warns about kinds the chart doesn't have.
  `0sec` and `0B` set only their own kind.
- **Each flag takes one value a kind,** repeated for more:
  `--y-max 100 --y-max 2sec`. A second value for a kind fails, except
  that a bare `0` gives way to another number, as in `--y-min 0 --y-min 5`.
  In Nushell, it's a list: `--y-max [100 2sec]`.

Columns read from CSV or JSON text are numbers, even when they're named
with a unit, such as `took_ms`, since only Nushell's durations and file
sizes are durations and sizes in a line chart today. So their ranges are
bare numbers in the column's unit: `--y-max 2000`, not `--y-max 2sec`.

> [!NOTE]
> Superseded by the
> [data types RFC](../2026-12-21-data-types/README.md#ranges-on-columns-named-with-a-unit),
> which reads such columns as durations and sizes in line charts, so their
> ranges take units, as in `--y-max 2sec`, and a bare number sets only the
> panel of plain numbers.

With a number `--y-max`, numbers share one panel instead of splitting by
size: the split gives each its own top, which `--y-max` now sets for all of
them. So `--y-title` works on more charts. `--y-min` alone keeps the split,
since each panel's top still comes from its data.

A value for a kind no panel has, such as `--y-max 2sec` on a chart without
durations, is a warning under the chart. `--y-min` at or above `--y-max` for
the same kind fails. Bool panels keep their range of false to true.

**The axis:**

- A given end is the axis's end, not rounded to a tick. The ticks fall at
  round values between.
- The other end comes from the values inside the range, as today: the
  bottom includes 0, unless `--y-min` is given or 0 is above `--y-max`.
  So `--y-min` is what lets an axis start above 0.
- If that leaves no room, because no value lies inside the range or they
  all equal the given end, the axis reaches past the given end, into the
  range, by a tenth of the end's size and at least 1, rounded out to a
  tick. So `--y-min 100` over values up to 50 draws an empty panel from 100
  to 110, and `--y-max -100` over values above it one from -110 to -100.
- A duration's or size's unit is picked from the axis's range, given ends
  included, not from the data alone. So `--y-max 30sec` on data that peaks
  at 5 minutes labels the axis in seconds.

Lines are cut where they leave the plot, once, as the chart fills in the
scene: after points are mapped to pixels and drawn as steps, and before
they're dashed. So the scene needs no clipping shape, no painter has to
clip, and a line that leaves and comes back isn't joined across the gap.
Dots outside the range are left out. Since the user asked for the range,
the points outside it are info, printed with `--verbose`, not warnings.
There's a line for each measure and end with points past it, such as
`5 points of latency below 1 s` and `12 points of latency above 2 s`, with
the end written in the axis's unit rather than as it was given, which from
Nushell is in nanoseconds or bytes.

From Nushell, durations and file sizes are passed as whole nanoseconds and
bytes, such as `1500000000ns`, since `into string` writes `1sec 500ms` and
rounds sizes to one decimal. Reading durations and sizes from text is also
the start of reading them in CSV columns; see [Room for later](#room-for-later).

### Log scales

- **`--y-log`** draws every panel except bool panels on a log scale, and
  numbers share one panel, since the log scale does what splitting them by
  size did. Points at or below 0 can't be drawn on it, so they're left out,
  with a warning that counts them, and their lines break there as at empty
  values.
- **`--x-log`** does the same for x, when it's a number or a duration. With
  a datetime x or the row number, it fails. It also fails if no point is
  left, since there's then no x axis to draw. Under `--y-log`, by contrast,
  a panel can draw empty beside others.
- **What's left out goes first.** Points that can't be drawn are left out
  before `render` picks which series and measures to keep, groups them into
  panels and compares them with a range. So they don't take the place of
  ones that can be drawn, and aren't counted twice. Their columns stay, so
  a measure with no points left still has its panel. The warning counts
  the points left out of the lines that are drawn.
- **Ticks** fall on powers of 10. When the axis's top is less than 100
  times its bottom, 2 and 5 times each power are ticks too, and when fewer
  than two of those fit, the ticks are round values, as on a linear axis.
  They're thinned to fit the panel. Each label gets the decimals it needs,
  since 0.01 and 1,000 can share an axis.
- **Durations and sizes** are kept in nanoseconds and bytes on a log axis,
  with ticks at powers of 10 of them. Each tick is labeled in the largest
  unit it's a whole number of, such as `100µs`, `1ms` and `1,000s`, or
  `10kB` and `1MB`, which adds µs and ns to the units labels use. No power
  of 10 of seconds is a whole number of minutes, so longer times stay in
  seconds, such as `100,000s`. The axis's title then has no unit, for x
  as for y, and `--y-title` is shown as it's given.
- **Ranges:** an end that isn't given is the power of 10 at or past the
  values in range that are above 0, so values from 30 to 70 run from 10 to
  100. Where that leaves no room, because the values are all one number,
  all equal a given end, or there are none, each end that isn't given goes
  a power of 10 further. So 100 alone runs from 10 to 1,000, `--y-min 100`
  with nothing above it from 100 to 1,000, and a panel with no values and
  no given ends from 1 to 10, with the warning. Given ends must be above 0,
  or it fails.

### In the plan

The options are part of each chart's plan, as the columns given with `--x`
or `--y` are, since they're choices about the chart, and some change it:
a log scale leaves points out, and its warnings come from the plan. A
chart value in Nushell holds the plan, so `render show`, `save` and the
display hook draw the chart with its options, and neither `render draw`
nor the module's chart record gets new fields.

- The flags every chart takes are one struct, flattened into each chart's
  flags and stored in each plan.
- A range is stored as a value for each kind. What the warnings count,
  such as points left out by a log scale, is stored too, as other warnings'
  counts are.
- The new fields default to none, so plans saved by an older `render`
  still draw as if no option was given. Fields already in plans keep their
  shapes.
- `--explain` lists the options given, beside the columns chosen.

The Nushell module's `render linechart`, `render timeline` and `render
flamechart` take the same flags. `--y-min` and `--y-max` take a number,
a duration, a file size or a list of them. `--help`, the
[skill](../../../skills/render-press/SKILL.md) and the README say what each
does.

### Checking it

- Tests of each flag, each error and each warning, and of reading
  durations and sizes, such as `1.5sec`, `10MiB` and `2KB`.
- Tests of negative values, of repeated flags, and of Nushell lists through
  both `--plan` and `--out`.
- Tests of lines that leave the plot and come back, of steps and dots near
  its edges, and of log axes with one value, no values above 0, and
  narrow ranges.
- A saved plan drawn with `render draw` matches the chart drawn directly,
  with every option, and plans saved before this change, for each chart,
  still draw.
- The test that no text is cut off, from the scene RFC, also runs with long
  titles.
- A snapshot of a line chart with every option, and one of a timeline with
  `--title`, `--x-title` and `--legend none`.
- Before and after screenshots in the pull request, as
  [AGENTS.md](../../../AGENTS.md) asks.

### Delivery

One branch and pull request, in three commits, each passing
`tools/check.nu`, with a GPT review of each: the options in the plan with
`--title`, `--x-title` and `--legend`; `--y-title`, `--y-min` and
`--y-max`; then `--y-log` and `--x-log`.

## Room for later

- **`--y-title` for several panels,** such as one title each.
- **Reading durations and sizes in CSV and JSON,** such as `1.5s` or
  `12 MB` in a column, or a number named `took_ms`, built on the parsing
  `--y-min` and `--y-max` need. See [Costs](#costs) for what that changes.
- **Kusto's other options:** `accumulate`, for running totals, and
  `ysplit=axes`, for a second y axis. Stacked charts, Kusto's `kind`, come
  with bar and area charts.
- **An x range,** such as a time window for a timeline. Kusto has none.
- **More places for the legend,** such as `--legend right`, beside the
  plot.

## Alternatives

- **Kusto's names,** `--xtitle`, `--ymin` or `--legend hidden`: familiar to
  Kusto users, but unlike our other flags and Nushell's.
- **A `--no-legend` switch,** like `--no-detect-types`: shorter, but
  putting the legend somewhere else later would need a second flag beside
  it.
- **Options given when drawing,** as `--theme` and `--height` are, instead
  of in the plan: `render draw` and the module's chart record would each
  need them, and a log scale's warnings would come from drawing, which
  has none.
- **One y range for every panel, in each panel's unit:** shorter, but the
  unit is picked from the data, so `--y-max 500` could mean 500 ms on one
  run and 500 s on the next.
- **`--y-min` and `--y-max` only with one panel:** simpler, but a chart of
  durations beside counts couldn't be given a range at all.
- **Keeping numbers split by size under `--y-max` or a log scale:** each
  panel would get the same top, or a log scale it doesn't need, and
  `--y-title` would work on fewer charts.
- **`--y-title` failing with several panels:** clearer, but whether it
  fails would depend on the data.
- **Clipping in the scene,** with an SVG clip path: a sixth kind of shape
  that every painter must support, where cutting lines at the edge takes a
  few lines of arithmetic.

## Costs

- Eight more flags in `render linechart --help`, and three in the others'.
- Plans grow a field each, which every new chart must also store.
- Parsing durations and sizes in flags adds a unit table to keep in step
  with Nushell's.
- **Ranges on columns such as `took_ms` will change meaning** if line
  charts later read them as durations: `--y-max 2000` would then match no
  panel, with a warning, and need to become `--y-max 2sec`. Reading them as
  durations first would avoid that.

## Outcome

Accepted on 2026-12-20, after a review by three models and two rounds of
review by a fresh reader. Shared chart options come before the work on types.
The decisions:

- **Names of our own,** in kebab case, rather than Kusto's.
- **A y range for each kind of panel,** with a warning when a kind matches
  no panel.
- **`--y-title` for one panel only, for now,** as a warning rather than a
  failure with several, since how many there are depends on the data.
- **Points outside a range are reported only with `--verbose`.**
- **Numbers share one panel under a number `--y-max` or `--y-log`.**
- **`--legend top|none`** rather than `--no-legend`, so the legend can go
  elsewhere later without a second flag.
- **Options before types,** accepting that ranges on columns such as
  `took_ms` will change meaning if line charts later read them as
  durations; `render` has no other users yet.

The smaller choices the RFC makes were accepted too: units kept after the
axis titles, a 14-pixel title, repeated flags rather than comma lists, how
a bare `0` works, empty titles, and long log durations labeled in seconds.

### What was built differently

- **Lines are cut by value, not in pixels.** x is mapped to pixels and
  steps are added first, as planned, but y stays a value until each segment
  is cut where it crosses an end. Whether it crosses is decided from the
  values, and on a log axis where it crosses comes from the logarithm of
  their ratio. So an outlier far past the plot can't overflow a pixel, and
  two values on either side of an end keep the segment between them, even
  when their logarithms round to the same number.
- **`--x-log`'s axis runs over the x values,** as a linear x axis does,
  rather than out to powers of 10, so lines reach both sides of the plot. A
  single x value v runs from v/10 to 10v.
- **When a log axis falls back to round ticks, they share one unit,** as on
  a linear axis: `800ms` to `1,200ms`, with no `1s` among them.
- **A row with no x leaves out its measures' values before lines are
  picked,** whether its x is empty or `--x-log` leaves it out, and series
  and measures with no points left go last when picking which to keep.
  Before, a measure with values only in rows without an x could take the
  place of one that's drawn. This applies without options too, though no
  fixture's chart changed.
- **Ticks stay whole numbers only when the values in range and the given
  ends are all whole numbers,** so `--y-max 2.5` over counts puts ticks
  every 0.5. The RFC left this open.
- **Numbers are read exactly,** in the data and in saved plans, so a plan
  drawn with `render draw` matches the chart drawn directly.
- **Units are applied in decimal,** so `0.3sec` is exactly 300,000,000 ns. A
  value that isn't 0 but reads as 0, such as `1e-400`, fails as too small to
  tell from 0.
- **`--y-max 1,000` fails with a hint** to write numbers without separators,
  and to repeat the flag for more than one value.
- **`--explain` writes each range as text,** one value for each kind, such
  as `"y_min": "-5, 150 ms"`.
- **A range set only by a bare `0` is checked against the kinds the chart
  has:** `--y-min 0 --y-max 0` fails on a chart of numbers, as 0 isn't below
  0, but draws a chart of only bools, which ranges don't set.
- **A line chart with nothing to draw fails, and says why,** rather than
  drawing empty axes under an x axis made up for them. Without options,
  that's a chart where no row has both an x and a value. `--y-log` and
  `--x-log` fail the same way when they leave out the last points, and the
  message names the one that did. A panel with nothing above 0 still draws
  empty beside others that have points. On a chart of only bools, `--y-log`
  warns that it matches no panel.
- **Ticks get a finer step when a given end leaves fewer than two on the
  axis:** `--y-min 51 --y-max 99` on a short panel gets ticks at 60 and 80,
  where the step of 50 chosen for its height left none between those ends.
  Where the finer step gives more ticks than fit, they're thinned, keeping
  at least two. A log axis does the same where fewer than two of its 1-2-5
  ticks fit.
- **A point on a given end that its line only touches is drawn as a dot,**
  rather than left out with the parts of the line outside the range.
- **Values in messages are written short.** Given ends are written in the
  largest unit that keeps them all exact to 3 decimals, such as `--y-min 130
  s isn't below --y-max 125 s`, not `2.1666666666666665 min`, or exactly in
  nanoseconds or bytes where no unit does. In the `--verbose` counts, the
  ends are in the axis's unit and rounded to 4 significant digits, such as
  `above 2.083 min`. They get more digits where fewer would put any of the
  panel's points on the other side of an end or bring the two ends
  together, so measures that share a panel write an end alike. A log axis
  has no one unit, so there each end is in the unit a linear axis would
  pick for it.
