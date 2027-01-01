# Newsrooms and data journalists

## 1. Sources

| Name | Link | Kind | Charts covered | Status |
|---|---|---|---|---|
| Amy Cesal, Writing Alt Text for Data Visualization | [Nightingale](https://nightingaledvs.com/writing-alt-text-for-data-visualization/) | guideline | line, bar, other (stripes) | seen |
| Datawrapper, How to write good alternative descriptions | [Docs](https://www.datawrapper.de/docs/how-to-write-good-alternative-descriptions-for-your-data-visualization) | tool/guideline | line, bar, map | seen |
| Datawrapper, improving accessibility | [Blog](https://www.datawrapper.de/blog/better-accessibility-for-datawrapper-visualizations) | tool/practice | line, scatter | seen |
| BBC, Complex images | [GEL](https://www.bbc.co.uk/gel/features/complex-images) | guideline | bar, map, infographic | seen |
| BBC, A final checklist | [GEL](https://www.bbc.co.uk/gel/features/a-final-checklist) | guideline | charts generally | seen |
| BBC, Drug deaths in Scotland | [Published article](https://www.bbc.co.uk/news/uk-scotland-58024296) | practice | bar, line | seen |
| Financial Times, Global inflation and interest rates tracker | [Published article](https://www.ft.com/content/088d3368-bb8b-4ff3-9df7-a7680d4d81b2) | practice | line, other (heatmap) | seen |
| Pew, Americans following news | [Published article](https://www.pewresearch.org/short-reads/2026/12/21/since-2016-americans-have-become-much-less-likely-to-say-they-closely-follow-the-news/) | practice | line, table | seen |
| Pew, Understanding error bars | [Decoded](https://www.pewresearch.org/decoded/2025/09/16/understanding-error-bars-in-charts/) | guideline | bar/point estimates | seen |
| Urban, Centering Accessibility | [Report landing page](https://www.urban.org/research/publication/do-no-harm-guide-centering-accessibility-data-visualization); [full PDF](https://www.urban.org/sites/default/files/2022-12/Do%20No%20Harm%20Guide%20Centering%20Accessibility%20in%20Data%20Visualization.pdf) | guideline | line, column | seen |
| Urban, Graphics Style Guide | [Accessibility section](https://urbaninstitute.github.io/graphics-styleguide/#accessibility) | guideline | charts generally | seen |
| ProPublica, Poison in the Air | [Published article](https://www.propublica.org/article/toxmap-poison-in-the-air) | practice | map; list | seen |
| The Pudding, The World through the Eyes of the US | [Published article](https://pudding.cool/2018/12/countries/) | practice | other (country history) | seen |

## 2. What descriptions say

**Line:** Cesal prescribes chart type, data (axes), then why included. Datawrapper’s unemployment example: scope/seasonal adjustment, opening value, dated peak, subsequent monthly decline, latest value. FT published alt: “A grid of line charts showing latest 2-year government bond yields data for the US, UK, Canada, Eurozone and Japan” (subject/countries; no numbers). The article tells readers to use interactive charts. **Bar/column:** BBC recommends type/subject, standout, range and comparisons: “Scotland is much higher than any other country, with more than 300 deaths per million people.” Urban’s column example: Queensland’s highest net gain, 25,300 people. **Timeline/flame:** no newsroom example found; Pudding’s country-history chart had no chart-specific alt in the HTML inspected; its introduction gives dataset, period and count.

## 3. Long series and many items

No source supports five equal-axis averages or 10/100 cutoffs. Datawrapper selects endpoints, peaks and current value; Bitcoin’s second-highest peak is also named. BBC selects Scotland, Sweden, Lithuania and a UK/Scandinavia comparison rather than every country. BBC recommends adjacent prose, bullets or an HTML table for missing information. Urban’s PDF checklist recommends raw CSV when a chart is for analysis and inadequately described. Pew’s published table has 12 dates plus prose highlighting endpoints and a 20-point fall; another table gives 12 dates for four age groups.

## 4. Length and layout

BBC: 150 characters is a rule of thumb, not a ceiling; complex images may be longer. Its bar example is about 260 characters. Urban suggests fewer than 160 for search optimization, not as an accessibility ceiling. Cesal recommends short alt plus a long description and source link outside it. Datawrapper allows HTML tables/links and says not to repeat title/subtitle/footer, which screen readers already read. Fallback: type, axis range, legend, annotations; a custom description replaces automatic chart-body information, including annotations.

## 5. Numbers, dates and lengths of time

BBC uses “about 80,” “more than 300” and “£1,750”; Datawrapper “January 8th, 2021,” “$40,600” and “3.5%.” Pew uses “20 percentage points” and table dates like “6/2026”; FT uses “Jan 2021.” None tests speech, abbreviations or durations. No timeline/flame duration example found.

## 6. Evidence from readers

No reader study or blind-user sample found. Urban reports nine expert essays, many by disabled people; no blind count, comparison or outcome. BBC asks writers to consult screen-reader-using colleagues, without reporting a test. Datawrapper reports a tool comparison: VoiceOver did not announce its automatic axis summary, NVDA did; no participant count or accuracy/time. Pew/FT/ProPublica examples report no user testing.

## 7. Against the draft

- **P1:** moderately supported: chart/data first; Datawrapper says chart type can be omitted when words already describe data.
- **P2/P12:** strongly contradicted by Cesal’s reason-for-chart formula, Datawrapper’s trends/comparisons, BBC’s standout and FT’s energy-chart alt describing a rise then a fall. Editorial guidance, not reader-test outcomes.
- **P3/P4:** selected peaks/endpoints strongly preferred in Datawrapper’s line example; no evidence for five averages. P4 supported modestly, not universally.
- **P5/P6:** no threshold evidence. BBC’s list/table and Urban’s CSV support preserving detail elsewhere, not dropping it.
- **P7:** not universal; examples use paragraphs; BBC explicitly offers bullets/table.
- **P10:** no evidence for a four-digit ceiling; BBC approximations/Pew percentages are examples, not speech tests.
- **P11:** Urban’s line example mentions a near-black emphasized line; BBC’s map uses colors. No evidence for suppressing meaningful color.

## 8. Anything surprising

- BBC’s published article still has generic bar-chart alt (“graph showing drug death rates across europe”); BBC’s guide recommends richer replacement. Publication and guidance differ.
- Datawrapper explicitly says custom alt hides annotations and automatic chart information; repeat important facts in custom text.
- ProPublica’s adjacent “Top Polluters” list and Pudding’s inspected markup do not establish blind-reader preferences.
