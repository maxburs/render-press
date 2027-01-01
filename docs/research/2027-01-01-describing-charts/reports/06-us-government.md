# US federal and state government: chart descriptions

## Sources

| Name | Link | Kind | Charts covered | Evidence |
|---|---|---|---|---|
| GSA, Section508.gov alternative text | [Charts, Graphs, and Diagrams](https://www.section508.gov/create/alternative-text/#charts-graphs-and-diagrams) | Guideline | Bar, scatter, flow/organization diagrams | seen |
| USWDS data visualizations | [Guidance and worked examples](https://designsystem.digital.gov/components/data-visualizations/) | Guideline/practice | Line, bar | seen |
| Digital.gov, accessibility for visual designers | [Data visualizations](https://digital.gov/guides/accessibility-for-teams/visual-design/#data-visualizations) | Guideline | General graphs | seen |
| CDC COVE, line chart | [Line chart guidance and examples](https://www.cdc.gov/cove/data-visualization-types/line-chart.html) | Tool/practice | Line | seen |
| CDC COVE, bar chart | [Bar chart guidance](https://www.cdc.gov/cove/data-visualization-types/bar-chart.html) | Tool/practice | Bar | seen |
| CDC COVE, data table panel | [Configuration documentation](https://www.cdc.gov/cove/documentation/data-table-panel.html) | Tool | All COVE chart types except listed exclusions | seen |
| CDC COVE, general panel | [Text configuration](https://www.cdc.gov/cove/documentation/general-panel.html) | Tool | All COVE chart types | seen |
| CDC COVE, standard chart configuration | [Published example JSON](https://www.cdc.gov/cove/examples/Line_Chart_Viz.json) | Tool output/configuration | Line | seen |
| Census Bureau, population graphic | [Publication and graphic](https://www.census.gov/library/visualizations/2026/demo/natural-increase-sustains-growth.html) | Practice | Population-change graphic; chart subtype not verified | seen |
| EIA, natural gas exports | [Today in Energy article](https://www.eia.gov/todayinenergy/detail.php?id=68664) and [chart SVG](https://www.eia.gov/todayinenergy/images/2026.12.29/main.svg) | Practice | Time-series chart | seen |
| NASA, global temperature | [Earth indicator](https://science.nasa.gov/earth/explore/earth-indicators/global-temperature/) | Practice | Line; accompanying map animation | seen |
| Massachusetts Department of Public Health | [Respiratory illness dashboard](https://www.mass.gov/info-details/respiratory-illness-reporting) | Practice | Dashboard graphs (subtypes not verified) | seen |
| Washington WaTech | [Digital Accessibility Standard](https://watech.wa.gov/policies/digital-accessibility-standard) | Guideline | Not chart-specific | seen |
| SSA, Alternative Text Guide | [PDF linked by GSA](https://www.ssa.gov/accessibility/files/SSA_Alternative_Text_Guide.pdf) | Guideline | Unknown | unverified: HTTP 403 |

## What descriptions say

- **Line:** USWDS gives a comparison first: “Search interest in Franklin D. Roosevelt has been consistently higher than Theodore Roosevelt.” It explains the index (100 = peak; 50 = half; 0 = insufficient data), then gives seven dates. NASA starts: “The 10 most recent years are the warmest on record”; then annual anomalies (1.19 °C / 2.14 °F), baseline 1951–1980, record year and comparison, and data link. EIA’s alt: “Quarterly U.S. pipeline natural gas exports to Mexico (Jan 2015-Sep 2026)”; adjacent prose gives record 7.6 Bcf/d, fourth consecutive record summer, then historical comparisons.
- **Bar:** GSA: chart type, subject and days; trend and peak; optionally, all day/category values in a linked table. Example: “Bar chart of event sales for Monday through Friday.” USWDS says Great Smoky Mountains was most visited “by more than a factor of two,” then gives five rows. CDC suggests removing/adjusting an obscuring outlier, splitting the chart, or changing chart type.
- **Timeline/flame:** No opened source described state histories or nested spans. GSA’s diagrams are flow/organizational, not these kinds.

## Long series and many items

No source gave 10-item, 100-item, or five-part averaging thresholds. USWDS gives 7 dates / 5 bars as full tables plus summaries; a table alone is not an equivalent narrative, and complex data may need a specialized tool. COVE’s line example has a configurable last-30-days default for its brush slider, not a description threshold. EIA uses calendar quarters; NASA’s five-year running average applies to a map animation, not a line description.

## Length and layout

GSA: short alt; for detailed graphics add a link beneath the image to a longer description/data table; avoid repeating main text. Digital.gov: brief overall trend, clearly labeled variables, complementary table. COVE: title/message above, citation below the chart, footnotes below the table; large tables can collapse, and data may be hidden only if presented elsewhere. The standard example configures an initially collapsed table, CSV download and descending date sort; caption and legend description are empty. No spoken line/sentence limit found.

## Numbers, dates and lengths of time

NASA gives both temperature units; EIA spells out “billion cubic feet per day” in the chart and explains `1Q15` as first quarter of 2015. COVE’s [Columns Panel](https://www.cdc.gov/cove/documentation/columns-panel-charts.html) configures prefixes, suffixes, rounding and commas for four or more digits; its [Date Axis Panel](https://www.cdc.gov/cove/documentation/date-category-axis-panel.html) allows separate axis/table/hover formats. No source tested speech pronunciation or duration wording.

## Evidence from readers

No source reports participant counts, number blind, comparisons or measured outcomes. COVE’s [About page](https://www.cdc.gov/cove/about/index.html) calls its visualizations “user-tested” and “508-compliant,” without test design or numbers. Massachusetts offers “Skip this data visualization presentation” and a data download; that demonstrates an alternative, not measured preference.

## Against the draft

- **P1 supported, moderately:** GSA starts with chart type; USWDS gives context and summary before data. GSA’s short/long split supports a short entry point, not a fixed sentence.
- **P2 strongly opposed:** GSA, USWDS and Digital.gov recommend trends/relationships/intent; USWDS says not to leave readers guessing at the conclusion.
- **P3 untested:** no equal-part average evidence; calendar quarters and a 30-day slider differ.
- **P4 supported, weakly:** examples identify peaks/records; no universal requirement or fixed position.
- **P5/P6 untested:** no thresholds; USWDS distinguishes simple/complex without counts.
- **P12 strongly opposed:** USWDS compares lines and bars; GSA asks for relationships.

## Anything surprising

- COVE’s standard example leaves configurable descriptions empty; documentation says those are author-entered, not automatically narrated.
- EIA’s SVG has no `<title>` or `<desc>`; its HTML `alt` is only a title/range, while the detailed interpretation is ordinary adjacent prose.
- Census’s linked graphic has title-only alt and no on-page long description seen; linked PDF accessibility unverified.
