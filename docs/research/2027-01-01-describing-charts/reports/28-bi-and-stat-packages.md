# BI and statistical packages

## Sources

| Name | Link | Kind | Charts covered | Evidence |
|---|---|---|---|---|
| Tableau Summary Card | [Help](https://help.tableau.com/current/pro/desktop/en-us/inspectdata_summary.htm) | tool | selected marks | seen |
| Tableau Data Stories: types | [Help](https://help.tableau.com/current/pro/desktop/en-us/data_stories_story_types.htm) | tool | line/bar/pie/scatter | seen |
| Tableau Data Stories: analytics | [Help](https://help.tableau.com/current/pro/desktop/en-us/data_stories_analytics.htm) | tool | line/bar/scatter/pie | seen |
| Tableau Data Stories: layout | [Narrative](https://help.tableau.com/current/pro/desktop/en-us/data_stories_narrative.htm); [display](https://help.tableau.com/current/pro/desktop/en-us/data_stories_display.htm) | tool | line/bar | seen |
| Tableau Data Stories: retirement | [Overview](https://help.tableau.com/current/pro/desktop/en-us/data_stories.htm); [creation](https://help.tableau.com/current/pro/desktop/en-us/data_stories_create.htm) | tool | line/bar/pie/scatter | seen |
| Tableau Data Guide | [Help](https://help.tableau.com/current/pro/desktop/en-us/data_guide.htm) | tool | dashboard/viz/mark | seen |
| Tableau accessibility | [Help](https://help.tableau.com/current/pro/desktop/en-us/accessibility_create_view.htm) | guideline | bar/line/scatter | seen |
| Qlik Insight Advisor | [Visualizations](https://help.qlik.com/en-US/cloud-services/Subsystems/Hub/Content/Sense_Hub/Insights/insight-advisor-create-visualizations.htm); [language](https://help.qlik.com/en-US/cloud-services/Subsystems/Hub/Content/Sense_Hub/Insights/insight-advisor-natural-language.htm) | tool | bar/line/time | seen |
| SAS Accelerator | [Support](https://support.sas.com/software/products/graphics-accelerator/) | tool | bar/line/time/other | seen |
| SAS graph view | [View](https://documentation.sas.com/api/docsets/gracclug/1.0/content/p18jiwnztpcoz9n11vca4b8qqzch.htm?locale=en); [quick start](https://documentation.sas.com/api/docsets/gracclug/1.0/content/n0qftyr2bewa49n1f8h5dt28uucp.htm?locale=en) | tool | line/time; bar | seen |
| SAS sample SVGs | [Samples](https://support.sas.com/software/products/graphics-accelerator/samples/index.html) | tool | bar/line/pie | seen |
| IBM SPSS accessibility | [JAWS](https://www.ibm.com/docs/api/v1/content/SSLVMB_30.0.0/statistics_mainhelp_ddita/spss/base/access_blind_main.html?lang=en); [output](https://www.ibm.com/docs/api/v1/content/SSLVMB_30.0.0/statistics_mainhelp_ddita/spss/base/access_issues_viewer.html?lang=en) | tool | charts; tables | seen |
| Desmos | [Audio Trace](https://help.desmos.com/hc/en-us/articles/37064105800333-Audio-Trace); [API](https://www.desmos.com/api/v1.11/docs/index.html#document-accessibility); [speech](https://help.desmos.com/hc/en-us/articles/4404860698253-Introduction-to-Accessibility-Features) | tool | function graphs | seen |
| Wolfram|Alpha | [Statistics](https://www.wolframalpha.com/examples/mathematics/statistics); [plotting](https://www.wolframalpha.com/examples/mathematics/plotting-and-graphics) | tool | function plots/statistics | seen |
| Stata graphics | [Features](https://www.stata.com/features/publication-quality-graphics/) | tool | line/bar/other | seen |

All positive claims below are **seen**; explicitly marked limitations are **unverified**.

## What descriptions say

- **Line/time:** Tableau Data Stories: average/count, min/max with dates, change and final direction, largest percentage/absolute changes, correlations, cycles/segments, slope/prediction. Example: “Average Sales was $47,858 across all 48 months.” SAS: plot type, title, axis labels/ranges/types/scales, optional statistic, layout/point count. Sample SVG: “Series plot showing International Air Travel.”
- **Bar:** Tableau: total/count, dimension drivers, mean/median/skew, concentration, clusters, outliers. Example: “Total Sales is $2.3 million across all 17 products.” Qlik’s documented real output: total “21.9M,” top member/share, then “The top 9 Manager represents 78.3% of Sales.” It gives these only when a matching result exists. SAS SVG: “Bar chart showing Cars by Make.”
- **Other:** Tableau Summary Card: sum, average, minimum, maximum, median, count. Data Guide separates dashboard/viz/mark; lists fields, filters, sorting, outliers. Desmos separately describes points, curves and axes; default canvas text includes layout, bounds and visible features. SPSS says charts are **not** screen-reader accessible; pivot tables/text are. Wolfram advertises numeric summaries and plotting; generated chart prose **unverified**. Stata documents construction, not automatic narration (**unverified**). No verified timeline/flame output.

## Long series and many items

Tableau recommends **≤1,000 points** for Data Stories; there is no hard data-size limit, but generation times out at **45 seconds**. Segments below a configured change threshold and trends below a configured confidence threshold are omitted; predictions require ≥30 linear points. SAS previews the first **20 rows**; CSV is separate. Tableau accessibility recommends under **1,000 marks** for browser rendering and shows a simpler **<100**-mark example; neither is a spoken-list limit. Qlik’s “top 10” is a query example, not a listing limit; its search scans the first 100,000 field values.

## Length and layout

Tableau allows bullets/paragraphs, high/low verbosity, viewer-controlled verbosity, hidden/reordered sentences and configurable maximum drilldowns; lowest-ranked drilldowns are dropped first. SAS separates summary and table; if sound is unsupported it shows only those. Tableau accessibility recommends precise names and removing redundancies. Desmos has separate shortcuts for point, curve and axes.

## Numbers, dates and lengths of time

Tableau examples: **$47,858**, **+1,132%**, **$2.3 million**, **$902 per month**, month/year dates, and “three” for a cycle count. Qlik: **21.9M**, **78.3%**. SAS documents range/type/scale, not speech formatting. Desmos says it speaks “cosine” rather than “cos” and “x squared” rather than “x superscript 2.” No verified elapsed-time abbreviation guidance.

## Evidence from readers

No participant study found; no blind-reader counts, comparisons or task results reported. IBM says SPSS was tested with JAWS, without participant counts or chart-task results. Desmos/SAS describe reader interactions, not evaluations.

## Against the draft

- **P1/P4 — supports:** SAS includes type/title, axes and count; Tableau locates min/max in its real line example.
- **P2 — strong counterexample:** Tableau’s fixed rules generate trend words, correlations and interpretation, gated by thresholds; no evidence blind readers preferred them. **P3 — alternative:** largest percentage/absolute changes, cycles, slope and predictions; no evidence for or against five equal-part averages.
- **P5/P6 — weak/indirect:** Tableau’s <100 example and SAS’s 20 rows are not spoken enumeration thresholds. **P7 — against a universal one-line rule:** Tableau permits paragraphs/bullets/reordering; SAS separates panes.
- **P10 — weak support:** Tableau/Qlik use compact numbers and separators; no evidence here about hearing them.
- **P12 — strong counterexample:** Tableau compares series and ranks category drivers; Qlik reports top member/share and top-nine concentration.

## Anything surprising

- Tableau Data Stories was **rules-based, not generative AI**, and retired January 2025; Pulse is its different, AI-powered successor.
- SAS separates text, table, sound and low-vision visualization; some plot types support description but not sound.
- Tableau lets screen readers announce mark metadata by default or customized tooltip text instead.
