# Smart home and sensor histories

## Sources

| Name | Link | Kind | Charts covered | Evidence |
|---|---|---|---|---|
| Home Assistant History | https://www.home-assistant.io/integrations/history/ | tool | line, timeline | seen |
| Home Assistant Activity (formerly Logbook) | https://www.home-assistant.io/integrations/logbook/ | tool | timeline/event list | seen |
| Home Assistant History graph card | https://www.home-assistant.io/dashboards/history-graph/ | tool | line, timeline | seen |
| Home Assistant History Stats | https://www.home-assistant.io/integrations/history_stats/ | tool | timeline/state totals | seen |
| Home Assistant long-term statistics | https://www.home-assistant.io/docs/configuration/long-term-statistics/ | tool | line, bar | seen |
| Home Assistant statistics graph card | https://www.home-assistant.io/dashboards/statistics-graph/ | tool | line, bar | seen |
| Home Assistant Energy cards | https://www.home-assistant.io/dashboards/energy/ | tool | bar, line, other | seen |
| Home Assistant chart keyboard issue | https://github.com/home-assistant/frontend/issues/16229 | forum | bar | seen |
| Home Assistant chart keyboard implementation | https://github.com/home-assistant/frontend/pull/53533 | tool | line, bar, timeline exclusion | seen |
| Home Assistant 2026.9 release | https://www.home-assistant.io/blog/2026/09/02/release-20269/ | tool | line, bar, timeline, security | seen |
| Home Assistant calendar accessibility issue | https://github.com/home-assistant/frontend/issues/21327 | forum | timeline/history UI | seen |
| Google Nest Thermostat Energy History | https://support.google.com/googlehome/answer/9247300?hl=en-419 | tool | bar/timeline | seen |
| Ring Event History and Summary | https://ring.com/support/articles/16fks/Using-Event-History-Timeline | tool | timeline/event list | seen |
| Alexa DeviceUsage.Meter | https://developer.amazon.com/docs/alexaplus/device-apis/alexa-deviceusage-meter | tool | other/energy time series | seen |
| Home Assistant Assist sentences | https://www.home-assistant.io/voice_control/builtin_sentences/ | tool | other/voice status | seen |

## What descriptions say

- **Line:** Home Assistant announces each focused point’s time and value. Actual screenshot tooltip: “August 5, 2026 at 8:49:06 AM, Grid Power Base: 6,366 W.” Exact spoken output unverified. History supports named lines; eight entities maximum per card.
- **Bar:** Actual mouse tooltip: “12:00 AM - 1:00 AM / Grid consumption low tariff: 0.28 kWh / Total consumed 0.28 kWh.” Interval, series/value, then total. Energy cards also show source/amount and optional cost; device breakdown sorts highest usage first.
- **Timeline/state:** Home Assistant separates charts from Activity (newest first). Release example: “a light turned on, a door unlocked, a blind closed.” Selecting a row gives origin (person, state, schedule, integration or restart), automations/scripts, then entity change; millisecond order. Nest shows heating/cooling bars and total runtime; Ring lists motion, answered/missed rings and detection categories. Ring’s summary is documented, not shown.
- **Flame:** No relevant source found; not assessed.

## Long series and many items

Home Assistant stores 5-minute and hourly statistics separately; measurement means are time-weighted (a 4-minute value counts four times a 1-minute value), with minimum/maximum. Older hourly history uses means for measurements, end-of-hour readings for totals. Activity excludes numeric/unit/state-class sensors to avoid flooding; supports filters/CSV. Energy devices show all by default; `max_devices` keeps highest users (example: 5), hiding others; legends offer **More**. Nest’s thermostat shows 10 days; app offers day/week/month. Alexa recommends hourly–daily reports; more frequent data is not all recorded, less frequent is not useful. No source validates P3’s five parts or P6’s 100.

## Length and layout

Home Assistant announces individual points and offers keyboard shortcuts (`H`), not a long chart summary. Release 2026.9 covers line/bar, not timelines; the implementation PR explicitly excludes horizontal charts too (release claims energy device breakdown covered). History waits for targets; Activity defaults to all events. Energy’s source table can show totals only; comparisons place previous-period numbers below current ones. No spoken-description length limit found.

## Numbers, dates and lengths of time

History Stats gives time in hours, ratio (percent), and count; it counts already-matching state at period start and transitions between configured states as one event. `min_state_duration` can exclude brief changes (example: two minutes). Assist recommends “1 hour and 3 minutes” rather than “63 minutes” for voice timer input. Ring timestamps are in the viewer’s **current local time**, not the device’s home timezone. Nest distinguishes runtime from energy savings; Alexa distinguishes measured versus estimated use.

## Evidence from readers

Chart issue: one keyboard user (blindness unstated); mouse saw time/source/value/total, keyboard reached only buttons. They requested arrow-key access and screen-reader data, not a summary. Date-selector issue: one reporter describing blind users and NVDA/JAWS access (own blindness unstated); date/time selection required a mouse, still inaccessible December 2024 and March/September 2025. Neither was a controlled study; no accuracy or speed measurements.

## Against the draft

- **P1:** Interval and named series are useful as point/tooltip context, not a demonstrated global label.
- **P2:** Nest gives the main contributor to changes (weather/manual settings); counterevidence, not blind-reader preference.
- **P3:** Moderate counterevidence: native statistics use calendar/retention periods and time-weighted means; not five equal parts.
- **P4:** Supports min/max availability, not priority.
- **P5/P6:** No threshold support; Activity suppresses high-frequency sensors; energy graphs truncate by top usage.
- **P7:** Supports names; Activity’s newest-first order differs from P8.
- **P8:** Supports time/count/ratio; not longest-first or longest span. Distinguishes matches from transitions.
- **P10:** Supports explicit units/timezones; `0.28 kWh` shows why four digits cannot be universal.
- **P12:** Moderate counterevidence: Nest compares weeks/months and the previous seven-day average; Energy compares current/previous periods. No blind-reader preference established.

## Anything surprising

- Official chart PR excludes timelines and horizontal charts; release wording is broader.
- Activity details who/what triggered a change; P11 prohibits reasons for chart construction, not event causes.
- Alexa’s energy interface has **no user utterances**; it reports data to the dashboard, not spoken answers.
