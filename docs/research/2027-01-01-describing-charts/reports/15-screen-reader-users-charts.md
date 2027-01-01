# Screen-reader users and charts: Sharif and colleagues

## Sources

| Name | Link | Kind | Charts covered | Status |
|---|---|---|---|---|
| S1: Sharif et al., *Screen-Reader Users’ Experiences with Online Data Visualizations* (2021) | [Full paper](https://wildlab.cs.washington.edu/Publications_files/Sharif_ASSETS2021.pdf) | Study | Line, bar, scatter | seen |
| S2: Sharif et al., *VoxLens* (2022) | [Full paper](https://wildlab.cs.washington.edu/Publications_files/Sharif_CHI2022.pdf) | Study/tool | Line, bar, scatter | seen |
| S3: Sharif et al., *Geospatial Data Visualizations* (2022) | [Full paper](https://wildlab.cs.washington.edu/Publications_files/Sharif_ASSETS2022.pdf) | Study/tool | Maps | seen |
| S4: Sharif et al., *Drilled-Down Information Extraction* (2023) | [Full paper](https://athersharif.me/documents/w4a-2023-voxlens-drilled-down.pdf) | Study/tool | Bar, multi-series line, maps | seen |
| S5: Sharif dissertation (2024), chapter 9: VoxEx | [Full dissertation](https://digital.lib.washington.edu/researchworks/items/a57ab639-047f-42d9-9f2c-a1823aa9a360) | Study/tool | General, data tables | seen |
| S6: VoxLens documentation | [README](https://github.com/athersharif/voxlens) | Tool | Bar, line, multi-series, scatter, map | seen |
| S7: VoxLens summary source and test | [Source](https://raw.githubusercontent.com/athersharif/voxlens/main/src/commands/summary.js), [test](https://raw.githubusercontent.com/athersharif/voxlens/main/__tests__/commands/summary.js) | Tool | Generic numeric charts | seen |
| S8: VoxLens command parser and factor response | [Parser](https://raw.githubusercontent.com/athersharif/voxlens/main/src/commands/index.js), [factor](https://raw.githubusercontent.com/athersharif/voxlens/main/src/commands/factor.js) | Tool | Generic, multi-series | seen |
| S9: VoxLens numeric/response formatting | [Source](https://raw.githubusercontent.com/athersharif/voxlens/main/src/utils.js) | Tool | Generic | seen |

## What descriptions say

- **Line/bar/scatter:** S1 observed holistic-first: overall trend, extrema, axes labels/ranges; then individual points and comparisons. S2’s summary: title → x-axis → y-axis/range → maximum and corresponding x → minimum and corresponding x → average. Real S2 example: “The maximum data point is $290,000 belonging to Ferrari, and the minimum data point is $20,000 belonging to Kia. The average is $60,000.” S2 explicitly omits overall line trend from summary; sonification is separate. S7’s source omits y range; its tested output: “The average is 35.25.” S4’s frequency order: extrema, averages, axis ranges, factor levels, medians, sums. [seen]
- **Multi-series line:** S4 found comparisons within/across series: “Texas 2017 vs. Oregon 2019.” Unspecified series queries default to average; factor-level categorization and top/bottom ranking are supported. S3’s maps also elicited top/bottom rankings and values near average. No timelines/flame charts found. [seen]

## Long series and many items

S4 recommends a hidden data table for all data: listening to large sets is cognitively heavy. It returns a factor count first, then lists levels on request: “Data is from three companies: Apple, Microsoft, and Google.” S8 implements this; S3 allows arbitrary top/bottom X, including top three or bottom ten. S1 found large datasets time-consuming; complexity quartiles were experimental, not narration thresholds. S2/S7 use a global average; none tests five parts or 10/100 thresholds. [seen]

## Length and layout

S2: minimum that lets users decide whether to dig deeper; concise, not a replacement. S5: 75% wanted to customize alt text; some wanted more than average/min/max, others wanted excess omitted; one preferred fragments to full sentences. S4: requests for succinct responses, repeat and text-copy access. S2 task usage: Q&A 71.9%, summary 22.5%, sonification 5.5%. [seen]

## Numbers, dates and lengths of time

S9 rounds to two decimals and inserts commas; no date/duration special case. S7: `35.25`; S2: `$290,000`. None tests spoken pronunciation or date/duration formatting. S1: a participant could not tell what spoken `12k` or `1k` referred to—context matters. [seen]

## Evidence from readers

- **S1:** 9 interviewees (2 blind since birth, 7 lost vision gradually; some partial); controlled: 36 screen-reader vs 36 non-screen-reader users (screen-reader group included partial vision). Accuracy 34% vs 87%; time 84.6s vs 27.2s. 33% of 27 visualizations undiscoverable. Screen-reader accuracy: Google Charts 73%, D3 17%, ChartJS 11%; Google’s hidden table helped accuracy but increased time. [seen]
- **S2:** 5 Wizard-of-Oz users; 22 recruited, 21 analyzed (20 complete/2 partial blindness among recruits); 6 interviewees. Compared with 36 prior screen-reader controls: 75% vs 34% accuracy; 54.1s vs 84.6s (122% accuracy improvement, 36% less time). [seen]
- **S3:** 12 screen-reader users; maps, no quantitative comparison. [seen]
- **S4:** 12 role-study users (11 completely blind), 7 longitudinal (5 completely blind); separate task study: 10 completely blind vs 10 non-screen-reader users. Accuracy 5.6% higher for screen-reader users (not significant); 42.4s vs 22.0s. [seen]
- **S5:** 60 survey respondents (53 completely blind), 12 interviewees (10 completely blind), 3 diary users (2 completely blind) plus 3 creators. No controlled speed/accuracy comparison; 3/3 creators rated implementation difficulty 1/7. [seen]

## Against the draft

- **P1:** Strong support for title/axes; S2 includes y range, S7 omits it. [seen]
- **P2:** Strong counterevidence: S1 requests trend wording (up/down/stagnant); S4 finds trend, best-fit and correlation requests. S2 says summary trend is absent, not undesirable. [seen]
- **P3:** Weak counterevidence: global average (S2/S7); five windows untested. [seen]
- **P4:** Strong support: extrema and corresponding x; S4 says extrema most sought. [seen]
- **P5/P6:** No thresholds; S4/S8 support opt-in listings and tables. [seen]
- **P7:** S5 supports fragments for some; no mandatory line-per-series evidence. [seen]
- **P12:** Strong counterevidence: S1/S4 found point/series comparisons; S8 automatically compares multiple requested values. [seen]

## Anything surprising

- S1: a table was more accurate but slower. S2’s intervention combined modes; summary alone wasn’t evaluated. [seen]
- S5: 73% wanted customizable tables, 48% sonification, 8% verbal Q&A (not mutually exclusive). All three diary users wanted settings definitions. [seen]
