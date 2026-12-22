# RFC: Area, stacked area and scatter charts

**Status:** proposed

`render` draws line charts, timelines and flame charts. Kusto's `render` also
draws `areachart`, `stackedareachart` and `scatterchart`
([render operator](https://learn.microsoft.com/en-us/kusto/query/render-operator)),
and its `kind` property sets whether areas stand on their own, stack, or stack
to 100%. This RFC adds the three, picking columns by themselves as the line
chart does. It follows the decisions in the
[bar, column and pie charts RFC](../2026-12-21-bar-and-pie-charts/README.md):
stacking is `--kind`, with Kusto's values; `render` doesn't count or add up
rows; and it keeps the table's order. That RFC is still proposed, but Max has
made those three decisions.

Accepting this RFC means:

1. **`render areachart` and `render scatterchart` are new charts,** each with
   its own folder, sharing the line chart's planning and layout.
2. **`render stackedareachart` is `render areachart --kind stacked`,** as in
   Kusto, so a query moved from Kusto keeps its chart's name.
3. **`--kind default|unstacked|stacked|stacked100` stacks areas** as it stacks
   bars, and `default` is `unstacked`.
4. **A stack lines its series up by x:** a series with no row at an x where
   another series has one stacks as zero, with a warning, and an empty value
   is a gap. Times off a regular grid can't be stacked, unless there are
   fewer than four distinct times, and nor can repeated rows: `render` says to summarize
   them into bins first. Number xs stack wherever they fall.
5. **A scatter plots one measure against another,** row by row, unsorted, as
   translucent dots.
6. **The skill stops turning away scatter charts,** and says when an area or a
   scatter fits better than a line.

Line charts, timelines and flame charts stay the same.

## Why

- **Stacks show a total and its parts at once.** Daily users by platform,
  power by device, or CI minutes by pipeline: a line chart shows each part,
  but the total has to be added up by eye.
- **Shares over time need `stacked100`,** such as the share of users on each
  platform, which a line chart can't show without computing percentages
  first.
- **Two measures against each other need a scatter,** such as request latency
  against payload size, or a pipeline's median duration against its success
  rate. The line chart sorts by x and joins the points, which draws a
  scribble when x isn't time.
- **Events need dots, not lines.** CI runs over a month, plotted by duration,
  are separate events; joining them with lines suggests a trend between them
  that isn't there. Today the line chart draws dots only for points that share
  an x, or stand alone between gaps.
- **Agents are told not to use `render` for these.** The
  [skill](../../../skills/render-press/SKILL.md) turns away scatter charts, so
  an agent writes a plotting script instead.

## Proposal

### The charts

| Command | Kusto | Draws |
|---|---|---|
| `render areachart` | `areachart` | Lines with the area under each filled; `--kind` stacks them |
| `render stackedareachart` | `stackedareachart` | The same as `render areachart --kind stacked` |
| `render scatterchart` | `scatterchart` | A dot for each row, unsorted and unjoined |

Each is a subcommand of `render` and a command in the Nushell module, with its
own folder in `src/charts/`, as the
[source layout RFC](../2026-12-19-source-layout/README.md) asks.
`stackedareachart` is another name for the area chart: it takes the area
chart's flags but not `--kind`, since Kusto's `stackedareachart` takes no
`kind` either. It makes an area chart's plan, so the summary line reads
`areachart: kind=stacked, x=date, y=active_users, by=platform`, and a saved
plan is the same whichever name made it.

Kusto's scatter chart has one kind, `map`, for longitudes and latitudes, left
for later. So `render scatterchart` takes no `--kind`.

### Picking columns for areas

An area chart picks columns as the line chart does: `--x`, `--y` and `--by`
override, and `--explain` says why. x is the first datetime, preferring names
like `time` or `*_at`, else a sorted number or duration, else the row number.
y is every measure not named like an ID; by is every repeating text column
that splits rows further, since an area chart draws a summarized table, whose
grouping columns the user chose. Panels split by kind (count, duration, size)
and by ranges more than 10 times apart, as for lines, when unstacked.
Unstacked, at most 10 areas are drawn, counting series times measures as
lines do, keeping the largest series by total, and the rest are left out with
a warning. Stacked, the cap is 10 bands in each stack, and the rest join a
`(k others)` band; see [Stacking](#stacking).

As on the line chart, `daily-users.csv` picks `release`, a version number,
beside `active_users`, and `--y active_users` leaves it out.

**Areas don't plot true or false columns.** A line chart falls back to them
when there's nothing else, drawing 0 and 1; filled, those read as a total, so
an area chart picks none, and `--y` naming one fails, suggesting a timeline,
which draws states.

### Drawing areas

- **Areas fill down to zero,** or to the plot's edge nearest zero when a range
  given with `--y-min` or `--y-max` leaves zero out.
- **Ranges cut fills and lines separately.** A fill is cut at the plot's edges:
  where its outline crosses an edge, the crossing point is added, and points
  beyond are moved onto the edge. Its line is split into the runs inside the
  plot, as lines are in the
  [options RFC's build](https://github.com/maxburs/render-press/pull/4), so no
  line is drawn along an edge.
- **Unstacked areas are translucent,** filled at 25% opacity in legend order,
  with every series' line drawn on top at full strength, so a series hidden
  behind another still shows its line. In a sketch of `daily-users.csv`'s four
  platforms, each line stayed clear at 25%; at 40% the overlaps turned muddy.
- **Stacked areas are nearly opaque,** at 70%, with each band's top drawn as a
  line in its color, so bands next to each other stay apart.
- **Gaps break the area** as they break the line, at an empty value or a
  missing step in a regular grid, such as a day with no rows. A point alone
  between gaps is a dot, as on a line chart.
- **Points that share an x in one series** are drawn as dots, with no fill
  under them, as on a line chart. Stacks don't allow them; see below.
- **The legend's swatches are filled squares,** at the fills' opacity.
- **Measures in one panel, with series,** are told apart by dashed lines, as
  on the line chart. Their fills share the series' color; the dashed lines
  tell them apart. Stacks don't mix them; see below.

### Stacking

| `--kind` | Kusto `kind` | Draws |
|---|---|---|
| `default`, `unstacked` | `default`, `unstacked` | Each area from zero, overlapping |
| `stacked` | `stacked` | Each area on top of the ones before it, the top line the total |
| `stacked100` | `stacked100` | Stacks stretched to 100% at every x, the y axis in percent |

**What a stack holds** depends on whether the chart has series:

- **With series,** each measure is its own stack, in its own panel, of its
  series. `daily-users.csv` stacks `active_users` by platform in one panel,
  and `release` in another, unless `--y` leaves it out.
- **Without series,** as in a wide table with a column for each platform,
  measures of the same kind stack together in one panel, however far apart
  they are, as bars do. Each measure is a color. A column that isn't one of
  the parts, such as a version number, needs leaving out with `--y`.

So every band in a stack has its own color, and `daily-users.csv` never adds
`release` to `active_users`. Bands stack in the table's order: the first
series or column seen is at the bottom. At most 10 bands stack; see below.
The rules for bars carry over:

- **Negative values stack below zero,** so positives and negatives each build
  outwards from zero. Where a series changes sign between two points, its band
  is split at the crossing, so bands never cross each other.
- **`stacked100` leaves out negative values,** with a warning, since they
  can't be shares, before stretching each x to 100%.
- **Stacking measures that don't add up,** such as success rates or averages,
  draws the stack with a warning naming the columns, by the same name test as
  bars: names like `success_rate`, `avg_ms` or `p95_ms`.

Areas need rules that bars don't, because series in a long table rarely share
every x. **A stack is drawn at every x any of its series has,** and:

- **A series with no row at an x where another series has one stacks as
  zero.** A summarized table has no row for an empty bin, such as no tablet
  users on a day, so zero is what's meant. The chart warns with a count, `3
  missing values stacked as 0`, and `--explain` names the series and xs.
- **An empty value is a gap,** breaking the whole stack at that x, since
  `render` can't tell what it would have been. A wide table's empty cell is
  one, and so are the words for missing values in the
  [types RFC](../2026-12-21-data-types/README.md).
- **An x on a regular grid that no series has is a gap,** breaking the stack,
  as a missing day breaks a line.
- **Times that don't fall on a regular grid can't be stacked.** Readings
  logged when they change, such as power by device, have no shared xs, and
  stacking them would need a rule for what each series was between its
  readings. `render` fails and says to summarize them into bins first, as it
  says to count raw events. The same table draws unstacked. With fewer than
  four distinct times there's no grid to test, so they stack at the times
  they have.
- **Number and duration xs stack wherever they fall:** there's no grid, so
  only empty values make gaps, as on the line chart.
- **Repeated rows can't be stacked.** Two rows with the same series and x
  would need adding up, so `render` fails, naming one, and says to summarize
  first.
- **In `stacked100`, an x whose total is zero is a gap,** since there are no
  shares to draw.
- **More than 10 series:** the 10 largest by total stack in the table's order,
  and the rest stack as one gray band at the top, `(k others)`, so the total
  and the shares stay right. The warning names how many were lumped together.

### Options on areas

From the [options RFC](../2026-12-20-chart-options/README.md):

| Flag | Unstacked | `stacked` | `stacked100` |
|---|---|---|---|
| `--title`, `--x-title`, `--legend`, `--y-title` | Yes | Yes | Yes |
| `--y-min`, `--y-max` | Yes, on each panel of that kind | Yes, cutting the stacked bands | Fails: the axis is 0 to 100% |
| `--y-log` | Yes, filling to the plot's bottom; values at or below zero are gaps, with a warning that counts them | Fails | Fails |
| `--x-log` | When x is a number or a duration | The same | The same |

Ranges cut a stack after it's built, so bands keep their places and the
total line is cut too.

**A log scale can't stack,** since the bands' heights would no longer add up
to the total, so `--y-log` fails with a stacked kind and says why. Kusto
allows `yaxis=log` on area charts, and its own example draws one unstacked.

### Picking columns for scatters

A scatter plots one measure against another, so x is a measure too, which
Kusto's scatter chart also expects:

- **x is the first number, duration or size not named like an ID or given to
  `--y`,** as long as another measure is left for y. Otherwise it's the
  first datetime, preferring time names, as on a line chart; that's beyond
  Kusto, which needs a number. With neither, it fails, saying a scatter needs
  two measures, or a time and a measure. `--explain` lists a datetime passed
  over for a measure.
- **y is every other measure,** split into panels by kind and range as on a
  line chart.
- **by is one column: the first repeating text column that splits rows,**
  each of its values a color. A line chart takes every such column, but on a
  scatter, color is the only way to tell series apart, and colors for every
  combination of pipeline, branch, result and trigger can't be read. Lines
  and bands each have their own path or height, so many series stay apart
  there.
  `--explain` lists the other columns that split rows, and `--by` can name
  more. With several measures in a panel, each measure in each series gets
  its own color, named like `api · latency_ms`. Past 10 colors, the series
  with the most rows are colored, since a scatter's series have no total,
  and the rest are drawn underneath as gray dots, `(k others)`, so no row
  disappears.
- **Rows aren't sorted,** and repeated x values are fine.

That gives:

| Table | x | y | by |
|---|---|---|---|
| `ci-daily-median.json` | `success_rate` | `median_s` | `pipeline` |
| `ci-runs.json` | `started_at`, as `run_id` is named like an ID and `duration_s` is the only other measure | `duration_s` | `pipeline` |
| Synthetic requests, a new fixture | `payload_bytes` | `latency_ms` | `service` |

Durations and sizes written as text, such as `1.5s` or `12 MB`, come from the
types RFC, still proposed. This RFC only needs the x axis to take sizes,
which the line chart's x doesn't yet.

**Over time, a scatter isn't just a line chart without lines:** it doesn't
sort, step or break at gaps, and draws every row as a dot. That's the chart
for events such as CI runs or deploys, where a line chart joins runs that
have nothing to do with each other.

### Drawing scatters

- **Dots have a radius of 2.5 pixels and 70% opacity,** so where they pile
  up, the color deepens. The scene's dot gains an opacity, as its rectangle
  has.
- **Series draw in legend order,** so the last is on top where they overlap.
  The legend's swatches are dots.
- **Dots outside a range** given with `--y-min` or `--y-max` aren't drawn,
  as a line chart's points aren't, and values at or below zero on a log
  scale are left out with a warning that counts the rows, as on a line chart.

A scatter takes `--title`, `--x-title`, `--y-title`, `--legend`, `--y-min`,
`--y-max`, `--y-log` and `--x-log`. `--x-log` works on a number, duration or
size x, not on time.

**100,000 rows should draw in under a second,** the
[first release's](../2026-12-13-first-release/README.md) target for line
charts. The line chart today draws
97,405 opaque dots, for repeated x values, in 0.48 seconds to a PNG, against
0.11 seconds for 100,000 rows as a line. Translucent dots cost more to blend,
so the scatter's pull request times them, scattered and piled up. If they're
too slow, dots of one series that fall in the same device pixel merge into
one, drawn at the opacity the pile would have had, 1 − 0.3ⁿ for n dots. That
happens when drawing, since only then is the size known; the plan keeps every
point. In a sketch, merging drew 100,000 synthetic requests as 27,481 dots
that looked nearly the same.

### In the plan

- **The line chart's planning moves to `src/plan/`,** for the three charts to
  share: picking columns, panels by kind, the 10-series cap, and the x axis's
  scale and ticks. **Its layout moves to `src/draw/`:** the legend, panels with
  their y axes, and the shared x axis. The move comes first, on its own, and
  changes no snapshot. Each chart keeps its own painting.
- **Stacking is new code, not part of the move.** The line chart finds gaps in
  each series against its own last point; a stack lines up all its series'
  xs first, then finds gaps and missing values across them, from the same
  grid the line chart finds.
- **An area's plan** holds what a line's does, plus the kind and, when
  stacked, each band's bottom and top at every x. Stacks are computed in the
  plan, so `--explain` and the warnings can say what was stacked as zero or
  lumped together.
- **A scatter's plan** holds each series' points.
- **The scene gains a filled polygon,** `Shape::Polygon { points, color,
  opacity }`, which the bar chart RFC also proposes, and **`Shape::Dot` gains
  an `opacity`.** Whichever chart lands first adds them.
- **`--kind` is one type,** shared with bar and column charts, parsed once.
- **Plans store the options** as the options RFC asks, and new fields default
  to none, so older plans still draw.

The [architecture diagram](../../architecture.md) gains the two charts' boxes
in the change that adds them.

### Skill and help

- **The skill's description stops excluding scatter charts,** and adds area
  and stacked area charts beside line charts. Its table of charts gains:
  - an area chart for totals and their parts over time, stacked, or shares
    with `--kind stacked100`;
  - a scatter for one measure against another, or for events where lines
    would join unrelated runs.
- **Step 1's advice to count events per hour or day** before a line chart
  applies to stacked areas too, and so does summarizing readings into bins.
- **Each chart's `--help` says how it picks columns,** what each `--kind`
  draws, and the rules for missing values in a stack.
- The bar chart RFC edits the skill too; whichever is built second merges the
  two.

### Checking it

- **`--explain` tests** of the picks: areas over `daily-users.csv` and
  `daily-users-wide.json`, scatters of `ci-runs.json` and
  `ci-daily-median.json`, and one of synthetic requests, payload size against
  latency, added to `tests/fixtures/synthetic/make.nu`.
- **Stacking tests:** missing rows as zero, empty values and grid gaps as
  gaps, irregular times and repeated rows failing, fewer than four times,
  negatives below zero, a series changing sign, `stacked100` with a zero
  total, more than 10 series, and measures that don't add up.
- **The two names give the same plan:** `stackedareachart` and `areachart
  --kind stacked` write the same JSON.
- **Option tests:** `--y-log` failing on stacks, ranges cutting fills and
  lines, and dots outside a range.
- **The no-text-cut-off test** from the scene RFC, over every new chart and
  kind, and a check that every area and dot in the plan is drawn, or merged
  into a drawn dot.
- **Snapshots:** unstacked, stacked and `stacked100` areas of
  `daily-users.csv` with `--y active_users`, and of `daily-users-wide.json`;
  scatters of `ci-runs.json` and `ci-daily-median.json`.
- **Timing** a 100,000-row scatter, scattered and piled up, and a stacked
  area, against the one-second target.
- **Screenshots** from `tools/term-harness --sharp` and iTerm2 in each pull
  request.
- **A real task:** an agent charting Home Assistant power by device with the
  skill, then reading its session for where the skill or `--help` misled it.

### Delivery

After the [options PR](https://github.com/maxburs/render-press/pull/4)
merges, four pull requests, each passing `tools/check.nu` with a GPT review,
and each updating `--help`, the skill and the README for what it adds:

1. **The move:** the line chart's planning and layout shared through
   `src/plan/` and `src/draw/`, with no snapshot changed.
2. **Unstacked area charts,** with the polygon shape.
3. **Stacking:** `--kind`, `stackedareachart`, and the rules for lining
   series up.
4. **Scatter charts,** with dot opacity, merging if the timing needs it, and
   a size x.

## Room for later

- **Stacking readings at irregular times,** holding each series' last value,
  or drawing between its neighbors, with a flag to say which the data means.
- **Kusto's `anomalychart`,** a time chart with anomalies marked as points,
  which Kusto finds with `series_decompose_anomalies`. `render` would need its
  own detection, or a column saying which points are anomalies.
- **Kusto's `card`,** showing the first row's values as large text.
- **Scatter `--kind map`,** longitudes and latitudes over a map.
- **Dot size from a third column,** a bubble chart. Kusto has none, and picking
  which column sizes dots would need its own rules.
- **`accumulate`,** for running totals, and **`ysplit`,** for an axis or panel
  for each measure, which Kusto's area charts take.
- **Density charts,** such as hexagonal bins, for millions of points where
  dots cover the plot.

## Alternatives

- **Areas and scatters as kinds of the line chart,** such as `render linechart
  --fill`: one command fewer, but unlike Kusto, and the flags each takes would
  depend on another flag.
- **No `stackedareachart` command,** only `--kind stacked`: one fewer name, but
  Kusto queries using it wouldn't move over as they are.
- **Stacking every measure of a kind in one panel, with series,** as bars do:
  `daily-users.csv` would add release numbers to user counts, and bands of
  one series would share a color.
- **Leaving a stack's missing values out,** drawing each band only where its
  series has a value: the total would jump wherever a series is missing.
- **Empty values stacked as zero,** like missing rows: one rule, but an empty
  reading is unknown, not zero, and a stack of power readings would dip.
- **Gaps wherever any series is missing:** cautious, but a long table
  summarized by bin would break at every empty bin of every series.
- **Stacking irregular times as steps,** each value held until the series'
  next reading: right for states, but wrong for counts, and a series that
  starts late would read as zero before it.
- **Keeping the first of repeated rows:** draws something, but which row is
  first is an accident of the query.
- **Failing past 10 series in a stack,** or leaving the rest out: leaving them
  out changes the total and every share, and failing forces a filter onto
  every summarized table with many series.
- **`--y-log` on stacks,** with bands drawn between the logs of their bottoms
  and tops: the bands' heights stop meaning anything.
- **Thinning scatters by sampling:** simpler, but it leaves out outliers,
  which a scatter is often drawn to find.
- **Opaque dots:** crisper alone, but piles of dots look like solid blocks
  with no density, as a sketch of 100,000 opaque dots showed.
- **Every text column that splits rows as a scatter's series,** as on a line
  chart: consistent, but a scatter of `ci-runs.json` would color 10 of 33
  combinations of four columns.
- **Picking the scatter's x as on a line chart,** time first: a table with a
  timestamp and two measures would always draw against time, and a scatter of
  two measures would need `--x` every time.

## Costs

- Three more commands in `render --help`, and the line chart's code moved,
  which every open branch touching it must rebase over.
- Stacking rules that bars don't have, for lining series up by x, each with a
  warning or error to keep in step with `--help`.
- **The `(k others)` band adds values across series,** though never across
  rows. It's the same sum a stack already draws, in one color.
- A scatter's x can be a size, which the line chart's x can't, so the shared
  x axis grows a kind only one chart uses at first.
