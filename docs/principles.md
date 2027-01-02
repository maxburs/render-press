# Principles

Read before writing an RFC or a pull request that changes what `render` does.
This is a tree: the outcomes we want for whoever runs `render`, the design
principles that lead to them, and under each, decisions we've made that show
how it applies.

- For something new, start from the outcomes and work down.
- The outcomes are in order: when two conflict, the earlier one wins. For
  example, a bar chart of raw events fails, since counting them would save the
  user a step but draw numbers that aren't in their data. A guess with a
  warning isn't a conflict, because the user is told.
- If a principle would lead to a worse outcome, go with the outcome and say
  why.
- The decisions are examples, not rules. An accepted RFC stands until a change
  to it is decided too, even if a principle here seems to say otherwise.

This replaces the principles in the frozen [vision](./vision.md#principles).

## A chart they can trust

Never hide bad data without telling the user, and never show a chart that
misleads.

### Surface anything odd

When something looks wrong with the data, or some of it can't be drawn, draw
the rest with a warning. Fail only when there's nothing useful left to draw,
or when what's left would mislead even with a warning.

- A CSV row with too many or too few fields is still drawn, with a warning.
- When most of a column is dates, one `2026-13-45` may keep the column out of
  the chart, but never without a warning.
- A log axis leaves out values at or below zero, with a warning that
  [counts them](./rfc/2026-12-20-chart-options/README.md#log-scales).
- A pie with a negative value
  [fails](./rfc/2026-12-21-bar-and-pie-charts/README.md#stacking): without
  it, every other slice's share would be wrong.
- When new data gives a chart a second panel, `--y-title`
  [warns](./rfc/2026-12-20-chart-options/README.md#titles-and-the-legend)
  rather than breaking a script that worked yesterday.
- Columns the chart doesn't need, and points outside a range the user asked
  for, aren't odd, so they're
  [listed only with `--verbose`](./rfc/2026-12-20-chart-options/README.md#y-ranges).

### Draw the table as it is

Choosing how to read a value is our job. Changing the data isn't: cleaning it,
summarizing raw events and filling in missing rows are for the user to do
first, in a tool such as Nushell or jq.

- A bar chart of raw events, such as one row for each CI run,
  [fails](./rfc/2026-12-21-bar-and-pie-charts/README.md#picking-columns)
  rather than counting them.
- A missing row in a stacked area chart is
  [a gap with a warning](./rfc/2026-12-22-area-and-scatter-charts/README.md#stacking),
  not a zero, since `render` can't tell what it would have been.

### Take a value's meaning from the data, not the computer

The computer's settings may change how a value is shown, such as in which time
zone, but not what it means. Today's date should change neither, so the same
table draws the same chart tomorrow. If the data doesn't say enough, show only
what it does say.

Make an exception only when a value can't be drawn without something from the
computer and one reading is clearly the likeliest. Then warn, saying what was
assumed. Never assume today's date: if a value can't be drawn without a date,
leave it out.

- `10:30` is a time of day, not 10:30 today, so its axis
  [shows no date](./rfc/2026-12-21-data-types/README.md#outcome).
- A job with no end time is drawn open-ended to the end of the data, not to
  now.
- `2026-03-02T10:30:00Z` is
  [shown in the computer's time zone](./rfc/2026-12-18-local-time-zones/README.md#proposal).
  That changes its label, not when it happened.
- An exception: if only some of a column's dated times have an offset, the
  others are read as local time, so that they can share an axis. A warning
  names the zone.

## A useful chart from one short command

The user shouldn't have to spell out columns, units or options. Many charts
are looked at once, so if the first one is right, they're done.

### Choose for the user

Pick columns, units and defaults from the data's types and names. Flags are
for changing a choice, not for getting a chart at all.

- A scatter chart's x is
  [a measure before a time](./rfc/2026-12-22-area-and-scatter-charts/README.md#picking-columns-for-scatters),
  so comparing two measures doesn't need `--x` every time.
- `took_ms` is
  [milliseconds, from its name](./rfc/2026-12-21-data-types/README.md#units-from-names).

### Read values however tools write them

- `1.5s`, `1sec 500ms` and `PT1.5S` are
  [the same duration](./rfc/2026-12-21-data-types/README.md#durations).
- `NA` and `unavailable` are
  [gaps in a column of numbers](./rfc/2026-12-21-data-types/README.md#other-text),
  with a warning, but are kept as written in a column of text.

### When a value or unit has several likely meanings, pick the likeliest and say so

If the guess is right, the user is done, and if it's wrong, the warning says
how to correct it. Don't warn when only one meaning is likely, or the warnings
that matter get lost.

- `5m` could be minutes or meters. It's
  [read as minutes, with a warning](./rfc/2026-12-21-data-types/README.md#values-with-more-than-one-likely-meaning).
- `temp_min` could be in minutes or a minimum. It's
  [read as minutes, with a warning](./rfc/2026-12-21-data-types/README.md#units-from-names).
  `took_ms` has one likely meaning, so it gets none.

## A quick fix when we're wrong

Some choices will be wrong. The user should be able to see what was chosen,
and correct it in one step.

### Show what was chosen

- `--explain` gives
  [what was chosen, why each column was picked, and every warning](./rfc/2026-12-30-explain-and-describe/README.md#--explain),
  with or without writing a file.
- A column read as a duration
  [shows its unit](./rfc/2026-12-21-data-types/README.md#units-and-axis-titles)
  in the chart, as in `took (s)`.

### Say exactly what to change

When something goes wrong, say what happened and, if there is one, give the
flag or the command that fixes it.

- Every column a chart picks
  [has a flag](./rfc/2026-12-13-first-release/README.md#4-commands) that
  overrides it.
- The error for a bar chart of raw events
  [prints the Nushell and jq lines](./rfc/2026-12-21-bar-and-pie-charts/README.md#picking-columns)
  that count them.

## How we decide

### Look at real data

Before adding a rule, find real datasets that need it, starting with
[our own research](./research/). If there are none, leave the rule out. Prefer
one general rule to several special ones, and the simpler code when the benefit
is unclear.

- A column named `unit` gives its rows' units only if it
  [holds units of measurement we know](./rfc/2026-12-28-quantities/README.md#pull-request-3-units-from-a-unit-column),
  because in real data it can hold other things, such as the names of systemd's
  services.

### Cite prior art

A chart that works like the ones people already know is easier to read and to
ask for. So for charting decisions, say what other tools do, with links, and
whether we do the same: how a chart looks, how its columns are picked and what
its options are called. Going our own way is fine, but say why.

- `barchart`, `piechart` and the values of `--kind` are
  [named as in Kusto](./rfc/2026-12-21-bar-and-pie-charts/README.md#outcome).
  Other flags have
  [names of our own](./rfc/2026-12-20-chart-options/README.md#alternatives),
  such as `--y-min` rather than `ymin`, to match Nushell's.
- The area chart RFC
  [compares its choices](./rfc/2026-12-22-area-and-scatter-charts/README.md#what-other-tools-do)
  with other tools in a table, and says why it differs where it does.

Try Kusto and Grafana first, or whichever of these fit the question best:

| Reference | Good for |
|---|---|
| [Kusto's `render`](https://learn.microsoft.com/en-us/kusto/query/render-operator) | Which charts and options to have, what charts and their kinds are called, and how columns are picked |
| [Grafana's visualizations](https://grafana.com/docs/grafana/latest/visualizations/panels-visualizations/visualizations/) | Time series, state timelines, legends, units and thresholds |
| [Vega-Lite](https://vega.github.io/vega-lite/docs/) | Defaults for scales, axes, stacking and missing values |
| [Observable Plot](https://github.com/observablehq/plot) | Picking a chart from the data, and axes and ticks |
| [ggplot2](https://ggplot2.tidyverse.org/reference/) | Scales, grouping, and the names of parts of a chart |
| [Datawrapper](https://www.datawrapper.de/blog/category/datavis-dos-and-donts) | Advice on charts that read well |
| [Perfetto](https://perfetto.dev/docs/) and [speedscope](https://github.com/jlfwong/speedscope) | Flame charts, traces and timelines |
| [YouPlot](https://github.com/red-data-tools/YouPlot) | Charts from the command line |
| [DuckDB](https://duckdb.org/docs/stable/data/csv/auto_detection) and [pandas](https://pandas.pydata.org/docs/reference/api/pandas.read_csv.html) | Reading types and missing values from text |
| [Prometheus](https://prometheus.io/docs/practices/naming/) | Units in names |
| [Nushell](https://www.nushell.sh/book/style_guide.html) | How flags are named |

Our own research covers several of these, as of December 2026: a
[prior art report](./research/2026-12-13-charts-in-nushell/reports/prior-art.md)
on charts, and [how other tools read types](./research/2026-12-21-reading-types/README.md)
from text and names.
