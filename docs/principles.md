# Principles

Read before writing an RFC or a pull request that changes what `render` does.
They're rules of thumb for what to build, not a description of what `render`
does today. A proposal can depart from one if it says why.

## Be liberal with well-formed data, and fail on malformed data

Accept the different ways tools write the same value, when the meaning is
clear. When data the chart needs is malformed, fail: don't guess what it
meant, repair it or leave it out. Cleaning data isn't `render`'s job: that's
for the user to do first, in a tool such as Nushell or jq.

- **Well-formed:** `1.5s`, `1sec 500ms` and `PT1.5S` are all the same
  duration. In a column of numbers, an empty cell, `null` and `NA` are all
  missing values, which are gaps, not errors.
- **Malformed:** JSON that's cut off, a CSV row with more fields than the
  header, `2026-13-45` in a column of dates, or a span that ends before it
  starts.
- **It depends on the column.** `1.2.3` is fine in a column of versions, which
  is text. It's malformed only where the rest of the column, or a flag, calls
  for another type.

## Cite prior art for charting decisions

Whenever you can, say what other tools do, with links, and whether we do the
same. That goes for how a chart looks, how its columns are picked and what its
options are called. Going our own way is fine, but say why.

Try Kusto and Grafana first, or whichever of these fit the question best:

| Reference | Good for |
|---|---|
| [Kusto's `render`](https://learn.microsoft.com/en-us/kusto/query/render-operator) | Which charts and options to have, what they're called, and how columns are picked |
| [Grafana's visualizations](https://grafana.com/docs/grafana/latest/visualizations/panels-visualizations/visualizations/) | Time series, state timelines, legends, units and thresholds |
| [Vega-Lite](https://vega.github.io/vega-lite/docs/) | Defaults for scales, axes, stacking and missing values |
| [Observable Plot](https://github.com/observablehq/plot) | Picking a chart from the data, and axes and ticks |
| [ggplot2](https://ggplot2.tidyverse.org/reference/) | Scales, grouping, and the names of parts of a chart |
| [Datawrapper](https://www.datawrapper.de/blog/category/datavis-dos-and-donts) | Advice on charts that read well |
| [Perfetto](https://perfetto.dev/docs/) and [speedscope](https://github.com/jlfwong/speedscope) | Flame charts, traces and timelines |
| [YouPlot](https://github.com/red-data-tools/YouPlot) | Charts from the command line |
| [DuckDB](https://duckdb.org/docs/stable/data/csv/auto_detection) and [pandas](https://pandas.pydata.org/docs/reference/api/pandas.read_csv.html) | Reading types and missing values from text |
| [Prometheus](https://prometheus.io/docs/practices/naming/) | Units in names |
| [Nushell](https://www.nushell.sh/book/style_guide.html) | Names of commands and flags |

Our own [prior art report](./research/2026-12-13-charts-in-nushell/reports/prior-art.md)
covers several of these, as of December 2026.
