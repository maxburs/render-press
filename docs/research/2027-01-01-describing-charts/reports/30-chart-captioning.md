# Chart captioning datasets and models

## 1. Sources

| Name | Link | Kind | Charts covered | Status |
|---|---|---|---|---|
| Chart-to-Text (Kantharaj et al., 2022; 44,096 charts) | [Full paper](https://arxiv.org/html/2203.06486v3) | study/dataset | bar, line, area, scatter, pie | seen |
| VisText (Tang et al., 2023; 12,441 charts) | [Full paper](https://arxiv.org/html/2307.05356) | study/dataset | bar, line, area | seen |
| AutoChart (Zhu et al., 2021) | [Full paper](https://arxiv.org/html/2108.06897) | study/dataset | bar, line, scatter | seen |
| LineCap (Mahinpei et al., 2022; 3,528 charts) | [Full paper](https://arxiv.org/html/2207.07243) | study/dataset | line | seen |
| LineCap annotations | [Raw test labels](https://raw.githubusercontent.com/anita76/LineCapDataset/main/test_labels.csv) | tool/data | line | seen |
| SciCap (Hsu et al., 2021) | [Full paper](https://arxiv.org/html/2110.11624) | study/dataset | graph plots, bar, other figures | seen |
| SciCap+ (Yang et al., 2023) | [Full paper](https://arxiv.org/html/2306.03491v1) | study/dataset | scientific graph plots | seen |
| ChartSumm (Rahman et al., 2023) | [Full paper](https://arxiv.org/html/2304.13620) | study/dataset | line, bar, pie | seen |
| FigCAP (Chen et al., 2019) | [Full paper](https://arxiv.org/html/1906.02850v1) | study/dataset | bar, line/dot-line, pie | seen |

## 2. What descriptions say

- **Bar:** [seen, 1] Statista often starts with subject/date, then ranks categories and gives values: “In 2019, Singapore imported approximately 236.8 billion Singapore dollars worth of machinery and equipment”; next comes the runner-up. [seen, 2] VisText: title/type, axes, statistics, patterns. [seen, 3] AutoChart compares categories and special points.
- **Line:** [seen, 2] VisText: type/title/axes before statistics/trends; its model often gives trend then minimum/maximum. [seen, 4–5] LineCap: each line separately, then overall relative rate, intersections and vertical order; example: “Line 1 decreases at a faster rate than line 2. Both lines converge near xlabel 1024.” Segments follow chronological order.
- **Area:** [seen, 2] Same VisText rules; example model statement: “The highest was in 2015 at 80k and the lowest was in 2000.” [seen, 6–7] Scientific captions emphasize findings/context, not universal reading order. [seen, 9] FigCAP’s synthetic pie/dot-line captions identify type, labels and relations; no timeline/flame evidence.

## 3. Long series and many items

[seen, 2] VisText uses univariate charts, 10–500 rows; larger tables are randomly sampled, not binned. [seen, 3] AutoChart uses 2–8 x values, 1–2 series: dataset limits, not reader thresholds. [seen, 4] LineCap caps charts at five lines, describing each separately; exact axis values are often omitted. [seen, 1, 2, 8] No source tested 10/100 listing thresholds or five equal-part averages.

## 4. Length and layout

[seen, 2] VisText L1: 1 type/title sentence plus 1–2 axes sentences; average 255 characters/2.5 sentences. L2/L3 averages 177 characters/2 sentences; 95% of coded statements were L2/L3. [seen, 3] AutoChart averages 8 sentences/140 words: overview → optional structure → trend/numbers → optional evaluation → conclusion. [seen, 4] LineCap: 14 words/line, 26 overall; no value references was the mode. [seen, 6] SciCap: 70.47% of graph captions are single-sentence; one collection caps captions at 100 words, not points. [seen, 1] Pew summaries were about twice Statista’s length.

## 5. Numbers, dates and lengths of time

[seen, 1] Real examples: “236.8 billion,” “9.12 percent,” “2019.” [seen, 2] VisText: “80k.” [seen, 4–5] LineCap normalizes values to `_value_`; labels are `xlabel`, `ylabel`, `Line n`. [unverified] No source tested screen-reader pronunciation, date/time abbreviations or duration speech.

## 6. Evidence from readers

- [seen, 1] Four native-English internal annotators, 150 charts/450 comparisons; blindness unreported. Table-input T5 beat OCR-input T5 significantly on factual correctness, coherence and fluency; agreement excluding ties: 74.3%.
- [seen, 2] Prolific writers explicitly sighted; count unstated, blind=0. Authors coded 230 human captions: 180 statistical, 253 perceptual/cognitive statements. Separately, 241/512 model statements were accurate; authors’ judgments, not blind-reader testing.
- [seen, 3] 30 linguistics researchers wrote 60 descriptions; 600 crowd raters, blind count unreported. Generated versus human: no significant naturalness/informativeness/quality differences (p=.056/.288/.227); line-chart informativeness 4.6 vs 4.4.
- [seen, 4] Mechanical Turk rated 100 figures; rater/blind counts unreported; mean 3.20/5, single-line 3.43; 2/3/4/5 lines: 3.13/3.03/3.22/3.36. [seen, 7] Two CS PhDs, blind count unreported, rated 100 ground-truth/model captions; ground truth averaged 1.95/2.07 on a 1–4 scale.

## 7. Against the draft

- **P1:** [seen, 2–3] Supports structure first, not its single-sentence limit; VisText uses 2–3. **P4:** [seen, 1–2] Strong support for extrema; VisText gives locations, but 86 identity errors (22.93%) warn to preserve correct categories/dates.
- **P2/P12:** [seen, 2–5] Strong counterevidence: VisText solicits trends/patterns; LineCap gives relative rate, intersections and ordering; AutoChart compares time points/categories. This is author/crowd practice, not blind-reader preference. [seen, 1, 2, 8] Caution: models hallucinate; VisText had 32 direction (8.53%) and 4 stability errors (1.07%).
- **P3/P5/P6:** [seen, 2–4, 6] No evidence for five averages, 10-item listing or 100-item global cap; SciCap’s 100 is words. **P7:** [seen, 4–5] Separate per-line fields supported; no evidence for mandatory colon-led lines. **P11:** [seen, 5, 9] LineCap numbers lines; FigCAP explicitly uses colors in synthetic captions.

## 8. Anything surprising

- [seen, 2] VisText’s 1,024 input/512 output character limits can truncate a long title or L2/L3 caption: not an accessibility recommendation.
- [seen, 4] LineCap’s common words include “roughly” and “constant”; rates/segments are more common than exact values.
- [seen, 2] Repetition: 117 model statements (31.2%), the most common error. [seen, 8] ChartSumm: a model called 62.1 **billion** cubic meters **million** and falsely described an increase.
