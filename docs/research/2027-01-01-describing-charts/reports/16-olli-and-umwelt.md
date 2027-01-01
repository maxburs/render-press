# Sources

| Name | Link | Kind | Charts covered | Evidence |
|---|---|---|---|---|
| S1 Rich Screen Reader Experiences (Zong et al., 2022) | [Full paper](https://vis.csail.mit.edu/pubs/rich-screen-reader-vis-experiences/) | study | line, bar (small multiples), scatterplot, choropleth, other | seen |
| S2 “Customization is Key” (Jones et al., 2024) | [Full paper](https://vis.csail.mit.edu/pubs/customization.pdf) | study | line, bar, scatterplot, other | seen |
| S3 Umwelt (Zong et al., 2024) | [Full paper](https://vis.csail.mit.edu/pubs/umwelt.pdf) | study | line, scatterplot, stacked area, other | seen |
| S4 Olli poster (Blanco et al., 2022) | [Full paper](https://vis.csail.mit.edu/pubs/olli.pdf) | tool | other (quantitative axes); line mentioned | seen |
| S5 Olli: Navigating Charts | [Documentation](https://umwelt-data.github.io/olli/using/charts) | tool | bar, line, scatterplot, multi-view | seen |
| S6 Olli: Customizing Descriptions | [Documentation](https://umwelt-data.github.io/olli/using/descriptions) | tool | chart roles generally | seen |
| S7 Olli: Tokens | [Documentation](https://umwelt-data.github.io/olli/docs/tokens) | tool | chart roles; boxplot exception | seen |
| S8 Olli: Presets and source | [Docs](https://umwelt-data.github.io/olli/docs/presets); [source](https://raw.githubusercontent.com/umwelt-data/olli/main/packages/olli-vis/src/presets/index.ts) | tool | chart roles generally | seen |
| S9 Umwelt: Designing Text Descriptions | [Documentation](https://umwelt-data.github.io/umwelt/using/text) | tool | chart views, temporal grouping | seen |
| S10 Olli token implementation | [Source](https://raw.githubusercontent.com/umwelt-data/olli/main/packages/olli-vis/src/tokens/index.ts) | tool | chart roles generally; boxplot exception | seen |

# What descriptions say

- **Line:** Overview then detail: chart structure, axes/legend, range, selected data. S1’s stock-chart prototype puts global trend and first-to-last overview before zooming into an outlier. S2 demonstrates five stock-price lines. S3 gives exact average/minimum/maximum for a selected country, then each year’s value; real example: “the peak they heard was for 1990, when life_expect was 61.89.” S3 can traverse country→year or year→country. [S1–S3]
- **Bar:** Chart type/axis names, then axes/legends and category/data detail. Real output: “a bar chart of sales by region”; “x-axis titled region. 4 values.” [S5]
- **Other:** Scatterplots include categories, ranges, points, summaries; S2 example: “180 to 190 millimeters, which has 69 values.” No timeline or flame-chart description found. [S1,S2]

# Long series and many items

S1 prototypes use axis intervals, categories, binary subdivision of time and annotated ranges, not fixed averages. S2 defaults to average/minimum/maximum; S10 computes means/extrema and boxplot median/quartiles/extrema (long form). No evidence for five equal parts, weekly/monthly averages or listing thresholds. S1 participants tabbed through at most 20–30 of 393 table rows during prompted tasks; outside studies, they would check a few and move on. [S1,S2,S10]

# Length and layout

S1: hierarchy gives overview, summaries, leaves; S5: root → guides → intervals/categories/data. S2: users liked minimum workable verbosity; novices sometimes raised it after becoming confused. S6: Detailed/Standard/Minimal; S8: Standard default, role-specific recipes. S7 joins fragments as sentences/clauses; no global word cap. [S1,S2,S5–S8]

# Numbers, dates and lengths of time

S2 contrasts “the value for the ‘x’ field is 5” with “x: 5”; examples include “2000 to 2002,” “Jan 1 2010,” and “price: $400.” S3 reports 61.89 and 1990. S10 formats data/labels; none tests separators, duration abbreviations, pronunciation or date ambiguity. [S2,S3,S10]

# Evidence from readers

- S1: 13 participants (7 totally blind, 4 almost totally blind/light perception, 2 low vision); 90 minutes comparing table, multi-view, targeted scatterplot. Nine described iterative hypothesis testing; eight wanted filtering/sorting. Median ease: 4/3/3; enjoyment: 3/4/4. Multi-view versus table ease: p<0.01. No accuracy/time comparison. [S1]
- S2: 13 participants (10 totally blind, 2 totally blind with light perception/low vision, 1 unreported); 90 minutes comparing settings menu/command box on multi-series lines, extrema and trend tasks. Settings: 37% low, 37% medium, 16% high, 11% custom. Commands: 69% presence, 22% order, 10% brevity. Median ease getting information: 3/4; trends: 3/4. Command box came second; learning/fatigue confound comparison. [S2]
- S3: five expert participants (3 blind/no usable vision, 2 low/partial vision); 3 hours each, viewer/editor, no baseline. Median viewer ease: learning 4, enjoyment 5, switching modalities 4, trends 4. Text supplied min/max/average hard to obtain from sound; sound gave trends without point-by-point reading. [S3]

# Against the draft

- **P1/P7:** Strong support for overview/named starting point; S2 users front-loaded names or data depending on task. S1’s blind co-designer wanted redundant level labels only when changing level. Fixed series-first layout unproven. [S1,S2]
- **P2:** Strong counterevidence to forbidding trend language: S1’s blind co-designer wanted global trend; S2 found users wanted easy-to-understand trends, others statistics/raw points. No evidence favors unreliable automatic trend wording. [S1,S2]
- **P3/P5/P6:** No support for five equal parts, ten or 100 items; S1/S2 instead support selectable detail/interval summaries. [S1,S2]
- **P4:** Strong support for extrema/average; S2 lacked extremum location as a default token. S3 located a peak via linked navigation. [S2,S3]
- **P11:** S1 shows optional color encoding can establish common ground, not that it is always useful. [S1]
- **P12:** S1 supports comparing/moving across series/facets; S2 tasks required extrema across series. This supports enabling comparison, not necessarily authored conclusions. [S1,S2]

# Anything surprising

- S2 users hid summaries while navigating, restored them for trends; some missed averages placed too far back. [S2]
- S1 low-vision users preferred verbose writing alongside terser speech. [S1]
- S3’s 2024 paper omitted a Text tab; S9 documents a current tab editing hierarchy/order/named highlights. [S3,S9]
