# Sources

| Name / link | Kind | Charts | Evidence |
|---|---|---|---|
| [Jung et al., Communicating Visualizations without Visuals, 2022](https://arxiv.org/html/2108.03657v1) ([stimuli PDF](https://arxiv.org/pdf/2108.03657)) | Study/corpus | Bar, combined bar/line, bubble, choropleth | seen |
| [Mack et al., Alt Text Authoring, 2021](https://cs.stanford.edu/~merrie/papers/assets2021_alttext.pdf) | Study | Graphs/charts generally | seen |
| [Kim et al., Explain What a Treemap is, 2023](https://pages.cs.wisc.edu/~yeaseulkim/assets/papers/2023_explanation.pdf) | Study | Treemap, stacked bar, radar, Nightingale, others | seen |
| [McNutt et al., UpSet Text Descriptions, 2025](https://arxiv.org/html/2503.17517); [real output](https://vdl.sci.utah.edu/upset-alttext-example/text.html) | Study/tool | UpSet | seen |
| [Moraes et al., Generating Summaries of Line Graphs, 2014](https://aclanthology.org/W14-4413.pdf) | Tool demonstration | Line | seen |
| [Moraes et al., Evaluating line graph accessibility, 2014](https://dl.acm.org/doi/epdf/10.1145/2661334.2661368) | Study | Line | described: indexed paper passages; publisher blocked |

## What descriptions say

- **Bar/combined bar–line (Jung):** Type/topic; axes/ranges, marks/encoding and trends; then data access. Real bar: “This horizontal bar chart describes the number of job changes in 13 sectors in January.” Detailed version lists categories/range/colors; trend version compares largest gain/loss. Combined-chart trend: “The seven-day average is overall increasing gradually.”
- **Line (SIGHT):** Type, measured entity, volatility and intended message; then outstanding trends/features, then overall change/rate, time span, extrema and dates. Demo wording: “a highly volatile rising trend.”
- **UpSet:** Overview; dataset, sets, intersections, statistics, trends. Real output: “The largest intersection is Anosmia, and Fatigue, with 281 elements.”
- **Unfamiliar charts (Kim):** Describe appearance, then map marks to data; actual generated example: “A nightingale chart is similar to a pie chart, with minor differences.” Chart-type teaching, not data summarization. No source here describes timelines or flame charts.

## Long series and many items

Jung: 14/22 emphasized trends; 4/22 explicitly wanted spikes/dips/outliers and dates. No averaging method/cutoff tested. All wanted underlying data; HTML tables beat raw values inside alt text; sorting should be explicit. SIGHT prioritizes salient features; no threshold. UpSet names largest 5–10 intersections; its real 32-intersection example lists five. No global 10/100 threshold established.

## Length and layout

Jung: most suggested **2–8 sentences**; one preferred 4–6 and found >6 overwhelming; others welcomed longer useful descriptions. Academic average: **3.5 sentences** (median 3); 89 ASSETS descriptions averaged 4.4, 752 CHI descriptions 3.5. Type/summary, details, data; some requested sentence-by-sentence navigation. UpSet’s blind coauthor rejected a middle verbosity indistinguishable by screen reader; short/long remained. All 11 valued headings; several suggested bullets for navigation, long sentences and numeric sections. Mack: preferences ranged from concise to detailed; completeness often outranked conciseness.

## Numbers, dates and lengths of time

Jung’s real chart uses “January 11th”/“January 19th” and “2.25 million”/“3.5 million” doses. No source tested thousands separators, abbreviated units, duration formatting or time pronunciation. UpSet: P2 said screen readers fully articulate `281` as “two hundred and eighty-one”; P3 noted rereading takes longer; several slowed speech. The paper suggests fewer significant figures plus a high-fidelity table. Real output uses `78.1%`. Jung participants wanted units and calculation definitions; none called axis tick increments helpful.

## Evidence from readers

- **Jung:** 22 (21 blind, 1 low vision); counterbalanced four chart/style pairings: brief, detailed, trend, data-point; half received HTML data tables, half raw data in alt text. Chart type first: 11/22; trends: 14/22; spikes/dips/outliers: 4/22; data access: 22/22. All HTML-table recipients navigated fluently. Qualitative; no speed/accuracy trial.
- **Mack:** 6 screen-reader users (5 blind, 1 low vision), plus 12 authors. Half of six requested chart/graph trends or takeaways; one suggested linking data, another consulted raw data when alt text was poor. No chart-specific accuracy/speed trial.
- **Kim:** 24 legally blind (14 without functional vision, 10 with); compared familiar-chart comparisons, declarative vs drawing instructions, abstract vs concrete. Declarative QA mean 8.98 vs procedural 7.19 (0–15; t=-2.3, p<.05); treemap drawing comparison 3.03 vs no comparison 0.90 (0–5; t=-2.3, p<.05).
- **McNutt:** 11 BLV (3 no residual vision, 4 light perception, 4 severe/profound low vision); generated-description interviews/factual questions. 4/11 could not identify the largest intersection; 2/2 residual-vision participants saw a mismatch between mental image and plot matrix. All valued headings; overall length appropriate.
- **Moraes evaluation:** Indexed primary passages report 75% correct for visually impaired users vs 80.87% sighted; 16/27 sighted users revisited a hard chart. Blind/visually impaired sample size unavailable in the passage.

## Against the draft

- **P1:** Strong partial support: Jung (11/22) wants type first, then summary/details; not necessarily range/count in that same sentence.
- **P2:** Strong contradiction to banning trend words: Jung 14/22; Mack 3/6. Jung still supports objective wording, not adjectives like “only.”
- **P3:** No validation of five equal-axis averages; Jung’s dated spikes warn they may hide important events.
- **P4:** Moderate support: Jung peaks; SIGHT extrema/dates; UpSet largest intersection.
- **P5/P6:** No fixed 10/100 evidence; Jung strongly supports separate navigable data access.
- **P7:** UpSet supports headings/bullets, not one line per series/lane/top span.
- **P10:** UpSet shows spoken-number cost; exact formats untested.
- **P11:** Color preferences varied; Jung participants sometimes wanted data-encoding colors but disliked later color references requiring memory.
- **P12:** Weak contradiction: Jung’s bar example compares gain/loss; a participant asked for quantified gap.

## Anything surprising

- Blind participants actively imagined charts; some wanted color to “level the playing field.” Jung recommends referencing data labels rather than color when explaining trends.
- UpSet’s largest-intersection errors and layout mismatches show that concise factual descriptions can fail to convey chart structure; glossary/type explanation matters.
