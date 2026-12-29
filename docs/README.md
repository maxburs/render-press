# Docs

RFCs propose changes and record decisions; research records what we found and
why. Each lives in a dated folder, listed here newest first. How to add one is
in [AGENTS.md](../AGENTS.md#where-things-go).

Seven documents sit alongside them: the [principles](./principles.md), with
positions to check proposals against; the [vision](./vision.md), with the
example commands v0.1 worked towards, now frozen; the [ideas](./ideas.md),
with features we might build; the [bugs](./bugs.md) we know about; the
[backlog](./backlog.md), with what we've decided to build, in order; the
[architecture](./architecture.md), a diagram of how a table becomes a chart;
and the [glossary](./glossary.md), for words that have caused a mix-up.

## RFCs

| RFC | Status | Summary |
|---|---|---|
| [Quantities and units](rfc/2026-12-28-quantities/README.md) | Proposed | Give each measure a quantity, such as a duration or a temperature, that decides in one place which measures share a panel, their ranges, units and zero, and whether they add up, with units held as data and values kept as 64-bit floats; then read temperatures from names such as `temp_c` and `(°C)`, on an axis that takes in zero; then read each series' unit from a column named like Home Assistant's `unit_of_measurement` or MIMIC's `valueuom`, checking that a column named `unit` holds units, and units in brackets such as `(hPa)`, never sharing a panel between units that don't convert. |
| [Picking columns in one place](rfc/2026-12-22-picking-columns/README.md) | Accepted | Move the three charts' column picking into one module, where a chart lists what it wants for each role in order of preference and sees a column's kind but never the format it was written in, with no change to what's drawn, so new types and new charts can be built apart. |
| [Area, stacked area and scatter charts](rfc/2026-12-22-area-and-scatter-charts/README.md) | Accepted | Add `render areachart` and `scatterchart`, as in Kusto; `--kind` stacks areas, lining series up by x, with missing rows and empty values as gaps; irregular times and repeated rows must be binned first; scatters pick a measure for x and one column for series, and draw rows unsorted as translucent dots; the skill stops turning scatters away. |
| [Reading durations, sizes and other types from data](rfc/2026-12-21-data-types/README.md) | Accepted | Read durations, sizes, percents and thousands separators from text, and words for missing values as gaps with a warning; read values with several likely meanings, such as `5m`, as the likeliest, with a warning; numbers named with a unit become durations or sizes in every chart, and Unix times by name; timelines and flame charts take offsets, and datetime axes tick below a second; `--type` corrects how a column is read; one table of type tests across every input, with round trips of random values; less common formats last, each only with a real example. |
| [Bar, column and pie charts](rfc/2026-12-21-bar-and-pie-charts/README.md) | Accepted | Add `render barchart`, `columnchart` and `piechart`, as in Kusto, drawing summarized tables and failing on events with the line that counts them; categories in the table's order, the first kept past the caps; `--kind default\|unstacked\|stacked\|stacked100`; pie slices under 3% put together; a filled polygon in the scene. |
| [Titles, y ranges, log scales and hiding the legend](rfc/2026-12-20-chart-options/README.md) | Accepted | Add `--title`, `--x-title` and `--legend` to every chart, and `--y-title`, `--y-min`, `--y-max`, `--y-log` and `--x-log` to line charts, stored in the plan; ranges are set for each kind of panel, by bare numbers or values with units. |
| [Drawing charts as a scene of shapes](rfc/2026-12-20-scene/README.md) | Accepted | Charts record a scene of shapes that our own code writes as SVG, replacing plotters, with resvg still making the PNG; inline PNGs compressed fast; each chart laid out before it's painted, so no text is cut off. |
| [Organizing the source by chart](rfc/2026-12-19-source-layout/README.md) | Accepted | Give each chart a folder with its flags, planning and drawing behind one trait and one list of charts; keep shared planning and drawing by stage, run type detection once, and move generic code to `kit/`. |
| [Asking the terminal for its colors](rfc/2026-12-19-terminal-queries/README.md) | Accepted | Before drawing inline, ask the terminal for its colors and whether it shows kitty images; draw in its colors, guard keys typed meanwhile, and say how to turn on images in VS Code. |
| [Local time zones](rfc/2026-12-18-local-time-zones/README.md) | Accepted | Draw times that have an offset in the local time zone, from `TZ` or the system, instead of UTC, moving from chrono to jiff; ticks, date labels and daily grids follow local time across daylight saving changes. |
| [render-press v0.1](rfc/2026-12-13-first-release/README.md) | Accepted | Build v0.1 as one Rust program, `render`, that picks columns and draws line charts, timelines and flame charts with plotters, with a small Nushell module; publish to registries after v0.1. |
| [Render architecture](rfc/2026-12-13-render-architecture/README.md) | Superseded by render-press v0.1 | Describe charts in Vega-Lite and draw them inline with the kitty protocol, starting as a Nushell module; line charts, then timelines and flame charts. |

## Research

| Research | Summary |
|---|---|
| [Where real data puts its units](research/2026-12-28-units-in-data/README.md) | 50 agents, each on one slice of the world's data, on where tables put units and what unit columns are called, with a synthesis. Units are in column names more often than in a column of their own; only a third of 130 real unit columns are named exactly `unit`, `units`, `unit_of_measurement` or `uom`, but 94% have `unit` or `uom` in the name; text that looks like units, such as `M`/`F` and `S`/`M`/`L`, is common in other columns. Recommends a wider name rule with a check that the values are units. |
| [More colors from the terminal's palette](research/2026-12-27-more-colors-from-the-palette/README.md) | How to get up to ten series colors from a terminal's six hues: prior art and libraries, and seven approaches and today's switch to Tableau 10 measured on 1,327 themes. Recommends our own small function, which adds hues matching the theme's lightness and chroma, and searches wider once those would be hard to tell apart. Also whether one state's color can be split into shades: two work, and whether three do depends on the color. |
| [How other tools read types](research/2026-12-21-reading-types/README.md) | How pandas, polars, DuckDB, ClickHouse, Vega, agate and qsv infer types from text; units in names in Prometheus, OpenTelemetry and other conventions; duration and size parsers, from jiff to Go's; and how they're tested. Includes Nushell 0.117 reading its own negative durations wrongly. |
| [What render draws with](research/2026-12-19-renderers/README.md) | Renderers compared for static images, live charts, interaction, dashboards and crisp text, with a bakeoff of five spikes and a review by three models. Recommends a scene of shapes with our own SVG writer in place of plotters, keeping resvg; a layout step before painting; and a browser page later for interaction. |
| [Libraries for kit/](research/2026-12-19-kit-libraries/README.md) | Whether crates could replace the generic code in `src/kit/`: terminal images and queries, color math, the SVG canvas, table reading and time zones. None is worth adding; the unused font setup and unkerned text measuring turned up on the way. |
| [Organizing agent sessions](research/2026-12-19-agent-sessions/README.md) | How render-press's long agent session went: why it compacted so often, what was lost, which subagents worked, where the user fell behind, what the tools and other developers offer, and a recommendation with an experiment. |
| [Querying the terminal](research/2026-12-18-terminal-queries/README.md) | Asking iTerm2 and xterm.js for their colors and kitty support: reply times, keys typed during a query and how to keep them, `poll()` on macOS, and how readable each terminal's palette is for lines. |
| [Building and publishing v0.1](research/2026-12-13-building-and-publishing/README.md) | Vega-Lite in Node timed against vl-convert, publishing to each registry from Rust or Node, how other tools ship Nushell setup, plotters' maintenance, and reviews of the module layout. |
| [Line chart prototype](research/2026-12-13-linechart-prototype/README.md) | A throwaway `render linechart` tried on the fixtures: column choice, chart values with a display hook, the agent path from bash, rendering and speed. |
| [Charts in Nushell](research/2026-12-13-charts-in-nushell/README.md) | Terminal image protocols tested in iTerm2 and VS Code, Kusto's `render` and other prior art, Nushell integration, and a comparison of five charting libraries. |
