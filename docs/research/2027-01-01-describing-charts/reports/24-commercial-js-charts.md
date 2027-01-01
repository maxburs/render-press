# Sources

| Name | Link | Kind | Charts covered | Status |
|---|---|---|---|---|
| amCharts 5 accessibility | [Docs](https://docs.amcharts.com/v5/concepts/accessibility/) | Tool; output | Line, bar, pie, flow, hierarchy | seen |
| amCharts Gantt | [Docs](https://docs.amcharts.com/v5/charts/gantt/#accessibility) | Tool | Timeline/Gantt | seen |
| AG Charts screen readers | [Docs](https://www.ag-grid.com/charts/javascript/accessibility-screen-readers/) | Tool; output | Line, bar | seen |
| AG Charts VPAT | [Report](https://www.ag-grid.com/charts/javascript/accessibility-conformance-report-vpat/) | Tool evaluation | Line, bar, hierarchy | seen |
| ECharts accessibility | [Handbook](https://echarts.apache.org/handbook/en/best-practices/aria/) | Tool; output | Pie, scatter | seen |
| ECharts ARIA | [Source](https://github.com/apache/echarts/blob/master/src/visual/aria.ts), [English](https://github.com/apache/echarts/blob/master/src/i18n/langEN.ts) | Tool source | Line, bar | seen |
| ApexCharts | [Docs](https://apexcharts.com/docs/options/chart/#accessibility), [source](https://github.com/apexcharts/apexcharts.js/blob/main/src/modules/accessibility/KeyboardNavigation.js) | Tool; source | Line, bar | seen |
| AnyChart accessibility | [Docs](https://docs.anychart.com/Common_Settings/Accessibility/Settings), [API](https://api.anychart.com/anychart.core.utils.ChartA11y) | Tool | Cartesian | seen |
| Syncfusion EJ2 | [Docs](https://ej2.syncfusion.com/javascript/documentation/chart/accessibility), [chart](https://github.com/syncfusion/ej2-javascript-ui-controls/blob/master/controls/charts/src/chart/chart.ts), [series](https://github.com/syncfusion/ej2-javascript-ui-controls/blob/master/controls/charts/src/chart/series/chart-series.ts), [markers](https://github.com/syncfusion/ej2-javascript-ui-controls/blob/master/controls/charts/src/chart/series/marker.ts) | Tool; source | Line, bar | seen |
| Kendo jQuery | [Docs](https://www.telerik.com/kendo-jquery-ui/documentation/controls/charts/accessibility/overview), [keyboard](https://www.telerik.com/kendo-jquery-ui/documentation/controls/charts/accessibility/key-nav) | Tool | Line, bar | seen |
| DevExtreme | [Policy](https://js.devexpress.com/react/documentation/guide/common/accessibility/), [aggregation](https://js.devexpress.com/react/documentation/guide/ui_components/chart/data_aggregation/) | Tool | Line, bar, Gantt; inaccessible | seen |
| FusionCharts Gantt | [Docs source](https://github.com/fusioncharts/dev_centre_docs/blob/master/chart-guide/standard-charts/gantt-chart.md) | Tool; example | Timeline/Gantt | seen |

# What descriptions say

- **Line/bar:** amCharts optionally gives chart label → series name → count → first/last (XY) → highest → lowest; legend items repeat each series summary. Example: “Values: 30. From Jan 01, 2025 (100) to Jan 30, 2025 (158).” Columns require developer-provided labels. Syncfusion defaults: title + `Syncfusion interactive chart.`; series name/type/count; marker `x: y, seriesName` (illustrative: `Jan 1: 100, North`). Apex emits `seriesName: value, category` (or series/value); its chart description is developer-supplied. AG gives title/series count → subtitle/footnote → tooltip per point; example: “chart, Fuel Expenditure by Quarter, 3 series.” Kendo documents a chart root named via `aria-roledescription` (example: “Sales by year”), not a statistical summary.
- **Pie/other:** ECharts gives title/type/series, then items in order: “the data of Direct Visit is 335,the data of Mail Marketing is 310.” Its source’s English template says `the data for {name} is {value}`. amCharts pie: count, highest, lowest; percentages when available.
- **Timeline/Gantt:** amCharts announces editable bars’/milestones’/grips’ dates or progress; read-only bars/milestones are `img`. FusionCharts offers developer-authored tooltip macros: `$processName{br}$label starting date $start{br}$label ending date $end`. DevExtreme lists Chart and Gantt as inaccessible. No flame-chart descriptions found.

# Long series and many items

ECharts defaults to **first 10 series** and **first 10 data items per series**, configurable separately; it never selects extrema/averages, and says “The first {displayCnt} items are:”. It warns that listing all scatter points can become too long; `aria.description` can replace it. AnyChart uses **count + first + last for >20 X categories**; zoomed ordinal axes report visible count/first/last. AG recommends a table for large datasets but exposes every datum as text. amCharts offers summary plus hidden table of every value; no five-part averages or threshold documented. DevExtreme supports visual aggregation by axis intervals (including days), pixels or categories, for performance/readability—not spoken summaries.

# Length and layout

amCharts separates short `ariaLabel` from longer `ariaDescription`; summary/table coexist. AG separates name from subtitle/footnote, with focusable data elements; no word limit. ECharts puts everything into one root `aria-label`; manual text replaces it. Kendo uses one focusable wrapper, arrow-navigating points/legend via `aria-activedescendant`. No source establishes a global 100-item cap or one-line-per-series layout.

# Numbers, dates and lengths of time

amCharts formats values using value-axis tooltip/number format, dates using date-axis tooltip/base-interval format: `Jan 01, 2025`, `14:00 - Jan 01, 2025`, `Jan, 2025`, `2025`. Apex uses visible tooltip/axis formatters. ECharts joins raw dimensions with `, `. FusionCharts allows input/output date formats; amCharts Gantt sliders announce dates/progress, stepping one day by default, skipping weekends/holidays. No speech-pronunciation tests found.

# Evidence from readers

No participant study or blind-reader account found. AG reports manual testing with VoiceOver, NVDA, JAWS and Windows Narrator, accessibility-tree inspection and axe; no participant counts or comparisons. Kendo reports Firefox/NVDA, Chrome/JAWS, Edge/JAWS and axe; no counts or comparisons. Syncfusion reports automated accessibility-checker/axe testing; no participants or outcomes. No source says which facts blind people preferred.

# Against the draft

- **P1:** amCharts/AG support short identity plus longer detail; AG includes series count (moderate support).
- **P2:** amCharts’ custom-description example: “Marketing spending doubled in the third quarter, while other departments stayed flat.” Apex’s example also interprets above-target performance; neither is automatic or reader evidence (weak counterevidence).
- **P3:** amCharts emits first/last for XY, including 30 values; not five-part averages (moderate counterevidence to exclusivity).
- **P4:** amCharts gives highest/lowest with locations, highest first (moderate support for facts, not order).
- **P5/P6:** ECharts’ configurable 10 per series, not global 100; AnyChart’s 20 X categories (moderate counterevidence to universality).
- **P7:** amCharts/Syncfusion separate series labels; ECharts concatenates into one root label (weak mixed evidence).
- **P8/P9:** amCharts Gantt supports dates/progress and nested task names; Fusion supports task starts/ends/milestones. No state totals, longest spans or flame failure summaries.
- **P11:** AG legend includes “Press Space or Enter to toggle visibility”; amCharts gives navigation guidance (weak qualification).
- **P12:** AG/amCharts/ECharts generated text does not compare series (weak support).

# Anything surprising

- ECharts labeling is opt-in (ECharts 5 requires explicit component import); AG/AnyChart/Apex default accessibility on; amCharts’ summary is opt-in.
- AG’s VPAT calls every datum exposed as text the complex-image long description; a table is optional. amCharts recommends summary plus table as complementary.
