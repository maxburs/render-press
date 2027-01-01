## Sources

| Name / link | Kind | Charts covered | Status |
|---|---|---|---|
| [Lundgard & Satyanarayan, 2022; full paper](https://vis.csail.mit.edu/pubs/vis-text-model/) and [blind](https://vis.csail.mit.edu/pubs/vis-text-model/table-blind-rankings.html) / [sighted](https://vis.csail.mit.edu/pubs/vis-text-model/table-sighted-rankings.html) rankings | Study | Line, bar, scatter | seen |
| [Tang, Boggust & Satyanarayan, VisText, 2023](https://arxiv.org/html/2307.05356) | Study / tool | Line, bar, area | seen |
| [Mahinpei et al., LineCap, 2022](https://arxiv.org/html/2207.07243) | Study / tool | Line (1–5 series) | seen |
| [Chintalapati et al., HCI alt texts, 2022](https://arxiv.org/html/2209.13718) | Study / corpus | Line, bar, other scientific plots | seen |
| [Stokes et al., Striking a Balance, 2022](https://arxiv.org/html/2208.01780) | Study | Line | seen |
| [Zong et al., Rich Screen Reader Experiences, 2022](https://arxiv.org/html/2205.04917) | Study / tool | Scatter, multi-view, other | seen |
| [Jones et al., Customization is Key, 2024](https://arxiv.org/html/2307.08773) | Study / tool | Multi-series line, bar, scatter | seen |
| [McNutt et al., UpSet, 2025](https://arxiv.org/html/2503.17517) | Study / tool | UpSet (other) | seen |
| [Arunkumar et al., Lost in Translation, 2025](https://arxiv.org/html/2503.14965) | Study | Line, bar, pie, scatter, map, heatmap | seen |
| [Zong et al., Semantic Scaffolding, 2025 preprint](https://arxiv.org/html/2506.15883) | Study / tool | Scatter, bar, line | seen |

## What descriptions say

L1: chart type, title, axes, labels, ranges, encodings. L2: computed statistics, extrema, outliers, correlations, pointwise comparisons. L3: overall trends, patterns, exceptions in ordinary language. L4: outside context, explanations, domain-specific insights. These are semantic categories, **not a required reading order**. Original bar example: “The highest COVID-19 mortality rate is in the 80+ age range” (L2); line: “Years 2008-2009 are exceptions as we can see an extreme drop in prices of all given corporations” (L3). VisText starts L1, then L2/L3, excluding L4; L1 has a construction sentence and 1–2 axis sentences. UpSet starts short with a salient trend, then headings for introduction, dataset, sets, intersections, statistics and trends; example: “The largest intersection is between Drama and Comedy, with 208 items.” No source directly studies timelines or flame charts.

## Long series and many items

No source tests five equal-time averages, weekly boundaries or 10/100 listing thresholds. LineCap annotators described line segments chronologically but often omitted change locations; overall summaries compared rates, crossings and relative order. It capped charts at five lines. UpSet lists the largest five–ten intersections; VisText used 10–500 rows and sampled larger tables, warning that sampling could affect trend salience. These are dataset/design choices, not reader thresholds.

## Length and layout

Original: roughly 12% of both groups wanted maximum concision, while 40% (12/30) of blind readers wanted combined levels. Jones: 37% chose low verbosity, 37% medium, 16% high, 11% custom; 69% of commands changed presence, 22% ordering, 10% brevity. Important information was often missed toward the back. UpSet abandoned medium length (indistinguishable from verbose speech); short/long remained. All 11 BLV participants valued headings; several requested bullets.

## Numbers, dates and lengths of time

Original examples use ranges, dates and explicit extrema, but prescribe no spoken formatting. UpSet participants said “281” became “two hundred and eighty-one”; some slowed speech or reread numbers. No direct evidence on separators, abbreviations, units or date pronunciation.

## Evidence from readers

Original: 30 blind, 90 sighted; each group made 1,800 rankings (chart type, topic and difficulty did not significantly change results). Blind: L2/L3 most useful; L1/L4 least. Rank-4: L3 173, L2 131, L1 101, L4 45. Rank-1: L1 196, L4 177, L2 42, L3 35. L2 vs L3 p=.148; L1 vs L4 p=.321. Sighted: L3/L4 most useful (150 rank-4 each), L1 least (223 rank-1); L3 vs L4 p=.059. Blind: 63% (19/30) opposed author interpretation/context; sighted: 41% (37/90) wanted it, 4% (4/90) opposed it. Zong: 13 BLV (7 totally blind, 4 near-total, 2 low vision), tables vs navigable prototypes. Jones: 13 BLV (10 totally blind), settings vs commands. UpSet: 11 BLV, plus 83 sighted comparing text, chart and both. Scaffolding: 15 BLV, exploratory. VisText: sighted crowdworkers (count unstated), 12,441 captions; 176 generated captions audited, no blind trial. LineCap: 3,528 charts, 3,964 annotations; 100 charts crowd-rated, no blind trial. Chintalapati: two annotators, 547 chart alt texts. Stokes: 302, blindness unstated. Arunkumar: 557 Tamil/English, 539 Arabic/English, blindness unstated.

## Against the draft

- **P1:** Supports orientation; weakly challenges L1-only: blind readers were bimodal, 40% wanted combinations.
- **P2:** Supports omitting subjective L4; **strongly challenges** banning L3 trend words: 38% ranked L3 first (173/450), not just statistics.
- **P3/P5/P6:** No direct reader test for thresholds/averaging; weakly suggests P3 could lose salient changes (VisText sampling warning).
- **P4/P12:** Strong support for extrema; P12 unsupported as a blanket ban: L2 includes comparisons; LineCap human summaries compare lines. Omitting interpretive rankings may preserve agency, not factual relationships.
- **P7/P11:** Headings/custom ordering supported; no evidence for mandatory single lines. Omitting colors compatible with original feedback, not universally: Jones found varied needs.

## Anything surprising

- L1 was rank-4 in 101/450 blind responses: do not discard it.
- Chintalapati: only 50% of chart alt texts contained extrema/outliers, 31% major trends/comparisons; length did not ensure more levels.
- Stokes: 446/736 takeaways L3; L2 annotations increased L2 takeaways 1.6–2.0×; 42/302 (14%) ranked text-only first. Arunkumar: full-text was most accurate across languages; semantic level alone did not significantly affect comprehension.
- VisText: about half of generated L2/L3 statements accurate; 86 identity and 32 direction errors. Scaffolding: BLV users benefited from L4 for unfamiliar data while scrutinizing its source—conditional, not a ranking reversal.
