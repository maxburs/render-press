# Older research systems

## Sources

| Name | Link | Kind | Charts covered | Status |
|---|---|---|---|---|
| Ferres et al., iGraph-Lite evaluation (2013) | [Full paper](https://ndownloader.figshare.com/files/47518775) | study/tool | line, bar | seen |
| Demir, Carberry & McCoy, Summarizing Information Graphics Textually (2012) | [Full paper](https://aclanthology.org/J12-3004.pdf) | study/tool | bar; line as related work | seen |
| SIGHT bar-chart output corpus | [Index](https://www.cis.udel.edu/~carberry/barcharts-corpus/), [example](https://www.cis.udel.edu/~carberry/barcharts-corpus/nlg/B6.nlg) | tool | bar | seen |
| Moraes et al., Generating Summaries of Line Graphs (2014) | [Full paper and output screenshots](https://aclanthology.org/W14-4413.pdf) | tool/study | line | seen |
| Moraes, McCoy & Carberry, Adapting Graph Summaries to Users’ Reading Levels (2014) | [Full paper](https://aclanthology.org/W14-4409.pdf) | study/tool | line | seen |
| Greenbacker, Carberry & McCoy, A Corpus of Human-written Summaries of Line Graphs (2011) | [Full paper](https://aclanthology.org/W11-2703.pdf) | study | line | seen |
| Elzer et al., A Probabilistic Framework for Recognizing Intention in Information Graphics (2005) | [Full paper](https://ijcai.org/Proceedings/05/Papers/0572.pdf) | study/tool | bar | seen |
| Kennel, AudioGraf: a diagram-reader for the blind (1996) | [DOI](https://doi.org/10.1145/228347.228357), [dissertation](https://www.research-collection.ethz.ch/handle/20.500.11850/142776) | study/tool | other: technical diagrams | described: abstract only |
| Horstmann et al., TeDUB (2004) | [Author repository abstract](https://uhra.herts.ac.uk/handle/2299/10709) | study/tool | other: technical diagrams | described: abstract only |
| Demir et al., Interactive SIGHT (2010) | [DOI and abstract](https://doi.org/10.1080/13614568.2010.534186) | study/tool | bar | described: abstract only |

## What descriptions say

**Line:** iGraph-Lite’s static output: title, graph type, period/granularity, unit, then extrema with dates. Real excerpt: “Quarterly values from 1996 to 2006 are shown. The values are given in billions of dollars.” Interactive commands exposed first/last points, extrema, individual points and slopes. SIGHT opens with graph type, measured entity, volatility and intended message; details give salient trends (sometimes before chronological ones); conclusion gives overall change/rate, time span, extrema and dates. Real screenshot: Seattle sea level is stable from 1900 to 1928, then rising through 2003; starting/ending values are 1.97 and 8.9 inches.

**Bar:** SIGHT emphasizes intended message, then salient features; outputs include ranges, percentage changes, exceptions, rankings and comparisons. Real output: “The number of civilian employees is highest for army at 233030 and is lowest for other defense agencies at 100678.” No timeline/flame wording found.

## Long series and many items

No equal-part averaging, monthly/weekly bins or 10/100 listing thresholds found. SIGHT enumerates comparison entities only when **five or fewer**; above that it uses “the countries listed” or similar. It omits all bar values/rankings if not central to the message. iGraph provides per-point access and skipping, not a fixed threshold. The human line-summary corpus specified no length.

## Length and layout

iGraph: predictable order and short parts queryable separately; static descriptions alone failed to give a complete mental model. SIGHT bar: one paragraph; planning prefers fewer than five sentences per proposition class, not a universal cap. SIGHT line: introduction/detail/conclusion; outstanding segments may precede other trends. Human corpus: **2.26 sentences/summary**, **20.70 words/sentence** (965 summaries). Graduate students found atomic sentences repetitive/confusing; some found long sentences with numbers/dates difficult.

## Numbers, dates and lengths of time

Outputs use “billions of dollars,” “percent,” quarters and years; SIGHT sometimes spells “year 2002,” uses unseparated `233030`, and says “nearly” for rounded comparisons. iGraph includes units with extrema. Blind participants preferred “horizontal/vertical” to “X/Y,” “up/down” to “increasing/decreasing,” and leftmost-first over the most recent point. No evidence for pronunciation of abbreviations or durations.

## Evidence from readers

- **iGraph:** preliminary sessions: **3 legally blind + 2 sighted statisticians** (one per session); axes were among the first three questions, title first in five of six graphs. Two usability studies each: **10 legally blind + 10 sighted**. Second-study accuracy: **84.17% vs 85.42%**, no significant accuracy/response-time difference; commands: **171.70 vs 113.80** (p<.05). Users preferred interpreting graphs themselves; a **one-blind-user** field study ranked title, type, axis/units, general shape, extrema/context, then color.
- **SIGHT bar:** **20** classified propositions, blindness unstated; **18** graduate students redrew summaries; **3** evaluators rated drawings **4.22/4.63** (increasing/decreasing) vs **3.53/4.07** (maximum/rank), on 1–5. Interactive SIGHT’s abstract reports favorable blind-user interviews but gives no count.
- **SIGHT line:** **69 sighted, 0 blind** wrote 965 summaries. Reading-level comparison: **5 fifth-graders + 34 freshmen**, blindness unstated; **80% vs 53%** chose their grade-appropriate summary. Simpler text was not universally preferred.

## Against the draft

- **P1:** Strong support for chart type/range/units; blind readers requested title, axes/type. Line counts were asked; no convention tested.
- **P2/P4/P12:** Strong counterevidence: blind readers requested general trend; SIGHT explicitly gives trends and bar comparisons/ratios. Extrema support is strong; SIGHT sometimes prioritizes message-related ranks. Line-series comparison evidence is weaker.
- **P3:** No evidence for five-part averages; SIGHT instead uses salient trends, endpoint changes and extrema; weak counterevidence.
- **P5/P6:** SIGHT’s five-entity rule applies only to comparison expressions; no 100-item evidence.
- **P7:** Predictable short parts supported; SIGHT’s paragraph/reading-level work cautions against one short phrase per entity.
- **P11:** One blind participant wanted color; iGraph removed it because it confused congenitally blind users and seemed more relevant to graph creation. Mixed evidence.

## Anything surprising

- Blind users needed follow-ups even after an expert’s orderly spoken description.
- SIGHT’s bar-message recognizer reached **79.1%** on 110 charts vs **23.6%** baseline; the paper says not all graphics have an intended message. P2’s caution about inference is well founded.
- Kennel’s AudioGraf (not AudioGraph) describes finger-selected audio-tactile exploration, not chart summaries; TeDUB describes navigation/annotation of technical diagrams. Neither establishes chart/timeline/flame wording; abstracts give no counts.
