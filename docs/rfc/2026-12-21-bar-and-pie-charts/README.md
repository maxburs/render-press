# RFC: Bar, column and pie charts

**Status:** proposed

`render` draws lines over time, spans in lanes and nested spans, but not the
chart people ask for most after a trend: amounts by category, such as CI runs
by result, files by type, or how often each bridge opened. Kusto's
[render](https://learn.microsoft.com/en-us/kusto/query/render-operator) draws
these as a `barchart`, with horizontal bars, a `columnchart`, with vertical
ones, and a `piechart`. It takes a table that's already summarized, one row per
category, and its `kind` property sets whether bars stand side by side, stack,
or stack to 100%.

Accepting this RFC means:

1. **Three charts, named as in Kusto:** `render barchart`, `render
   columnchart` and `render piechart`. Bar and column charts are one chart
   drawn in two directions.
2. **`render` counts rows itself** when a table isn't summarized: `open
   ci-runs.json | render barchart` counts runs by pipeline and result. A table
   with one row for each category and series draws its numbers, as in Kusto.
3. **Text categories are sorted largest first,** showing the 10 largest and
   a bar for the rest; in bar and column charts, dates and numbers keep
   their order. A pie has at most 7 slices, and only of something that adds
   up.
4. **`--stack none|total|percent`** sets whether bars stand side by side,
   stack, or stack to 100%. Area charts will take the same flag.
5. **The skill and `--help` stop turning bar and pie charts away.**
6. **A filled shape in the scene,** for pie slices, which area charts will
   also use.

The charts `render` draws now stay the same. The work starts once the flags
from the [options RFC](../2026-12-20-chart-options/README.md) have landed,
since these charts take them.

## Why

- **Agents are told to look elsewhere.** The skill says not to use `render`
  for bar or pie charts, so an agent asked for runs by result writes a
  plotting script, or says it can't.
- **Kusto users and agents know these charts.** `barchart`, `columnchart`,
  `piechart` and stacking are what they reach for after `timechart`.
- **Counting is harder in a shell than in Kusto.** Kusto's `summarize count()
  by State` is one line before `render`. In bash it's a `jq` `group_by` or
  `sort | uniq -c` plus reformatting, and agents get it wrong. In Nushell
  it's shorter, but still a step that `render` can take.
- **Most of the pieces exist:** column picking, state colors, the legend,
  the layout step that keeps text from being cut off, `--explain`, and the
  flags from the options RFC.

## Proposal

### The charts

| Command | Kusto | Draws | Best for |
|---|---|---|---|
| `render barchart` | `barchart` | Horizontal bars, with the categories down the left | Text categories, whose names need room |
| `render columnchart` | `columnchart` | Vertical columns, with the categories along the bottom | Dates, and short names |
| `render piechart` | `piechart` | Slices of a whole, one for each category | A few categories that add up to something |

Each is a subcommand of `render`, a command in the Nushell module, and a kind
of plan for `render draw`.

x is always the category and y the value, even on a bar chart, where x runs
down the left. So `--x`, `--y`, `--x-title` and `--y-title` mean the same on
bar and column charts. Kusto's docs disagree on this: its bar chart page
calls the categories the y axis, but its render operator page calls the
first column x, and its bar chart example names the categories with
`xtitle`.

### Picking columns

Categories are the values of the x column. Series split each category's bar
into one bar for each value of the `--by` columns, as series split a line
chart into lines. Bar and column charts pick columns in the same way, and
`--help` would say:

```text
How it picks columns, unless flags name them:
  --x   the first datetime binned by day, or on a regular grid as times
        summarized by hour are; else the first text or bool column with
        more than one value, taking those named like IDs (id, *_id) last
        if no two rows share a value
  Series could be text and bool columns whose values repeat, and columns
  named like a state, such as status, numbers included, with more than one
  value. The table is summarized if x and those columns tell every row
  apart and a measure is left, unless x repeats and there are times that
  aren't binned or an ID no two rows share. If it's summarized:
  --by  those columns, each kept if it splits rows with the same x
  --y   every number, duration and file size left, except columns named
        like IDs or states
  If not, its rows are events, and it counts them (y=count), or adds up a
  column named count or count_:
  --by  the first column that could be a series named like a state
```

In more detail:

- **x is Kusto's first column, with exceptions.** It skips columns with a
  single value, and numbers, which JSON often puts first (`run_id`). A
  number is a category only when `--x` names it: status codes and version
  numbers look like measures, a mistake Kusto makes too
  ([Kusto-Query-Language#55](https://github.com/microsoft/Kusto-Query-Language/issues/55)).
- **Only binned times are picked:** whole days, at midnight local time or
  UTC, or times that the line chart's test finds regular, on a grid whose
  step is whole minutes. A table summarized by day or hour passes, giving
  one bar for each day or hour. A log of events, such as when each CI run
  started, doesn't: its times need binning first, or `--x`. Binned times
  come before text, so `pipeline, day, runs` draws runs by day.
- **A text column named like an ID comes last when no two rows share a
  value,** as `request_id` in a log: it's then each row's key, not a
  category. One whose values repeat, such as `entity_id` in Home
  Assistant's history, is a fine category.
- **Summarized or not.** The columns that could be series are tried in the
  table's order, each kept if it splits rows that share an x, as in line
  charts. If x and those kept tell every row apart, and a measure is left,
  the table is summarized and the bars are its measures, as in Kusto. A
  column whose values never repeat, such as a file name or a message, can't
  be a series, so it can't make events look summarized. Columns named like
  states are the exception, since their values come from a short list: in
  a small summary, each status code may show only once.
- **Times that aren't binned, or an ID no two rows share, mean events,**
  when x repeats: a summary has neither. IDs can be text or numbers, such
  as `run_id`. So 7 CI runs are counted, even though their pipeline,
  branch, result and trigger happen to tell every row apart. A column with
  one value, such as when a report was made, says nothing either way. `ls`
  has times, its `modified`, but its x, `name`, doesn't repeat, so its
  sizes are drawn.
- **Events are counted.** The bars are named `count`. As timelines do when
  coloring spans, it splits them by a column named like a state, so CI runs
  come out by result. A number column
  named `count`, or `count_` as Kusto's `count()` names it, is added up
  instead, since it holds counts already. So a table of counts by region and
  status code comes out right even when the code's column isn't named like a
  state.
- **Columns named like states aren't measures,** even when they're numbers,
  such as HTTP status codes.
- **`--y` with repeated rows adds them up:** `ls | render barchart --x type
  --y size` draws the total size of each type. `--y count`, when no column is
  named `count`, counts the rows, split as events are, so a table that looks
  summarized can still be counted. The summary line says `y=count` either
  way, so running the command again with what it says draws the same chart.
  To count rows of a table with a `count` column, drop or rename it.
- **What adds up:** counts, durations, file sizes and numbers, except those
  named like rates, ratios, averages, percentiles, minimums or maximums,
  such as `success_rate`, `avg_ms`, `p95_ms` or `max_mem`. Fractions and
  negative numbers add up, such as a cost or a profit. `--y` naming one
  that doesn't add up, over repeated rows, still adds it up, as asked, with
  a warning.
- **Measures that differ get their own panels,** as in line charts: those of
  another kind, such as a duration beside a count, or ranges 10 times apart.
  When stacked, measures of the same kind share a panel however far apart
  they are, so a stack can hold them. A column chart's panels share its x
  axis, one above another; a bar chart's sit side by side and share the
  rows' labels.
- **An empty category or series is a value of its own,** `(none)`, as in
  timelines. An empty measure draws no bar, and counts for nothing in
  totals.

**Flags.** `--x` fixes x, and can name a number or any datetime; the steps
go on from there. `--by` fixes the series, numbers included, and the same
tests then decide, with those columns, whether the table is summarized; if
it isn't, its rows are counted, or added up, split by them. `--y` fixes the
measures.

**A pie** picks columns as a bar chart does, and then:

- **It draws one measure,** the first y, or the count, and that measure must
  add up: a pie of `success_rate` or `avg_ms` fails, suggesting a bar chart.
  `--y` with more than one column fails.
- **Its slices are x's values,** added up across the series: a pie is one
  stacked bar bent into a circle. The summary line says so: `y=runs, added
  up across branch`. Pies don't take `--by` or `--stack`.
- **When x is a datetime, the first series takes its place,** or, without
  one, the first text or bool column that could be x. The pie adds up
  across days, since days are a sequence rather than parts of a whole:
  `pipeline, day, runs` gives runs by pipeline. Without such a column, it
  fails, suggesting a column chart. `--x` naming a datetime keeps it as the
  slices.

On the fixtures in `tests/fixtures`:

| Table | x | by | y |
|---|---|---|---|
| CI runs, `ci-runs.json`: 1,363 runs | `pipeline` | `result` | count |
| A pipeline run's steps, `run-steps.json` | `type` | `result` | count |
| CI success rates by day, `ci-daily.json` | `day` | `pipeline` | `success_rate` |
| Home Assistant states, `ha-states.json` | `entity_id` | `state` | count |
| Seattle bridge openings, `drawbridges.csv` | `entityname`, since `entitytype` is always `Bridge` and opening times aren't binned | | count |
| Daily users, `daily-users.csv` | `date` | `platform` | `release`, `active_users`, in two panels |
| `ls` | `name` | | `size` |
| `ls \| select type size` | `type` | | count |

And on tables that look alike:

| Table | x | by | y | Why |
|---|---|---|---|---|
| An HTTP log: `timestamp, method, path, status, latency_ms` | `method` | `status` | count | Times to the second aren't binned, and a status is a state, not a measure |
| API events: `id` (a UUID), `path`, `status`, `bytes`, 8 of them | `path` | `status` | count | An ID that no two rows share means events |
| The first 7 rows of `ci-runs.json` | `pipeline` | `result` | count | `run_id` and the times mean events, though the text columns tell every row apart |
| Counts: `region, status_code, count` | `region` | `status_code` | `count` | Region and status code tell every row apart |
| Counts: `region, code, count` | `region` | | `count`, added up | `code` isn't named like a state, so rows repeat |
| Requests: `region, service, requests`, 5 regions by 12 services | `region` | `service` | `requests` | Region and service tell every row apart; 9 services and the rest |
| Runs: `pipeline, day, runs` | `day` | `pipeline` | `runs` | Days are binned, so they come before text |
| Sessions: `user_id, sessions` | `user_id` | | `sessions` | An ID comes last, but nothing else is a category |

The daily users chart picks `release`, a version number, as the line chart
does; `--y active_users` fixes it. The summary line says what was picked and
whether rows were counted: `barchart: x=pipeline, y=count, by=result, 1,363
rows counted`.

### Order, caps and the rest

- **Text and bool categories are sorted largest first:** top to bottom,
  left to right, or clockwise from 12 o'clock. A category's size is the
  sum, ignoring sign, of the first measure across its series, or, for a
  measure that doesn't add up, its largest value ignoring sign. So a large
  loss isn't hidden in the rest, and series of +100 and -100 don't make a
  category look empty. Ties are in natural order, so `switch_2` comes
  before `switch_10`, and a table always draws the same.
- **Categories are drawn by their value,** from the largest to the smallest,
  so negative ones come after the positive ones, and the rest comes last.
  A category's value is the sum of the first measure across its series,
  signs counted, or, for a measure that doesn't add up, the value its size
  came from.
- **Dates and numbers are sorted ascending** in bar and column charts. A
  pie sorts them largest first, as it does text.
- **Series are sorted in the same way,** by their size over the whole table.
  That sets the order of the legend, of bars side by side, and of stacks.
  Sorting comes before stacks are stretched to 100%.
- **Bar and column charts show the 10 largest text categories,** and a
  category for the rest, last, labeled `(38 others)`. This matches the
  10-line cap, the bar charts in [ideas](../../ideas.md), and Splunk, which
  shows 10 series and puts the rest in `OTHER`.
- **A pie has at most 7 slices:** the 6 largest and `(k others)`. Chart
  recommenders cap pies at 5 to 7 slices
  ([prior art](../../research/2026-12-13-charts-in-nushell/reports/prior-art.md)).
  Its measure always adds up, so its rest always does too, dates and numbers
  included.
- **A rest of one is drawn as itself,** wherever the rest is lumped:
  categories, series and slices. So 11 categories are all drawn, since a
  bar for one other would hide nothing.
- **The rest of a bar or column chart is drawn only for measures that add
  up,** such as counts, not rates or averages. Where a measure doesn't, its
  bar in the rest is left out, with a warning, as line charts leave out
  lines.
- **Dates and numbers aren't lumped together in bar and column charts.** A
  bar chart draws at most 24 rows, as timelines do. A column chart draws at
  most 100 categories, and only as many as fit with each bar in them at
  least 2 pixels wide. Past that, it keeps the last ones, the latest dates
  or largest numbers, and warns, suggesting binning by a longer step first.
- **At most 10 bars stand side by side or stack in each category,** counting
  each measure in each series. So with two measures, 5 series fit. Past
  that, each measure keeps its largest series and one bar for the rest,
  under the rule above, filling its share of the 10. Each measure's rest
  adds up only that measure. Past 10 measures, the 10 largest are kept if
  they all add up, otherwise the first 10, as in line charts, and a warning
  names the rest.

### Stacking

| `--stack` | Kusto `kind` | Draws |
|---|---|---|
| `none`, the default | `default`, `unstacked` | Each series' bar side by side in its category |
| `total` | `stacked` | One bar for each category, its series stacked, as long as their total |
| `percent` | `stacked100` | Stacks stretched to the same length, with the value axis in percent |

A stack holds every bar in its category and panel, series and measures alike,
so a wide table with a column of counts for each result, such as `succeeded`,
`failed` and `canceled`, stacks them. Bars stack from the axis outwards in
the legend's order, largest first. Side by side stays the default, as in
Kusto, so `render` doesn't guess what's being compared. `--stack none` is
the same as leaving the flag out.

- **Negative values** stand on the other side of zero. In a `total` stack,
  positives stack one way from zero and negatives the other, so each side is
  as long as its sum.
- **Values below zero can't be shares.** A `percent` stack leaves them out,
  with a warning. A pie with any fails, suggesting a bar chart, since leaving
  them out would change the whole that every slice is a share of. Zero draws
  nothing, with no warning.
- **Stacking measures that don't add up,** such as success rates, gives a
  warning, as adding them up does.
- **`--y-min` and `--y-max` with `--stack percent` fail,** since its axis is
  always 0 to 100%.

The area chart RFC will use the same flag and values, with `none` meaning
areas that overlap.

### Drawing

- **Bar charts** put category labels on the left, in at most 30% of the
  width, shortened in the middle with "…" as lane labels are. The value axis
  runs along the bottom, from zero. A category with one bar is 16 to 28
  pixels high, as timeline rows are. Side by side, each bar is at least 6
  pixels high, and the category grows to hold them, so the chart grows. A
  bar side by side shows its value at its end, and a `total` stack its
  total; the value axis leaves room past the longest bar for its value.
  When a value still doesn't fit, it's left out.
- **Column charts** put text labels under the columns, shortened to each
  column's width. When a column is too narrow for one letter and "…", the
  labels are left out, and a warning suggests `render barchart`; the scene
  has no turned text to fit them. Dates on a grid go on a time axis,
  labeled as a line chart's x axis is, with each column as wide as the
  grid's step less a gap, so a missing day shows as a gap. Other dates, and
  numbers, sit in even slots, in order, their labels thinned to fit as axis
  ticks are. The value axis runs up the left, from zero, as a line chart's y
  axis does.
- **Pie charts** draw a circle as tall as the plot, with a key on its right:
  each slice's swatch, name, value and share, such as `failed  91  6.7%`.
  When the key would leave the pie less than 120 pixels across, it goes
  above the pie instead, values and shares included. `--legend top` puts it
  there anyway, and `--legend none` leaves it out.
- **Bars and ranges.** A bar runs from zero, or from the end of the axis
  nearest zero when the range leaves zero out. It's cut at the plot's edge,
  as lines are, and a bar wholly outside the range is left out, as info
  under `--verbose`, as points are.
- **Colors.** With one measure and no series, every bar is the first color,
  unless the categories are states, such as `result`: then each bar takes its
  state's color, as timeline spans do. Series and measures take colors as
  lines do, and states keep their meanings: succeeded is green and failed
  red. Line charts tell measures that share a panel apart by dashes, which
  bars don't have, so there each measure of each series takes a color of its
  own, named such as `ios · active_users`; the 10 colors cover the 10 bars.
  Slices take one color each. The rest of slices or of series is gray, and
  so is the rest category's bar in a chart without series; with series, its
  bars take their series' colors.
- **The legend** of a bar or column chart shows only with more than one
  series or measure, as in line charts. Its title is the series columns'
  names, joined with " · " as in line charts.
- **Axis titles stay level.** A column
  chart names its x axis under it and its value axis in the panel's title,
  as a line chart does. A bar chart names its value axis under it, and its
  categories above their labels.

### Edge cases

- **An empty table, or one with nothing that can be x,** fails, naming the
  columns and suggesting `--x`.
- **A table whose columns each have one value** takes its first text column
  as x anyway, and draws one bar. So does a table of one row.
- **Lists and records** in cells are never picked. `--x`, `--y` or `--by`
  naming such a column fails.
- **Rows with an empty date or number for x** can't be placed on an axis, so
  they're left out, with a warning that counts them, as a line chart leaves
  out rows without an x.
- **A category named `(none)`, or like `(3 others)`,** is drawn as it's
  named. `--explain` says which bar is the rest.
- **A category whose `percent` stack totals zero** draws its label and no
  bar.
- **A pie with nothing above zero** fails. A pie of one category is a whole
  circle.

### The options

The [options RFC](../2026-12-20-chart-options/README.md) gives every chart
`--title`, `--x-title` and `--legend top|none`. Bar and column charts take
them all, and the y options line charts take, except the log scale. Pies are
the exception: they have no axes, so no `--x-title`, and their legend goes
on the right.

| Flag | Bar and column charts | Pie charts |
|---|---|---|
| `--title` | A title above the chart | The same |
| `--x-title` | Names the categories: above their labels in a bar chart, under the axis in a column chart | Not offered: there's no axis |
| `--legend` | `top` or `none` | `right`, the default, `top` or `none` |
| `--y-title` | Names the value axis: under it in a bar chart, in the panel's title in a column chart | Not offered |
| `--y-min`, `--y-max` | The value axis's range, for each kind of panel | Not offered |
| `--y-log` | Not offered: a log axis has no zero, so a bar's length would mean nothing | Not offered |
| `--x-log` | Not offered: x is categories | Not offered |

They also take `--x` and `--y`; bar and column charts take `--by` and
`--stack`, and pies don't. A pie's `--legend right` is the first use of the
place the options RFC left room for, so the options' legend place gains
`right`. Other charts reject it until they draw a legend there.

### In the code

- **`src/charts/barchart/`** plans and draws bar and column charts, and its
  plan records the direction. **`src/charts/piechart/`** plans and draws
  pies. Picking x, the series and the measures, counting, adding up, sorting
  and lumping the rest are shared, in `src/plan/categories.rs`. The test for
  regular times moves from the line chart to `src/plan/times.rs`, to be
  shared, and `src/plan/names.rs` gains names of counts, rates and averages.
  Whether a measure adds up is a new test, by name: the line chart's
  `adds_up`, which takes durations, file sizes and whole numbers of zero or
  more, answers another question, whether its measures' totals can be
  ranked.
- **The plan holds the bars' values,** already counted, added up, sorted
  and lumped, so drawing needs no table. It also holds the options, as other
  plans do. `--explain` lists the picks and why, whether rows were counted
  or added up, and what went into `(k others)`.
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
  name the new commands.

### `--help` and the skill

- **Each chart's `--help`** says how it picks columns, as above, with its
  caps, stacking and examples:

  ```text
  render barchart ci-runs.json
  render columnchart --stack total ci-runs.json
  render piechart --x result ci-runs.json
  ```

- **The skill's description** drops "bar, pie" from what not to use it for,
  keeping scatter and histogram charts, and adds "counts or totals by
  category, such as runs by result". Its table gains a row for each chart.
- **Its steps.** Step 1 says that `render` counts rows by category itself,
  so events can be passed as they are, and a summary works too; times still
  need counting by hour or day first. Step 3's check that `y` has no
  unrelated numbers, such as codes or a version, covers every chart, and
  adds checking that the summary line says what was meant: `1,363 rows
  counted`, or the measures' names.
- **Its limits** name the charts it draws, and add the caps on categories
  and slices.

### Checking it

- **Tests of the picks,** through `--explain`: both tables above, `--y
  count`, adding up, the rest, and the errors, such as no category column, or
  a pie with two `--y` columns, of a rate, or with values below zero.
- **The no-text-cut-off test** gains bar, column and pie cases with long
  category names, huge values, `(k others)`, 100 date columns and stacks,
  drawn at widths from 240 to 1,600 pixels. For the new charts it also
  checks that no two texts overlap, and that every bar drawn is at least a
  pixel thick.
- **Snapshot tests** of each chart and `--stack` value, drawn from the
  fixtures: runs by pipeline and result, bridge openings, and states by
  entity. A plan saved from Nushell draws the same as one drawn at once.
- **Screenshots** of each chart in dark and light, from
  `tools/term-harness --sharp`, and once in iTerm2, in the pull request.
- **A real task:** an agent charts Home Assistant states by entity with the
  skill, and its session is read for where the skill or `--help` misled it.

### Delivery

Three pull requests, after the options flags land, each commit passing
`tools/check.nu` with a GPT review, and each bringing the module, `--help`,
the skill and the docs up to date for what it adds, and no more:

1. **Bar and column charts, side by side,** with panels: the shared
   category planning and the tests of its picks first, then drawing.
2. **Stacking.**
3. **Pie charts:** the polygon shape, then the pie and its key.

## Room for later

- **Histograms,** `render histogram`, binning one number column. Picking bin
  widths is its own design.
- **Binning dates,** such as `--bin day`, so raw events count by day in a
  column chart without a step before.
- **Keeping the table's order,** as Kusto does, with a flag such as
  `--sort input`, or sorting by name.
- **A flag to raise the caps,** from [ideas](../../ideas.md).
- **A way to turn series off,** such as `--by none`, for line charts too.
- **Turned labels** under narrow columns.
- **Values on columns, shares inside slices, and donuts.**
- **Kusto's `accumulate` and `ysplit=axes`.**

## Alternatives

- **One chart with a direction flag,** such as `render barchart
  --vertical`: one command fewer, but Kusto users and agents know the three
  names, and each `--help` can lead with examples that suit it.
- **Summarized tables only,** as in Kusto: simpler, and it never guesses
  whether rows are events. But `ls | render barchart --x type` would fail,
  and every pipeline would need a `group-by` or `jq` step first.
- **Always adding up the measures,** as a spreadsheet's pivot chart does:
  one rule, with no guessing whether rows are events. But CI runs would come
  out as total seconds by pipeline, not runs, and counting would need its
  own flag.
- **A `--count` switch** in place of `--y count`: plainer, but one more flag,
  and the summary line couldn't be passed back as it is.
- **Series picked as line charts pick them,** from every text column whose
  values repeat, with no test for events: one rule for both charts, but 7
  CI runs, or a log with a URL column, would look summarized.
- **Series only from columns with 2 to 10 values:** a simpler test for
  events, since a message or URL can't be a series. But a summary by 12
  services would be counted, drawing 12 for every region.
- **Datetimes as x only when `--x` names them:** simpler, but a table
  summarized by day, the commonest column chart, would need the flag.
- **Text before dates as x in bar charts,** keeping dates first only in
  column charts: dates suit a column chart's bottom better than a bar
  chart's side, but the two would then pick differently from the same
  table, and a bar chart of runs by pipeline and day would count days
  rather than draw runs.
- **Times on whole minutes as binned:** simpler than a grid, but events
  recorded to the minute, such as the bridge openings, would look binned.
- **The table's order for text categories,** as in Kusto: the user decides
  the order. But counted rows have no order worth keeping, and sorting is
  one `sort-by` away in Nushell but harder in bash.
- **Kusto's `--kind unstacked|stacked|stacked100`:** familiar, but the
  options RFC chose names of our own, and `kind` doesn't say what it does.
- **`--stacked` and `--stacked100` switches:** shorter to type, but, as with
  `--no-legend`, another way to stack, such as centered, would need a third.
- **`--y-log` on bars, as Kusto offers it:** values from 1 to a million
  would all show, but a log axis has no zero, so a bar's length depends on
  where the axis starts, and stacks can't be read at all.
- **Stacking by default when counting:** totals read better for runs by
  result, but whether bars stack would depend on the data.
- **The rest as a warning, not a bar:** a long tail's bar can be the
  longest and squash the others, but leaving it out hides how much is
  left.
- **A histogram when a column chart is given one number column:** no new
  command to learn, but guessing bin widths needs its own design, so it's
  left for later.
- **Arcs in the scene,** a wedge shape the SVG writer draws with arcs:
  exact, but area charts need filled polygons anyway, and a point every
  degree looks the same.

## Costs

- **Three more commands,** in `render`, the module and the skill, each
  with its own `--help`.
- **`render` changes values for the first time,** counting and adding up
  rows rather than only placing them. The summary line and `--explain` must
  say so every time, or a count could be read as a measure.
- **More guessing than other charts:** whether rows are events depends on
  the data. A small table of events with no times or IDs can look
  summarized; `--y count` fixes it. A summary by pipeline and branch that
  keeps each one's last run time is counted; `--y runs --by branch` fixes
  it. Times binned by an uneven step don't look binned; `--x` fixes it. The
  summary line says which way it went.
- **A sixth kind of shape** that every painter must support.
- **Different rules for x:** a line chart takes the first datetime,
  preferring time names; these charts take binned times, then text, in the
  table's order.
- **Caps hide data:** 10 categories and 7 slices are less than some tables
  have, until a flag raises them.
