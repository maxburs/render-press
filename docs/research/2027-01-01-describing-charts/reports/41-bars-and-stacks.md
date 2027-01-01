# 1. Sources

| Name | Link | Kind | Charts covered | Evidence |
|---|---|---|---|---|
| W3C WAI, Complex Images | https://www.w3.org/WAI/tutorials/images/complex/ | guideline | bar (grouped example) | seen |
| W3C WAI, Long Description Example | https://www.w3.org/WAI/tutorials/images/examples/long-description/ | guideline / real example | bar (grouped) | seen |
| WCAG G92, long description | https://www.w3.org/WAI/WCAG22/Techniques/general/G92 | guideline / example | bar | seen |
| WCAG G73, linked long description | https://www.w3.org/WAI/WCAG22/Techniques/general/G73 | guideline / example | bar | seen |
| Portland Community College, Bar Charts | https://spot.pcc.edu/accessibility/docs/library/articles/complex-images-bar-charts/ | guideline / worked example | bar, grouped | seen |
| Accessible Bar Charts Through Textual Description Templates | https://journals-sol.sbc.org.br/index.php/jbcs/article/view/2301 (full text via https://r.jina.ai/https://journals-sol.sbc.org.br/index.php/jbcs/article/download/2301/2180/12924) | study | simple and grouped bars | seen |
| Interactive SIGHT into Information Graphics | https://edmcman.github.io/papers/w4a10.pdf (text: https://r.jina.ai/https://edmcman.github.io/papers/w4a10.pdf) | study / real output | simple bars | seen |
| Generating Textual Summaries of Bar Charts | https://aclanthology.org/W08-1103.pdf (text: https://r.jina.ai/https://aclanthology.org/W08-1103.pdf) | study / real output | simple bars | seen |
| Accessible Stacked Bar Charts | https://www.accessible-data-interfaces.com/virtualization-charts-dynamic-data-displays/chart-type-specific-patterns/accessible-stacked-bar-charts/ | practice / worked example | stacked, grouped | seen |
| Highcharts, advanced accessibility and source | https://www.highcharts.com/docs/accessibility/configure-the-accessibility-module ; https://raw.githubusercontent.com/highcharts/highcharts/master/ts/Accessibility/Options/A11yDefaults.ts | tool / source | bar and other chart types | seen |

# 2. What descriptions say

- **Simple:** W3C G92 orders by sales, highest first, when showing leaders: “Maria is highest with 349 units.” SIGHT starts with the inferred message and salient context; example: United States third-highest at 35 thousand dollars; Luxembourg highest at 44.2 thousand. Follow-ups offer extrema, closest higher bar, average, all bars, a subset, individual value/rank, or two-bar comparison. Its 2008 predecessor generates ratios and differences.
- **Grouped:** PCC gives type, measurement, axes and takeaway, then groups with named series/values: dentists, men 99% (1970), 71.8% (2007); women 1%, 28.2%. ChartVision’s templates give type/title, y/x labels, counts/names, then group values; on-demand repeats each series name. It recommends configurable order, e.g. unordered weekdays.
- **Stacked:** the practice guide says give total, then composition; preserve absolute totals even for 100% stacks. Example: “Q3, Software: 2.9 M, 54% of 5.4 M.” It recommends a Total column and stack/legend/table order. No independent stacked-bar reader study was opened.

# 3. Long series and many items

ChartVision tested 3, 5, 7 and 9 simple bars, not a maximum. Grouped tests found unrepeated series names hard to remember. Highcharts stops exposing individual point descriptions above **200 per series**; keyboard navigation remains; configurable, not reader evidence. W3C G92 lists six bars when leaders are the purpose; PCC recommends a list/table for easily recreated data and a table for working with values. Stacked guide: four/five series maximum; beyond, table or small multiples. No evidence establishes 10 or 100 reader thresholds.

# 4. Length and layout

W3C: short identifier plus longer, visible equivalent; WAI example: Overview, Values (table), Presentation. SIGHT: brief initial summary, then follow-ups; general follow-ups contain four propositions, plus one if only one remains; seven navigation buttons maximum. PCC: list; ChartVision: brief introduction, full description or parts. Stacked guide: two-sentence summary; detailed values in table.

# 5. Numbers, dates and lengths of time

W3C: thousands as table-caption unit; G92: “349 units”; PCC: 71.8%, 1970/2007. SIGHT: “35 thousand dollars,” “79.2 percent”; stacked guide: “2.9 M,” “54%.” ChartVision recommends rounding non-integers when possible: harder to understand. No direct speech-engine test or bar-specific duration evidence found.

# 6. Evidence from readers

- **ChartVision:** 30 template-test participants (15/variant); 45 tool-test participants (15 each: sighted control, simulated low vision/blindness); none blind. Four specialists later tested templates. More elements produced more errors, especially grouped; differences not significant (simple p=.846; grouped p=.321). Participants forgot unnamed series; 21/45 confused grouped categories with series.
- **SIGHT 2010:** seven visually impaired (totally blind count unspecified), 19 sighted raters, 17 other sighted question writers. All seven answered every key question; usefulness 9.4/10, ease 8.7/10; different follow-up paths. Sighted raters: 3.7/5; verbosity was the common complaint. No flat-list comparison.
- **SIGHT 2008:** 20 graduate students rated propositions; 15 participants ranked four summaries; vision status unreported. System summary: best 65.6%, top two 92.2%; blind-user testing deferred.

# 7. Against the draft

- **P1:** strongly supported; grouped descriptions should identify groups/series and axis units.
- **P2/P12:** SIGHT gives extrema, ratios/differences; PCC says state the comparison; W3C G92 explicitly orders sales. Strong counterevidence to forbidding comparisons; SIGHT’s blind test did not compare a flat list.
- **P4:** supported; SIGHT/PCC use extrema. SIGHT also highlights bars close to the maximum: extrema are not sufficient.
- **P5:** W3C lists six in purpose-driven order; ChartVision tested nine but recommends configurable order. Fixed data order contradicted for rankings and expected categories.
- **P6:** no evidence for global 100 cap or “everything summarized”; Highcharts uses 200 per series; W3C/PCC offer tables.
- **P7:** short phrases/per-group organization plausible; ChartVision shows on-demand series-name repetition matters. No universal one-line evidence.
- **P11:** ChartVision participants found colors distracting/unnecessary in simple bars; specialists wanted them optionally for low vision.

# 8. Anything surprising

- SIGHT users chose different follow-up paths; menu includes closest-higher and two chosen bars.
- ChartVision participants could not reconstruct charts from “measuring 10 by 7 years” and increments; explicit axis labels were essential.
- Stacked guide: prefer grouped bars for precise cross-category comparison of one series; only the bottom stack segment shares a baseline.
