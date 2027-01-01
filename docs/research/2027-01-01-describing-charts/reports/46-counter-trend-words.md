# Sources

| Name | Link | Kind | Charts covered | Evidence |
|---|---|---|---|---|
| Jung et al., *Communicating Visualizations without Visuals* (2022) | [Full paper, §5](https://arxiv.org/html/2108.03657#S5.SS2.SSS4) | Study | Line, bar, map; mentions scatterplots | seen |
| Lundgard & Satyanarayan, *Accessible Visualization via Natural Language Descriptions* (2022) | [Full paper, §5](https://vis.csail.mit.edu/pubs/vis-text-model/#S5.SS4) | Study | Line, bar, scatter | seen |
| Zong et al., *Rich Screen Reader Experiences for Accessible Data Visualization* (2022) | [Full paper](https://vis.csail.mit.edu/pubs/rich-screen-reader-vis-experiences/) | Study | Line, bar, scatter, trellis | seen |
| Jones et al., *“Customization is Key”* (2024) | [Full PDF](https://vis.csail.mit.edu/pubs/customization.pdf) | Study | Multi-series line, bar | seen |
| Moraes et al., *Generating Summaries of Line Graphs* (2014) | [Full PDF](https://aclanthology.org/W14-4413.pdf) | Tool/demo paper | Line, bar (system); demo: line | seen |
| Sharif et al., *VoxLens* (2022) | [DOI](https://doi.org/10.1145/3491102.3517431); [abstract metadata](https://api.openalex.org/works/https://doi.org/10.1145/3491102.3517431) | Study | Online charts, not specified in abstract | described |

# What descriptions say

- **Line:** Jung’s participants wanted trends, data ranges and exceptions. Example: “it shows an increasing trend between Jan 3rd to Feb 3rd” (Jung’s recommendation). Lundgard’s corpus: “Prices of particular Big Tech corporations seem to fluctuate but nevertheless increase over time.” Zong’s blind co-author: “I want to see the global trend, which is why sighted people rely on visualization.” SIGHT orders introduction (chart type, measured entity, volatility, intended message), trends, then overall change/rate, time span and extrema; it can generate “a highly volatile rising trend.”
- **Bar:** Lundgard’s corpus example: “The mortality rate increases with age, especially around 40-49 years and upwards.” The same corpus also provided relational extrema, e.g., “GOOG has the greatest price over time” for a multi-line chart. Jung: a participant wanted to know how wide a gap was between boys and girls; their proposed example was “this chart shows the difference of 20%.”
- **Timeline/flame:** no direct counterevidence found.

# Long series and many items

No tested shortening threshold surfaced. Jung says to reference data and range when describing a trend; 4/22 wanted outliers, spikes or dips. Zong’s 8/13 wanted filters/sorting to explore trends instead of reading line by line. Customization: some disabled summaries to navigate, then re-enabled them to identify a trend; one explicitly sought averages. These do not establish or reject five partitions.

# Length and layout

Jung: chart type and topic first; then detail, including axes/range and trend. One participant preferred four to six sentences; not a consensus. Lundgard: 40% of blind participants (12/30) wanted combinations of levels; roughly 12% of both groups wanted maximum concision. Customization found lower verbosity widely preferred, but novices sometimes needed more; order was task-dependent. P5 missed averages placed too far back. No source tested P7’s one-line-per-series layout.

# Numbers, dates and lengths of time

Jung recommends concrete numbers and a date range for trend statements. SIGHT explicitly includes extrema and dates when they occur. No evidence here on spoken abbreviations, thousands separators, or duration units.

# Evidence from readers

- **Jung:** 22 participants, 21 blind and 1 low vision; compared four alt-text styles (brief, detailed, trends, data points), then combined them and asked for refinements. 14/22 highlighted trends; 11/22 found chart type helpful, especially first. Participants wanted independent verification; “only” felt opinionated.
- **Lundgard:** 30 blind vs 90 sighted; each ranked four semantic levels. 3,600 rankings (1,800/group); blind readers ranked 2 (statistics/relations) and 3 (overall trends/patterns) most useful; 1 (encoding) and 4 (external context) least. 63% (19/30) rejected author subjectivity/context/editorializing; 41% of sighted (37/90) valued storytelling/insight. No direct randomized numbers-only versus trend-word condition; levels differed in more than wording.
- **Zong:** 13 participants: 7 totally blind, 4 nearly totally blind with light perception, 2 low vision. Compared a static table, multi-view and targeted prototypes; 8 wanted filters/sorts to find trends, 9 described iterative hypothesis testing. Not a trend-word test.
- **Jones:** 13 blind/low-vision (10 totally blind; 2 blind with some light perception/low vision; 1 undisclosed); compared settings menu vs command box; tasks included summarizing a single-series trend. Median ease for understanding trends: 3/5 vs 4/5, respectively; not a causal trend-word comparison.
- **VoxLens:** abstract reports 21 screen-reader users and 122% higher accuracy/36% less interaction time versus conventional visualizations; holistic summary, sonification and drill-down were bundled, so no isolated trend-word effect.

# Against the draft

- **P2 — strong counterevidence to blanket exclusion of trend words:** 14/22 Jung participants explicitly wanted trends; Lundgard’s blind group favored level 3 alongside statistics. “Objective” is not “numbers only.” **Support for excluding speculative context/causes:** 19/30 in Lundgard rejected subjective interpretations/editorializing; Jung’s “only” objection reinforces restraint. A data-grounded trend differs from an inferred cause.
- **P12 — moderate counterevidence:** Jung has explicit demand for a between-group gap; Lundgard classifies point-wise comparisons as level-2 content, which blind readers ranked highly. No evidence all cross-series comparisons should always be emitted.
- **P1/P4 — supports but qualifies:** chart type and extrema are useful; Lundgard says extrema/means alone can miss “overall trends and distributions.”
- **P3/P7 — no tested five-part threshold or one-line layout:** averages can help with trend tasks; position matters. P6’s cap and P8/P9’s interval rules are untested here.

# Anything surprising

- An explicit counterevidence boundary: blind readers did not simply prefer “more interpretation”; they favored perceivable trends/statistics while actively resisting editorial interpretation.
- A user can want a summary *and* independent access to the data: wanting trends is not acceptance of the author’s conclusions.
