# Microsoft: charts described in words

## 1. Sources

**Seen** means I opened the documentation or source and read the relevant passage. Examples are from documentation, not independently run output.

|Name|Link|Kind|Charts covered|Status|
|---|---|---|---|---|
|Power BI: design for accessibility|[Microsoft Learn](https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-accessibility-creating-reports)|Guideline/tool|Line, bar, other|seen|
|Power BI: consume reports|[Microsoft Learn](https://learn.microsoft.com/en-us/power-bi/explore-reports/desktop-accessibility-consuming-tools)|Tool|Power BI visuals|seen|
|Power BI: custom Smart Narrative|[Microsoft Learn](https://learn.microsoft.com/en-us/power-bi/visuals/power-bi-visualization-smart-narrative)|Tool/practice|Line, scatter|seen|
|Power BI: narrative with Copilot|[Microsoft Learn](https://learn.microsoft.com/en-us/power-bi/create-reports/copilot-create-narrative)|Tool|Selected visuals/pages|seen|
|Microsoft 365: effective alt text|[Microsoft Support](https://support.microsoft.com/en-us/accessibility/office-accessibility/everything-you-need-to-know-to-write-effective-alt-text)|Guideline/practice|Bar, pie, flow|seen|
|PowerPoint accessibility|[Microsoft Support](https://support.microsoft.com/en-us/accessibility/powerpoint/make-your-powerpoint-presentations-accessible-to-people-with-disabilities)|Guideline/tool|Charts generally|seen|
|Excel: Analyze Data|[Microsoft Support](https://support.microsoft.com/en-us/excel/analyze-data-in-excel)|Tool/practice|Line, scatter, donut|seen|
|Excel: chart labels with screen readers|[Microsoft Support](https://support.microsoft.com/en-us/accessibility/excel/use-a-screen-reader-to-add-a-title-data-labels-and-a-legend-to-a-chart-in-excel)|Guideline/tool|Bar, others|seen|
|Fluent UI: LineChart source|[GitHub](https://github.com/microsoft/fluentui/blob/master/packages/charts/react-charting/src/components/LineChart/LineChart.base.tsx#L1913-L1936)|Tool/source|Line|seen|
|Fluent UI: VerticalBarChart source|[GitHub](https://github.com/microsoft/fluentui/blob/master/packages/charts/react-charting/src/components/VerticalBarChart/VerticalBarChart.base.tsx#L1184-L1200)|Tool/source|Bar/column|seen|
|Fluent UI: CartesianChart source|[GitHub](https://github.com/microsoft/fluentui/blob/master/packages/charts/react-charting/src/components/CommonComponents/CartesianChart.base.tsx#L1002-L1028)|Tool/source|Line/bar/other|seen|
|WinUI experimental Chart|[Microsoft Learn](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/chart#make-a-chart-accessible)|Guideline/tool|Line, bar, area|seen|
|Narrator: rich image descriptions|[Microsoft Support](https://support.microsoft.com/en-us/accessibility/windows/copilot/frequently-asked-questions-about-rich-image-descriptions)|Tool/practice|Charts/graphs|seen|
|Narrator: reading text|[Microsoft Support](https://support.microsoft.com/en-us/accessibility/windows/narrator/chapter-4-reading-text)|Tool|Spoken text|seen|
|Windows: accessible names/descriptions|[Microsoft Learn](https://learn.microsoft.com/en-us/windows/apps/design/accessibility/basic-accessibility-information#accessible-description-optional)|Guideline|Charts as images|seen|

## 2. What descriptions say

- **Line, seen:** Fluent's SVG region gives title (if supplied), chart type and line count, then X and Y axes (defaults: categories, time or values). Each line region gives legend, ordinal, total and point count; each point defaults to X, legend and Y. WinUI's worked example: “Profit rises from 18 in January to 52 in June.”
- **Bar, seen:** Fluent gives title, `Vertical bar chart with n bars` (plus `and 1 line` if present), then axes. Points give X, optional legend, Y; an overlaid line is optional. Office's worked example: “In July, sales for brand A surpassed sales for brand B and kept increasing throughout the year.” It rejects merely saying “A bar chart showing sales over time.”
- **Other, seen:** Power BI's sample scatter narrative identifies highest revenue per transaction and highest transaction count, then expected range: most cities produce less than $45 per transaction and fewer than 10 transactions. No timeline or flame-chart description was found.

## 3. Long series and many items

**Seen:** Fluent's line implementation generates point labels individually; no ten/100 cutoff was found. Power BI custom narratives cap **four summaries per visual, 16 per page**, not data points. Excel offers user-selected fields and sum/average by year, not fixed-part averaging. WinUI recommends accessible table/list/text when exact values matter; the experimental control exposes no individual plotted points.

## 4. Length and layout

**Seen:** Power BI limits author-entered alt text to **250 characters**; screen readers announce title and visual type separately. Accessible `Show data` is `Alt+Shift+F11`; opening it from the header instead shows a table that is **not** screen-reader compatible. `Ctrl+Shift+F11` toggles `Show visuals as tables`. Office says a sentence or two, often a few words. Windows recommends a concise accessible name and optional detail; Narrator normally reads that detail **on demand** (`CapsLock+F`). Narrator can reread by paragraph, line, sentence, word or character.

## 5. Numbers, dates and lengths of time

**Seen:** Fluent uses custom X/Y callout strings when supplied; otherwise numeric Y is interpolated directly and date X uses culture/UTC-aware formatting. Smart Narrative allows currency, decimal places and thousands separators. Narrator's default punctuation mode uses natural pauses instead of speaking most punctuation; users can change it. No chart-specific spoken test of `4 d 8 h`, `12 min 41 s`, `842 ms` or `Nov 7` was found.

## 6. Evidence from readers

**Seen:** Excel says it tested Narrator, JAWS and NVDA, without participant counts, blind-participant counts, comparisons or outcome metrics. Legends help identify greatest discrepancies. Narrator's rich-image FAQ reports human-expert judgments and LLM-assisted scoring for accuracy, completeness, relevance and usefulness, including charts/graphs; no counts or numerical outcomes. It warns chart data can be inaccurate. The AI feature was, at publication, limited to Snapdragon Copilot+ PCs in Windows Insider.

## 7. Against the draft

- **P1, seen, moderate support:** Fluent/Power BI identify title/type/count and Fluent adds axes; default title does not include date range.
- **P2/P12, seen, strong opposition:** Office asks for insights, brand comparisons and continued increase; Excel identifies “steady trend” and outliers; WinUI says “rises”; Smart Narrative highlights trends and highest measures. Guidance/examples, not reader preference data.
- **P3, seen, no support:** Excel offers year-based sum/average, not five equal parts; no weekly-cut test found.
- **P4, seen, partial support:** Excel ranks significantly larger items and highlights outliers; Smart Narrative selects highest values and expected range. No requirement for both extrema or their locations.
- **P5/P6, seen, no support:** Fluent labels individual points without a ten/100 cutoff; Power BI's 4/16 and 250-character limits are different units.
- **P7, seen, partial support:** Fluent groups lines and enables point navigation; no one-prose-line rule. Windows/Power BI distinguish short identification from detail.
- **P10, seen, weak opposition:** Fluent dates follow culture/UTC; Smart Narrative permits currency/decimal/separator formatting, not four-digit rounding.
- **P11, seen, qualification:** Power BI's example uses color as data: “Net user satisfaction by color of product sold, further broken down by product class.”

## 8. Anything surprising

- **Seen:** Power BI warns against static specific data points in alt text when data changes; DAX measures can provide dynamic alt text.
- **Seen:** PowerPoint auto-generates alt text for photos, stock images and icons; charts, SmartArt, screenshots and shapes need manual alt text. Office's general AI-alt-text guidance names inserted pictures, not chart data. Narrator warns its AI may misread chart data.
