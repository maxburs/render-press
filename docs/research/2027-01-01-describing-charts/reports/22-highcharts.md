# Highcharts

## Sources

All **seen**: opened documentation, code, samples or first-person account. “Tool” includes implementation, demos/tests; not reader experiments.

|ID|Name/link|Kind|Charts covered|Mark|
|---|---|---|---|---|
|S1|[Accessibility module](https://www.highcharts.com/docs/accessibility/accessibility-module)|Guideline/tool|Line, bar/column, other|seen|
|S2|[Advanced configuration](https://www.highcharts.com/docs/accessibility/configure-the-accessibility-module)|Guideline/tool|Line, bar/column|seen|
|S3|[Feature overview](https://www.highcharts.com/docs/accessibility/accessibility-module-feature-overview)|Guideline/tool|Line, bar, other|seen|
|S4|[Accessibility defaults](https://raw.githubusercontent.com/highcharts/highcharts/master/ts/Accessibility/Options/A11yDefaults.ts)|Tool/source|Line, bar, other|seen|
|S5|[Series/point describer](https://raw.githubusercontent.com/highcharts/highcharts/master/ts/Accessibility/Components/SeriesComponent/SeriesDescriber.ts)|Tool/source|Line, bar, timeline, other|seen|
|S6|[Language defaults](https://raw.githubusercontent.com/highcharts/highcharts/master/ts/Accessibility/Options/LangDefaults.ts)|Tool/source|Line, bar, other|seen|
|S7|[Chart/axis utilities](https://raw.githubusercontent.com/highcharts/highcharts/master/ts/Accessibility/Utils/ChartUtilities.ts)|Tool/source|Line, bar, timeline|seen|
|S8|[Accessibility option tests](https://raw.githubusercontent.com/highcharts/highcharts/master/samples/unit-tests/accessibility/accessibility-options/demo.js)|Tool/tests|Line, other|seen|
|S9|[Datetime tests](https://raw.githubusercontent.com/highcharts/highcharts/master/samples/unit-tests/accessibility/datetime/demo.js)|Tool/tests|Line/time|seen|
|S10|[Sparkline source](https://raw.githubusercontent.com/highcharts/highcharts/master/samples/highcharts/accessibility/accessible-sparklines/demo.js)|Tool/demo|Line/time|seen|
|S11|[Accessible line: HTML](https://raw.githubusercontent.com/highcharts/highcharts/master/samples/highcharts/accessibility/accessible-line/demo.html) / [JS](https://raw.githubusercontent.com/highcharts/highcharts/master/samples/highcharts/accessibility/accessible-line/demo.js)|Tool/demo|Line/time|seen|
|S12|[Timeline documentation](https://www.highcharts.com/docs/chart-and-series-types/timeline-series) / [demo](https://www.highcharts.com/demo/highcharts/timeline)|Guideline/tool/demo|Timeline (events)|seen|
|S13|[Gantt demo](https://www.highcharts.com/demo/gantt/project-management)|Tool/demo|Gantt (tasks)|seen|
|S14|[Gantt source](https://raw.githubusercontent.com/highcharts/highcharts/master/ts/Series/Gantt/GanttSeries.ts)|Tool/source|Gantt|seen|
|S15|[Elsevier collaboration/blind tester](https://www.elsevier.com/connect/making-charts-accessible-for-people-with-visual-impairments)|Practice/account|Line, scientific charts|seen|

## What descriptions say

- **Line/bar/column:** S1–S7: title; chart type and count (single series: points/bars; multiple: series/lines); subtitle; author description; optional sound/table buttons; x/y axes and ranges; annotations. Multi-series example: `NVDA, line 1 of 6 with 8 data points.` (S6/S11). Points: x/category, value, optional author description, series name (multiple or named single series), annotations. S9 asserts `Wednesday, Nov 15, 10:45:12, 1.` Columns are called “Bar chart.” Generic module does not compute trend, extrema or cross-series comparisons (S5–S7); authors can (S10–S11).
- **Timeline:** S12 is events, not state intervals. Event name, label, longer description in data order; dates can be equally spaced or a true datetime axis. Demo customizes `{index}. {point.label}. {point.description}.`; first event: “14 February 2000, first orbiting of an asteroid (433 Eros).” No interval totals, longest span or state aggregation found (S5/S12).
- **Gantt:** S13 customizes task, completion percentage, start/end date, owner and dependency; milestones say “Milestone at” plus date. Example format: `Start {point.x:%Y-%m-%d}, end {point.x2:%Y-%m-%d}.` S14 maps start/end/y, not duration/completion; S5 formats arrays as `key: value`. No flame-chart behavior found.

## Long series and many items

S4/S5/S8: point descriptions stop at **200 per series** (not 201); `>=`, confirmed by a threshold-7 test. `false` disables it; keyboard navigation has a separate threshold, default disabled (S2/S4). The series remains described; no replacement summary, chart-wide cap or five-bin averaging (S4–S7). S2 recommends tables or sonification; `exposeAsGroupOnly` hides points. S10, an author-written demo, computes first/last, min/max and `increased`/`decreased`.

## Length and layout

S1–S3: information region first, then optional table or navigable points; recommend a visible linked description for the main takeaway and deciding whether to explore. S4 defaults to a heading and separate `div`s; S6 ends with `End of interactive chart.` No word/character limit or line-per-series prescription found. Gantt demo uses serialized keyboard navigation (S13).

## Numbers, dates and lengths of time

S6 warns that many screen readers treat space-separated `11 700` as two numbers; accessibility separator defaults to comma. S5 uses configured decimals, then tooltip decimals, otherwise `-1`; value prefix/suffix may come from tooltip. Axis-range dates default to `%Y-%m-%d %H:%M:%S` (S4/S7); point dates default to tooltip formatting (S5/S9); S9’s custom `%H:%M:%S` yields `10:45:12, 1.` Zero-based axis durations choose seconds/minutes/hours/days, with one decimal only for hours/days (S7). No `4 d 8 h` convention found.

## Evidence from readers

S15: eight-month collaboration; two named test users, **one explicitly blind from birth**, the other’s disability unstated. No controlled comparison, task counts, accuracy or timing numbers. The blind tester said chart interaction let them understand relationships independently rather than just receive a description; previously they paid a reader or found a volunteer. The article contrasts old chart text (only labels) with accessible navigation; an external table lacked relationships. Qualitative, not measured. S3 says native screen-reader commands can explore points; S1 reports disabled-user testing without numbers.

## Against the draft

- **P1:** Strong support for type/count/structure first (S1–S7); axes follow optional description/buttons.
- **P2/P12:** S1/S11 encourage author takeaway, cross-series context and trend words; S10 computes “increased/decreased” and endpoints/range. Contradicts strict facts-only/no-comparison as universal, but these are author/demo choices; no comparative reader test.
- **P3/P4:** S10 supports first/last plus min/max, not equal-part averages or extrema locations; S5–S7 do not automatically locate extrema.
- **P5/P6:** S4/S8 contradict 10 and global 100 as defaults; 200 per series is exposure, not summarization.
- **P7:** S4/S6 support series labels but use sentences/navigable groups, not a physical line.
- **P8/P9:** No matching summaries in S12–S14; Gantt gives task dates/dependencies, not state totals/flame hierarchy.
- **P10:** S6 supports comma grouping; S9 supports tooltip date formats, not a fixed compact format.

## Anything surprising

- S10’s `first < last ? 'increased' : 'decreased'` labels equal endpoints “decreased”; a useful caution against naive trend rules.
- S11’s linked author text says “JAWS was the most used screen reader until 2019, when NVDA took over” and explains an outlier; S10’s actual generated education example: `Sessions decreased overall from 2015 to 2020, starting at 178 and ending at 138. Values ranged between 138 and 184.`
- S15 says a separate table can lose relationships and a fixed description can impose another person’s interpretation; freedom to explore mattered to a blind tester.
