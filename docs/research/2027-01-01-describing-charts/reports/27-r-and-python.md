## Sources

| Name | Link | Kind | Charts | Evidence |
|---|---|---|---|---|
| BrailleR `VI()` | https://ajrgodfrey.github.io/BrailleR/reference/VI.html | tool | line, bar | seen |
| BrailleR Exploring Graphs | https://ajrgodfrey.github.io/BrailleR/articles/ExploringGraphs.html | practice | line, bar | seen |
| BrailleR preprocessing/template | https://github.com/ajrgodfrey/BrailleR/blob/master/R/VIMethod3_TH.R ; https://github.com/ajrgodfrey/BrailleR/blob/master/inst/whisker/VIdefault.txt | tool | line, bar | seen |
| ggplot2 `get_alt_text()` | https://ggplot2.tidyverse.org/reference/get_alt_text.html | tool | any, if authored | seen |
| MatplotAlt notebook | https://matplotalt.readthedocs.io/en/latest/notebooks/examples.html | tool | line, bar | seen |
| MatplotAlt API/source | https://matplotalt.readthedocs.io/en/latest/matplotalt.html ; https://github.com/make4all/matplotalt/blob/main/matplotalt/chart_descriptions.py | tool | line, bar | seen |
| MatplotAlt paper | https://arxiv.org/html/2503.20089 | study | line, bar, other | seen |
| MAIDR Python examples | https://py.maidr.ai/examples/line-step.html ; https://py.maidr.ai/examples/bar.html | tool | line, bar | seen |
| MAIDR line/bar source | https://github.com/xability/maidr/blob/main/src/model/line.ts ; https://github.com/xability/maidr/blob/main/src/model/bar.ts | tool | line, bar | seen |
| MAIDR Gantt (R/Python/core) | https://r.maidr.ai/reference/maidr_gantt.html ; https://py.maidr.ai/examples/candlestick-gantt.html ; https://github.com/xability/maidr/blob/main/src/model/gantt.ts | tool | timeline | seen |
| JupyterLab statement | https://jupyterlab.readthedocs.io/en/latest/getting_started/accessibility.html | guideline | general | seen |
| pandas `describe` | https://pandas.pydata.org/docs/reference/api/pandas.DataFrame.describe.html | tool | no chart | seen |
| UnicodePlots/Plots.jl search | https://juliaplots.org/UnicodePlots.jl/stable/ ; https://github.com/JuliaPlots/Plots.jl/issues?q=is%3Aissue+%22screen+reader%22 | tool | line/bar; no prose | seen |
| BrailleR history | https://ajrgodfrey.github.io/BrailleR/articles/BrailleRHistory.html | practice | general | seen |

All tool observations below are **seen**.

## What descriptions say

- **Line/time series:** BrailleR: title/subtitle/caption, axes/ticks, legend, layer, line count and each line’s point count; small sets list coordinates. Real: “Line 1 connects 32 points.” MatplotAlt: type/title, axes/ranges/scales, colors, annotations; per-series min/where, max/where, mean; optional shape/correlation. Real: “Hours of sunshine has a minimum value of y=-71.15 at x=12, a maximum value of y=73.09 at x=7, and an average of y=0.” MAIDR: counts, x extent, global min/max, and single-line turning points; navigation announces x/y/series and can jump to extrema. Ordinal `REM` replaces `3`.
- **Bar:** BrailleR gives count/orientation, then small sets’ centers/lengths. MatplotAlt gives count, min/where, max/where and mean; real: “a maximum value of x=234400 at y=july.” MAIDR gives count, min/max, largest/smallest as value **at** category, gap count; navigation announces category/value and grouped/stacked series with totals.
- **Timeline/Gantt:** Experimental MAIDR gives lane/interval counts, empty lanes, shortest/longest, range and peak concurrency/when; table: lane, label, start, end, length. Navigation gives lane, interval name, range, duration and overlap traversal. R/Python require `maidr_gantt`/`broken_barh`. Python example: Build spans 3–7 and 8–11. No flame-chart support found.
- **Non-chart:** pandas `describe` gives count, mean, std, min, quartiles, max by column.

## Long series and many items

BrailleR’s `threshold=10` is inclusive: lines and points per line must each be ≤10 to list coordinates; above, it reports counts, not averages/extrema. SVG separately uses 5 for line/point summaries; bars stay individually navigable. MatplotAlt caps Markdown tables at 20 rows × 20 columns; >9 subplots gives only count/suptitle. MAIDR caps description tables at 1,000 rows, admitting “first … of …”; it names the first 5 turning points for a single line of ≥20 points, then counts the rest. No equal-five-part averages found. **Seen.**

## Length and layout

BrailleR prints individual sentences/lines; SVG separates graph, `VI`, key help and `Describe`. MatplotAlt gives one paragraph per subplot, with Markdown/HTML/cell/file options. Its paper measured heuristic L3 means: 92.8 tokens (VisText), 138.6 (gallery); human VisText: 90.0. Not recommended limits. MAIDR offers terse/verbose text plus a dialog/table. JupyterLab recommends Notebook over Lab and warns that community content may be inaccessible. **Seen.**

## Numbers, dates and lengths of time

MatplotAlt: 4 significant figures; output says `7`/`12` despite other month labels; December is x=12 in prose, 11 in its table. MAIDR’s [formatting](https://github.com/xability/maidr/blob/main/src/util/format.ts): 2 decimals, 3 significant figures below 0.1, grouping from 10,000 (`2024` stays ungrouped); authored formats supported. Python: `Nov 01, 2019` or `09:30`; Gantt converts milliseconds to natural units. Not screen-reader tests. **Seen.**

## Evidence from readers

MatplotAlt: two researchers reviewed 20 images per dataset; one BVI collaborator used a screen reader full-time, not a blind-reader usability trial. They annotated 400 captions, then 1,000 descriptions (100 per strategy/dataset). Heuristics: fully correct 48/100 VisText, 10/100 gallery; value-correct 57/100 and 65/100. Gallery heuristics lacked necessary context 67/100 and misidentified locations 20/100. GPT4-turbo alone: fully correct 10/100 and 33/100; plus heuristics: 45/100 and 39/100. The collaborator said errors misled expected insights. No blind-participant preference, timing or accuracy trial reported. BrailleR [history](https://ajrgodfrey.github.io/BrailleR/articles/BrailleRHistory.html): one blind author’s account, no comparison. **Seen.** Jupyter `99.81%` claim: **described** by MatplotAlt, not independently verified.

## Against the draft

- **P1/P4:** structure/extrema supported; MAIDR’s bar summary gives category, but line summary gives global extrema without locations; navigation supplies them. **P5:** BrailleR supports 10; others differ. **P6:** no whole-chart 100 limit found; MAIDR admits 1,000, MatplotAlt 20×20. **P3:** no five-part averages found; MatplotAlt’s two normalized lines both averaged 0 despite distinct monthly shapes. **P2:** opt-in trends supported by MatplotAlt, but 16/100 heuristic VisText captions had trend errors. **P11:** BrailleR/MatplotAlt include colors. **P12:** MatplotAlt optionally gives correlation; MAIDR names intersecting series. **P7:** series statements, not a universal one-line rule. **P10:** 4 significant figures versus 2 decimals; MAIDR leaves years ungrouped.
- **P8:** Gantt gives concurrency/empty lanes, not state totals or longest per state. **P9:** no flame evidence.

## Anything surprising

- BrailleR’s `Describe()` explains chart types generically; `VI()` inspects data. ggplot2’s `get_alt_text()` returned `""` without authored `alt`.
- MAIDR Gantt treats adjacent spans as nonoverlapping; reports empty lanes and peak concurrency/when.
- Julia: no screen-reader prose generator found in checked sources; UnicodePlots prints terminal graphics, not prose. **Seen** for its output/search; not proof across Julia.
