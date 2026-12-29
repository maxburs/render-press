# RFC: Bar, column and pie charts

**Status:** accepted, 2026-12-22. See [Outcome](#outcome).

`render` draws lines over time, spans in lanes and nested spans, but not
amounts by category, such as CI runs by result, files by type, or how often
each bridge opened. Kusto's
[render](https://learn.microsoft.com/en-us/kusto/query/render-operator) draws
these as a `barchart`, with horizontal bars, a `columnchart`, with vertical
ones, and a `piechart`. It takes a table that's already summarized, one row per
category, and its `kind` property sets whether bars stand side by side, stack,
or stack to 100%.

Accepting this RFC means:

1. **Three charts, named as in Kusto:** `render barchart`, `render
   columnchart` and `render piechart`. Bar and column charts are one chart
   drawn in two directions.
2. **They draw summarized tables, as Kusto does,** one row for each category,
   or for each category and series. `render` doesn't count or add up rows. A
   table that looks like events, such as CI runs, fails, and the error prints
   the Nushell and jq lines that count them.
3. **Text categories keep the table's order.** Past the caps, bar and column
   charts keep the first categories in the table's order, with a warning,
   then draw dates and numbers in order. A pie keeps the table's order for
   every kind of category, puts slices under 3% of the whole together as
   `(k others)`, and draws only measures that add up.
4. **`--kind default|unstacked|stacked|stacked100`, as in Kusto,** sets
   whether bars stand side by side, stack, or stack to 100%. Area charts will
   take the same flag.
5. **The skill stops turning bar and pie charts away.** It and `--help`
   tell agents to count events first.
6. **A filled shape in the scene,** for pie slices, which area charts will
   also use.

The charts `render` draws now stay the same. The work starts once the
flags from the [options RFC](../2026-12-20-chart-options/README.md) and the
module from the [picking RFC](../2026-12-22-picking-columns/README.md) have
landed, since these charts take the flags and pick their columns with the
module.

## Why

- **Agents are told to look elsewhere.** The skill says not to use `render`
  for bar or pie charts, so an agent asked for runs by result writes a
  plotting script, or says it can't.
- **Kusto users and agents know these charts.** `barchart`, `columnchart`,
  `piechart` and `kind` are what they reach for after `timechart`.
- **Summarizing is one line before `render`,** as Kusto's `summarize count()
  by State` is: `uniq --count` or `group-by` in Nushell, `group_by` in jq. So
  the charts can draw what they're given, without guessing whether to count.
- **Most of the pieces exist:** column picking, state colors, the legend,
  the layout step that keeps text from being cut off, `--explain`, and the
  flags from the options RFC.

## Proposal

### The charts

| Command | Draws | Best for |
|---|---|---|
| `render barchart` | Horizontal bars, with the categories down the left | Text categories, whose names need room |
| `render columnchart` | Vertical columns, with the categories along the bottom | Dates, and short names |
| `render piechart` | Slices of a whole, one for each category | A few categories that add up to something |

Each is a subcommand of `render`, a command in the Nushell module, and a kind
of plan for `render draw`.

x is always the category and y the value, even on a bar chart, where x runs
down the left. So `--x`, `--y`, `--x-title` and `--y-title` mean the same on
bar and column charts. Kusto's docs disagree on this: its bar chart page
calls the categories the y axis, but its render operator page calls the
first column x, and its bar chart example names the categories with
`xtitle`.

### Picking columns

Columns' types are read as the
[data types RFC](../2026-12-21-data-types/README.md) decides. Strings stay
strings, and numbers aren't categories just because their values repeat.
Words for missing values, such as `n/a`, are gaps in a column of another
kind, but kept in a column of text, so a category named `unknown` stays.

Categories are the values of the x column. Series split each category's bar
into one bar for each value of the `--by` columns, as series split a line
chart into lines. Each bar is a value from the table: one row and measure.
Unless a flag names its columns, each role is picked by rules in order of
preference, written for the
[picking RFC's](../2026-12-22-picking-columns/README.md) module, so
`--explain` gives the reason for each column `render` picked itself. Bar and
column charts pick columns in the same way, and `--help` would say:

```text
How it picks columns, unless flags name them:
  --x   the first datetime binned by day, or on a regular grid as times
        summarized by hour are; else the first text or bool column with
        more than one value, taking IDs (id, *_id) that no two rows share
        last
  --by  text and bool columns whose values repeat, and columns named like
        a state, such as status, numbers included, with more than one
        value; each is kept if it splits rows with the same x
  --y   every number, duration and file size left, except columns named
        like IDs or states
It draws summarized tables: x and the --by columns must tell every row
apart, and a measure must be left. When x repeats, rows are events if a
time column isn't binned, or if no two rows share an ID. Count events
first; the error prints how.
```

These rules are a first version, kept simple; improving them can come later,
once real tasks show where they go wrong. In more detail:

- **x is the first column, with exceptions,** as in Kusto. It skips columns
  with a single value, and numbers, which JSON often puts first (`run_id`). A
  number is a category only when `--x` names it: status codes and version
  numbers look like measures, a mistake Kusto makes too
  ([Kusto-Query-Language#55](https://github.com/microsoft/Kusto-Query-Language/issues/55)).
- **Only binned times are picked:** whole days, at midnight local time or
  UTC, or times that the line chart's test finds regular, on a grid whose
  step is whole minutes. A table summarized by day or hour passes, giving
  one bar for each day or hour. A log of events, such as when each CI run
  started, doesn't: its times need binning first, or `--x`. Binned times
  come before text, so `pipeline, day, runs` draws runs by day.
- **An ID comes last when no two rows share a value,** as `request_id` in
  a log: it's then each row's key, not a category. One whose values
  repeat, such as `entity_id` in Home Assistant's history, is a fine
  category.
- **Series are columns whose values repeat,** tried in the table's order,
  each kept if it splits rows that share an x, as in line charts. A column
  whose values never repeat, such as a file name or a message, can't be a
  series. Columns named like states are the exception, since their values
  come from a short list: in a small summary, each status code may show
  only once. Series read their cells as written, as `--by` does, so a
  `status` of codes with an `error` among them is still a series, and
  `error` is one of its values.
- **Columns named like states aren't measures,** even when they're numbers,
  such as HTTP status codes.
- **A table is summarized if x and the series tell every row apart,** and a
  measure is left. But when x repeats, a time column that isn't binned, or
  an ID no two rows share, makes the rows events, even when the other
  columns tell them apart. IDs can be text or numbers, such as `run_id`. So
  the first 7 CI runs are events, though their pipeline, branch, result and
  trigger happen to tell them apart. A column with one value, such as when
  a report was made, says nothing either way. `ls` has times, its
  `modified`, but its x, `name`, doesn't repeat, so its sizes are drawn.
- **A table that isn't summarized fails,** and the error says why. Rows
  that look like events get a line in Nushell and one in jq that count them
  by x and the first series named like a state, as timelines color spans by
  it, or by x alone if there's none:

  ```text
  Error: the 1,363 rows look like events: pipeline repeats, and the table
  has IDs (run_id) and times (started_at). Bar charts draw one bar for each
  row, so count them first:
    select pipeline result | uniq --count | flatten
    jq 'group_by(.pipeline, .result) | map({pipeline: .[0].pipeline, result: .[0].result, count: length})'
  ```

  Rows that don't look like events, but that nothing tells apart, as in
  `region, code, count`, may hold a series no name gave away. So the error
  suggests a `--by` naming the series picked, if any, and the first other
  column that, with them and x, tells every row apart and leaves a measure.
  Then it prints the lines that add up the first measure left that adds
  up, by x, or the lines that count the rows if there's none:

  ```text
  Error: rows share a region, and nothing tells them apart. If code names
  a series, try --by code. To add up count by region:
    group-by region --to-table | update items { get count | math sum } | rename region count
    jq 'group_by(.region) | map({region: .[0].region, count: map(.count) | add})'
  ```

  The suggestion skips a column left out for bad values, since `--type` is
  the fix there, not `--by`. With one bad date in `day, pipeline, runs`,
  where pipelines repeat, x is `pipeline`, so the error suggests no `--by`
  and ends with the warning that gives `--type day=datetime`.
- **An empty category or series is a value of its own,** `(none)`, as in
  timelines. An empty measure draws no bar, and adds nothing to its stack.
- **Measures that differ get their own panels,** as in line charts: those of
  another kind, such as a duration beside a count, or ranges 10 times apart.
  When stacked, measures of the same kind share a panel however far apart
  they are, so a stack can hold them. A column chart's panels share its x
  axis, one above another; a bar chart's sit side by side and share the
  rows' labels.
- **What adds up,** for pies and stacks: a measure is taken to add up,
  unless it's a percent, such as `45%`, or the words of its name, matched
  as other names are, say it's a rate, ratio, average, percentile, minimum
  or maximum, such as `success_rate`, `avg_ms`, `p95_ms` or `max_mem`. A
  unit at the end of a name, as the data types RFC reads it, isn't one of
  those words, so `took_min` is minutes and adds up, while `min_took_ms`
  doesn't. Fractions and negative numbers, such as a cost or a profit,
  don't by themselves rule a measure out.

**Flags.** `--x` fixes x, and can name a number or any datetime; the steps
go on from there, and the test for events ignores a time it names. `--by`
fixes the series, numbers included, and turns off the test for events.
Either way, x and the series must still tell every row apart. `--y` fixes
the measures.

`--x` and `--by` don't fail on a bad value, as `--y` does: like the data
types RFC's other flags that take text, they read a column with bad values
as written, since any text can be a category. So one bad value in a column
of dates or numbers that `--x` names makes every value text, drawn in the
table's order rather than earliest or smallest first, with a warning that
names it and gives the `--type` that puts the rest back in order:

```text
day is drawn as text, in the table's order: 1 value isn't a datetime, on
line 4: 2026-13-45. To draw the rest by date: --type day=datetime
```

The summary line says what was picked, as for other charts: `barchart:
x=pipeline, y=count, by=result, 12 rows`.

**A pie** picks columns as a bar chart does, except:

- **It draws one measure,** the first y, and that measure must add up: a
  pie of `success_rate` or `avg_ms` fails, suggesting a bar chart. `--y` with
  more than one column fails.
- **It has one row for each slice.** Pies have no series, so x must tell
  every row apart. If it doesn't, the pie fails as a bar chart does, and the
  error prints the lines that count the rows by x, if they look like
  events, or add up the measure by x. Pies don't take `--by` or `--kind`.
- **Text comes before dates as x,** since days are a sequence rather than
  parts of a whole. So a pie of `pipeline, day, runs` fails, printing the
  line that adds up runs by pipeline. `--x` naming a datetime gives a slice
  for each day.

On the fixtures in `tests/fixtures`:

| Table | Draws | x | by | y |
|---|---|---|---|---|
| CI runs, `ci-runs.json`: 1,363 runs | Fails: `run_id` and the times mean events; the error counts them by pipeline and result | `pipeline` | | |
| A pipeline run's steps, `run-steps.json` | Fails: `id` and the times mean events | `type` | | |
| Home Assistant states, `ha-states.json` | Fails: the times of changes aren't binned | `entity_id` | | |
| Seattle bridge openings, `drawbridges.csv` | Fails: opening times aren't binned | `entityname`, since `entitytype` is always `Bridge` | | |
| CI success rates by day, `ci-daily.json` | Yes | `day` | `pipeline` | `success_rate` |
| Daily users, `daily-users.csv` | Yes | `date` | `platform` | `release`, `active_users`, in two panels |
| `ls` | Yes | `name` | | `size` |
| `ls \| select type size` | Fails: types repeat, with nothing to tell them apart | `type` | | |

The daily users chart picks `release`, a version number, as the line chart
does; `--y active_users` fixes it. On tables that look alike:

| Table | Draws | Why |
|---|---|---|
| An HTTP log: `timestamp, method, path, status, latency_ms` | Fails | `method` repeats, and times to the second aren't binned |
| API events: `id` (a UUID), `path`, `status`, `bytes`, 8 of them | Fails | `path` repeats, and no two rows share an ID |
| The first 7 rows of `ci-runs.json` | Fails | `run_id` and the times mean events, though the text columns tell every row apart |
| Counts: `region, status_code, count` | x=`region`, by=`status_code`, y=`count` | Region and status code tell every row apart |
| Counts: `region, code, count` | Fails, suggesting `--by code` | `code` isn't named like a state, so nothing tells the rows of a region apart |
| Requests: `region, service, requests`, 5 regions by 12 services | x=`region`, by=`service`, y=`requests` | Region and service tell every row apart; the first 10 services are kept |
| Runs: `pipeline, day, runs` | x=`day`, by=`pipeline`, y=`runs` | Days are binned, so they come before text |
| Last runs: `pipeline, branch, runs, last_run` | Fails; `--by branch` draws it | `pipeline` repeats, and `last_run` isn't binned |
| Sessions: `user_id, sessions` | x=`user_id`, y=`sessions` | An ID comes last, but nothing else is a category |

### Order and caps

- **Text and bool categories keep the table's order:** top to bottom in a
  bar chart, left to right in a column chart, and clockwise from 12 o'clock
  in a pie. To order them otherwise, sort the table first, such as with
  `sort-by count --reverse`, as Kusto's
  [render](https://learn.microsoft.com/en-us/kusto/query/render-operator)
  page advises: "Sort the data to define the order of the x-axis."
  [Datawrapper](https://www.datawrapper.de/developer/visualizations/d3-bars)
  keeps the data's order too, while
  [Vega-Lite](https://vega.github.io/vega-lite/docs/sort.html) and
  [Observable Plot](https://observablehq.github.io/plot/features/scales#sort-mark-option)
  sort text categories alphabetically by default. Nushell's `uniq --count`
  keeps the order values first show in; jq's `group_by` sorts them.
- **Dates and numbers are drawn in order,** earliest or smallest first, as
  on any axis, after the caps have kept the first ones in the table's
  order. A pie keeps the table's order for them too.
- **Series keep the order they first show in,** and measures their columns'
  order. That sets the order of the legend, of bars side by side, and of
  stacks.
- **At most 10 bars stand side by side or stack in each category,**
  counting each measure in each series across the panels, as line charts
  draw at most 10 lines. This cap comes first, over the whole table. The
  first 10 measures are kept, then as many of the first series as fit, and
  at least one: with two measures, 5 series. A warning names the rest.
  Side by side, they're left out. In a stack, the series left out stack as
  one more gray part for each measure, `(k others)`, at the end, so totals
  and shares stay right, as stacked areas do in the
  [area chart RFC](../2026-12-22-area-and-scatter-charts/README.md).
- **A bar chart draws at most 24 categories,** as timelines draw at most 24
  lanes, and grows taller to fit its bars. **A column chart draws as many
  columns across as fit at 2 pixels each, up to 100,** counting each bar
  that stands side by side, so at most 25 categories with 4 series side by
  side. Past that, it keeps the first categories in the table's order, and
  a warning says how many it left out, suggesting a filter, or binning
  dates by a longer step. So a table sorted newest first keeps its newest
  24 days, still drawn in order. The plan applies the fixed caps, and the
  layout step leaves out the columns that don't fit its width, adding a
  warning of its own. So a chart saved in Nushell keeps every bar, and
  draws as many as fit at each width.
- **A pie puts slices under 3% of the whole together,** in a gray slice,
  last, labeled `(k others)`, when at least two are that small; one small
  slice is drawn as itself. Google Charts' rest is gray too, labeled
  `Other`; `(k others)` also says how many. 3% is about 11 degrees, a wedge
  that can be seen. There's no most: a pie of 20 slices of 5% draws 20.
  Chart advice caps pies at 5 to 7 slices
  ([prior art](../../research/2026-12-13-charts-in-nushell/reports/prior-art.md)),
  and tools put the smallest slices together:
  [Datawrapper](https://www.datawrapper.de/developer/visualizations/d3-pies)
  keeps 5 by default,
  [Google Charts](https://developers.google.com/chart/interactive/docs/gallery/piechart)
  those under half a degree, and Grafana's old pie panel those under a share
  the user sets. The measure adds up, so the rest does too. Slices of zero,
  or with no value, are left out first, and a pie with values below zero
  fails before then; see [Stacking](#stacking).

### Stacking

| `--kind` | Draws |
|---|---|
| `default`, the default, or `unstacked` | Each series' bar side by side in its category |
| `stacked` | One bar for each category in each panel, its series and measures stacked from zero |
| `stacked100` | Each side of zero stretched to 100%, each part its share of its side's total, with the value axis in percent |

These are Kusto's values for bar, column and area charts, where `default`
also means `unstacked`. Side by side stays the default, so `render` doesn't
guess what's being compared. A stack holds every bar in its category and
panel, series and measures alike, so a wide table with a column of counts
for each result, such as `succeeded`, `failed` and `canceled`, stacks them.
Bars stack from the axis outwards in the legend's order, as
[Vega-Lite](https://github.com/vega/vega-lite/blob/64c38b5a350b63b0817b214baec57c5cc278156d/src/compile/data/stack.ts#L138-L151)
stacks horizontal bars. Vega-Lite and
[ggplot2](https://ggplot2.tidyverse.org/reference/position_stack.html)
stack columns the other way, the first series on top, to match a legend
that runs down the right; `render`'s legend runs across the top, so the
first series sits nearest the axis in both directions.

- **Negative values** stand on the other side of zero. In a `stacked` stack,
  positives stack one way from zero and negatives the other, as
  [Vega](https://github.com/vega/vega/blob/c369d3b3a6579b724570f23108c5cbc1d2977901/packages/vega-encode/src/Stack.js#L83-L99)
  and ggplot2 stack them, so each side is as long as its sum, and each side
  shows its sum at its end.
- **In `stacked100`, each side of zero stretches on its own,** as in
  ggplot2's
  [`position_fill`](https://github.com/tidyverse/ggplot2/blob/v4.0.5/R/position-stack.R#L197-L232)
  and
  [Grafana's 100% stacks](https://github.com/grafana/grafana/blob/4e701b98e3facea52fa30a0655c2c85b47d7045c/packages/grafana-ui/src/components/uPlot/utils.ts#L269-L292):
  the parts above zero fill 0 to 100%, each its share of their sum, and
  the parts below zero fill 0 to −100% the same way, so a stack of `6`,
  `2`, `−3` and `−1` draws 75%, 25%, −75% and −25%. The axis runs from
  −100% only when a stack has values below zero.
  [Vega](https://github.com/vega/vega/blob/c369d3b3a6579b724570f23108c5cbc1d2977901/packages/vega-encode/src/Stack.js#L70-L80)
  instead divides by the sum of absolute values and draws every part on
  one side, so the signs are lost.
- **A pie with values below zero fails,** suggesting a bar chart, since
  leaving them out would change the whole that every slice is a share of;
  [Google Charts](https://github.com/google/google-visualization/blob/bf7955b75cd54d0567455173c3c3fefa5d2a1ebf/visualization/corechart/pie_chart_definer.ts#L200-L205)
  rejects them too. Zero draws nothing, with no warning.
- **Stacking measures that don't add up,** such as success rates, gives a
  warning.
- **`--y-min` and `--y-max` with `stacked100` fail,** since its axis is
  always 0 to 100%, or −100% to 100%. So does `--y-log` with either stack;
  see [The options](#the-options).

The area chart RFC will use the same flag and values, with `default` and
`unstacked` meaning areas that overlap.

### Drawing

- **Bar charts** put category labels on the left, in at most 30% of the
  width, shortened in the middle with "…" as lane labels are. The value axis
  runs along the bottom, from zero. A category with one bar is 16 to 28
  pixels high, as timeline rows are. Side by side, each bar is at least 6
  pixels high, and the category grows to hold them, so the chart grows. A
  bar side by side shows its value at its end, and a stack its total, or
  each side's sum when it crosses zero; the value axis leaves room past the
  longest bar for its value. When a value still doesn't fit, it's left out,
  as values are in
  [Grafana's bar chart](https://grafana.com/docs/grafana/latest/visualizations/panels-visualizations/visualizations/bar-chart/),
  which shows them when there's room;
  [Datawrapper](https://www.datawrapper.de/developer/visualizations/d3-bars)
  shows them too.
- **Column charts** (text labels changed on 2026-12-28: see
  [Outcome](#outcome)) put text labels under the columns, shortened to each
  column's width. When a column is too narrow for one letter and "…", the
  labels are left out, and a warning suggests `render barchart`; the scene
  has no turned text to fit them. Dates on a grid go on a time axis,
  labeled as a line chart's x axis is, with each column as wide as the
  grid's step less a gap, so a missing day shows as a gap, as
  [Vega-Lite](https://vega.github.io/vega-lite/docs/bar.html) draws bars on
  a time scale and
  [Observable Plot](https://observablehq.github.io/plot/transforms/interval)
  draws `rectY` with an interval. Other dates, and
  numbers, sit in even slots, in order, their labels thinned to fit as axis
  ticks are; so do dates whose grid would need more columns across than
  fit, counting each bar side by side. The value axis runs up the left,
  from zero, as a line chart's y axis does. When the chart is narrow,
  columns lose their gaps first, and are at least 2 pixels wide.
- **Pie charts** draw a circle as tall as the plot, its first slice starting
  at 12 o'clock and the rest going clockwise, as in
  [Google Charts](https://developers.google.com/chart/interactive/docs/gallery/piechart)
  and [D3](https://d3js.org/d3-shape/pie). D3 also sorts slices largest
  first; `render` keeps the table's order, as it does for bars. A key on
  the pie's right, where Google Charts and
  [Vega-Lite](https://vega.github.io/vega-lite/docs/legend.html) put
  legends, shows each slice's swatch, name, value and share, as
  [Grafana's pie chart](https://grafana.com/docs/grafana/latest/visualizations/panels-visualizations/visualizations/pie-chart/)
  can, such as `failed  91  6.7%`.
  When the key would leave the pie less than 120 pixels across, it goes
  above the pie instead, values and shares included. `--legend top` puts it
  there anyway, and `--legend none` leaves it out. The chart grows taller
  to fit a long key, as a bar chart grows to fit its bars.
- **Bars and ranges.** A bar runs from zero, or from the end of the axis
  nearest zero when the range leaves zero out. It's cut at the plot's edge,
  as lines are, and a bar wholly outside the range is left out, as info
  under `--verbose`, as points are.
- **Colors.** With one measure and no series, every bar is the first color,
  unless the categories are states, such as `result`: then each bar takes its
  state's color, as timeline spans do. Series and measures take colors as
  lines do, and a series named like a state keeps its states' colors:
  succeeded is green and failed red. Line charts tell measures that share a
  panel apart by dashes, which bars don't have, so when measures share a
  panel, each measure of each series takes a color of its own instead,
  named such as `ios · active_users`; the 10 colors cover the 10 bars.
  Slices take a color each, in turn, repeating past 10 as timeline states
  do, and the rest of a pie or a stack is gray.
- **The legend** of a bar or column chart shows only with more than one
  series or measure, as in line charts. Its title is the series columns'
  names, joined with " · " as in line charts.
- **Axis titles stay level.** A column chart names its x axis under it and
  its value axis in the panel's title, as a line chart does. A bar chart
  names its value axis under it, and its categories above their labels.

### Edge cases

- **An empty table, or one with nothing that can be x,** fails, naming the
  columns and suggesting `--x`.
- **A table with no measure,** such as `ls | select type`, fails, printing
  the lines that count its rows.
- **A table of one row** doesn't skip columns with one value when picking
  x; the other rules still apply. A longer table whose columns each have
  one value fails, as nothing tells its rows apart.
- **Lists and records** in cells are never picked. `--x`, `--y` or `--by`
  naming such a column fails.
- **Rows with no date or number for x,** an empty cell or a word for a
  missing value, can't be placed on an axis, so they're left out, with a
  warning that counts them, as a line chart leaves out rows without an x.
- **A column that only its bad values keep from being picked is left
  out of its ordinary typed role,** with a warning that names a bad value
  and the `--type` that keeps the column, as the
  [data types RFC](../2026-12-21-data-types/README.md#outcome) decides and
  the [picking RFC](../2026-12-22-picking-columns/README.md#values-that-dont-fit)
  builds, following the [principles](../../principles.md#surface-anything-odd).
  That's a column where more than half the values read as one kind, such
  as `2026-13-45` among dates, or `about 40` among counts. It isn't picked
  by the ordinary typed rule: a bad date sends x on to the next ordinary
  category it would pick, and a bad count leaves that measure out. If no
  ordinary category is found, the last x rule may read a column with bad
  values as text, in input order, if a measure remains; its warning gives
  the bad value and a working `--x` plus `--type` fix. This applies across
  types, including malformed dates and sizes with a word such as `M`. A
  measure that `--y` names fails instead, naming the bad value, as `--y runs`
  does with `about 40`. The rules for series, and the columns
  that `--x` and `--by` name, read cells as written, so they take a column
  with bad values. An explicitly named `--x` draws a bad-value column as text
  and warns with its `--type` fix; see [Picking columns](#picking-columns).
  Bad values in a column the chart wouldn't pick anyway are ignored. Missing
  values aren't bad values: a row with no x is left out, as above, and a
  measure with no value draws no bar.
- **The test for events reads a column with bad values as the kind most
  of its values are.** A time column with a bad value is still a time
  column, and its other times say whether it's binned, so Home Assistant's
  history with one bad `last_changed` still looks like events, and fails
  with the lines that count them. An ID can be text or numbers, so a bad
  value in `run_id` changes nothing: the test still asks whether any two
  rows share a value.
- **A category named `(none)`, or a slice named like `(3 others)`,** is
  drawn as it's named. `--explain` says which slice is the rest.
- **A category whose `stacked100` stack has only zeros or gaps** draws its
  label and no bar.
- **A pie with nothing above zero** fails. A pie of one category is a whole
  circle.

### The options

The [options RFC](../2026-12-20-chart-options/README.md) gives every chart
`--title`, `--x-title` and `--legend top|none`, and line charts the y
options and log scales. Bar and column charts take them all, except
`--x-log`. Pies have no axes, so they take only `--title` and `--legend`,
whose key goes on the right.

| Flag | Bar and column charts | Pie charts |
|---|---|---|
| `--title` | A title above the chart | The same |
| `--x-title` | Names the categories: above their labels in a bar chart, under the axis in a column chart | Not offered: there's no axis |
| `--legend` | `top` or `none` | `right`, the default, `top` or `none` |
| `--y-title` | Names the value axis: under it in a bar chart, in the panel's title in a column chart | Not offered |
| `--y-min`, `--y-max` | The value axis's range, for each kind of panel | Not offered |
| `--y-log` | A log value axis, as Kusto's [`yaxis=log`](https://learn.microsoft.com/en-us/kusto/query/visualization-columnchart) offers. Bars start at its bottom, so their ends show their values but their lengths can't be compared. Fails with a stack | Not offered |
| `--x-log` | Not offered: x is categories | Not offered |

- **Under `--y-log`,** the axis's bottom is the power of 10 below the
  smallest value, so the smallest bar still shows and every bar runs the
  same way.
  [ggplot2](https://ggplot2.tidyverse.org/reference/geom_bar.html) starts
  log bars at 1 instead, so values below 1 hang down from it. Values at or
  below zero can't be drawn on a log axis, so their bars are left out, with
  a warning that counts them, as line charts leave out points. A stack
  fails, since a part's length on a log axis says nothing about its value;
  ggplot2's docs say never to stack bars on a log scale either.
- **They also take `--x` and `--y`.** Bar and column charts take `--by` and
  `--kind`, and pies don't.
- **A pie's `--legend right`** is the first use of the place the options RFC
  left room for, so the options' legend place gains `right`. Other charts
  reject it until they draw a legend there.

### In the code

- **`src/charts/barchart/`** plans and draws bar and column charts, and its
  plan records the direction. **`src/charts/piechart/`** plans and draws
  pies. The rules for picking x, the series and the measures, given to
  `src/plan/pick.rs`, the test for a summarized table and its error,
  ordering and the caps are shared, in `src/plan/categories.rs`. The test
  for regular times moves from the line chart to `src/plan/times.rs`, as
  the helper that says whether times are binned, unless the area chart's
  pull request has moved it there first. `src/plan/names.rs` gains names
  of rates and averages. Whether a measure adds up is a new test, by
  its kind and name: the line chart's `adds_up`, which takes durations,
  file sizes and whole numbers of zero or more, answers another question,
  whether its measures' totals can be ranked.
- **The plan holds the bars' values,** already ordered and capped, so
  drawing needs no table. It also holds the options, as other plans do.
  `--explain` says why each column was picked, in the `picked` line that
  every chart gains from the picking RFC, and adds why the table counts as
  summarized and what went into `(k others)`.
- **The layout step can add warnings,** a first: a column chart's layout
  leaves out the columns that don't fit and says so. Its warnings are
  drawn under the chart and printed to stderr with the plan's.
- **A filled polygon in the scene,** `Shape::Polygon { points, color,
  opacity }`, with opacity as rectangles have it, which the SVG writer
  writes as `<polygon>`; the PNG comes from the SVG, so nothing else
  changes. A slice is a polygon with a point every degree or so. Area charts
  will fill their areas with it, and areas that overlap need the opacity.
- **The bars are drawn anew,** not by `src/draw/bars.rs`. Its bars are
  spans on a time axis, in lanes; these measure from zero, in groups and
  stacks. They share smaller pieces, such as labels inside bars and row
  heights.
- **[docs/architecture.md](../../architecture.md)** gains no boxes; its notes
  name the new commands, and say that a column chart's layout can leave
  columns out.

### `--help` and the skill

- **Each chart's `--help`** says how it picks columns, as above, that it
  draws summarized tables, and its caps, with examples that summarize first:

  ```text
  render columnchart ci-daily.json
  open ci-runs.json | select pipeline result | uniq --count | flatten | render barchart --kind stacked
  jq 'group_by(.result) | map({result: .[0].result, runs: length})' ci-runs.json | render piechart
  ```

- **The skill's description** drops "bar, pie" from what not to use it for,
  keeping scatter and histogram charts, and adds "amounts by category, such
  as runs by result". Its table gains a row for each chart.
- **Its steps.** Step 1 already says to count raw events per hour or day for
  a line chart; it adds counting or adding up events by category for these
  charts, with the Nushell and jq lines, since each bar is a row. Step 3's
  check that `y` has no unrelated numbers, such as codes or a version,
  covers every chart.
- **Its limits** name the charts it draws, and add the caps on categories
  and how a pie puts small slices together.

### Checking it

- **Tests of the picks,** through `--explain`: both tables above, and the
  errors, such as events with the lines that count them, rows nothing tells
  apart with `--by` and the lines that add them up, no category column, no
  measure, a pie with two `--y` columns, of a rate, or with values below
  zero, `--y-log` with a stack, and `--y` naming a measure with a bad
  value. Bad values also get tests of their own: a bad date in the column
  x would be, which sends x on with a warning that names it; a bad count
  in a measure, which is left out with a warning; a bad value in a column
  the chart wouldn't pick, which gets no warning; a bad time in Home
  Assistant's history, which still fails as events; a bad date in the
  column `--x` names, drawn as text in the table's order with a warning;
  a `status` of codes with an `error`, which is still a series; and
  `day, pipeline, runs` with a bad date and repeating pipelines, whose
  error suggests no `--by` and ends with the warning that gives
  `--type day=datetime`.
- **The no-text-cut-off test** gains bar, column and pie cases with long
  category names, huge values, `(k others)`, 100 date columns and stacks,
  drawn at widths from 240 to 1,600 pixels. For the new charts it also
  checks that no two texts overlap, and that every bar drawn is at least a
  pixel thick.
- **Snapshot tests** of each chart and `--kind` value, and of `stacked100`
  stacks that cross zero, such as `6`, `2`, `−3`, `−1` and `4`, `−4`, drawn
  from summaries that `tests/fixtures/derived/make.nu` makes from the
  fixtures, such as runs by pipeline and result, and openings by bridge. A
  plan saved from Nushell draws the same as one drawn at once.
- **Screenshots** of each chart in dark and light, from
  `tools/term-harness --sharp`, and once in iTerm2, in the pull request.
- **A real task:** an agent charts Home Assistant states by entity with the
  skill, and its session is read for whether it counted first, and where
  the skill, `--help` or the error misled it.

### Delivery

Three pull requests, after the options flags and the
[picking RFC's](../2026-12-22-picking-columns/README.md#delivery) pull
request land, each commit passing `tools/check.nu` with a GPT review, and
each bringing the module, `--help`, the skill and the docs up to date for
what it adds, and no more:

1. **Bar and column charts, side by side,** with panels and the options:
   the shared category planning and the tests of its picks first, then
   drawing.
2. **Stacking,** `--kind`.
3. **Pie charts:** the polygon shape, then the pie and its key.

Bad values, percents and units read from names come with the
[data types RFC's](../2026-12-21-data-types/README.md#delivery) pull
requests, which are built at the same time. Until then every column's
values fit its kind. So what needs a pull request here and one of theirs
comes with whichever of the two merges second: the order warning for
`--x`, the tests of bad values, and percents and units in what adds up.

## Room for later

- **Counting or adding up rows in `render`,** behind a flag of its own, as
  YouPlot's `uplot count` or Vega-Lite's `aggregate` ask for it, if counting
  first proves a burden. It would need its own RFC, and binning dates, such
  as `--bin day`, would come with it.
- **Better rules for picking columns** and telling summaries from events,
  once real tasks show where these go wrong.
- **Histograms,** `render histogram`, binning one number column. Picking bin
  widths is its own design. Kusto's
  [render](https://learn.microsoft.com/en-us/kusto/query/render-operator)
  has no histogram either: its users count by `bin()` and draw a column
  chart, as `render columnchart` can draw once the table is counted.
- **Sorting,** such as by size, and a bar for the rest, the "top 10 plus
  other" in [ideas](../../ideas.md).
- **A flag to raise the caps,** from [ideas](../../ideas.md).
- **A way to turn series off,** such as `--by none`, for line charts too.
- **Values on columns, shares inside slices, and donuts.**
- **Kusto's `accumulate` and `ysplit=axes`.**

## Alternatives

- **One chart with a direction flag,** such as `render barchart
  --vertical`: one command fewer, but Kusto users and agents know the three
  names, and each `--help` can lead with examples that suit it.
- **Counting rows when the table isn't summarized:** `open ci-runs.json |
  render barchart` would count runs by pipeline and result, with no step
  first. But tools count only when asked: ggplot2's
  [`geom_bar`](https://ggplot2.tidyverse.org/reference/geom_bar.html) counts
  rows and its `geom_col` draws the values given; YouPlot has
  [`uplot count`](https://github.com/red-data-tools/YouPlot#count) and
  `uplot barplot` the same way; and Vega-Lite counts with
  [`aggregate: count`](https://vega.github.io/vega-lite/docs/aggregate.html)
  and Splunk with
  [`chart count by`](https://www.splunk.com/en_us/blog/tips-and-tricks/search-commands-stats-chart-and-timechart.html).
  Kusto,
  [Grafana](https://grafana.com/docs/grafana/latest/visualizations/panels-visualizations/visualizations/bar-chart/)
  and
  [pandas](https://pandas.pydata.org/docs/reference/api/pandas.DataFrame.plot.bar.html)
  draw what they're given.
  A wrong guess would draw counts where measures were meant, or the
  reverse, and counting is one line in Nushell.
- **Always adding up the measures,** as a spreadsheet's pivot chart does: no
  step first for totals, but CI runs would come out as total seconds by
  pipeline, and `render` would still change values.
- **No test for events,** drawing any table whose x and series tell its rows
  apart: simpler, but 7 CI runs would be drawn as durations by pipeline,
  branch, result and trigger, with no hint that they're runs to count.
- **Series only from columns with 2 to 10 values:** a simpler test for
  events, since a message or URL can't be a series. But a summary by 12
  services would fail.
- **Datetimes as x only when `--x` names them:** simpler, but a table
  summarized by day would need the flag.
- **Text before dates as x in bar charts,** keeping dates first only in
  column charts: dates suit a column chart's bottom better than a bar
  chart's side, but the two would then pick differently from the same
  table, and a bar chart of runs by pipeline and day would fail.
- **Times on whole minutes as binned:** simpler than a grid, but events
  recorded to the minute, such as the bridge openings, would look binned.
- **Sorting text categories largest first,** with the 10 largest and a bar
  for the rest, as ideas suggest: it reads best for counts, but the user
  couldn't choose the order, and sorting is one `sort-by` away.
- **A bar for the rest in bar and column charts:** it hides less than a
  warning, but in the table's order the rest is whatever comes last, not
  the smallest, and its bar can be the longest.
- **`--stack none|total|percent`:** names that say what they do, but
  Kusto's are what users and agents know, and area charts can take them as
  Kusto's do.
- **`--stacked` and `--stacked100` switches:** shorter to type, but, as with
  `--no-legend`, another way to stack, such as centered, would need a third.
- **No `--y-log` on bars:** a log axis has no zero, so a bar's length
  depends on where the axis starts. But Kusto offers it, and values from 1
  to a million all show, read by their ends.
- **A pie of one stacked bar,** adding up the series as a stack does:
  `pipeline, branch, runs` would draw runs by pipeline with no step first,
  but that adds up rows, and a pie can't show the series.
- **A pie of at most 7 slices,** the 6 largest and the rest, as chart
  advice and Datawrapper's 5 suggest: a pie that reads at a glance, but
  slices well over 3% could be hidden in the rest, and which ones would
  depend on how many there are.
- **A pie's first 6 slices in the table's order,** as bar charts keep their
  first categories: one rule for both, but a large slice late in the table
  would be hidden in the rest.
- **At most 10 slices as well as the share,** one for each color: colors
  would never repeat, but large slices could again be hidden.
- **Keeping the largest series by total,** as line charts do and the area
  chart RFC proposes: the biggest parts stay, but series would be kept by
  another rule than categories, which keep the first in the table's order.
- **Leaving series out of stacks too,** as side by side: simpler, but a
  stack's total and shares would be wrong.
- **Leaving values below zero out of `stacked100`,** with a warning, and
  taking shares of the values above zero: the axis always runs from 0 to
  100%, but none of the tools cited here does it, and it leaves out values
  that can be drawn.
- **Failing on values below zero in `stacked100`,** as pies do: simple, but
  unlike a pie's slices the parts can be drawn, and ggplot2 and Grafana
  draw them.
- **Shares of the sum of absolute values,** as Vega takes them, but with
  the parts below zero drawn below it: every stack is 100% long and keeps
  its signs, but stacks start and end in different places, so they're
  harder to compare.
- **A fixed cap of 100 columns,** applied in the plan: a saved chart would
  draw the same bars at any width, and the layout step would add no
  warnings, but columns could be a pixel wide.
- **Stacking by default:** totals read better for runs by result, but Kusto
  stands bars side by side unless asked.
- **A histogram when a column chart is given one number column:** no new
  command to learn, but guessing bin widths needs its own design, so it's
  left for later.
- **Arcs in the scene,** a wedge shape the SVG writer draws with arcs:
  exact, but area charts need filled polygons anyway, and a point every
  degree looks the same.

## Costs

- **Three more commands,** in `render`, the module and the skill, each
  with its own `--help`.
- **A step before events.** Every table of events must be counted or added
  up first, in Nushell or jq. The error prints the line, and the skill says
  so, but it's one more step for an agent to get right, especially in jq.
- **Some guessing,** since whether a table is summarized depends on the
  data. A small table of events with no times or IDs can look summarized,
  and draws each row; the summary line's `by` then lists every column. A
  summary that keeps each group's last run time looks like events and
  fails; `--by` fixes it. Times binned by an uneven step don't look binned;
  `--x` fixes it.
- **A sixth kind of shape** that every painter must support.
- **Different rules for x:** a line chart takes the first datetime,
  preferring time names; bar and column charts take binned times, then
  text, and pies text, then binned times, in the table's order.
- **Caps hide data, and which depends on the table's order:** past 24
  categories in a bar chart, or as many columns as fit in a column chart,
  the first categories are kept, so keeping the largest takes a sort first.
  Past 10 bars in a category, the first series are kept. The warnings say
  how many were left out.
- **A column chart's bars depend on its width,** so the same saved chart
  can leave out more columns in a narrow terminal than in a wide one.
- **A pie can have 30 slices or more,** when each is just over 3% of the
  whole, with colors repeating past 10.
- **A `stacked100` stack that crosses zero** has two 100%s, so 50% below
  zero can be a smaller amount than 50% above it.

## Outcome

Accepted on 2026-12-22, after a review by three models and three rounds of
review by a fresh reader of each version. The first version counted rows
itself when a table wasn't summarized, sorted text categories largest first,
and stacked with `--stack none|total|percent`. This version replaced it, with
these decisions:

- **Three commands,** `barchart`, `columnchart` and `piechart`, as in
  Kusto.
- **No counting or adding up in `render`.** A table that isn't summarized
  fails, and the error prints the Nushell and jq lines that summarize it.
  Counting in `render` is left for an RFC of its own, if counting first
  proves a burden.
- **Simple rules for telling events from summaries,** to be improved once
  real tasks show where they go wrong, and none based on Kusto's names,
  such as `count_`.
- **`--kind default|unstacked|stacked|stacked100`,** as in Kusto, with bars
  side by side by default. The area chart RFC takes the same flag.
- **The table's order** for text categories and series, and for what the
  caps keep: the first categories and the first series. Dates go along the
  axis in order.
- **A column chart draws as many columns as fit at 2 pixels each,** up to
  100, so its layout step leaves out the rest, with a warning.
- **Series left out of a stack go into a gray `(k others)` part,** as in
  the area chart RFC.
- **A pie puts slices under 3% together** as `(k others)`, with no most.
  It needs one row for each slice, and takes text before dates as x.
- **`--y-log` on bars,** failing with either stack, and negative values on
  the other side of zero.
- **`--by` turns off the test for events.**
- **A key beside the pie,** histograms later, three pull requests, and the
  skill changed as proposed.

The smaller choices the RFC makes were accepted too: series in the order
they first show in, the error counting by x and the first column named
like a state, dates and numbers sorted after the caps, a log axis starting
at the power of 10 below the smallest value, snapshots drawn from
summaries that `tests/fixtures/derived/make.nu` makes, and date grids too
wide to fit drawn in even slots.

After the [data types RFC](../2026-12-21-data-types/README.md) was
accepted the same day, its rules were linked here, and the test for what
adds up was brought in line with it: percents don't add up, and a unit at
the end of a name, as in `took_min`, isn't read as a minimum.

Later the same day, the RFC was checked against the
[principles](../../principles.md). It now cites the tools that its choices
about looks, picks and names follow or differ from, and says what a bad
value does, as the data types RFC decides: a column that only its bad
values keep from being picked is left out, with a warning that names one,
and a column that a flag names fails if it can't be read as its role
needs. One decision changed: `stacked100` now stretches each side of zero
to 100%, as ggplot2 and Grafana do, instead of leaving values below zero
out with a warning, though they can be drawn.

After the [picking RFC](../2026-12-22-picking-columns/README.md) was
accepted the same day, the picks were written as its rules, and the work
starts once its pull request merges. Its `picked` line in `--explain` says
why each column was picked, so this RFC's pull requests don't add that.
The rules for series, and the columns that `--x` and `--by` name, now read
cells as written, as the data types RFC's flags that take text do, so of
the flags only `--y` still fails on a bad value. One decision
was added: a bad value in a column of dates or numbers that `--x` names
makes every value text, drawn in the table's order, with a warning that
names it and gives the `--type` that puts the rest back in order. Failing,
leaving out the row, and drawing with no warning were the other choices.
The error's `--by` suggestion skips columns left out for bad values,
since `--type` is the fix there.

**While building side-by-side bars and columns:** The Home Assistant trial
found that the event error's suggested grouping by `state` creates too many
series for numeric sensors, where `state` holds each reading. The picking
rule is unchanged. The skill now says to count by category alone when a
breakdown isn't needed, such as counting readings per `entity_id`. The
width limit is applied when drawing, not when saving a plan, so a saved
plan can show more categories when redrawn wider.

**Decided on 2026-12-23, while building:** a column of numbers with a few
words, such as device IDs `1`, `2` and `A`, splits bars into series when it
would split a line chart's lines, though the body takes only text, bools and
columns named like a state. It does if it's named like an ID and its values
repeat, or if it both tells apart all the rows that share a category and has
no more different values than the busiest category has rows. Without it, a
table with one row per day and device failed as if it weren't summarized.
The bar and line charts share this rule's code. Other columns left out for
bad values stay out, and the error's `--by` suggestion still skips them.

**Implementation:** In shared series-measure panels, bars avoid colors used
by state-named series in standalone panels. Repeated unrecognized state
values get distinct colors, up to the 10-bar category cap.

**Decided on 2026-12-28, while building:** Column-chart time-axis labels are
thinned to fit and, on sub-day grids, appear only at positions aligned to the
columns' time grid. A label may appear at a grid position with no column. Daily,
weekly and monthly column labels, and line-chart labels, are unchanged.

**Decided on 2026-12-28, while building:** If no ordinary category is
selected (binned date, text/bool or ID), the last x rule may read a column
with values that don't fit their inferred type, or durations, sizes, percents
and grouped numbers parsed from text, as text when a measure remains. This
applies across types, including malformed dates and sizes with words; plain
numbers still need `--x`. Labels stay as written, bad values get a warning
with a working `--x` plus `--type` fix, and alternate-meaning caveats are
omitted. Repeated durations, sizes and percents parsed from text can split
rows that share a category when they distinguish them and another measure
remains, using the line chart's shared `telling_apart` check. Percent
measures use `%` units and percent ranges, and aren't included in suggested
sums.

Decided on 2026-12-28: states that mean the same, such as `skipped` and
`cancelled`, will get different shades of their color, in a pull request
before stacked bars. Until then they share one.

**Decided on 2026-12-28:** names that don't fit level under a column chart's
columns slant instead of being shortened, so names that differ in the middle
stay readable. An 800-pixel chart fits about 38 typical service names.
They're never vertical, which is hard to read.

- **They slant at the shallowest angle that fits, from 20° to 45°,** such as
  20° for 14 service names and 30° for 26 at 800 pixels. Shallower text is
  easier to read and takes less height. The downsides: the angle differs
  between charts, and a long first name reaches further left, which leaves
  less width for the plots. If that would make the columns too narrow, the
  first name is shortened.
- **Every name shows, or none do and the chart warns** to use
  `render barchart`, unless the names are a sequence: at least three that
  differ only by a number that goes up or down evenly, such as `shard-0`,
  `shard-1`, `shard-2`. A reader can work out a missing name from its
  neighbors, so if they don't all fit, only every 2nd name shows, or every
  5th, 10th and so on if that's still too many, at round numbers if possible,
  with no warning.
- **A sequence's first and last names show whenever any do,** so a reader
  sees where it starts and ends: at 800 pixels, `integration-tests-shard-0` to
  `integration-tests-shard-29` show 0, 10, 20 and 29. Any name between
  them that would touch either is left out, so `integration-tests-shard-1`
  to `integration-tests-shard-16` show 1, 5, 10 and 16, without 15.
- **A sequence stays level if three of its longest names would fit side by
  side across the chart,** even if all would fit at an angle, since level
  names are easier to read. Otherwise it slants as other names do, and leaves
  names out only if they don't all fit even at 45°. Those that show are then
  usually at 20°.
- **A level name that would be cut off at the chart's edge moves in,** and its
  tick mark stays under its column.
- **A slanted name is at most 30% of the chart's width long,** as a bar
  chart's names are, and names take at most half the height when one is set,
  so the plots stay the larger part. Longer names are shortened, and the
  chart still warns if that makes two the same. With no set height, the chart
  grows to hold them.
- **Names are still level and shortened to their columns** where that leaves
  them more room, as under a few wide columns or in a short chart.

Dates and numbers under columns are still thinned to fit, and bar charts
don't change.
