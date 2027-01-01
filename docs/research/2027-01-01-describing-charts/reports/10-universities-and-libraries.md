## 1. Sources

| Name | Link | Kind | Charts covered | Evidence |
|---|---|---|---|---|
| University of Technology Sydney, Education Express | [Write alternative text for graphs, charts and diagrams](https://educationexpress.uts.edu.au/collections/accessible-practice-for-maths-and-diagrams/resources/write-alternative-text-for-graphs-charts-and-diagrams/) | Guideline, worked examples | Line, bar, other | seen |
| Stanford University IT | [Illustrations, graphs, and charts](https://uit.stanford.edu/accessibility/learn-about/images/image-informative/image-complex) | Guideline, worked examples | Line, other | seen |
| Penn State Accessibility | [Charts](https://accessibility.psu.edu/images/charts/) | Guideline, worked examples | Line, bar | seen |
| University of Nevada, Reno | [Making Graphical Data More Accessible](https://www.unr.edu/accessibility/resources/documents/accessible/research-and-publications/strategy-2) | Guideline | Line, bar (generic) | seen |
| UC Berkeley, Digital Accessibility | [Graphs, Charts, and Complex Images](https://dap.berkeley.edu/websites/accessibility-content-editors/images-and-alt-text/graphs-charts-and-complex-images) | Guideline, worked examples | Line, bar, other | seen |
| University of Minnesota | [Alternative Text](https://accessibility.umn.edu/guides-resources/7-core-accessibility-skills/alternative-text) | Guideline | Charts/graphs generically | seen |
| University of Bath, Teaching Hub | [How to create accessible figures and diagrams](https://teachinghub.bath.ac.uk/guide/accessible-maths-diagrams-and-figures-guidance/) | Guideline | Line, bar, other | seen |
| University of Bath, Teaching Hub | [Writing alt-text](https://teachinghub.bath.ac.uk/guide/writing-alt-text/) | Guideline | Charts/graphs generically | seen |
| University of Washington | [Images](https://www.washington.edu/accesstech/guide/images/) | Guideline | Charts/graphs generically | seen |
| University of Lincoln | [How can I create accessible Tables and Graphs?](https://unihelp-guides.lincoln.ac.uk/digital-service/how-can-i-create-accessible-tables-and-graphs/) | Guideline, worked examples | Bar | seen |
| Illinois Institute of Technology, library | [Writing Alt Text](https://guides.library.iit.edu/c.php?g=1535610&p=11510548) | Guideline | Charts generically | seen |
| LibreTexts, open educational resource library | [Accessibility Guide for H5P Timeline](https://commons.libretexts.org/insight/accessibility-guide-for-h5p-timeline) ([primary JSON](https://commons.libretexts.org/api/v1/kb/page/slug/accessibility-guide-for-h5p-timeline)) | Guideline, tool assessment | Timeline (historical events) | seen |

## 2. What descriptions say

- **Line:** UTS gives title, series, axis labels/ranges/increments, then start, turning points and recovery, followed by a table. Example: “Exports … drops to 15 million in 2021 then rises to 34 million in 2022.” Stanford gives comparison and seasonal peak: “hotter in Sacramento during the summer, peaking around July, but warmer in Los Angeles during the winter.” Penn describes Mac declining and Windows/Linux increasing. **seen** [UTS, Stanford, Penn].
- **Bar:** UTS gives title, measure, countries/years, trend and table; Penn names categories and compares regions; Lincoln gives identification and a caption with endpoints and trend: “Student average marks increased steadily from 43% in AY 17/18 to 64% in AY 19/20.” **seen** [UTS, Penn, Lincoln].
- **Timeline:** LibreTexts assesses accessibility, not prose: dates are level-2 headings; events are level-3; duplicated event titles at the end are timeline markers and can confuse readers. No worked Gantt or flame-chart description was found. **seen** [LibreTexts]; absence is a search finding.

## 3. Long series and many items

- UTS lists seven coordinate points and supplies tables with 10 years × 2 lines and 5 years × 4 countries. Penn recommends summary plus exact table; Nevada suggests aggregation without specifying how. No source establishes 10, 100, or five-part averages. **seen** [UTS, Penn, Nevada].

## 4. Length and layout

- Short identification plus nearby/linked detail is repeated. Berkeley: under 150 characters for alt text; longer plain text “as detailed as necessary.” IIT, Minnesota and Bath: 1–2 sentences; Stanford: excessively long alt text cannot be navigated freely. **seen** [Berkeley, IIT, Minnesota, Bath, Stanford].
- Lincoln orders longer descriptions: overview, data, presentation; UTS uses bullets/line breaks; Washington suggests headings, lists and tables. **seen** [Lincoln, UTS, Washington].

## 5. Numbers, dates and lengths of time

- UTS prints units, years and exact values; it suggests spelling the comma between X–Y coordinates when important. Lincoln uses academic years and percentages. No speech tests for dates, thousands separators, `ms` or compact durations. **seen** [UTS, Lincoln].

## 6. Evidence from readers

- No reader study or first-person blind-reader account was found: no participant or blind-participant counts, comparisons or measured outcomes. LibreTexts reports potential screen-reader confusion without numbers. **seen** [LibreTexts]; absence is a search finding.

## 7. Against the draft

- **P1 supported, strong:** short identifier/summary plus long description/table; key trends can belong in the short description. **seen** [Nevada, Washington, Stanford, Berkeley].
- **P2 opposed, strong:** UTS, Penn, Stanford and Lincoln use trend language; Nevada recommends describing conclusions/calculations. Bath urges objective, observable descriptions, not assumptions. **seen** [all named].
- **P3 not supported:** no equal-part averaging; UTS uses turning points/tables, Stanford a seasonal summary. **seen** [UTS, Stanford].
- **P4 weakly supported:** Stanford names a peak and UTS turning points; no universal min/max rule. **seen** [Stanford, UTS].
- **P5/P6 unsupported:** no threshold/rationale for 10/100; UTS gives seven points and larger tables. **seen** [UTS].
- **P7 partly opposed:** sentences, bullets and overview/data/presentation; no one-line-per-series rule. **seen** [IIT, UTS, Lincoln].
- **P8/P9:** no duration totals, longest spans or nested-span prose; LibreTexts distinguishes date/event/marker headings only. **seen** [LibreTexts].
- **P10:** UTS labels units and may spell coordinate commas; no speech test for draft date/duration formats. **seen** [UTS].
- **P11 partly supported:** UTS/IIT omit styling unless meaningful; Lincoln separately offers presentation detail. **seen** [UTS, IIT, Lincoln].
- **P12 opposed, strong:** Stanford compares cities; Penn regions; Nevada recommends describing relationships. **seen** [Stanford, Penn, Nevada].

## 8. Anything surprising

- Bath says tabulating a huge scatterplot with weak correlation may not be meaningful; it suggests tactile graphics, not for lines/bars specifically. **seen** [Bath figures].
- Penn distinguishes charts (trends) from tables (exact data); several guides recommend both. **seen** [Penn, UTS, Stanford].
