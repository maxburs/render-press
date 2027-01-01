# Sources

| Name | Link | Kind | Charts covered | Evidence |
|---|---|---|---|---|
| VizAbility (2024) | [Full paper](https://arxiv.org/html/2310.09611) | Study/tool | Line, bar, scatter, map | seen |
| Chart4Blind (2024) | [Full paper](https://arxiv.org/html/2403.06693); [output template](https://github.com/moured/chart4blind_code/blob/main/src/constants/gapText.ts) | Study/tool | Line | seen |
| AltGeoViz (2024) | [Full paper](https://arxiv.org/html/2406.13853); [speech source](https://github.com/makeabilitylab/altgeoviz/blob/main/static/js/transit.js) | Study/tool | Choropleth map | seen |
| MAIDR (2024) | [Full paper](https://arxiv.org/html/2403.00717) | Study/tool | Bar, heatmap, box, scatter with smoothed line | seen |
| ChartA11y (2024) | [Full paper](https://arxiv.org/html/2410.20545) | Study/tool | Line, bar, scatter | seen |
| MAIDR Meets AI (2024) | [Publisher](https://doi.org/10.1145/3663548.3675660); [indexed abstract](https://api.openalex.org/works/https://doi.org/10.1145/3663548.3675660) | Study | Box plots | described: abstract only; publisher inaccessible |
| Tactile Data Comics (2025) | [Publisher](https://doi.org/10.1145/3663547.3746338); [indexed abstract](https://api.openalex.org/works/https://doi.org/10.1145/3663547.3746338) | Study | Unspecified tactile data graphics | described: abstract only; publisher inaccessible |

# What descriptions say

- **Line:** Chart4Blind’s template gives type/title, x/y labels/ranges, then line count/names. Each line gets start, global maximum, global minimum, end, then labeled points. Real VizAbility output: “A line chart. With axes Date and Number of Homes for Sale.” ChartA11y gives overview, x axis, y axis, filters, data; it speaks x first on a jump, y first on adjacent navigation.
- **Bar:** MAIDR reports the focused data point; terse mode is x/y values, verbose adds labels. Real example: “Cut is Fair, Count is 1610” (verbose); terse: “Fair, 1610.” ChartA11y gives an overview and then navigable axes, filters and data.
- **Other:** AltGeoViz gives title, then on request high/low regions, average, highest/lowest units; boundaries are separate. Real output: “Moved right, now centered on Missouri.” MAIDR covers heatmaps, box and scatter plots; its scatter example gives engine displacement and highway mileage. No source here covered timelines/flame charts.

# Long series and many items

Chart4Blind includes start/end/extrema regardless of length; it lists all annotated points, without threshold/cap, and does not average periods. MAIDR traverses points; terse mode/shortcuts reduce speech/navigation, not data. ChartA11y pages dense levels by finger-sized targets, not count; it sonifies series averages and scatter densities. VizAbility’s tree exposed 170+ bar values; participants wanted jumps or a raw table. No source tested 10/100 or five equal time windows.

# Length and layout

VizAbility added starter questions: four of six initially could not imagine asking beyond retrieval; one requested adjustable answer verbosity. Chart4Blind emits line paragraphs plus labeled-point lines. ChartA11y starts with overview then semantic zones; MAIDR offers terse/verbose toggles and persistent review for hard-to-retain values. AltGeoViz separates immediate title/navigation from detail-on-request. No universal limit was established.

# Numbers, dates and lengths of time

Chart4Blind uses two decimals and time-axis `dd/mm/yy`; coordinate pairs use `|`. AltGeoViz uses one decimal for density/percentages. MAIDR preserves `20448.04` and `1.9051`; terse mode may omit labels. No source measured pronunciation/memory for these formats; MAIDR participants said transient speech/braille made large/complex values hard to retain.

# Evidence from readers

- **VizAbility:** six BLV participants, no randomized comparison; 5/6 initially asked data-driven questions; all rated analytical queries most useful. Tree-only usefulness ~3/5 versus 4–5/5 integrated. Human grading of 979 real BLV questions plus 48 synthetic navigation queries: 82.50% good/very good; GPT-4V 38.06%. This graded answers, not comprehension.
- **Chart4Blind:** 10 sighted, inexperienced converters: 4 min 36 s average conversion (main text; abstract says 44 minutes), SUS 90/100; three visually impaired readers (paper also calls them blind) tried SVG/screen-reader then embossed output; 2 found templates informative, 1 wanted overall trends/patterns.
- **AltGeoViz:** five screen-reader users; blind count unspecified. 4/5 completed tasks; all rated data-request ease 7/7 and summary/statistics understanding 6.8/7 (SD 0.4). They requested comparisons and tables.
- **MAIDR:** 11 blind participants, no comparison arm; SUS: bar 81.36, heatmap 75.5, box 74, scatter 70.25. A majority preferred whole-to-part scanning; one explicitly preferred text/axes/title first.
- **ChartA11y:** two blind co-designers, 13 sessions over eight months; both independently interpreted previously inaccessible charts; one’s multi-series scatter interpretation was judged accurate by all sighted researchers. No controlled comparison.
- **MAIDR Meets AI:** abstract reports 8 BLV participants interpreting box plots; no numerical results available. **Tactile Data Comics:** abstract reports 16 visually impaired students (blind count unspecified); stepwise tactile+verbal narration versus verbal-only and static tactile graphics significantly improved comprehension/engagement; no effect sizes available.

# Against the draft

- **P1:** Strong support for chart type, axes, range and overview; AltGeoViz also requests title up front. **P4:** strong support for extrema plus location from Chart4Blind/AltGeoViz.
- **P2/P12:** Moderate counterevidence: Chart4Blind readers wanted trends/patterns; VizAbility users asked analytical relationships and color meaning; AltGeoViz readers requested cross-area/dataset comparisons. No evidence these must be automatic in line charts.
- **P3:** Strong counter to replacing endpoints with averages: Chart4Blind explicitly outputs start/end and extrema; no source validates five equal windows. **P5/P6:** no evidence for 10/100; strong counter to assuming every user wants a fixed list, given paging, terse/verbose and navigation.
- **P7:** moderate counter to fixed order: ChartA11y changes x/y order by navigation; MAIDR lets readers choose detail. **P10:** weak precision support: systems differ on decimals/dates; no speech tests.
- **P11:** VizAbility’s blind user explicitly asked what color 2020 was to infer encoding meaning; colors should not be unconditionally suppressed if they encode data (not evidence about advice/reasons).

# Anything surprising

- ChartA11y’s blind partners asked why not send the chart to ChatGPT; the authors argue independent exploration lets users pose questions and verify AI, rather than passively trust it.
- Chart4Blind’s actual generator has no general trend phrase; its paper reports readers asking for more trend/pattern content.
