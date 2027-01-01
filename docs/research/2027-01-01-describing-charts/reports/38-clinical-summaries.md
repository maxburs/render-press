# Clinical summaries

## Sources

| Name | Link | Kind | Charts covered | Evidence |
|---|---|---|---|---|
| Hunter et al. (2008), BT-45 ICU summaries | [PMC2656014](https://pmc.ncbi.nlm.nih.gov/articles/PMC2656014/) | study, tool | line, timeline (signals/events) | seen |
| Hunter et al. (2011), BT-Nurse shift summaries | [PMC3168319](https://pmc.ncbi.nlm.nih.gov/articles/PMC3168319/) | study, tool | line, timeline | seen |
| Belden et al. (2019), medication timeline | [PMC7647176](https://pmc.ncbi.nlm.nih.gov/articles/PMC7647176/) | study, tool | timeline, other (table) | seen |
| Bergenstal et al. (2013), AGP standardization | [PMC3737658](https://pmc.ncbi.nlm.nih.gov/articles/PMC3737658/) | guideline, tool | line (modal day), timeline (daily views) | seen |
| Battelino et al. (2019), international CGM consensus | [PMC6973648](https://pmc.ncbi.nlm.nih.gov/articles/PMC6973648/) | guideline | line, timeline (time in ranges) | seen |
| Wright et al. (2020), clinical time-in-range interpretation | [PMC7755049](https://pmc.ncbi.nlm.nih.gov/articles/PMC7755049/) | practice | line, timeline | seen |
| Van der Plas et al. (2021), automated hypnograms | [PMC8521900](https://pmc.ncbi.nlm.nih.gov/articles/PMC8521900/) | study, tool | timeline (sleep stages) | seen |
| Van der Woerd et al. (2024), expert hypnogram interpretation | [Europe PMC abstract](https://www.ebi.ac.uk/europepmc/webservices/rest/search?query=EXT_ID%3A38038673&resultType=core&format=json) | study | timeline | described (abstract only; full text unavailable) |
| AASM (2018), arousal-based PSG scoring | [PMC6040795](https://pmc.ncbi.nlm.nih.gov/articles/PMC6040795/) | guideline | timeline (sleep/respiratory events) | seen |
| Faramand et al. (2021), automated ECG statements | [PMC8664995](https://pmc.ncbi.nlm.nih.gov/articles/PMC8664995/) | study, tool | line (ECG) | seen |
## What descriptions say

- **ICU:** BT-45: key event, then causal/contemporaneous events; repetitions grouped. Real human text: “T2 drifts down over the 45 minutes from 34 to 33.3C.” BT-Nurse: 12-hour shift by physiological system, current status/problems, events.
- **Medication:** name, strength, daily dose, instructions, start/stop/change dates/reasons; compare concurrent drugs and labs/vitals. Overview all medications; details on demand. Real task: “How many years has Alendronate been prescribed to the patient?”
- **Glucose:** AGP: statistical summary, modal-day curves, daily thumbnails. Adequacy, mean, variability, percentages/time in/below/above target; modal day: median, 25th/75th and 10th/90th percentiles. Real standard: `70–180 mg/dL`. Clinical order: adequacy, below-range, variability, above-range, improvement in range.
- **Sleep:** W, N1, N2, N3, REM (R), 30-second epochs; experts also use transitions/hour and stage distribution (abstract). Real guideline: “RDI = (# apneas + # hypopneas + # RERAs) × 60 / total sleep time in minutes.”
- **ECG:** real machine statement: `>>>Acute MI<<<`. No blind-reader ECG narrative found.

## Long series and many items

BT-45 sampled once/second, selected key events and grouped repetitions; it failed to aggregate a temperature trend once. AGP collapses days by time of day, not five equal parts; 14 days preferred, 7–10 may suffice; consensus recommends ≥70% sensor activity over 14 days. Sleep: 30-second epochs. No 10/100-item accessibility threshold found.

## Length and layout

AGP: one page, clinical statistics, optional research detail, modal-day graph/daily thumbnails. Medication: two years, all medications on one screen, zoom/detail. BT-45: paragraph/event; BT-Nurse: physiological sections. No evidence-based word/line/spoken-item limit; no screen-reader tests.

## Numbers, dates and lengths of time

Examples: `30-s`, `12 h`, `45 minutes`, `70–180 mg/dL`, `≥70%`. AGP: percentages/time in ranges, optionally episodes/day and mean duration. 2013 episode: ≥10 consecutive minutes (three readings at five-minute intervals); 2019 lists 15 minutes as an earlier, not core, metric. No blind speech-synthesis tests.

## Evidence from readers

- BT-45: 35 staff (9 senior/9 junior doctors, 9 senior/8 junior nurses); no blind participants reported. Graphs/human/automatic action scores: 0.33/0.39/0.34; human better than both (p=0.03), computer/graphs indistinguishable; difference mostly junior nurses.
- BT-Nurse: 54 nurses, 165 trials, 148 summaries, 31 babies; no blind participants reported. Positive: understandable 90.3%, accurate 70.3%, helpful 58.8%. 109/237 comments noted missing content, 46 incorrect content; 8/35 overall comments cited missing causal links/big picture.
- Medication: 23 physicians; no blind participants reported. Timeline/table accuracy: current 64%/50%; past 91%/17%; duration 93%/44%; new 62%/50%; dosage change 18%/0%. Faster in 4/5, nonsignificant; remote pilot.
- Sleep: 3 experts, up to 612 hypnograms (abstract); experts κ=0.38–0.50, models/experts κ=0.47–0.52. Automated study: 50 PSGs, 4–7 experts; accuracy 82.7%, 97.8% where experts/algorithm certain (63.3% of epochs). No blind participants reported.
- ECG: 2,400 patients, not readers; automated statements vs adjudicated outcomes: sensitivity 62.9% for STEMI, 30.7% for any ACS; specificity 95.6%/96.3%. No blind readers.

## Against the draft

- **P1:** moderate support for overview/adequacy first; BT-45 leads with clinical event.
- **P2:** moderate counterevidence: “drifts,” event grouping/causal links; nurses missed causal links/big picture. Not blind-reader evidence.
- **P3:** strong counterevidence to universal equal-part averages: AGP uses time-of-day medians/percentile bands and adequacy/variability alongside means.
- **P4:** weak support for extrema as a component: AGP highlights low/high risk/timing; time in ranges/variability also needed.
- **P7:** moderate counterevidence to rigid per-lane order: key event/physiological system; medications overviewed together.
- **P8:** supports counts/totals, counters longest-total sorting: glucose prioritizes below-range risk, sleep fragmentation, medication change dates/reasons. No longest-span priority found.
- **P10:** explicit units/compact times supported; spoken pronunciation untested.
- **P12:** weak domain-specific counterevidence: medication readers wanted concurrent-drug/lab/vital comparisons; not arbitrary chart series.

## Anything surprising

- AGP’s cases have similar average glucose/GMI but different below-range exposure; the paper prioritizes that difference.
- 69% of adjudicated ACS cases had neither automated “acute MI” nor “acute ischemia.”
- Nurses asked for more content more often than less, but the prototype lacked whole physiological systems.
