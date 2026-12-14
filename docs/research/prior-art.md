# Prior art for a zero-config `render` in Nushell (table → inline chart)

> [!NOTE]
> Source report for [research.md](../research.md), produced by a research agent on 2026-12-13 and kept unedited. Claims it could not check are marked unverified.

## Summary

- **Kusto `render` is a hint, not a renderer.** It only attaches a "Visualization" annotation to the result's extended properties. Each client (ADX web UI, Kusto.Explorer, Log Analytics) does its own chart drawing and guessing.
- **The documented default rule is positional plus type-based.** The x column is the first column the chart kind accepts, y is every column that "works", and series come from whatever is left. Kusto's own docs tell you to `project-away` "uninteresting" columns when the guess goes wrong. Nothing about the ADX web UI's actual inference is published; I couldn't observe it.
- **There is a closely matching Nushell plugin, and it is very new.** `fdncred/nu_plugin_render` (published 2026-11-14, v0.1.0) already registers a command called `render`. It draws *tables* as kitty/sixel images and has no charts. Max's command name collides with it. A second new plugin, `nu_plugin_charton` (0.9.2, 2026-11-29), draws charts inline but needs explicit `-x`/`-y`. The zero-config table-to-chart niche appears open.
- **Old Nushell charts:** `nu_plugin_chart` (0.44.0, 2022-02-08) did tui-rs bar and line charts and was never ported in the 0.60 engine rewrite. A core maintainer later said its output "didn't match excel or google sheets".
- **Heuristics converge across tools.** Datetime or sorted column → x. Low-cardinality string → series (or bar labels). One numeric → histogram or row index. Series cap ≈ 10–20. ID-like columns are skipped. Observable Plot's `auto`, Microsoft's Flint and Lux are readable as code.
- **Flamegraph and timeline need their own detection.** No recommender I found picks a flamegraph automatically. The only Rust flamegraph generator is `inferno` (CDDL-1.0 licence). `resvg` can probably rasterize its SVG; I haven't run it.
- **Downtime data is a state timeline, not a line chart.** Home Assistant's own frontend already splits numeric entities (line) from non-numeric ones (timeline).

Independent verification: I checked the Kusto, Nushell, crates.io and `fdncred/nu_plugin_render` material myself. For the delegated sections (3, 4, 6) I spot-checked a handful of claims (listed under gaps) and otherwise relay the sub-reports. Those are marked "(sub-report)".

---

## 1. Kusto `render`

### 1.1 Syntax and data model
- Syntax: `T | render <visualization> [with (propertyName = propertyValue [, ...])]`. It must be the last operator and works only on a single tabular stream (https://learn.microsoft.com/en-us/kusto/query/render-operator?view=microsoft-fabric, page updated 2026-05-27).
- **It is a client-side hint.** "The operator doesn't modify data. Instead, it adds a 'Visualization' annotation to the result's extended properties… Different user agents… interpret and support different visualizations" (same page).
- Wire format, from a third-party server emulator and the Azure Monitor SDK README:
  - JSON keys: `Visualization, Title, XColumn, Series, YColumns, AnomalyColumns, XTitle, YTitle, XAxis, YAxis, Legend, YSplit, Accumulate, IsQuerySorted, Kind, Ymin, Ymax, Xmin, Xmax`. Unset values are `null`, and `Ymin`/`Ymax` default to the string `"NaN"`.
  - `saoc90/kql-to-sql:rust/crates/kql-server/src/protocol.rs:95-122`
  - https://github.com/Azure/azure-sdk-for-python/blob/main/sdk/monitor/azure-monitor-query/README.md (the `include_visualization` section; the SDK exposes a `visualization` dict)
  - `IsQuerySorted` is an interesting flag: the server tells the client whether the data is already ordered.
- The three-column data model, quoted from the render page:
  - the **x axis** column (`xcolumn`);
  - **series** columns (`series`), where "the combined values of these columns define a single series";
  - **y** columns (`ycolumns`), where "the series has as many measurements… as there are y-axis columns".
- Tips from the same page:
  - "Sort the data to define the order of the x-axis."
  - "User agents are free to 'guess' the value of properties that are not specified… having 'uninteresting' columns… might translate into them guessing wrong. Try projecting-away such columns."

### 1.2 Visualization types
The doc table (Azure Data Explorer / Fabric monikers) lists:

| Type | Notes from the docs |
|---|---|
| `anomalychart` | timechart plus anomaly points via `series_decompose_anomalies`; extra property `anomalycolumns` |
| `areachart`, `stackedareachart` | `kind` = default / unstacked / stacked / stacked100 |
| `barchart` | horizontal strips; first column may be "text, datetime, or numeric" and the rest numeric |
| `columnchart` | vertical `barchart` |
| `card` | first record shown as scalar values |
| `linechart` | doc says "first column… should be numeric… other numeric columns are the y-axes", but its own examples use `StartTime` (datetime) as x. The docs are imprecise here |
| `piechart` | first column is the colour axis, second is numeric |
| `scatterchart` | first column x (numeric); `kind=map` for lon/lat |
| `table` | default |
| `timechart` | first column x and **must be datetime**; other numeric columns are y |
| `ladderchart` | "last two columns are the x-axis, others y". Kusto.Explorer only |
| `pivotchart`, `timepivot`, `treemap` | Kusto.Explorer only, not the ADX web UI |

- Azure Monitor flavour of `timechart`: "There's one string column whose values are used to 'group' the numeric columns… (further string columns are ignored)". The timechart page (https://learn.microsoft.com/en-us/kusto/query/visualization-timechart?view=azure-data-explorer) says the same.
- **Types that exist in the language but are barely documented.** The open-source parser's list is `table, list, barchart, piechart, ladderchart, timechart, linechart, anomalychart, pivotchart, areachart, stackedareachart, scatterchart, timepivot, columnchart, timeline, 3Dchart, card, treemap, plotly, graph, sankey`. `3Dchart`, `sankey` and `graph` are hidden from IntelliSense with "TODO: unhide once service-side supports this".
  - `microsoft/Kusto-Query-Language:src/Kusto.Language/Parser/KustoFacts.cs:98-118` (last commit to that file 2026-10-22)
  - So `timeline` is a recognised name, but I found no docs page for it.
- ADX dashboards and the web UI add visuals that are not `render` types: Stat, Multi Stat, Funnel, Heatmap, and a "Time series chart" (https://learn.microsoft.com/en-us/azure/data-explorer/dashboard-visuals, updated 2026-08-06). Heatmap's doc says "We recommend specifying each data field, instead of letting the tool infer the data source", with two inference rules: if x is a string, y must be a string; if x is datetime, y must be numeric.

### 1.3 All `with (...)` properties
From `QueryOperatorParameters.cs` (`RenderWithProperties`, around lines 349-366) and `KustoFacts.ChartProperties` (line 122):

| Property | Values |
|---|---|
| `kind` | `default`, `unstacked`, `stacked`, `stacked100`, `map` |
| `title`, `xtitle`, `ytitle` | string |
| `accumulate` | bool (running sum of each measure) |
| `xcolumn` | column |
| `ycolumns`, `series`, `anomalycolumns` | column lists |
| `xaxis`, `yaxis` | `linear` or `log` |
| `legend` | `visible` or `hidden` |
| `ysplit` | `none` (default), `axes` (one y-axis per series), `panels` (one chart per y column, max five) |
| `ymin`, `ymax` | real |
| `xmin`, `xmax` | scalar. **In the parser but missing from the docs table** |

Older syntax (`render x with "title"`, `by col`) is accepted but hidden.

The extension points are limited. Issues #164 ("style" property) and #165 ("heatmap" type) are third-party feature requests, both closed (https://github.com/microsoft/Kusto-Query-Language/issues/164, https://github.com/microsoft/Kusto-Query-Language/issues/165).

### 1.4 Documented default column rules (when none are given)
From the "How to render continuous data" section of the render page:
- **x:** "the user agent picks the first column that works for the visualization". For `timechart` that is "the first `datetime` column". If it is a `dynamic` array (as from `make-series`), the array elements are the x values.
- **y:** "picks all columns that work", i.e. for `timechart` "all columns with a numeric value that you didn't specify otherwise".
- **series:** picked "from the columns that are otherwise unspecified".
- **Position-and-type summary:**

| Visual | Rule |
|---|---|
| timechart | col 1 datetime, other numerics y, one string column groups |
| linechart / areachart / scatter / stackedarea | col 1 numeric x, other numerics y |
| barchart / columnchart | col 1 text/datetime/numeric, rest numeric |
| piechart | col 1 colour, col 2 numeric |
| ladderchart | last two columns are x |

- **Behaviour with several column kinds** (documented):
  - Several numerics become several y series.
  - Extra string columns are ignored (timechart).
  - String + datetime + numeric becomes one line per string value.

### 1.5 `timechart` vs `linechart`
- The timechart page says "The time chart visual is like a line chart except the x-axis is always time". `timechart` therefore requires and prefers datetime x. `linechart` is documented as numeric x but is used with datetime in examples.
- Examples show `timechart` splitting by a group column. `StormEvents | summarize count() by State, bin(StartTime, 1d) | render timechart with (ysplit=panels)` draws one panel per State.

### 1.6 How ADX web UI and Kusto.Explorer choose
- **Documented:**
  - The web UI has an **Add visual** pane with the fields "X column", "Y columns" and "Series columns". Pie uses "Category column" and "Numeric column". Map has "Define location by: Infer / Latitude and longitude / Geo point". These pre-fill from inference and are editable without re-running the query (https://learn.microsoft.com/en-us/azure/data-explorer/add-query-visualization, updated 2026-04-13).
  - Editing a `render`-created visual changes the picture but "doesn't modify the original query".
- **Not documented:** the actual inference code for the web UI and Kusto.Explorer. I found no description of tie-breaking, cardinality limits or series caps. Treat any claim about them as unverified.
- **Best open approximation:** `NeilMacMullen/kusto-loco` (MIT, pushed 2026-11-30) is a third-party client that reimplements `render` using ScottPlot.
  - Axis preference string: `StandardAxisPreferences = "tno|too|nno|ttx|ono|xxx|tn|nn|on|to|xx"` (`libraries/ScottPlotRendering/ScottPlotKustoResultRenderer.cs:14`).
  - Letters: `t` = datetime, `n` = numeric, `o` = string/bool/Guid ("nominal", `ResultChartAccessor.cs:163-164`), `x` = any. Positions are x, y, series.
  - `TryOrdering` (`ResultChartAccessor.cs:227-276`) tries each pattern in order. For each letter it claims the first unclaimed column that matches by index. It lets explicit `xcolumn`, `ycolumns` and `series` properties override.
  - If the first column is numeric or temporal and all others are numeric, every other column is a y series, named by column name (`ResultChartAccessor.cs` `CalculateSeries`, about lines 104-140).
  - Pie uses `"on|ot"`; ladder uses `"tto|nno"`. For bar/column, with only two columns and a nominal one among them, the nominal column becomes the series.
  - **Caveat:** this is a clone, not ADX's code.

### 1.7 Known pain points
- Wrong guesses from extra columns (render docs tip above).
- **Integer group keys are guessed as measures.** `make-series … by statuscode` (an int) produced a wrong timechart. The Kusto team said "This is an UX issue – not a KQL language bug" (https://github.com/microsoft/Kusto-Query-Language/issues/55, closed). That is a direct warning about numeric-looking categorical columns.
- `summarize … by bin()` omits empty buckets, which can shift the chart window. Workbooks docs recommend `make-series … default=0` (https://learn.microsoft.com/en-us/azure/azure-monitor/visualize/workbooks-chart-visualizations, updated 2026-04-02).
- x order comes from the query's sort, not from the client.
- `ysplit=panels` is capped at five.
- The set of working visuals depends on the client (Kusto.Explorer-only types).
- The `linechart` doc contradicts its examples (see 1.2).
- Azure Monitor accepts only a few properties (`kind`, `series`, `title`).

---

## 2. Similar commands in other tools

| Tool | Behaviour | Source |
|---|---|---|
| **Splunk `timechart`** | "time used as the X-axis". An optional split-by field gives one series per value. `limit` defaults to 10 distinct values; the rest are grouped into `OTHER` unless `useother=false`. `limit=0` disables it. | https://help.splunk.com/en/splunk-cloud-platform/spl-search-reference/10.6/search-commands/timechart (search snippet; the page itself returned HTTP 403) |
| **Splunk `chart`** | `chart <agg> over <row-field> by <col-field>`: at most two split dimensions. The column count is "limited to 10 by default". | https://help.splunk.com/en/splunk-enterprise/search/spl-search-reference/9.3/search-commands/chart |
| **Splunk visualizations** | "Column charts get x-axis values from the first column in the table. The next table columns contain y-axis values." Bar charts take y from the first column. `timechart` output has `_time` first. Pure Kusto-style positional rule. | https://help.splunk.com/en/splunk-cloud-platform/create-dashboards-and-reports/dashboard-studio/10.6/visualizations/bar-and-column-charts |
| **Azure Monitor Workbooks** | Time-series charts "must have time and metric information". Multiple numerics become separate series. A categorical column becomes a series per value. Categorical bar/pie from one string plus one numeric. | workbooks link in 1.7 |
| **PowerShell `Out-GridView`** | An interactive sortable table, not a chart. Windows only; `Out-ConsoleGridView` (ConsoleGuiTools) is the cross-platform version. | https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.utility/out-gridview?view=powershell-7.5 |
| **PowerShell chart modules** | `Graphical` (`Show-Graph -Type Bar/Line/Scatter` takes a plain list of data points, no table inference; last push 2023-11-30, no GitHub release). `PSWriteHTML` (`New-HTMLChart`, v1.45.0, 2026-11-03). `ImportExcel` (`New-ExcelChartDefinition -XRange State -YRange Units`, v7.8.10, 2024-10-21) with explicit ranges. | https://github.com/PrateekKumarSingh/Graphical, https://github.com/EvotecIT/PSWriteHTML, https://github.com/dfinke/ImportExcel |
| **DuckDB `bar()`** | A scalar text-bar function: `bar(x, min, max[, width])` returns a band of block characters; width defaults to 80. `bar(5, 0, 20, 10)` → `██▌`. | `duckdb/duckdb-web:docs/2.0/sql/functions/text.md:209-215` |
| **DuckDB UI** | Local notebook UI (`duckdb -ui`, `CALL start_ui()`) built by MotherDuck. Its summary charts come from MotherDuck's Column Explorer, not a chart picker. | https://duckdb.org/docs/2.0/core_extensions/ui.html, https://motherduck.com/blog/introducing-column-explorer/ |
| **DuckDB community ext. `anofox_visualization`** | Renders SVG from SQL. Relevant idea: result columns are tagged with role casts (`::ROLE`), so each `SELECT` becomes a chart, KPI or table. Powered by `sipemu/ggplot-rs` (Rust, 13 stars, pushed 2026-12-12). | https://github.com/DataZooDE/anofox-visualization; `duckdb/duckdb-web:community_extensions/extensions/anofox_visualization.md` |
| **pandas `.plot()`** | `kind='line'` is the default. `x` defaults to the index; `y` defaults to "all numerical columns". | `pandas-dev/pandas:pandas/plotting/_core.py:798-806, 1452-1459` |
| **Polars `.plot`** | A thin Altair shim with no inference. `df.plot.line(x=, y=, color=)` is `alt.Chart(df).mark_line(...).encode(**given)`. Only supplied channels are encoded. Before v1.6 it used hvPlot. | `pola-rs/polars:py-polars/src/polars/dataframe/plotting.py:77-88, 141-153` |
| **R ggplot2 `qplot`** | Defaults to `"point"` if x and y are given, `"histogram"` if only x; with only `y` it is a scatter against `seq_along(y)`. `qplot()` was deprecated in ggplot2 3.4.0. `autoplot` is a per-class generic with no table inference. | `tidyverse/ggplot2:R/quick-plot.R:1-12, 56-70` |

---

## 3. Automatic chart recommendation (sub-report; spot-checked)

I verified: `microsoft/flint-chart` exists (MIT, 4,642 stars, pushed 2026-12-13); the Observable Plot `auto.js` mark-selection code matches the sub-report (`observablehq/plot:src/marks/auto.js:66-80`). The rest is as reported by the sub-agent.

**Readable-as-code recommenders:**
- **Observable Plot `Plot.auto`** (`src/marks/auto.js:66-80`). The mark is chosen as follows:
  - **dot** if size or colour reducers apply.
  - **bar** for count/sum reducers.
  - **line** if x and y are both present, neither is string/boolean, and one is monotonic.
  - **dot** otherwise.
  - **rule** for a single channel.
  - A lone x or y gets a `count` reducer (histogram).
  - Series colouring is switched off if distinct values > n/2.
  - Type tests look at the first non-null value.
- **Microsoft Flint** (used by Data Formulator; `packages/flint-js/src/core/chart-type-recommendation.ts:98-136, 208-327` and `recommendation.ts:828-879, 1096-1109`):
  - Role order: geo → temporal → identifier → measure → ordinal → categorical.
  - Chart scores: temporal+measure → Line 88; ≥2 measures → Scatter 84; measure only → Histogram 82; dimension+measure → Bar 80.
  - Line x is the first temporal column, y the first non-ID quantitative column. A series column is used only if (x, series) pairs are unique and most groups have ≥2 points. Cardinality ≤ 20, lowest first.
  - Identifier columns: semantic type ID, or names equal to or ending in `_id`, `_index`, `_idx`, `_row`, `_order`, `_position`, `_pos`.
- **Lux** (`lux/processor/Compiler.py:268-382`):
  - temporal or ordinal dimension → line; unordered category → bar.
  - 2 measures → scatter; a third measure becomes colour.
  - Bars capped at 10 with "+k more"; scatter becomes a heatmap above 5,000 rows.
  - ID detection: distinct > 500 and (name contains "id" or ≥98% unique) plus evenly spaced or uniform-length values.
- **Tableau Show Me / automatic mark** (https://help.tableau.com/current/pro/desktop/en-us/viewparts_marks_marktypes.htm): dimension+dimension → text; measure+measure → shape (scatter); dimension+measure → bar; date+measure → line.
  - Default date level is "the level at which there are multiple instances" (https://help.tableau.com/current/pro/desktop/en-us/dates.htm).
- **CompassQL / Draco** (https://github.com/uwdata/compassql, https://github.com/cmudig/draco2):
  - Preferred axes: temporal on x, nominal on y.
  - Hard rules: aggregate line/area needs exactly one measure and one non-nominal dimension; line/area cannot have both axes discrete.
  - Thresholds: colour max cardinality 20 (prefer ≤ 7), shape ≤ 6, facet ≤ 20, ordinal > 30 penalised, discrete x > 50 penalised.
  - Key detection: ≥ 80% unique and count > 50. A number is nominal if distinct < 40 and distinct/count < 0.05.
- **LIDA:** the summarizer is non-LLM by default (dtype, `nunique`, 3 samples; `date` if `pd.to_datetime` parses the column, `category` if `nunique/len < 0.5`). Chart choice itself is by LLM (`microsoft/lida:lida/components/summarizer.py:34-91`).
- **Others:** DeepEye has explicit rules (temporal x + numeric y → line; pie unreliable above ~10 values). VizML's cited heuristics: "bars under 12", "pies ≤ 5–7". Datawrapper puts a pie remainder in "other" beyond 5 slices.

**Compact decision table to borrow** (N = numeric, T = datetime, C = low-cardinality string, S = high-cardinality string):
1. T + N(s) → line, x = T, each N a series. *(Tableau, Kusto, Flint, Lux)*
2. T + C + N → one line per C, if C ≤ ~12–20 distinct and (x, C) is unique. *(Flint, Kusto)*
3. T + S + N → single line or top-N plus "other"; skip S as series. *(Plot disables split above n/2; "top-N" is inference.)*
4. Monotonic N + N → line; otherwise N + N → scatter. *(Plot, Draco)*
5. C + N → horizontal bar, sorted, cap ~10 with "+k more". *(Lux, Flint, Tableau)*
6. One N → histogram (or row-index line in a terminal). *(Plot, Lux, Flint; the row-index variant is gnuplot/YouPlot-style)*
7. Skip ID-like columns as x, series or measure.

Nulls: only Plot's code handles them visibly. Open question: a flamegraph rule. No recommender I found has one, so it would be new.

---

## 4. CLI and terminal charting tools (sub-report; not independently re-verified)

**How each tool takes columns:**
- **YouPlot `uplot` v0.5.0 (2026-05-24).**
  - Positional, no `-x`/`-y`.
  - `line`: one series means x is the row index; two or more means column 0 is x and column 1 is y. `--fmt yx` swaps them.
  - `-H` means "has header", the opposite of csvtk (issue #20).
  - **No datetime support, open** (https://github.com/red-data-tools/YouPlot/issues/52).
  - Categorical data is an open question (#22).
  - Praise on HN: "I never could figure out gnuplot, this is way easier… and just does what you want" (https://news.ycombinator.com/item?id=34364807, 621 points).
- **plotext 6.1.0.** Python API. The CLI says "Every row is read, the first included", so remove header rows first. Dates must be activated per axis, with a fixed default format `%d/%m/%Y`, read as UTC (issues #229, #210). It does not use kitty/sixel; it paints one block per pixel.
- **gnuplot 6.0.x.**
  - `using 1` means `using 0:1`, i.e. record number on x.
  - Time axes need `set xdata time`, `set timefmt`, optionally `set format x`, and a complete `using` spec (https://www.gnuplot.info/docs_6.0/loc16971.html).
  - Terminals: `sixelgd` (default 640×480), `kittygd`, `kittycairo` (default placement `anchor` = top-left of window; `scroll` follows the cursor).
  - The release that first shipped the kitty terminals is **unverified**.
- **feedgnuplot** "No commandline-options are required for the most basic plotting" (https://github.com/dkogan/feedgnuplot).
- **VisiData graph mode** (`saulpw/visidata:visidata/graph.py`).
  - `.` plots the current numeric column as y; x comes from the numeric key column.
  - Categorical key columns determine colour.
  - `g.` plots all visible numeric non-key columns.
  - With no numeric key it errors. Dates work because they are a numeric type, but users must mark the date column as a key. The confusing error was reworded after issue #3041 (https://github.com/saulpw/visidata/issues/3041).
- **incplot** (C++, MIT, pushed 2026-07-18) is the closest zero-config CLI: "Automatically infers what to display and how based on the data piped in… No command line arguments necessary most of the time". Flags only refine (`-y 2 3 4 5`). It does not parse dates (https://github.com/InCom-0/incplot). I did not read its inference code.
- **malevich** (Rust, Apache-2.0, 225 stars): a real pixel plot via sixel, kitty or iTerm2, chosen by env sniffing then `/dev/tty` probing. "There is no 'unsupported terminal' error anywhere" (https://github.com/shergin/malevich).
- **Smaller tools:** termgraph (count-first `sort | uniq -c` input), lowcharts `timehist` (auto-detects timestamp format), ttyplot (realtime pipes), spark, asciichart, btop (user-selectable graph symbols), k-nine (stdin → plotnine → kitty image), kitcat (matplotlib backend → kitty).
- **Nushell's `explore`:** a table pager with `--head`, `--index`, `--tail`, `--peek`; no chart mode (https://www.nushell.sh/commands/docs/explore.html). `histogram` is the only built-in in the "chart" category: it outputs a table with frequency columns (https://www.nushell.sh/commands/docs/histogram.html).

**Terminal image protocols and support** (sub-report, mostly from https://www.arewesixelyet.com/ and vendor docs):

| Terminal | Kitty graphics | Sixel | iTerm2 |
|---|---|---|---|
| kitty | yes | no | not verified |
| Ghostty | yes | no | not verified |
| WezTerm | yes | yes (experimental) | yes |
| iTerm2 | yes | yes (3.3.0+) | yes |
| foot | not listed | yes (1.2.0+) | not listed |
| Windows Terminal | not listed | yes (1.22.10352.0+) | not listed |
| VS Code terminal | not listed | yes | yes |
| Alacritty, Terminal.app, GNOME Terminal | no | no | no |

- VS Code images are off by default; enable `terminal.integrated.enableImages` (https://code.visualstudio.com/docs/terminal/advanced).
- tmux: sixel only if built with `--enable-sixel` (version 3.4 is inferred). Kitty and iTerm2 need `set -g allow-passthrough on`.
- Detection: kitty query `a=q` followed by DA1; pixel size via `TIOCGWINSZ`, falling back to `CSI 14 t` / `CSI 16 t` (https://sw.kovidgoyal.net/kitty/graphics-protocol/).
- Rust crates: `viuer` 0.11.0 (2025-12-09), `ratatui-image` 12.0.0 (2026-12-12), `icy_sixel` 0.7.0 (2026-09-06), `sixel-rs` 0.5.1, `kitty_image` 0.2.0. Tools: chafa (LGPLv3), viu, timg (GPLv2).

**UX lessons** (my synthesis, partly from the sub-report):
- Default to the inference ladder above, then let explicit options override.
- Datetime x is the gap other tools fail on. Nushell has native `datetime`, so this is a differentiator.
- Never ask for headers or delimiters.
- Make errors name the columns considered and the one flag that fixes it.
- Size to the terminal in pixels and place at the cursor, not the window corner.
- Fall back gracefully (half-blocks or `table`) rather than erroring.
- Cap points and series, and say so.

---

## 5. Nushell-specific prior art

### 5.1 Current plugins (crates.io API, 2026-12-13)

| Crate | Version / date | Owner | What it does |
|---|---|---|---|
| **`nu_plugin_render`** | 0.1.0, 2026-11-14 (GitHub pushed 2026-12-04; 3 stars) | `fdncred` (a core Nushell maintainer) | **Registers a command named `render`.** Draws a *table* as an image with kitty graphics or sixel, falling back to `table`. Flags `--png`, `--copy`, `--width`, `--budget`, `--expand`, `--theme`. Prototype; targets nu 0.117; "Nobody has run the Linux or Windows binaries yet". https://github.com/fdncred/nu_plugin_render |
| **`nu_plugin_charton`** | 0.9.2, 2026-11-29 (releases 0.8.4 on 2026-10-12 onward) | `wangjiawen2013` | `charton <mark> -x -y -c --size …` for point, line, bar, area, hist, boxplot, etc. "infers column types". Inline via `halfblock` (default, soft), `kitty`, `sixel` or `iterm2` (set via `$env.config.plugins.charton.inline_style` or `CHARTON_INLINE_STYLE`). Outputs SVG/PNG via `-o`. Targets nu 0.117. Built on `charton` (Apache-2.0, 460 stars, pushed today). Not on 0.8-era GitHub paths; README is on crates.io. https://crates.io/crates/nu_plugin_charton |
| **`nu_plugin_plotters`** | 0.2.6+0.117.0, 2026-11-27 (releases track each nu version) | `cptpiepmatz` (inside `nu-jupyter-kernel`, MIT) | Three commands: `series`, `chart`, `draw`. `draw` outputs SVG or shows in the terminal via iTerm/kitty/sixel. Series come from tables with `x` and `y` columns, lists of pairs, or plain lists. 8,295 downloads. |
| **`nu_plugin_plot`** | 0.74.0, 2023-01-11 (GitHub pushed 2025-06-11) | `Euphrasiologist` | `plot`, `hist`, `xyplot` on lists of numbers as ASCII/braille. 1,765 downloads. |
| **`nu_plugin_nuplot`** | Go; v0.3.0 for nu 0.117.0; pushed 2026-12-07; 0 stars | `gtnebel` | Interactive charts opened in the browser. |
| `nu_plugin_termplot` | pushed 2026-09-16 | `astrohackerlabs` | Now requires "Astrohacker TermSurf"; "plotting currently requires Astrohacker TermSurf". Effectively not usable elsewhere. |
| `nu_plugin_charming` | pushed 2024-01-31; 1 star | `lambertsbennett` | Planned wrapper of ECharts (charming); stalled. |
| `nu_plugin_image` | pushed 2026-09-30; 23 stars | `FMotalleb` | Open PNGs in the shell; not a chart tool. |

All of these (the first three especially) are in or near https://github.com/nushell/awesome-nu (the README lists `charton`, `image`, `nuplot`, `plot`, `plotters`, `termplot`). The brand-new `render` plugin is not in awesome-nu's list.

### 5.2 Notes from `fdncred/nu_plugin_render` source worth copying
- Probing: `term.rs` queries `/dev/tty` in raw mode (kitty graphics query, `CSI 16t`, `CSI 14t`, OSC 11, DA1). It falls back to `table` on any failure (`DEVELOPMENT.md`).
- Kitty path: raw RGBA in a temp file (`f=32,t=t`, file name contains `tty-graphics-protocol`) if the terminal is local, otherwise chunked base64 PNG (`f=100`). Bands are 40 cell rows tall (`src/kitty.rs:1-60`; `DEVELOPMENT.md`).
- Sixel: whole image via `icy_sixel`, 256 colours, no dithering. Some terminals cap sixel size; `--budget` guards this (`TODO.md`).
- Fonts through `fontdb`/`swash`; PNG via `png`; no bundled fonts.
- Known gaps listed in its `TODO.md`: sixel untested on a real terminal, Windows compile-checked only, zellij untested, type-ahead can be lost during the first probe, no plugin config yet.

### 5.3 Plugin-protocol facts relevant to image output
- Plugins can run in **local socket mode** (`--local-socket`), in which "none of the standard input or output streams are redirected, and they may all be used to interact with the user's terminal" (https://www.nushell.sh/contributor-book/plugin_protocol_reference.html; source in `nushell/nushell.github.io:contributor-book/plugin_protocol_reference.md:11-13, 68-90`).
- `EnterForeground` gives a plugin direct terminal access (same page, line ~1405). `EngineInterface::is_using_stdio()` tells a plugin which mode it got.
- `nu_plugin_charton` writes inline only "when the plugin is not in stdio mode and its stdout is a TTY", else it returns SVG text. `nu_plugin_render` reads `/dev/tty` directly.

### 5.4 The old `chart` plugin and why it went away
- Created by Andrés Robalino ("andrasio"). PR #2621 (merged 2020-09-30/10-01) added bar charts; PR #2627 (merged 2020-10-02) split it into `chart bar` and `chart line` (https://github.com/nushell/nushell/pull/2621, https://github.com/nushell/nushell/pull/2627).
- **What it did:** `... | chart merged_at --format "%b-%Y"` counted occurrences per formatted date or value; `chart [merged_at, author]` produced grouped bars; `--acc` accumulates. In the PRs the author notes a limit of "one bar dataset… only one color".
- Implementation (0.44.0): crate `nu_plugin_chart` with `src/nu/bar.rs` and `line.rs`, using `tui = 0.15` and `crossterm 0.19`. It took over the terminal via the alternate screen (`EnterAlternateScreen`), so output was not an image or inline. `SubCommand` had `columns: One | Two | None` and a default `Reduction::Count`.
- **Why it disappeared (partly inferred):**
  - It was absent from the 0.60 rewrite. The 0.60 plugin list is `example, gstat, inc, python, query` (checked in the tag's `crates/` dir). The release's "breaking changes" table does not mention `chart`.
  - The last commit touching the old plugin directory was "Move old plugins (#4721)" on 2022-03-04.
  - `nu_plugin_chart` 0.44.0 was published 2022-02-08 and has 52,561 downloads.
  - I found no maintainer statement of an explicit decision. "Not ported in the engine rewrite" is an inference.
- Issue #5361 "built in plotting functions" (opened 2022-04-29, closed 2025-08-27) holds the maintainers' views:
  - `fdncred`: "I could never get the old charting commands to work right. They always gave me surprising results that didn't match excel or google sheets."
  - `cptpiepmatz` (closing comment): "I'd say this is out of scope of nushell itself… it should be part of a plugin".
  - The charton author announced a plugin there in Sept 2026 and fdncred replied he'd "like to see a nushell plugin with it… work natively with nushell but also with the nushell polars plugin".
  - https://github.com/nushell/nushell/issues/5361
- PR #11019 ("Add plotting with charming", 2023-11-10): a `plot rose` command. Reviewer `sholderbach` declined for the core repo because of dependency volume and asked for a plugin. The author moved it to `nu_plugin_charming` (https://github.com/nushell/nushell/pull/11019).
- Latest Nushell release: 0.117.0 (2026-11-10). Plugins are pinned to a specific nu version, so every plugin above tracks nu's minor releases.

---

## 6. Flamegraph-like and timeline charts

(Sections A–D are from the sub-report. I checked that `inferno` 0.12.8 (2026-07-18) is CDDL-1.0 and that `fornwall/escapade` exists. The rest is not re-verified.)

### 6.1 Flamegraph input shapes
- **Folded stacks** `a;b;c 123`: the inferno / flamegraph.pl format. The final number is the weight of that exact stack (self weight). A second number gives a differential flamegraph. Entry points: `inferno::flamegraph::from_lines`, `from_reader`, `from_files` (`jonhoo/inferno:src/flamegraph/mod.rs:380-396, 817-860`). Fractions are stripped, so scale to integers and set `Options.factor`.
- **`Options` fields:** `colors` (palette, default `hot`), `bgcolors`, `direction` (`Straight` or `Inverted` = icicle), `title`, `subtitle`, `min_width` (default 0.01), `image_width` (`None` means fluid via JS; set `Some(px)` for rasterizing), `no_sort`, `reverse_stack_order`, `flame_chart` (`mod.rs:97-260`).
- **Flame graph vs flame chart:** a graph has x = share of total samples (alphabetical), "not the passage of time" (https://www.brendangregg.com/flamegraphs.html). A chart has time on x. `inferno`'s `flame_chart` mode is unreliable: open issues #236 (reverses input) and #185 (merges adjacent equal stacks).
- **Parent/child table** `(id, parent_id, name, value)` → folded stacks: build children by id; `self = value − Σ child values` (clamp negatives to 0, which happens with parallel children); emit the root-to-node path joined with `;`; replace `;` inside names. Plotly takes `ids/parents/values` directly (`branchvalues="total"|"remainder"`).
- **Spans:** OpenTelemetry (`trace_id`, `span_id`, `parent_span_id`, `start/end_time_unix_nano`), Zipkin v2 (`id`, `parentId`, `timestamp`, `duration` in µs), Chrome trace-event JSON (`ph` B/E/X, `ts` in µs), speedscope (`evented` profile = flame chart; `sampled` = aggregate flame graph). Overlapping non-nested spans (parallel CI jobs) break the nesting requirement, so use lane packing for a Gantt.
- **Hierarchical path columns** `(level1, level2, …, value)` or path strings `a/b/c`: fold them as `join(levels, ";") value`. Plotly's `px.icicle(path=[…])` does this.

### 6.2 Which chart for which question
- **"What ran when" in a CI pipeline** (waits, parallelism, retries): a Gantt/waterfall. Flame-graph x is share of total, so parallel jobs inflate it.
- **"Where does time go across many runs":** aggregate `pipeline;stage;job;step` totals or medians and draw an icicle (`inferno` with `Direction::Inverted`). Label the axis "cumulative seconds".
- **Libraries without flame/icicle support:** Vega-Lite (but has ranged-bar Gantt via `x`/`x2`), Observable Plot (open requests #1710, #2010, #2236). Vega has `partition` and `treemap` transforms.

### 6.3 Rust crates for producing the image (versions from the crates.io API)

| Crate | Latest | Notes |
|---|---|---|
| `inferno` | 0.12.8, 2026-07-18 | Folded stacks → SVG. **Licence CDDL-1.0** (`Cargo.toml:15`, verified). Palettes and `Inverted` direction. |
| `resvg` | 0.51.0, 2026-12-07 | Static-SVG rasterizer, no scripts. Needs fonts supplied (`system-fonts` feature). |
| `escapade` (`fornwall/escapade`, 1 star) | pushed 2026-12-01 | Does inferno → resvg → kitty graphics (`src/features/kitty_graphics/flamegraph.rs:1-19, 134-193`). Says SVG interactivity "is inert once rasterized". |
| `charts-rs` | 2.6.1, 2026-12-09 | 31 chart types including line, gantt, timeline, treemap, sunburst; PNG/SVG output via internal resvg. Best ready-made option for lines plus Gantt. |
| `plotters` | 0.3.7, 2024-09-08 | `Rectangle` elements; `BitMapBackend::with_buffer`; SVG backend. Fonts: `ttf` needs fontconfig/freetype; `ab_glyph` is pure Rust. |
| `tiny-skia` | 0.12.0, 2026-02-02 | CPU raster; no text. |
| `charming` | 0.7.0, 2026-12-10 | ECharts; image export embeds a V8 runtime (`deno_core`). Heavy. |
| `plotly` | 0.14.1, 2026-02-15 | Static export needs a browser/WebDriver. |
| `poloto` | 19.2.0, 2026-11-25 | SVG; rect/Gantt support unverified. |
| `svg` | 0.18.0 | Compose SVG by hand, then rasterize with resvg. |

**Unverified by me:** inferno SVG → resvg end-to-end on macOS fonts (inferno emits `font-family: monospace`; resvg's default generic mapping is untested).

### 6.4 Timeline and state-timeline precedents
- **Grafana State timeline:** a table with timestamp(s), entity and a string/number/boolean state. "Each state ends when the next state begins or when there is a `null` value." Options include merge equal consecutive values, value mappings and thresholds. "Status history" does not merge consecutive values (https://grafana.com/docs/grafana/latest/visualizations/panels-visualizations/visualizations/state-timeline/).
- **Home Assistant:**
  - REST `GET /api/history/period/<timestamp>` returns one list of state objects per entity (`entity_id`, `state`, `attributes`, `last_changed`, `last_updated`). `last_changed` moves only when the state value changes (https://contributors.home-assistant.io/core/internals/rest-api/, https://contributors.home-assistant.io/core/internals/states/).
  - The recorder `states` table has `state`, `last_changed_ts`, `last_reported_ts`, `last_updated_ts` and `metadata_id` (`home-assistant/core:homeassistant/components/recorder/db_schema.py:404-431`). Use `COALESCE(last_changed_ts, last_updated_ts)`; a removed state is stored as `""` (`:482-493`).
  - Special states: `unknown` and `unavailable` (`homeassistant/const.py:302,312`).
  - The frontend sends an entity to a **line chart if it has `unit_of_measurement` or `state_class`** (or is a counter/input_number/number), else to a **timeline** (`home-assistant/frontend:src/data/history.ts:369-385, 510-516, 640-700`). That is exactly the numeric-vs-non-numeric split `render` could use.
  - The `history_stats` integration computes `time` / `ratio` / `count` for chosen states (`home-assistant.io:source/_integrations/history_stats.markdown:24-36`); useful to cross-check downtime percentages.
- **Plotly `px.timeline(df, x_start, x_end, y, color)`** and **Vega-Lite ranged bars** (`x` + `x2`) are the standard spans → Gantt mappings. Mermaid gantt is textual only.
- **Kusto:** `render` has no Gantt. `ladderchart` ("last two columns are the x-axis") comes closest and is Kusto.Explorer-only.

### 6.5 Table shape → default chart (design suggestion, not from a source)
Check in this order:

| Table shape | Chart | Detection |
|---|---|---|
| `[id, parent_id, name, duration]` | icicle, or nested Gantt if start/end also present | id-like column plus a parent column whose values are a subset of ids or null |
| `[start, end, name]` | Gantt | two datetime columns, start ≤ end for ≥99% of rows |
| `[start, duration, name]` | Gantt with `end = start + duration` | one datetime plus a duration-typed column or `*_ms`/`*_s` name |
| `[ts, entity, state]` | state timeline with derived intervals; if every state parses as a number, a line chart instead | one datetime, a low-cardinality string state, optional entity |
| `[stack-string, count]` | flamegraph | ≥80% of string values contain `;`, `/` or `>` |
| `[level1, level2, …, value]` | icicle | ≥2 string columns, each child with a single parent |
| `[name, duration]` | sorted horizontal bar | one string, one numeric |
| `[ts, numeric…]` | line chart | fallback |

The thresholds (80%, 99%) are my guesses.

**Event rows → state intervals (algorithm from the sub-report):**
- Per entity, sort by ts and drop rows after the window end.
- Keep the last row before the window start and clamp it to the start.
- Collapse consecutive equal states (attribute-only updates).
- Each state ends at the next row's ts; the last one ends at the window end ("now").
- Same-timestamp rows: keep the last. Leading gap before the first row is "no data".

**Downtime aggregation per entity** (design suggestion):
- Classify `unavailable` as Down and `unknown` or `""` as Unknown; everything else is Up. `off` on a switch is not downtime, so make this an explicit map.
- Compute `downtime_pct = down / observed`, outage count, MTTR and longest outage.
- Sort entities by downtime descending.

---

## Gaps and uncertainties
- **ADX web UI and Kusto.Explorer inference code** is not public. I only have the documented render rules, the Add-visual field names, and the `kusto-loco` clone. Nothing here describes ADX's tie-breaking, series caps or cardinality limits.
- **Splunk** pages returned HTTP 403 to fetch, so Splunk claims come from search-result snippets. I did not verify whether Splunk Web recommends visualizations automatically.
- **StackOverflow/Microsoft Q&A** pain points: search was blocked by a captcha or returned nothing useful, so Kusto pain points come from docs and GitHub issues (#55, #164, #165).
- **Why `nu_plugin_chart` was dropped** is inferred from the 0.60 rewrite; I found no explicit decision.
- **Sub-report claims I did not independently re-check** (beyond the spot-checks above): gnuplot kitty-terminal versions; tmux sixel version; Windows Terminal and Konsole details; Tableau per-chart requirements (secondary sources); Flint line numbers; Lux, CompassQL and Draco thresholds; HA frontend line numbers; resvg/plotters/charts-rs feature details.
- **Not run:** inferno → resvg on macOS; `nu_plugin_render` and `nu_plugin_charton` on a real terminal. `fdncred`'s `TODO.md` mentions a terminal called "Rex"; I didn't look into it.
- **Not researched:** Data2Vis, Plotly Express/seaborn defaults, the Voyager paper. Power BI and Google Sheets chart selection is undocumented.

## Sources (URLs)

**Kusto / Azure**
- https://learn.microsoft.com/en-us/kusto/query/render-operator?view=microsoft-fabric
- https://learn.microsoft.com/en-us/kusto/query/visualization-timechart?view=azure-data-explorer
- https://learn.microsoft.com/en-us/kusto/query/visualization-linechart?view=azure-data-explorer
- https://learn.microsoft.com/en-us/kusto/query/visualization-barchart?view=azure-data-explorer
- https://learn.microsoft.com/en-us/kusto/query/visualization-scatterchart?view=azure-data-explorer
- https://learn.microsoft.com/en-us/kusto/query/visualization-ladderchart?view=azure-data-explorer
- https://learn.microsoft.com/en-us/kusto/query/visualization-piechart?view=azure-data-explorer
- https://learn.microsoft.com/en-us/kusto/query/visualization-treemap?view=azure-data-explorer
- https://learn.microsoft.com/en-us/kusto/query/visualization-anomalychart?view=azure-data-explorer
- https://learn.microsoft.com/en-us/kusto/query/visualization-timepivot?view=azure-data-explorer
- https://learn.microsoft.com/en-us/kusto/query/visualization-stackedareachart?view=azure-data-explorer
- https://learn.microsoft.com/en-us/azure/data-explorer/add-query-visualization
- https://learn.microsoft.com/en-us/azure/data-explorer/dashboard-visuals
- https://learn.microsoft.com/en-us/azure/data-explorer/dashboard-customize-visuals
- https://learn.microsoft.com/en-us/azure/azure-monitor/visualize/workbooks-chart-visualizations
- https://github.com/microsoft/Kusto-Query-Language (`src/Kusto.Language/QueryOperatorParameters.cs`, `src/Kusto.Language/Parser/KustoFacts.cs`; issues #55, #164, #165)
- https://github.com/saoc90/kql-to-sql/blob/main/rust/crates/kql-server/src/protocol.rs
- https://github.com/Azure/azure-sdk-for-python/blob/main/sdk/monitor/azure-monitor-query/README.md
- https://github.com/NeilMacMullen/kusto-loco (`libraries/ScottPlotRendering/ScottPlotKustoResultRenderer.cs`, `ResultChartAccessor.cs`)

**Other tools**
- https://help.splunk.com/en/splunk-cloud-platform/spl-search-reference/10.6/search-commands/timechart
- https://help.splunk.com/en/splunk-enterprise/search/spl-search-reference/9.3/search-commands/chart
- https://help.splunk.com/en/splunk-cloud-platform/create-dashboards-and-reports/dashboard-studio/10.6/visualizations/bar-and-column-charts
- https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.utility/out-gridview?view=powershell-7.5
- https://github.com/PrateekKumarSingh/Graphical, https://github.com/EvotecIT/PSWriteHTML, https://github.com/dfinke/ImportExcel
- https://github.com/duckdb/duckdb-web/blob/main/docs/2.0/sql/functions/text.md
- https://duckdb.org/docs/2.0/core_extensions/ui.html
- https://motherduck.com/blog/introducing-column-explorer/
- https://github.com/DataZooDE/anofox-visualization, https://github.com/sipemu/ggplot-rs
- https://github.com/pandas-dev/pandas/blob/main/pandas/plotting/_core.py
- https://github.com/pola-rs/polars/blob/main/py-polars/src/polars/dataframe/plotting.py
- https://github.com/tidyverse/ggplot2/blob/main/R/quick-plot.R

**Chart recommendation**
- https://github.com/observablehq/plot/blob/main/src/marks/auto.js
- https://github.com/microsoft/flint-chart, https://github.com/microsoft/data-formulator, https://github.com/microsoft/lida
- https://github.com/lux-org/lux, https://github.com/uwdata/compassql, https://github.com/uwdata/draco, https://github.com/cmudig/draco2
- https://help.tableau.com/current/pro/desktop/en-us/viewparts_marks_marktypes.htm
- https://help.tableau.com/current/pro/desktop/en-us/buildauto_showme.htm
- https://help.tableau.com/current/pro/desktop/en-us/dates.htm
- http://dbgroup.cs.tsinghua.edu.cn/ligl/papers/icde18-deepeye.pdf
- https://arxiv.org/abs/1808.04819

**CLI and terminals**
- https://github.com/red-data-tools/YouPlot (issues 9, 19, 20, 22, 46, 52, 62), https://news.ycombinator.com/item?id=34364807
- https://github.com/piccolomo/plotext, https://www.gnuplot.info/docs_6.0/loc16971.html, https://github.com/dkogan/feedgnuplot
- https://github.com/saulpw/visidata (`visidata/graph.py`; issue 3041)
- https://github.com/InCom-0/incplot, https://github.com/shergin/malevich
- https://sw.kovidgoyal.net/kitty/graphics-protocol/, https://iterm2.com/documentation-images.html, https://www.arewesixelyet.com/, https://code.visualstudio.com/docs/terminal/advanced
- https://www.nushell.sh/commands/docs/explore.html, https://www.nushell.sh/commands/docs/histogram.html

**Nushell prior art**
- https://github.com/fdncred/nu_plugin_render
- https://github.com/wangjiawen2013/charton and https://crates.io/crates/nu_plugin_charton
- https://github.com/cptpiepmatz/nu-jupyter-kernel (`crates/nu_plugin_plotters`)
- https://github.com/Euphrasiologist/nu_plugin_plot, https://github.com/gtnebel/nu_plugin_nuplot, https://github.com/astrohackerlabs/termplot, https://github.com/lambertsbennett/nu_plugin_charming, https://github.com/FMotalleb/nu_plugin_image
- https://github.com/nushell/awesome-nu
- https://github.com/nushell/nushell/issues/5361, https://github.com/nushell/nushell/pull/2621, https://github.com/nushell/nushell/pull/2627, https://github.com/nushell/nushell/pull/11019
- https://github.com/nushell/nushell/tree/0.44.0/crates/nu_plugin_chart
- https://github.com/nushell/nushell.github.io (`blog/2022-03-22-nushell_0_60.md`, `contributor-book/plugin_protocol_reference.md`)
- https://crates.io/crates/nu_plugin_chart

**Flamegraph and timeline**
- https://www.brendangregg.com/flamegraphs.html, https://www.brendangregg.com/blog/2017-02-06/flamegraphs-vs-treemaps-vs-sunburst.html
- https://github.com/jonhoo/inferno (`src/flamegraph/mod.rs`, `Cargo.toml`; issues 185, 236)
- https://github.com/fornwall/escapade
- https://github.com/linebender/resvg, https://github.com/vicanso/charts-rs, https://github.com/plotters-rs/plotters, https://github.com/yuankunzhang/charming
- https://github.com/jlfwong/speedscope, https://perfetto.dev/docs/getting-started/other-formats, https://github.com/open-telemetry/opentelemetry-proto
- https://grafana.com/docs/grafana/latest/visualizations/panels-visualizations/visualizations/state-timeline/
- https://contributors.home-assistant.io/core/internals/rest-api/, https://github.com/home-assistant/frontend/blob/HEAD/src/data/history.ts, https://github.com/home-assistant/core/blob/HEAD/homeassistant/components/recorder/db_schema.py
- https://github.com/plotly/plotly.py/blob/HEAD/doc/python/gantt.md, https://vega.github.io/vega-lite/docs/bar.html
