# Data-to-text generation for time series

## Sources

| Name | Link | Kind | Charts covered | Status |
|---|---|---|---|---|
| V: Reiter & Sripada, *Human Variation and Lexical Choice* (2002) | [ACL PDF](https://aclanthology.org/J02-4007.pdf) | study | line (weather, turbine sensors) | seen |
| T: Reiter & Sripada, *Learning the Meaning and Usage of Time Phrases* (2003) | [ACL PDF](https://aclanthology.org/W03-0611.pdf) | study | line (marine weather) | seen |
| G: Sripada et al., *Generating English Summaries … Using the Gricean Maxims* (2003) | [paper PDF](https://static.aminer.org/pdf/PDF/000/473/301/generating_english_summaries_of_time_series_data_using_the_gricean.pdf) | study/tool | line (weather, turbine, ICU) | seen |
| U: Yu et al., *SumTime-Turbine* (2003) | [paper PDF](https://static.aminer.org/pdf/PDF/000/375/129/sumtime_turbine_a_knowledge_based_system_to_communicate_gas_turbine.pdf) | study/tool | line (multi-channel turbine) | seen |
| Y: Yu et al., *Choosing the content of textual summaries of large time-series data sets* (2007) | [Cambridge abstract](https://doi.org/10.1017/S1351324905004031) | study | line (turbine) | described |
| M: Sripada et al., *NLG meeting Weather Industry Demand* (2014) | [ACL PDF](https://aclanthology.org/W14-4401.pdf) | study/tool | line (site weather) | seen |
| A: Arria for Business Intelligence | [vendor documentation](https://www.arria.com/integrations/) | tool | line, bar, other | seen |
| N: Narrative Science, *Increasing speed to insight with data visualizations* (2018) | [vendor case-study PDF](https://cdn.featuredcustomers.com/CustomerCaseStudy.document/narrative-science_usaa5_98987.pdf) | practice/tool | other (40 dashboard charts; no chart types specified) | seen |
| I: Stats Perform, Automated Insights | [vendor documentation via Jina](https://r.jina.ai/https://www.statsperform.com/automated-insights/) | tool | other (sports event/season series; chart type not specified) | seen |
| R: Reiter, *We need to understand what users want!* (2022) | [author account](https://ehudreiter.com/2022/08/08/we-need-to-understand-what-users-want/) | practice | line (marine weather) | seen |

## What descriptions say

- **Line/weather:** G gives forecast period, then wind, waves/period, weather, visibility, temperature and cloud. Wind reports direction, range and turning points: “WSW 10-15 increasing 17-22 by early morning” (G). M gives conditions, temperature high/low and timing, then wind: “A mild night with temperatures of 6C” (M).
- **Line/turbine:** U gives subsystem, channels and operating-state/date range; then simultaneous events, counts and times; then exceptional channel patterns: “Spikes in all channels at 21:49:49 and 23:55:57” (U). G groups related multi-channel spikes and omits isolated ones. Arria advertises line/bar descriptions, trend/ranking/variance/anomalies and correlations; no generated chart text was visible (A).
- N generates plain-English driver/key-insight narratives alongside dashboard visualizations.

## Long series and many items

G uses linear segmentation and endpoints, not equal-window averages. A seven-point wind series became two endpoints; interpolation preserves observations, while regression could report 5 instead of observed 8 knots. Forecasters merged more than the prototype. U collapses nearby simultaneous events: five sets became three; isolated small spikes can be omitted. It handled ~600 points/second across 250+ channels. Y describes significant-pattern selection and aggregation for 100KB+ data (abstract only). No source supports fixed five, ten or 100 thresholds. (G,U,Y)

## Length and layout

G uses field labels, removes repeated direction/verbs, and maintains consistent ordering (channel or time, not alternating). U uses background and interesting-pattern paragraphs. Y targets “a few sentences” (abstract). M found 177 characters median; 26/35 respondents called it about right (74%), 7/35 too short/long (20%, not split), 2/35 unsure (6%); no accessibility limit. (G,U,Y,M)

## Numbers, dates and lengths of time

G uses weather ranges (10–14, not 12), broad directions and relative times for forecast uncertainty; U gives explicit times/units (`21:49:49`, `28 Nov 99`). T found “by evening” meant 1800 for two writers, 0000 for another; 2,539 aligned pairs; 86% correct matching for unambiguous clock phrases. Readers disliked inconsistent timing and “later”; R reports SumTime adopted consistent phrases such as “by midnight.” No screen-reader pronunciation tests. (G,T,U,R)

## Evidence from readers

- M: 35 end-user respondents; blind count unreported. 34/35 (97%) said text helped; 32/35 (91%) would recommend it, 3/35 (9%) would not. No task-performance comparison.
- G: 607 forecaster phrases; 178 (30%) matched exactly, 125 (20%) could not align, 664 edits elsewhere; 302 (46%) lexical, 138 (21%) ellipsis. These were professional editors; blind count unreported.
- V: two experts described 38 gas fragments (mean 8.3 words); no identical descriptions; disagreement on “oscillation” for two signals. Also 1,099 forecasts/five writers; “by evening” varied significantly (p<.001). R reports reader preference for some generated forecasts, no sample size/rates. N reports 40 dashboard charts, not readers; no blind-reader evidence.

## Against the draft

- **P1:** U supports contextual structure first; no chart-type/series-count convention tested.
- **P2:** Strong counterevidence to banning trend words: G uses increasing/easing; V shows synonyms can be interchangeable while “oscillation” is disputed. Avoid ambiguity, not all trend words.
- **P3:** G supports meaningful endpoints over indiscriminate averaging; fixed five-part means untested. U also selects events, not averages.
- **P4:** U/G show a large isolated spike can be noise; extrema alone are insufficient.
- **P7:** G supports consistent grouping/ellipsis, but permits channel or time order; not universally one line per series.
- **P10:** T/R support explicit, consistent times; G supports ranges for prediction uncertainty, not observed chart values.
- **P12:** U groups simultaneous cross-channel events; A advertises correlations. Counters a blanket ban, not proof of blind-reader demand.

## Anything surprising

- Forecasters omit “remaining” for a flat interval; anchor the next rise with “from evening” (G).
- Direction changes below 44° could be ignored below 15 knots for a North Sea rig versus 10 knots for Persian Gulf rigs (G).
- Automated Insights now advertises sports previews, live milestones, recaps and seasonal player bios; not accessibility or chart descriptions (I).
