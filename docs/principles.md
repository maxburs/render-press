# Principles

Read before writing an RFC or a pull request that changes what `render` does.
They're rules of thumb for what to build, not a description of what `render`
does today. A proposal can depart from one if it says why.

The examples under each are decisions already made, to show how it applies.
They aren't rules of their own. If a principle seems to call for changing an
accepted RFC, the RFC stands until that change is decided too.

These replace the principles in the frozen [vision](./vision.md#principles).

## Surface anything odd

When something looks wrong with the data, or some of it can't be drawn, tell
the user. Usually that's a warning: draw the rest, and say what was wrong and
how much was left out, or where to find it. Fail only when there's nothing
useful left to draw, or when what's left would mislead.

- A CSV row with too many or too few fields is still drawn, with a warning.
- One `2026-13-45` in a column of dates may keep the column out of the chart,
  but never without a warning.
- A log axis leaves out values at or below zero, with a warning that
  [counts them](./rfc/2026-12-20-chart-options/README.md#log-scales).
- A pie with a negative value
  [fails](./rfc/2026-12-21-bar-and-pie-charts/README.md#stacking): without
  it, every other slice's share would be wrong.
- An option that doesn't fit the data, such as `--y-title` on a chart with
  several panels, [warns](./rfc/2026-12-20-chart-options/README.md#titles-and-the-legend)
  rather than fails, so that a script doesn't break on tomorrow's data.
- Columns the chart doesn't need, and points outside a range the user asked
  for, aren't odd, so they're
  [listed only with `--verbose`](./rfc/2026-12-20-chart-options/README.md#y-ranges).

## Read data liberally, but don't rework it

Accept the different ways tools write the same value, when the meaning is
clear. Beyond that, draw the table as it is. Cleaning it, summarizing raw
events and filling in missing rows are for the user to do first, in a tool
such as Nushell or jq. A warning or an error can show how.

- `1.5s`, `1sec 500ms` and `PT1.5S` are
  [the same duration](./rfc/2026-12-21-data-types/README.md#durations). `5m`
  alone could be minutes or meters, so it stays text.
- `NA` and `unavailable` are
  [gaps in a column of numbers](./rfc/2026-12-21-data-types/README.md#other-text),
  with a warning, but are kept as written in a column of text.
- A bar chart of raw events, such as one row for each CI run, fails, and the
  error [prints the Nushell and jq lines](./rfc/2026-12-21-bar-and-pie-charts/README.md#picking-columns)
  that count them.
- A missing row in a stacked area chart is
  [a gap with a warning](./rfc/2026-12-22-area-and-scatter-charts/README.md#stacking),
  not a zero, since `render` can't tell what it would have been.

## Work without flags

Ordinary data should draw a useful chart with no flags. Pick columns, units
and defaults from the data's types and names, show what was picked in
`--explain`, and let the user override it. Such rules are sometimes wrong, so
say what they're likely to misread and how to correct it.

- Every column a chart picks
  [has a flag](./rfc/2026-12-13-first-release/README.md#4-commands) that
  overrides it.
- A scatter chart's x is
  [a measure before a time](./rfc/2026-12-22-area-and-scatter-charts/README.md#picking-columns-for-scatters),
  so comparing two measures doesn't need `--x` every time.
- `took_ms` is
  [milliseconds, from its name](./rfc/2026-12-21-data-types/README.md#units-from-names).
  `temp_min` is misread as minutes, which the RFC accepts and says to fix by
  renaming the column.

## Cite prior art for charting decisions

Whenever you can, say what other tools do, with links, and whether we do the
same. That goes for how a chart looks, how its columns are picked and what its
options are called. Going our own way is fine, but say why.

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
