# Sources

Claims below: **seen** unless marked otherwise.

| Name | Link | Kind | Charts covered | Evidence |
|---|---|---|---|---|
| Alexa list navigation: customer experience guidelines | [GitHub](https://github.com/alexa/skill-components/blob/main/list-navigation/docs/CX_DESIGN_GUIDELINES.md) | Guideline/tool | Other: spoken lists | seen |
| Google Assistant: informational statements | [Google](https://developers.google.com/assistant/conversation-design/informational-statements) | Guideline | Other: spoken lists/menus | seen |
| Google Assistant: lists | [Google](https://developers.google.com/assistant/conversation-design/list) | Guideline/tool | Other: visual selection list | seen |
| Google Assistant: speech synthesis (SSML) | [Google](https://developers.google.com/assistant/df-asdk/ssml) | Tool | Other: spoken numbers, dates, times | seen |
| Met Office shipping forecast key | [Met Office](https://weather.metoffice.gov.uk/guides/coast-and-sea/shipping-forecast) | Guideline | Other: marine time forecast | seen |
| Met Office live shipping forecast | [Met Office](https://weather.metoffice.gov.uk/specialist-forecasts/coast-and-sea/shipping-forecast) | Practice | Other: marine time forecast | seen |
| BBC Radio 4 shipping forecast | [BBC](https://www.bbc.co.uk/weather/coast-and-sea/shipping-forecast) | Practice | Other: marine time forecast | seen |
| BBC football scores and fixtures | [BBC](https://www.bbc.co.uk/sport/football/scores-fixtures/2026-12-26) | Practice | Other: paired results | seen |
| Football results intonation: 2014 study slides | [University of York](https://www-users.york.ac.uk/~gb1055/research/2014_mFiL_slides.pdf) | Study | Other: spoken paired results | seen |
| BBC Global News Podcast: tech stocks | [BBC](https://www.bbc.co.uk/programmes/p0plnyvn) | Practice | Other: market time changes | seen |
| Union Bank telebanking guide | [Union Bank](https://www.ublocal.com/telebanking-user-guide/) | Tool/practice | Other: spoken balances, transactions | seen |
| DCMP Description Key: how to describe | [DCMP](https://dcmp.org/learn/617-description-key---how-to-describe) | Guideline | Other: educational video descriptions | seen |
| DCMP Description Key: what to describe | [DCMP](https://dcmp.org/learn/618-description-key---what-to-describe) | Guideline | Other: educational video descriptions | seen |

## What descriptions say

No source describes a line, bar, timeline or flame **chart**. Marine: warnings, pressure synopsis, then named areas; wind direction/force, sea state, weather, visibility. Example: “Northwest 4 to 6, occasionally 3 at first and 7 later.” Sports: league, home team, score, away team, score, status; BBC web example: “Aston Villa 2, Leeds United 0 at Full time.” Markets: headline movement, indexes, percentages; example: “Japan’s Nikkei index and South Korea’s Kospi closed 6% down on Friday.” Banking: balance, recent withdrawals/deposits/ATM transactions, repeat/back.

## Long series and many items

Alexa: complex items individually; up to **five** distinctive one-word items together without confusing most listeners. Paginate long lists; contextual relevance, count preamble, and “next,” “more,” “go back,” or “repeat.” Google: spoken menus short and few; visual lists recommend **2–10**, permit 2–30; not a spoken limit. Met Office: **31** areas, four daily issues, each **24 hours**; fixed template, separate gale warnings. No source tests five averages, weekly cuts, or a 100-item chart cap.

## Length and layout

Google: overviews create mental compartments; short, relevant prompts; implicit confirmation then new information. Spoken prompts carry the core even when visuals give details. Alexa: **350–400 ms** between items; ordinals help complex/indistinct options but can slow simple lists. DCMP: clear, concise; complete sentences if possible, fragments only when time is severely limited; label before definition; neutral voice; don’t fill every pause.

## Numbers, dates and lengths of time

Google SSML distinguishes cardinal, ordinal and digit reading (`10`); `12,345` is “Twelve thousand three hundred forty five” (US); `2:30pm` is “Two thirty P.M.”; `10-9` is “The tenth of September.” It supports 12/24-hour interpretation and abbreviation aliases. BBC market: `6%`; shipping: `UTC`, `18:00`, “later”; banking: `9` repeat, `8` back. **Unverified:** `4 d 8 h`, `842 ms`, `p95_ms` or `14:30` pronunciation.

## Evidence from readers

Football study: **60** respondents (30 male, 30 female); blind participation unreported. Fifteen BBC clips were trimmed before the away score; listeners predicted home win, away win or draw. Overall **74%** correct: **82%** home wins, **73%** draws, **68%** away wins; **300** judgments each. Regular exposure: **83%**, occasional **77%**, rare **68%**; football interest also correlated. No chart, blind-reader, timing or memory comparison.

## Against the draft

- **P1:** Strong analogical support for structure/context first: Google, Met Office, DCMP.
- **P2:** DCMP supports objectivity, not banishing trend words; BBC uses “sharp losses” plus “6% down.” Weak counterevidence to numbers-only; no blind chart test.
- **P3:** Met Office keeps ranges and occasional extremes (“3 at first and 7 later”), not averages. Weak counterevidence if means would hide important exceptions.
- **P5/P6:** Alexa’s five is for *distinctive one-word options*, not data values; Google’s 10 is for *visual selection*. Neither establishes ten values or 100 chart items.
- **P7:** Alexa and DCMP support name/context and short chunks, but DCMP prefers complete sentences where time permits; Alexa recommends complex items individually. Weak-to-moderate challenge to one long fragment per series.
- **P8:** Marine states/intervals use named periods and “later,” but no counts, totals or longest spans; no direct evidence for the proposed priority.
- **P10:** Google supports explicit reading modes; BBC and Met Office examples support ordinary units and UTC. The draft’s compact forms remain unverified; do not assume abbreviations are spoken correctly.
- **P12:** BBC reports both indexes “6% down”; this is a useful cross-series comparison, but not evidence from blind chart readers.

## Anything surprising

- The football study shows pitch itself can reliably signal outcome for listeners, yet can mislead when patterns vary; do not use intonation as the sole carrier of data.
- Alexa’s list guidance is for selection, while Google’s visual-list cap is explicitly for screen choice; neither is a safe chart threshold.
- The shipping forecast’s 24-hour window is explicit; “later” is meaningful inside that shared window, not a stand-alone timestamp.
