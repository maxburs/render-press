# Sources

| Name | Link | Kind | Charts covered | Status |
|---|---|---|---|---|
| Apple Human Interface Guidelines: Charts | https://developer.apple.com/design/human-interface-guidelines/charts | guideline | line, bar, other | seen |
| Apple Human Interface Guidelines: Charting data | https://developer.apple.com/design/human-interface-guidelines/charting-data | guideline | line, bar, other | seen |
| Apple WWDC21: Bring accessibility to charts in your app | https://developer.apple.com/videos/play/wwdc2021/10122/ | tool/demo | line, bar, scatter | seen |
| Apple: Representing chart data as an audio graph | https://developer.apple.com/documentation/accessibility/representing-chart-data-as-an-audio-graph | tool/source example | scatter, line | seen |
| Apple WWDC22: Swift Charts: Raise the bar | https://developer.apple.com/videos/play/wwdc2022/10137/ | tool/demo | bar, line | seen |
| Apple: View your data in Health | https://support.apple.com/guide/iphone/view-your-health-data-iphe3d379c32/ios | tool/practice | health time series, bar | seen |
| Apple: Check stocks | https://support.apple.com/guide/iphone/check-stocks-iph1ac0b1bc/ios | tool/practice | stock line | seen |
| Google Sheets: Make documents accessible | https://support.google.com/docs/answer/6199477?hl=en | guideline | generic graphics; Sheets images | seen |
| Google Sheets: Line charts | https://support.google.com/docs/answer/9142593?hl=en | tool/practice | line | seen |
| Google Sheets: Add data labels, notes, or error bars | https://support.google.com/docs/answer/9085344?hl=en | tool/practice | line, bar, other | seen |
| Google Sheets: Add & edit a chart | https://support.google.com/docs/answer/63824?hl=en | tool | line, bar, other | seen |
| Looker Studio: Time series reference | https://docs.cloud.google.com/data-studio/time-series-reference.md.txt | tool | line/time series | seen |
| Google Finance: Follow & compare securities | https://support.google.com/websearch/answer/7579076?hl=en | tool/practice | stock line | seen |
| Android: Make apps more accessible | https://developer.android.com/guide/topics/ui/accessibility/apps | guideline | no chart-specific example | seen |

# What descriptions say

**Line/time series:** Apple HIG says to speak chart purpose and main features in a title and summary. Without Audio Graphs, identify type, axis meanings and bounds; put context (date/location) before details. Real VoiceOver: “1960. 268 births per 10,000 people,” spoken while scrubbing for the maximum. Stocks lists recent price, daily percentage change and market cap; details include 52-week high/low, Beta, EPS and average trading volume. Health flags significant changes, showing how much and how long; weekly/monthly/yearly views exist.

**Bar:** Swift Charts exposes an accessibility element for each mark/group and speaks label/value pairs; custom labels add units. Real transcript: “Cachapa, 916 sold. Injera, 850 sold.” HIG says Health labels each Steps bar because actual counts per tracking period matter.

**Other:** Apple’s demo says automatically inferred summaries identify shape, trend and outliers; its scatter chart has a downward trend and high outlier. Developer-authored, not automatic: “The chart shows that fuel efficiency decreases as vehicle weight increases.”

# Long series and many items

Apple WWDC21 says not to create an element for every one of hundreds/thousands of points: use “reasonable intervals,” with no numerical size. HIG suggests groups; Maps summarizes elevation changes over route portions, while Health Steps exposes every bar. No source gives Apple’s inference algorithm or an average-of-five rule. Looker Studio permits top/bottom N and aggregates remainder as “Others” by default: visualization, not spoken-summary.

# Length and layout

Apple WWDC21 recommends “a sentence or two” for a summary, presented separately from point navigation. HIG permits one succinct high-level label for a small chart in a button; dense charts can expose subsets. Sheets provides Enter/Tab/Esc navigation and recommends entering alt text, not a spoken ordering or length. Android recommends unique, nonredundant list descriptions, not a chart-specific layout.

# Numbers, dates and lengths of time

Apple’s API formats axis values through `valueDescriptionProvider`; units, dates and times are supported. WWDC distinguishes “5 cups” from “5”; HIG says “June 6” is clearer than “6/6,” and “60 minutes”/“60 meters” clearer than “60m.” HIG avoids subjective “rapidly,” “gradually” and “almost.” Sheets’ real data includes `213,933`. Looker’s visual data-label option renders `553,939` as `553.9K`; speech wasn’t tested. No source tested `4 d 8 h`, `12 min 41 s`, `842 ms` or `#482`.

# Evidence from readers

No blind-reader study, participant count or comparison was found. Apple’s transcripts demonstrate presenter use of VoiceOver and real output; hearing an outlier is a presenter observation. HIG reports product behavior (Maps/Health), not outcomes. No blind-reader accounts for Google Sheets, Looker, Finance or Android charts were verified.

# Against the draft

- **P1:** Apple supports type, axes and bounds without Audio Graphs; title/summary is separate. No prescribed count/x-range.
- **P2:** Apple HIG avoids subjective words but explicitly supports automatic trend/shape/outlier summaries and developer takeaways; “decreases as … increases” opposes a blanket ban. Design guidance, not reader evidence.
- **P3:** Grouping supports shortening dense series, not five equal bins or averages.
- **P4:** Apple’s maximum lookup and Stocks’ 52-week high/low support extrema with context, not mandatory listing of both.
- **P5/P6:** Maps groups versus Health Steps per-bar argues against universal thresholds; no evidence for 10 or 100.
- **P7:** Apple supports separate mark/group labels, not necessarily one line per series/lane.
- **P10:** Apple supports explicit units and unambiguous dates, not arbitrary abbreviations or a four-digit rule.
- **P11:** Apple says not to describe colors as a substitute for series identity.
- **P12:** Apple’s multi-series demo emphasizes comparing cities; omission of explicit comparisons isn’t an Apple requirement.

# Anything surprising

- Apple can infer trend/shape/outliers, but `summary` is developer-authored; don’t conflate them.
- Google Sheets recommends verifying automatic alt text, but its cited guidance describes an inserted image, not native-chart narrative.
- Google Finance documents comparison; the live chart returned a verification challenge, so spoken output remains **unverified**.
