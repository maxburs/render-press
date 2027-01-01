# Sources

| Name | Link | Kind | Charts covered | Status |
|---|---|---|---|---|
| Vega scenegraph and scale captions | [ARIA](https://github.com/vega/vega/blob/main/packages/vega-scenegraph/src/util/aria.js), [scale caption](https://github.com/vega/vega/blob/main/packages/vega-scale/src/caption.js), [SVG fixture](https://github.com/vega/vega/blob/main/packages/vega-scenegraph/test/resources/svg/scenegraph-description.svg) | tool | line, bar, other | seen |
| Vega-Lite ARIA compiler and tests | [compiler](https://github.com/vega/vega-lite/blob/main/src/compile/mark/encode/aria.ts), [tests](https://github.com/vega/vega-lite/blob/main/test/compile/mark/encoding/aria.test.ts) | tool | line, bar, other | seen |
| Observable Plot accessibility and tips | [guide](https://github.com/observablehq/plot/blob/main/docs/features/accessibility.md), [tip source](https://github.com/observablehq/plot/blob/main/src/marks/tip.js), [output](https://github.com/observablehq/plot/blob/main/test/output/tipFormatPaired.svg) | tool | line, bar, other | seen |
| Plotly.js hover | [docs](https://plotly.com/javascript/hover-text-and-formatting/), [source](https://github.com/plotly/plotly.js/blob/main/src/components/fx/hover.js), [defaults](https://github.com/plotly/plotly.js/blob/main/src/components/fx/layout_attributes.js) | tool | line, bar, other | seen |
| Bokeh HoverTool | [guide](https://github.com/bokeh/bokeh/blob/branch-3.8/docs/bokeh/source/docs/user_guide/interaction/tools.rst), [source](https://github.com/bokeh/bokeh/blob/branch-3.8/bokehjs/src/lib/models/tools/inspectors/hover_tool.ts) | tool | line, bar, other | seen |
| Chart.js accessibility | [guide](https://www.chartjs.org/docs/latest/general/accessibility.html) | tool | line, bar, other | seen |
| D3 selection | [README](https://github.com/d3/d3/blob/main/README.md), [attributes](https://github.com/d3/d3-selection/blob/main/src/selection/attr.js) | tool | other (low-level) | seen |
| Recharts accessibility and tooltip | [tests](https://github.com/recharts/recharts/blob/main/test/chart/AccessibilityLayer.spec.tsx), [tooltip](https://github.com/recharts/recharts/blob/main/src/component/DefaultTooltipContent.tsx) | tool | line, bar, other | seen |
| Nivo bar and line | [bar](https://github.com/plouc/nivo/blob/master/packages/bar/src/defaults.ts), [line](https://github.com/plouc/nivo/blob/master/packages/line/src/PointTooltip.tsx), [slice](https://github.com/plouc/nivo/blob/master/packages/line/src/SliceTooltip.tsx) | tool | line, bar | seen |
| visx XYChart | [source](https://github.com/airbnb/visx/blob/master/packages/visx-xychart/src/components/XYChart.tsx) | tool | line, bar | seen |
| Semiotic accessible data | [summary implementation](https://github.com/nteract/semiotic/blob/main/src/components/stream/accessibleDataTableModel.ts), [tests](https://github.com/nteract/semiotic/blob/main/src/components/stream/AccessibleDataTable.test.tsx), [paging](https://github.com/nteract/semiotic/blob/main/src/components/stream/accessibleTableStyles.ts) | tool | line, bar, other | seen |
| Carbon Charts tooltips | [axis tooltips](https://github.com/carbon-design-system/carbon-charts/blob/main/packages/core/src/components/essentials/tooltip-axis.ts), [formatting](https://github.com/carbon-design-system/carbon-charts/blob/main/packages/core/src/components/essentials/tooltip.ts) | tool | line, bar | seen |

# What descriptions say

- **Line/bar:** Vega-Lite generates per-mark field/value pairs; a bar test expects `category: ` followed by category and `; value: ` followed by formatted value. Vega axis guides give orientation, optional title, scale type and domain; legend guides add title and channels. Observable Plot defaults mark labels to names like `dot`, `bar`, `y-axis tick`; root label/description are null, per-instance labels require an explicit channel. Plotly closest-point hover gives `(x, y)`, optional trace name/text; unified hover gives common x/y and one entry per trace. Recharts focuses the first point, then moves with arrows; test output: `Page A`, `uv : 400`. Nivo’s line point tooltip says `x: …, y: …`; bar defaults to `id - indexValue` plus formatted value. Bokeh hover uses `(label, value)` tuples; `tooltips == null` produces no tooltip. Chart.js provides no automatic alternative; `aria-label="Hello ARIA World"` is authored. D3 `attr()` writes caller-supplied values. visx defaults its SVG label to `XYChart`.
- **Timeline/flame:** No dedicated automatic interval, state, or nesting descriptions found in these sources; they are not evidence that the libraries cannot draw those marks.

# Long series and many items

Vega’s discrete-domain caption lists all values up to 7; above that it lists the first 5 plus `ending with` the last, always stating the total. Semiotic shows 5 rows initially, then 25 per click; statistics cover all data. Its summary gives numeric min/max/mean, not extrema locations or trend; categorical fields show at most 3 examples plus unique count (5 stored). Plotly unified hover shows at most one point per trace. None implements P3’s five window averages or P6’s 100-item cap.

# Length and layout

Vega-Lite separates fields with semicolons, replacing newlines with spaces. Recharts, Nivo slices and Bokeh hover use list/table rows; Recharts shows the x/category label before entries. Observable Plot tip text wraps at 20 em; explicit formatting controls channel order, followed by remaining channels. Semiotic separates summary and expandable rows. No prose-length recommendation found.

# Numbers, dates and lengths of time

Vega expands abbreviated date specifiers `%a`/`%b` to full weekday/month names; default UTC caption includes weekday, day, month, year, time and `UTC`. Observable’s paired tip emits `x 0–1`; its stacked paired values instead emit a difference. Plotly docs demonstrate `.2f` (decimals) and `.2r` (significant digits). Carbon defaults dates to short month/day/year and locale number formatting. Semiotic rounds to 2 decimal places; `0.001` becomes `0`; dates become ISO `YYYY-MM-DD`. No source here tests spoken duration units.

# Evidence from readers

None of these sources reports a study with blind participants or measured reader outcomes. Recharts and Semiotic tests are automated DOM tests, not user studies; Semiotic’s 10,000-row test asserts `value: 0 to 10000, mean 5000.` and five initial rows, not reader performance. Chart.js’s canvas warning is documentation, not a study.

# Against the draft

- **P1:** Partial support (Vega guide structure); most do not automatically identify chart type, measure and range together.
- **P2/P3:** Weak support for facts only; no window-average or trend rule found. Semiotic’s global mean is a different operation and hides temporal shape.
- **P4:** Semiotic supports min/max, but no where; weak counterevidence to assuming automatic location.
- **P5/P6:** Vega’s 7/5+last and Semiotic’s 5/25 differ; not evidence for P5’s 10 or P6’s 100.
- **P7:** Semicolon fields and list/table implementations offer alternatives; no evidence for one line per series.
- **P10:** Vega’s full date words counter P10’s abbreviated dates; Semiotic’s ungrouped `10000` counters a separator requirement. No speech evidence.
- **P12:** Plotly unified hover can sort series by value; Carbon sorts entries descending and can add `Total`. Optional comparison, not demonstrated reader preference.

# Anything surprising

- Vega’s default per-item ARIA can be richer than a root chart summary; it is not an automatic narrative.
- Observable Plot’s tooltip may be hidden and pointer-driven; an SVG fixture with static `x 0–1` was `visibility="hidden"`. Don’t equate generated SVG text with a screen-reader description.
- Semiotic explicitly gates full statistics behind activation, but computes them across all rows once opened; its visual/data table and summary coexist.
