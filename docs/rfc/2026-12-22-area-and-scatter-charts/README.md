# RFC: Area, stacked area and scatter charts

**Status:** accepted 2026-12-22. See [Outcome](#outcome).

`render` draws line charts, timelines and flame charts. Kusto's `render` also
draws `areachart`, `stackedareachart` and `scatterchart`
([render operator](https://learn.microsoft.com/en-us/kusto/query/render-operator)),
and its `kind` property sets whether areas stand on their own, stack, or stack
to 100%. This RFC adds the three, as two commands, picking columns by
themselves as the line chart does. It follows the decisions in the
[bar, column and pie charts RFC](../2026-12-21-bar-and-pie-charts/README.md):
stacking is `--kind`, with Kusto's values; `render` doesn't count or add up
rows; and it keeps the table's order.

Accepting this RFC means:

1. **`render areachart` and `render scatterchart` are new charts,** each with
   its own folder, sharing the line chart's planning and layout. Kusto's
   `stackedareachart` is `render areachart --kind stacked`.
2. **`--kind default|unstacked|stacked|stacked100` stacks areas** as it stacks
   bars, and `default` is `unstacked`.
3. **A stack lines its series up by x:** where a series has no row at an x
   that another series has, or an empty value, the stack has a gap, with a
   warning for missing rows. Times off a regular grid can't be stacked,
   unless there are fewer than four distinct times, and nor can repeated
   rows: `render` says to summarize them into bins first. Number xs stack
   wherever they fall.
4. **A scatter plots one measure against another,** row by row, unsorted, as
   translucent dots.
5. **The skill stops turning away scatter charts,** and says when an area or a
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
| `render areachart --kind stacked` | `stackedareachart` | Each area on top of the ones before it |
| `render scatterchart` | `scatterchart` | A dot for each row, unsorted and unjoined |

Each is a subcommand of `render` and a command in the Nushell module, with its
own folder in `src/charts/`, as the
[source layout RFC](../2026-12-19-source-layout/README.md) asks. There's no
`stackedareachart` command; use `--kind stacked`. A query moved from Kusto
must change its chart's name, so `areachart --help` mentions
`stackedareachart` for searches to find.

Kusto's scatter chart has one kind, `map`, for longitudes and latitudes, left
for later. So `render scatterchart` takes no `--kind`.

**Values that can't be read are surfaced, as the
[types RFC](../2026-12-21-data-types/README.md) decides** under the
[principles](../../principles.md#surface-anything-odd). A column that would
have been picked but for a few such values, such as `2026-13-45` among dates,
is left out with a warning naming one; a column that a flag names fails,
naming one. Empty cells and words for missing values are gaps, the words with a
warning.

### Picking columns for areas

An area chart picks columns as the line chart does: `--x`, `--y` and `--by`
override, and `--explain` says why. x is the first datetime, preferring names
like `time` or `*_at`, else a sorted number or duration, else the row number.
y is every measure not named like an ID; by is every repeating text column
that splits rows further, since an area chart draws a summarized table, whose
grouping columns the user chose. Panels split by kind (count, duration,
size, percent) and by ranges more than 10 times apart, as for lines, when
unstacked.
Unstacked, at most 10 areas are drawn, counting series times measures as
lines do, keeping the largest series by total when the first measure adds
up, otherwise the first seen, and the rest are left out with a warning.
Stacked, the cap is 10 bands in each stack, and the rest join a
`(k others)` band; see [Stacking](#stacking). Charts on the x–y plane, lines
and areas, keep the largest series, so one table shows the same series in
both; the [bar chart RFC](../2026-12-21-bar-and-pie-charts/README.md)'s
category charts keep the first in the table's order.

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
| `stacked100` | `stacked100` | Each side of zero stretched to 100% at every x, the y axis in percent |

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
- **In `stacked100`, each side of zero stretches on its own:** the values
  above zero fill 0 to 100% at each x, each its share of their sum, and those
  below zero fill 0 to −100% the same way. The axis runs from −100% only when
  the stack has values below zero.
- **Stacking measures that don't add up,** such as success rates or averages,
  draws the stack with a warning naming the columns, by the same name test as
  bars: names like `success_rate`, `avg_ms` or `p95_ms`, and percents, as
  the [types RFC](../2026-12-21-data-types/README.md) reads them. A unit at
  the end of a name isn't one of those words, so `took_min` adds up.

Areas need rules that bars don't, because series in a long table rarely share
every x. **A stack is drawn at every x any of its series has,** and:

- **A series with no row at an x where another series has one is a gap,**
  breaking the whole stack at that x, with a warning that counts them, `3
  missing rows left as gaps`; `--explain` names the series and xs. That
  includes series lumped into `(k others)`. A
  summarized table may leave out an empty bin, meaning zero, but `render`
  can't tell that from a reading that wasn't taken, so the table should fill
  its zeros in.
- **An empty value is a gap** too, since `render` can't tell what it would
  have been. A wide table's empty cell is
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
- **In `stacked100`, an x where every value is zero is a gap,** since there
  are no shares to draw. A side of zero with no values draws nothing.
- **More than 10 series:** the 10 largest by total stack in the table's order,
  and the rest stack as one gray band at the top, `(k others)`, so the total
  and the shares stay right, as the bar chart RFC's stacks do. The warning
  names how many were lumped together.

### Options on areas

From the [options RFC](../2026-12-20-chart-options/README.md):

| Flag | Unstacked | `stacked` | `stacked100` |
|---|---|---|---|
| `--title`, `--x-title`, `--legend`, `--y-title` | Yes | Yes | Yes |
| `--y-min`, `--y-max` | Yes, on each panel of that kind | Yes, cutting the stacked bands | Fails: the axis is set by the shares, 0 to 100% or −100% to 100% |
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
[types RFC](../2026-12-21-data-types/README.md), and so do sizes and
durations named with a unit, such as `payload_bytes`. This RFC only needs
the x axis to take sizes, which the line chart's x doesn't yet.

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
  plan, so `--explain` and the warnings can say what was left as a gap or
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

### What other tools do

As the [principles](../../principles.md) ask, this is how the decisions above
compare with other tools, as of December 2026:

| Decision | Other tools | `render` |
|---|---|---|
| Stacking's names | Kusto's `kind`: `default`, `unstacked`, `stacked`, `stacked100` ([areachart](https://learn.microsoft.com/en-us/kusto/query/visualization-areachart#kind-property)); Grafana's Off, Normal, 100% ([stack series](https://grafana.com/docs/grafana/latest/visualizations/panels-visualizations/visualizations/time-series/#stack-series)); Vega-Lite and Plot: `normalize` for 100% ([Vega-Lite](https://vega.github.io/vega-lite/docs/stack.html#normalized), [Plot](https://observablehq.github.io/plot/transforms/stack#stack-options)) | Kusto's, as bars use |
| Where a fill starts | Zero in Vega-Lite, or the scale's minimum when zero isn't on it, such as on a log scale ([source](https://github.com/vega/vega-lite/blob/64c38b5a350b63b0817b214baec57c5cc278156d/src/compile/mark/encode/scaledZeroOrMinOrMax.ts#L10-L33)); zero in ggplot2's [`geom_area`](https://ggplot2.tidyverse.org/reference/geom_ribbon.html) and Plot's [`areaY`](https://observablehq.github.io/plot/marks/area#areaY) | Zero, or the plot's edge nearest zero, as Vega-Lite |
| Unstacked fill opacity | Grafana 0% until set ([source](https://github.com/grafana/grafana/blob/4e701b98e3facea52fa30a0655c2c85b47d7045c/public/app/plugins/panel/timeseries/config.ts#L28-L33)); opaque in Vega-Lite ([mark](https://vega.github.io/vega-lite/docs/mark.html#color)) and ggplot2 ([`geom_area`](https://ggplot2.tidyverse.org/reference/geom_ribbon.html)); Plot 0.3 when the area has a line on top ([areaY](https://observablehq.github.io/plot/marks/area#areaY)) | 25%, with lines on top, close to Plot, so overlaps stay readable |
| Stack order | First series at the bottom in Grafana ([source](https://github.com/grafana/grafana/blob/4e701b98e3facea52fa30a0655c2c85b47d7045c/packages/grafana-ui/src/components/uPlot/utils.ts#L240-L253)) and Plot ([stack options](https://observablehq.github.io/plot/transforms/stack#stack-options)); Vega-Lite sorts series by name, the first at the top ([source](https://github.com/vega/vega-lite/blob/64c38b5a350b63b0817b214baec57c5cc278156d/src/compile/data/stack.ts#L141-L152)), and ggplot2 puts the first at the top ([`position_stack`](https://ggplot2.tidyverse.org/reference/position_stack.html#details)) | First at the bottom, the table's order |
| Negative values | Stacked below zero, apart from positives, value by value, in Vega-Lite, through Vega's stack transform ([source](https://github.com/vega/vega/blob/c369d3b3a6579b724570f23108c5cbc1d2977901/packages/vega-encode/src/Stack.js#L83-L100)), and Plot ([source](https://github.com/observablehq/plot/blob/fddb8ce10b4a7dc459038321178d02ffa53dc2e8/src/transforms/stack.js#L101-L109)); Grafana stacks each series above or below zero as a whole, below when most of its values are negative ([source](https://github.com/grafana/grafana/blob/4e701b98e3facea52fa30a0655c2c85b47d7045c/packages/grafana-ui/src/components/uPlot/utils.ts#L357-L373)) | As Vega-Lite and Plot, split where a series changes sign |
| A series with no row at an x | Zero in Vega-Lite's stacked areas ([source](https://github.com/vega/vega-lite/blob/64c38b5a350b63b0817b214baec57c5cc278156d/src/compile/data/stack.ts#L231-L268)); drawn between its neighbors in ggplot2 ([`stat_align`](https://ggplot2.tidyverse.org/reference/geom_ribbon.html#details)) and Plot; Grafana stacks it as zero where other series have a value ([source](https://github.com/grafana/grafana/blob/4e701b98e3facea52fa30a0655c2c85b47d7045c/packages/grafana-ui/src/components/uPlot/utils.ts#L246-L253)) | A gap, with a warning: zero and joining neighbors each guess, and only the table knows whether an empty bin or an unread value was meant |
| A log scale on a stack | Vega-Lite stacks, warning only when `stack` is set explicitly ([source](https://github.com/vega/vega-lite/blob/64c38b5a350b63b0817b214baec57c5cc278156d/src/stack.ts#L254-L259)); Grafana allows it, with no check for the scale in its stacking code ([source](https://github.com/grafana/grafana/blob/4e701b98e3facea52fa30a0655c2c85b47d7045c/packages/grafana-ui/src/components/uPlot/utils.ts#L169-L292)) | Fails, since the bands' heights stop adding up |
| `stacked100` at a zero total, and negatives | Vega-Lite gives no number at a zero total and uses negatives' absolute values ([source](https://github.com/vega/vega/blob/c369d3b3a6579b724570f23108c5cbc1d2977901/packages/vega-encode/src/Stack.js#L70-L81), [sums](https://github.com/vega/vega/blob/c369d3b3a6579b724570f23108c5cbc1d2977901/packages/vega-encode/src/Stack.js#L123-L132)); Grafana draws zero at a zero total and stretches each side of zero to 100% ([source](https://github.com/grafana/grafana/blob/4e701b98e3facea52fa30a0655c2c85b47d7045c/packages/grafana-ui/src/components/uPlot/utils.ts#L269-L292)); ggplot2 stretches positives and negatives each to 100%, on either side of zero ([`position_fill`](https://github.com/tidyverse/ggplot2/blob/v4.0.5/R/position-stack.R#L191-L232)) | Each side of zero to 100%, as ggplot2, Grafana and bars do; a gap where every value is zero |
| A scatter's columns | Kusto: the first column is x, other numbers are y, and series combine every grouping column ([scatterchart](https://learn.microsoft.com/en-us/kusto/query/visualization-scatterchart)) | x is the first measure by type, not position; series from one column, for the reasons above |
| Dots | Vega-Lite 0.7 opacity and 30 px², about a 3-pixel radius ([mark](https://vega.github.io/vega-lite/docs/mark.html#color)); Plot a 3-pixel radius ([dot](https://observablehq.github.io/plot/marks/dot#dot-options)); ggplot2 opaque | Vega-Lite's opacity, the line chart's 2.5-pixel dots |
| Piles of dots | ggplot2 suggests transparency or hexagonal bins ([overplotting](https://ggplot2.tidyverse.org/reference/geom_point.html#overplotting)); Datashader adds points up per pixel ([reductions](https://datashader.org/user_guide/Inspection_Reductions.html)) | Transparency, merging per pixel if timing needs it, and bins later |
| A cap on series | None found in Kusto, Grafana, Vega-Lite or Plot | 10, as on line charts: the rest left out, with a warning, when unstacked; a `(k others)` band in a stack; gray dots on a scatter |

### Checking it

- **`--explain` tests** of the picks: areas over `daily-users.csv` and
  `daily-users-wide.json`, scatters of `ci-runs.json` and
  `ci-daily-median.json`, and one of synthetic requests, payload size against
  latency, added to `tests/fixtures/synthetic/make.nu`.
- **Stacking tests:** missing rows as gaps with a warning, empty values and
  grid gaps as
  gaps, irregular times and repeated rows failing, fewer than four times,
  negatives below zero, a series changing sign, `stacked100` with values on both
  sides of zero and with every value zero, more than 10 series, and measures that don't add up.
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
and the pull request that moves picking into one module, as the
[picking columns RFC](../2026-12-22-picking-columns/README.md#delivery) plans,
merge, four pull requests, each passing `tools/check.nu` with a GPT review,
and each updating `--help`, the skill and the README for what it adds:

1. **The move:** the line chart's planning and layout shared through
   `src/plan/` and `src/draw/`, with no snapshot changed. The line
   chart's picking rules move with it, and the test for regular times goes
   in `src/plan/times.rs`, unless the bar chart's pull request has put it
   there first.
2. **Unstacked area charts,** with the polygon shape.
3. **Stacking:** `--kind` and the rules for lining series up.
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
- **A `stackedareachart` command,** another name for `--kind stacked`: Kusto
  queries using it would move over as they are, but it's a second name for
  one chart, taking every flag but one.
- **Stacking every measure of a kind in one panel, with series,** as bars do:
  `daily-users.csv` would add release numbers to user counts, and bands of
  one series would share a color.
- **Leaving a stack's missing values out,** drawing each band only where its
  series has a value: the total would jump wherever a series is missing.
- **Missing rows stacked as zero,** as a summarized table usually means: no
  gaps for empty bins, but a reading that wasn't taken would dip the total,
  and the table can fill its own zeros in.
- **Empty values stacked as zero** too: one rule, but an empty reading is
  unknown, not zero, and a stack of power readings would dip.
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

- Two more commands in `render --help`, and the line chart's code moved,
  which every open branch touching it must rebase over.
- Stacking rules that bars don't have, for lining series up by x, each with a
  warning or error to keep in step with `--help`.
- **The `(k others)` band adds values across series,** though never across
  rows. It's the same sum a stack already draws, in one color.
- **A stack breaks at every empty bin of every series** that the table leaves
  out, so a long table summarized by bin needs its zeros filled in before it
  stacks well.
- A scatter's x can be a size, which the line chart's x can't, so the shared
  x axis grows a kind only one chart uses at first.

## Outcome

Accepted on 2026-12-22, after a review by three models (Claude, GPT, and Grok
standing in for Gemini, which wasn't available) and two rounds of review by a
fresh reader. Two things changed from the proposal, both now written into it
above:

- **No `stackedareachart` command.** Stacked areas are `render areachart
  --kind stacked` only.
- **A missing row is a gap, like an empty value, not a zero,** with a warning
  that counts missing rows. A table that means zero for an empty bin fills
  the zero in itself.

The rest was accepted as proposed: each measure its own stack when there are
series; irregular times and repeated rows failing, suggesting bins; past 10
series, a gray `(k others)` band; `--y-log` on unstacked areas only, and
ranges cutting stacks but failing on `stacked100`; no true or false columns
in areas; a scatter's x picked as a measure before a time; a scatter's series
from one column; translucent dots, merged only if timing needs it; dot size
from a column left for later; and the four pull requests after PR #4.

The bar chart RFC was then accepted, keeping the first series in the table's
order past its cap. Areas still keep the largest series by total, as line
charts do: charts on the x–y plane keep the largest series, and category
charts keep the first.

After the bar chart RFC changed `stacked100` to stretch each side of zero to
100% on its own, as ggplot2 and Grafana do, area charts followed, rather than
leaving values below zero out, so `--kind stacked100` means the same on both.

After the [picking columns RFC](../2026-12-22-picking-columns/README.md) was
accepted, the four pull requests wait for its pull request as well as the
options PR, and the line chart's picking rules move with the first.
