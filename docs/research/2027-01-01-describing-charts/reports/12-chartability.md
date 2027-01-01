## Sources

| Name | Link | Kind | Charts covered | Status |
|---|---|---|---|---|
| Chartability workbook v2 | [Workbook](https://chartability.github.io/POUR-CAF/) | Guideline/checklist | Line, bar, stacked bar, scatter, hierarchy; general | seen |
| Chartability: How accessible is my visualization? | [Full EuroVis paper](https://www.frank.computer/chartability/) | Study; practitioner evaluation | Line, bar, dashboard, bespoke visualization | seen |
| Data Visualization Society: A New Vision for Data Viz Accessibility | [Nightingale](https://nightingaledvs.com/visual-accessibility-barriers-change/) | Practice | Map; general charts | seen |
| DVS Accessibility Fireside Chat highlights | [Nightingale](https://nightingaledvs.com/highlights-from-the-dvs-accessibility-fireside-chat/) | Practice; panel account | General | seen |
| Fossheim: An intro to designing accessible data visualizations | [Article](https://fossheim.io/writing/posts/accessible-dataviz-design/) | Practice; checklist | Bar, timeline-like daily routines, other | seen |
| Fossheim: D3 accessible chart tutorial | [Tutorial](https://fossheim.io/writing/posts/accessible-dataviz-d3-intro/) | Practice; source snippets and transcripts | Bar | seen |
| Fossheim: 2020 election chart audit | [Audit](https://fossheim.io/writing/posts/accessible-dataviz-us-elections/) | Practice; audit and real output | Bar, line, map | seen |
| DeMartini: Tableau Accessibility Journey, parts I and II | [I](https://www.datablick.com/blog/2021/2/4/a-tableau-accessibility-journey-part-i), [II](https://www.datablick.com/blog/2021/2/18/a-tableau-accessibility-journey-part-ii-focus-order) | Practice; audit | Line, bar, whisker, small multiples | seen |
| Bokeh accessibility audit (Quansight/Elavsky) | [Summary](https://bokeh-a11y-audit.readthedocs.io/) | Audit | Line, bar, scatter, table | seen |
| Bokeh audit: title, narrative order, apparent features, human-readable values | [Title](https://bokeh-a11y-audit.readthedocs.io/plotting-interface/title-summary.html), [Order](https://bokeh-a11y-audit.readthedocs.io/plotting-interface/narrative-structure.html), [Features](https://bokeh-a11y-audit.readthedocs.io/plotting-interface/visually-apparent-features.html), [Values](https://bokeh-a11y-audit.readthedocs.io/plotting-interface/human-readable.html) | Audit; observed output/failures | Line, bar, scatter, table | seen |

## What descriptions say

- **Line:** Chartability’s worked figure pairs a line chart with a month-by-month table; its narrative is “New Product Launch a Success” rather than “Client Registration Chart.” Bokeh explicitly failed a line chart for not stating that it trends up. **Seen.**
- **Bar:** Fossheim’s election audit reports VoiceOver reading “3 votes, 14 votes, 7 votes” without candidate context (failure); a better example gives “Virgina, 13, Declared Democrat” (spelling as published). FiveThirtyEight’s SVG: “Electoral college vote distribution for Biden, who wins in 89.2% of simulated outcomes.” Fossheim endorses summarizing the outcome rather than every bin, but notes omitted detail. **Seen.**
- **Timeline/flame:** No specific description or threshold found; Chartability illustrates nesting with a treemap, not flame. Fossheim’s routine example depicts daily activities, not state-history descriptions. **Seen** (scope), **unverified** (timeline/flame guidance).

## Long series and many items

Chartability requires explanations of clusters/patterns, aggregation, or division into smaller charts when density is inappropriate; no fixed number, and don’t aggregate away signal. It recommends skippable content and comparing labor across modalities. Bokeh calls 1,000 forward navigations through a scatterplot painful; not a listing threshold. Fossheim says 7 bar points were manageable with separated labels/values, but larger data become harder; she groups each day and value. No five-part average or algorithm specified. **Seen.**

## Length and layout

Chartability: title, description, annotations, then lower-level structures; nested data allow movement between levels and laterally, plus a linear/tabular route. Require a visually available explanation/takeaway and a human-readable table unless summaries/annotations convey all relevant information; a table is not a replacement for the narrative. Reading grade ≤9. Its 5-category recommendation concerns chart complexity, not word/item limits. The paper cites 2–8 sentences (Jung et al.) as literature, not a tested Chartability limit. DVS recommends raw data alongside alt text. **Seen** (the paper’s attribution is **described**).

## Numbers, dates and lengths of time

Chartability contrasts visual “6.5b” with screen-reader wording “six point five billion”; require clear, consistent axis abbreviations and defined metrics/variables. Bokeh flags “Year: 1988.2027845” as unreadable. No tested convention for `ms`, days/hours or dates found. **Seen** for examples; **unverified** for those formats.

## Evidence from readers

Chartability paper: 19 participants/8 environments; 6 publishable interviews (3 data-practitioner novices, 3 accessibility experts); at least 1 explicitly blind expert, another participant’s disability unspecified. All 3 novices reported more confidence and easier auditing; experts’ ratings unchanged; all 6 planned to continue. It evaluated the **audit tool**, not chart-description comprehension. DVS panel: 4 panelists, 1 explicitly blind, requesting comparable access such as a data table for complex data; no controlled comparison. Fossheim: practitioner using VoiceOver, no blind sample/outcomes; real output shows missing context and useful summary. DeMartini: 1 self-described novice, no blind participants; after 5 minutes he could answer neither of 2 questions; 3/10 critical items passed. **Seen.**

## Against the draft

- **P1/P7:** Strong support for structure and title/description before detail; no evidence for one-line-per-series. **Seen.**
- **P2/P12:** Strong opposition to omitting relationships/interpretation: Chartability requires text for apparent trends, clusters, patterns, outliers, comparisons and significant findings; Bokeh failed for omitting an upward trend and 3 scatter clusters. DVS/Fossheim favor meaningful takeaways. Reliability of inferred trends not established. **Seen.**
- **P4:** Outliers/extreme differences required; global min/max and positions not mandated. **Seen**, partial support.
- **P5/P6:** Partial support for summarizing dense data/skipping repeats; no support for 10 or 100. **Seen.**
- **P10:** Supports spoken formatting; no rounding/date/duration convention established. **Seen.**
- **P11:** No-color-alone concerns chart encoding, not banning useful color language; no support for banning contextual explanations. **Seen.**

## Anything surprising

- Bokeh’s 76 evidence documents are not a blind-reader study; its narrative-order test explicitly used a sighted tester with default JAWS settings. **Seen.**
- Chartability warns automated descriptions may not reach meaningful higher levels, and tables alone lack the chart’s narrative. **Seen.**
