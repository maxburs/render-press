# Sources

| Name | Link | Kind | Charts covered | Status |
|---|---|---|---|---|
| r/Blind: How do blind people interact with data? | [Thread](https://www.reddit.com/r/Blind/comments/l9ms1w/how_do_blind_people_interact_with_data/), [public archive](https://api.pullpush.io/reddit/search/comment/?link_id=l9ms1w&limit=100) | forum | generic charts; pie mentioned | seen |
| r/Blind: Finance professionals | [Thread](https://www.reddit.com/r/Blind/comments/17dwn1k/any_finance_professionals_who_are_100_visually/), [archive](https://api.pullpush.io/reddit/search/comment/?link_id=17dwn1k&limit=100) | forum | generic work charts | seen |
| r/Blind: Is getting a Fitbit a really bad idea? | [Thread](https://www.reddit.com/r/Blind/comments/elgmzr/is_getting_a_fitbit_a_really_bad_idea/), [archive](https://api.pullpush.io/reddit/search/comment/?link_id=elgmzr&limit=100) | forum | fitness graphs, unspecified | seen |
| r/Blind: Making websites accessible | [Thread](https://www.reddit.com/r/Blind/comments/n2wndd/i_am_trying_to_make_my_websites_more_accessible/), [archive](https://api.pullpush.io/reddit/search/comment/?link_id=n2wndd&limit=100) | forum | generic charts | seen |
| AppleVis: Most Accessible Apps for Stocks | [Thread](https://www.applevis.com/forum/ios-ipados/most-accessible-apps-stocks) | forum | stock data; chart type unspecified | seen |
| AppleVis: Presenting a scientific paper with Keynote and VoiceOver | [Thread](https://www.applevis.com/forum/mac/presenting-scientific-paper-keynote-voiceover) | forum | line (curves), tables | seen |
| AppleVis: Accessifying Maps, Graphs, Charts and the Like | [Thread](https://www.applevis.com/forum/accessibility-advocacy/accessifying-maps-graphs-charts) | forum | generic graphs; maps/infographics | seen |
| AppleVis: VoiceOver issue with Swift Charts | [Thread](https://www.applevis.com/forum/app-development-programming/voiceover-issue-swift-charts) | forum | line/time series (hourly rainfall) | seen |
| AppleVis: Weather Gods 4.9.4 | [Thread](https://www.applevis.com/forum/ios-ipados/weather-gods-494-voiceover-improvements-almanac-pollen-timeline-more) | forum/practice | hourly weather charts, multi-pane | seen |
| AppleVis: VoiceOver navigation of precipitation charts | [Bug report](https://www.applevis.com/bugs/ios/voiceover-navigation-precipitation-charts-weather-app-slow-unreliable) | forum | hourly precipitation | seen |
| Hacker News: Grafana/uPlot accessibility discussion | [Thread](https://news.ycombinator.com/item?id=27442097) | forum | line/time series, bar, pie, heatmap (discussed) | seen |
| JAWS: Excel charts and pivot tables | [Group thread](https://groups.io/g/M365-Accessibility/topic/excel_charts_and_pivot_tables/92636497) | forum | generic Excel charts | unverified |

Reddit originals returned a JavaScript challenge; “seen” means I opened the public archive and read original comments. The JAWS page returned a bot check; its search snippets are not evidence here. No relevant chart-description passage was found on program-l or AudioGames.

# What descriptions say

**Line/time series:** AppleVis’s blind presenter wants curve identities and roughly where they cross if that is the slide’s point; example (paraphrase): “these two curves cross here.” Swift Charts reports hourly x values, amount y values, then a three-hour summary with hourly detail; actual wording was not supplied. Weather Gods offers day selection, then hourly navigation; it separately announces peak UV and when. **Bar/generic:** the finance/data threads discuss number access, not fixed chart descriptions; no real bar example. The data thread suggests alt text explaining data points, and a linked text/table equivalent for complex charts. Example (paraphrase): give me values and how many of each value there are. **Timeline/flame:** none found; Weather Gods’s “Timeline” is hourly weather, not state history.

# Long series and many items

Swift Charts groups three hours, then offers each separately; no averaging rule is stated. The data thread prefers querying columns, filtering rows and asking for counts/averages. The uPlot maintainer asks how to summarize 100 noisy trendlines with 2,000 points each; no answer or threshold. No forum tested 5 bins, 10 values or 100 items.

# Length and layout

The data thread recommends detailed explanations plus alt text and linked text/tables for complex charts; another commenter prefers a text REPL with adjustable verbosity. The website thread says descriptions should fit the graphic’s role and navigation structure matters; no prescribed lines or sentences. Apple’s precipitation report documents delayed speech and focus jumping to “Show map”; a container-rotor workaround was reported.

# Numbers, dates and lengths of time

Swift Charts’ user explicitly reported missing units in the three-hour summary, although individual hours had units. Weather Gods says minutely precipitation charts use full units rather than abbreviated letters; peak UV includes when. No source evaluated separators, date wording or spoken durations.

# Evidence from readers

No formal study or comparison. Data thread: at least one explicitly very-low-vision respondent prefers interactive text and dislikes charts; another works as an analyst but does not explicitly say they are blind, and recommends detailed explanations plus alt text. Finance: one explicitly legally blind chartered accountant reports no Excel/screen-reader problems and considers another team member making graphs reasonable; others disagree about chart access. Fitbit: one account reports accessible heart-rate-zone times, active minutes and sleep score but inaccessible graphs; blindness not stated. AppleVis: one explicitly blind presenter describes crossing-curve detail; Swift Charts’ developer reports one VoiceOver user’s complaint (blindness unstated); the Apple bug gives no participant count. No numerical outcomes.

# Against the draft

- **P1:** Moderate support for a short label plus longer detail; data thread explicitly recommends both. No evidence for a fixed opening sentence.
- **P2/P12:** The blind presenter’s request for which curves cross and where goes against forbidding *factual* comparisons (P12); no evidence on trend adjectives (P2).
- **P3:** Weak counterpoint: Swift Charts offers a three-hour summary plus drilldown, but no method or test.
- **P4:** AppleVis stock requester wants daily high and low; moderate support, though not explicitly chart wording.
- **P5/P6:** No threshold evidence; the data thread’s raw-access request weakly cautions against summary-only access.
- **P7:** No support for a fixed line-per-series format; no source tested it.
- **P10:** Strong practical support for including units in summaries, not merely detailed points.

# Anything surprising

- The blind presenter needed chart alt text *while presenting*, not just afterwards; relationships beat generic summary.
- An AppleVis poster considered text insufficient for some complex graphics and proposed audio/tactile alternatives; not tested.
- The fitness account could read aggregate heart-rate-zone times but not the graph; the finance account preferred data to chart-making.
