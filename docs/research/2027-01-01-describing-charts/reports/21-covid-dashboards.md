# COVID-19 dashboards

## Sources

| Name | Link | Kind | Charts covered | Status |
|---|---|---|---|---|
| Siu et al. (2021), COVID-19 Highlights the Issues Facing Blind and Visually Impaired People in Accessing Data on the Web | [Stanford PDF](https://shape.stanford.edu/research/DataAccessibility/COVIDHighlights/siu2021dataCovid-2.pdf) | study | line, bar, other (dashboard, tables) | seen |
| Fan et al. (2023), The Accessibility of Data Visualizations on the Web for Screen Reader Users | [author PDF](https://accessiblegraphs.github.io/Papers/TheAccessibilityOfDataVisualizationsOnTheWebForScreenReaderUsers.pdf) | study | line, bar, other (tables, maps) | seen |
| Holloway et al. (2020), Non-visual access to graphical information on COVID-19 | [DOI](https://doi.org/10.1145/3373625.3418015); [abstract](https://api.openalex.org/works/https://doi.org/10.1145/3373625.3418015?select=title,abstract_inverted_index) | study | other (graphical COVID information) | described: abstract only; full paper unavailable |
| Monash University (2020), COVID-19 information accessibility lacking for blind and low vision Australians | [press release](https://www.miragenews.com/covid-19-information-accessibility-lacking-for-blind-and-low-vision-australians/) | practice | line, other (geographical graphics) | seen |
| Holloway et al. (2022), Infosonics: Accessible Infographics for People who are Blind using Sonification and Voice | [author PDF](https://muttler.net/research/papers/CHI2022Infosonics.pdf) | study | line, other (infographic) | seen |
| Stanford Accessible Graphics (2022), Daily Trends in Number of COVID-19 Cases in Vermont Reported to CDC | [live page](https://accessiblegraphs.github.io/vermont.html) | practice | line, bar | seen |
| Jeffries (2020), Blind Users Struggle with State Coronavirus Websites | [The Markup](https://themarkup.org/coronavirus/2020/04/21/blind-users-struggle-with-state-coronavirus-websites) | practice | other (dashboards, infographics) | seen |

## What descriptions say

- **Line:** Stanford’s total-cases alt text gives type/title, line count, x-axis label/range, y-axis range/increments, color, trajectory and endpoint. Example: “initially flat at zero and sharply increases in mid-March.” New cases combines bars and a seven-day moving average: bars peak above 70 in early April; moving average peaks above 40. Infosonics’ text gives topic, trends and turning-point figures for cases, deaths and recoveries, then dated events. Spoken introduction explains mappings: “First peak, 111 cases.”
- **Bar:** Stanford describes bars before the overlaid line; bars stay below 10 except for a June increase to almost 20. No standalone bar description was tested.
- **Timeline/flame:** no evidence.

## Long series and many items

No tests of five-bin averages, 10-item cutoff or 100-item cap. Stanford names a seven-day moving average and calendar turning points, not equal-duration bins. Siu/Fan participants wanted daily updates and local/global trends; some wanted individual values, others key takeaways. Tables helped retrieve/verify values but not broader patterns. Fan auditors found trends without values and vice versa.

## Length and layout

Fan participants found key-metric summaries most digestible; authors recommend top placement and adjacent definitions. Users wanted progressive detail, zooming and links to points; sequential reading/comparison imposed cognitive load. Fan auditors found values preceding axis/category labels confusing. Infosonics’ text had structured headings and was quicker than audio. No word limit tested.

## Numbers, dates and lengths of time

Stanford uses `7-day moving average`, axis ranges/increments and approximate peaks (“past 70”); dates are January 22 to July 29, without a year. Infosonics says `March 4th, 2020`, `111 cases`, `700 cases`. Fan auditors reported a screen reader saying “one comma zero zero zero” instead of “one thousand” for a table. No tests of `5,365` or duration abbreviations.

## Evidence from readers

- **Siu/Fan:** 127 blind/visually impaired screen-reader users (54 totally blind, 40 legally blind); 12 follow-up participants (9 JAWS, 2 NVDA, 1 VoiceOver). 94% (117/125) worried about accurate, timely COVID data; 77/98 (79%) requesting improved access mentioned graphs/statistics. Fan: 28/85 (33%) wanted better descriptive text; 15/85 (18%) valued raw data for verification. The 12 compared table, sonification and alt text plus table to decide between states; almost all (P3–P12) combined representations. Overlapping samples.
- **Infosonics:** 18 BLV adults, 14 totally blind; compared text, traditional sonification and infosonic. Text easier to understand than infosonic (p=.021); infosonic easier than sonification (p=.030). Text and infosonic tied in preference (p=1.00; rankings figure n=15). Nine learned something new from text, versus four from sonification and three from infosonic. Mean exploration: 2.28, 5.64 and 7.33 minutes respectively.
- **Holloway/Monash:** 20 BLV and 63 sighted respondents; 79% of BLV felt well-informed, but only 30% had exposure to data/graphics such as cases over time; 45% relied on sighted assistance. No blind-only counts or chart-format comparison.
- **The Markup:** 50 state homepages audited; two screen-reader users and two experts interviewed; 12/50 lacked alternative text. One blind user could not detect a Washington infographic despite an accessible table elsewhere.

## Against the draft

- **P1 supports, strong:** Stanford gives title/type, date range and series/axis context; Fan auditors valued these and source/update time.
- **P2 mixed:** Fan documents distrust of subjective descriptions (supports facts-only); a Siu participant sought “sharp rises,” and Stanford uses trend language (against prohibition). Infosonics’ writer used “erratic”; readers called text factual, suggesting false confidence.
- **P3 untested:** Stanford uses seven-day averages and turning-point dates, not five equal parts; no evidence five bins are wrong.
- **P4 supports, moderate:** peaks/turning points recur; a Siu participant explicitly sought local/global extrema.
- **P5/P6 untested:** no listing threshold reported.
- **P7 layout supports, weak:** Fan recommends navigable, progressively revealed parts; no evidence for one line per series.
- **P10 supports, moderate:** comma finding supports natural-number presentation; no duration evidence.
- **P11 mixed:** Stanford names colors; Fan’s mixed-vision auditors appreciated color information (against blanket exclusion; not a blind-reader preference test).
- **P12 mixed:** Fan participants compared states; retaining values was burdensome.

## Anything surprising

- Fan users wanted raw data because descriptions select what merits mentioning.
- Infosonics text was faster/easier; audio enabled independent judgment and mental imagery.
