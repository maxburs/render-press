# Counterevidence: descriptions that fail or go unread

## Sources

| Name | Link | Kind | Charts covered | Evidence |
|---|---|---|---|---|
| Jung et al., *Communicating Visualizations without Visuals* (2021) | [Full paper](https://arxiv.org/html/2108.03657) | study | line, bar, other (choropleth, scatter) | seen |
| Zong et al., *Rich Screen Reader Experiences* (2022) | [Full paper](https://arxiv.org/html/2205.04917v1) | study | line, bar/trellis, scatter, other | seen |
| Lundgard & Satyanarayan, *Accessible Visualization via Natural Language Descriptions* (2021) | [Full paper](https://arxiv.org/html/2110.04406) | study | line, bar, scatter | seen |
| Fossheim, *How (not) to make accessible data visualizations* (2020) | [Article and code](https://fossheim.io/writing/posts/accessible-dataviz-us-elections/) | practice | line, bar, other (maps) | seen |
| Fox News electoral bars: VoiceOver transcript | [Actual transcript](https://pastebin.com/raw/YdtDPhSP) | tool output | bar | seen |
| NYT election chart: VoiceOver transcript | [Actual transcript](https://pastebin.com/raw/DyLfwnNt) | tool output | line | seen |
| FiveThirtyEight simulations: VoiceOver transcript | [Actual transcript](https://pastebin.com/raw/51fueMYS) | tool output | bar/distribution | seen |
| Elsevier/Highcharts, *Making charts accessible* (2020) | [Article; blind tester’s account](https://www.elsevier.com/connect/making-charts-accessible-for-people-with-visual-impairments) | practice | line, other (scientific charts) | seen |
| AFB, *Beyond Alt Text* (2025) | [Article](https://afb.org/blog/entry/alt-text-age-ai) | practice | other (graphs mentioned; generic image example) | seen |
| W3C WAI, *Complex Images* | [Guideline](https://www.w3.org/WAI/tutorials/images/complex/) | guideline | bar, other | seen |

## What descriptions say

- **Line:** NYT’s transcript gives ticks and percentages, not candidate identities: `49.4%. 48.8%.` Fossheim documents this failure. Elsevier’s earlier chart simply read text elements; its revision supplied chart type/axes, then creator-written description, with point navigation separately. **Bar:** Fox reads `3 votes. 13 votes. 7 votes.` without state/candidate identities. FiveThirtyEight instead says `Trump, who wins in 10.4% of simulated outcomes` and gives Biden’s 89.2%, omitting exact counts. Fossheim calls that useful but notes keyboard/platform gaps. **Other:** Guardian map states read as “image” (Fossheim). No timeline/flame evidence.

## Long series and many items

No tested threshold for 10, 100 or five averages. Jung: raw values in alt text prevented table commands; separately formatted HTML tables allowed fluent navigation. Zong’s 393-row table: participants tabbed through at most 20–30 rows when prompted; outside the study they would skim a few and move on. Eight of 13 wanted filter/sort without wading line by line. Unstructured streams and unabridged tables both obstruct overview. No CSV-specific preference found.

## Length and layout

Jung: most wanted >2 sentences; suggestions spanned 2–8; one found >6 overwhelming. Preferred chart type/brief summary, detail, then data; a participant wanted unavailable sentence-by-sentence rereading. Zong: repeated labels helped when changing level but were redundant laterally; speed/order/verbosity varied; magnifier users preferred verbose *written* text but terse narration. A blind co-designer called Apple’s all-points reading “very play-or-stop” when seeking middle points. WAI: `aria-describedby` flattens headings and tables into a paragraph, hiding their structure.

## Numbers, dates and lengths of time

Fox’s transcript includes `1 votes`; lost context matters more. NYT repeats ticks/percentages without candidate associations. No source tests `4 d 8 h`, `12 min 41 s`, `842 ms`, dates, separators or rounding. Jung: participants wanted units/calculation definitions; one did not understand achievement gaps below one.

## Evidence from readers

- **Jung:** 22 (21 blind, 1 low vision), comparing brief/detailed, trend, raw-data alt text and formatted tables across four charts. All wanted underlying data; HTML-table recipients navigated fluently; raw-text recipients could not use table commands/track columns. 11/22 valued chart type; 14/22 trends; 4/22 spikes/dips. No accuracy/time test.
- **Zong:** 13 (7 totally blind, 4 almost totally blind/light perception, 2 low vision), comparing table, trellis and targeted scatterplot navigation. Tables were easiest to learn (median 4/5; trellis 3/5; p<0.01). All called tables primary; 8 wanted filter/sort; 9 described hypothesis testing. Not a direct fixed-description test.
- **Lundgard:** 30 blind vs 90 sighted ranked four content levels on 15 charts. 40% (12 blind) wanted combinations; ~12% of each group wanted maximum concision. A blind participant explicitly skipped inaccessible charts; another said encoding-only descriptions increase burden without effective information. Self-reports, not measured skipping rates.
- **Elsevier:** one blind tester (blind since birth), before/after Highcharts, self-report: standalone descriptions did not reveal relationships; interactive charts allowed independent interpretation instead of scheduling a paid/volunteer reader. Other tester counts not stated.

## Against the draft

- **P1/P7:** Jung supports chart type/structure first; Jung/Zong counter fixed one-line-per-series as the *only* route (moderate).
- **P2/P4:** Strong support for facts, not subjective commentary (Lundgard: 63%, 19/30 blind). Counter to extrema/means alone: one blind reader preferred overall trends/distributions; Jung’s 14/22 wanted trends.
- **P3:** No direct test of five equal-axis averages; Zong’s filter/sort requests do not validate any averaging.
- **P5/P6:** No threshold validation. Strong counter to listed items as sole access: Jung participants all wanted raw data; Zong users still needed a table. No evidence 100 is wrong as a *spoken* limit.
- **P11:** Jung: some wanted color when it encoded data, but later color references increased cognitive load; prefer names (weak/moderate).
- **P12:** A Jung participant wanted the numerical gap between series: optional comparison could help (weak/moderate).

## Anything surprising

- Fox’s exact values lost candidate identity; FiveThirtyEight’s inexact spoken percentages retained the key result.
- A blind Lundgard participant called Facebook/Apple auto-descriptions a “timewaster” and said `if I find an inaccessible chart or graph, I just move on`.
- AFB gives an AI generic-image example, not chart-specific evidence or reader counts; do not equate AI hallucinations with rule-based `render`.
