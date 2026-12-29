# Browser timing

## Sources

| Source | Mark | Start column and value as written | Start code | Unit: where / which | How it ends (column and value) | Other time columns in same row |
|---|---|---|---|---|---|---|
| [Resource Timing API](https://w3c.github.io/resource-timing/#terminology) / [MDN](https://developer.mozilla.org/en-US/docs/Web/API/PerformanceResourceTiming) | described | `startTime`: none seen | O | docs / ms from navigation | end `responseEnd`: none seen; length `duration`: none seen | `fetchStart`, `redirectStart`, `redirectEnd`, `requestStart`, `responseStart`, `workerStart=0` if no worker |
| [Navigation Timing spec](https://w3c.github.io/navigation-timing/#introduction) | described | `startTime`: `0.000` (spec example) | O | docs / ms from navigation | end `responseEnd`: `100.000` (example); `loadEventEnd` / `duration` | `domInteractive`, `domContentLoadedEventStart`, `domContentLoadedEventEnd`, `loadEventStart` |
| [User Timing API](https://developer.mozilla.org/en-US/docs/Web/API/Performance_API/User_timing) | described | `startTime`: `12.5` (mark example) | O | docs / ms | mark `duration=0`; measure `duration`: none seen; or pair named marks | `name`, `entryType`, `detail`; options `start`, `end`, `duration` |
| [HAR 1.2 spec](https://webperfwg.org/specs/HAR/Overview.html) / [sitespeed HAR fixture](https://github.com/sitespeedio/sitespeed.io/blob/main/test/fixtures/www-sitespeed-io.har) | seen | `startedDateTime`: `2016-01-03T11:30:01.803+01:00` | T | values / ISO datetime; docs / ms for lengths | length `time`: `200` | `timings.blocked=11`, `dns=112`, `connect=31`, `send=2`, `wait=30`, `receive=14` |
| [WebPageTest HAR fixture](https://github.com/catchpoint/WebPageTest.api-nodejs/blob/master/test/fixtures/responses/har.json) | seen | `startedDateTime`: `2012-08-16T18:27:29.994+00:00` | T | values / datetime; docs / ms lengths | length `time`: `1491` | `timings.wait=1347`, `receive=144`, `dns=-1`, `connect=-1`, `ssl=-1`; page `startedDateTime=2012-08-16T18:27:29.000+00:00` |
| [WebPageTest result 2014](https://github.com/catchpoint/WebPageTest.api-nodejs/blob/master/test/fixtures/responses/testResults.json) | seen | request `load_start`: `"183"` | O | `load_ms` name / ms; others docs | end `load_end`: `249`; length `load_ms`: `"66"` | `date=1415299553`, `ttfb_start="183"`, `ttfb_end=247`, `download_start=247`, `download_end=249`, `dns_ms="-1"` |
| [WebPageTest result 2016](https://github.com/sitespeedio/sitespeed.io/blob/main/test/fixtures/webpagetest2.data.json) | seen | request `load_start`: `"148"` | O | name `load_ms` / ms; others docs | end `load_end`: `190`; length `load_ms`: `"42"` | `date=1457419639`, `all_start="107"`, `all_end=190`, `all_ms=83`, `download_ms=0` |
| [WebPageTest old timeline](https://github.com/catchpoint/WebPageTest.api-nodejs/blob/master/test/fixtures/responses/timeline.json) / [converter](https://github.com/catchpoint/WebPageTest/blob/master/www/getTimeline.php) | seen | `startTime`: `1348171818584.957` | U | docs / ms; converter multiplies by 1000 | end `endTime`: `1348171818610.957` | `type="ResourceReceivedData"`, `children`; top-level event timestamps are Unix ms |
| [Lighthouse network audit](https://github.com/GoogleChrome/lighthouse/blob/main/core/test/audits/network-requests-test.js) / [raw capture](https://github.com/GoogleChrome/lighthouse/blob/main/core/test/fixtures/traces/cutoff-load-m83.devtoolslog.json) | seen | `rendererStartTime`: `0`; `networkRequestTime`: `1` (assertion approximately) | O | [audit headings](https://github.com/GoogleChrome/lighthouse/blob/main/core/audits/network-requests.js) / ms | end `networkEndTime`: `702` (approximately); `finished=true` | `networkStartTimeTs=360725780729`, `transferSize=11358`; row 2 `networkEndTime=1289` approximately, `finished=false` |
| [Lighthouse User Timing fixture](https://github.com/GoogleChrome/lighthouse/blob/main/core/test/fixtures/artifacts/user-timing/trace.json) / [audit assertions](https://github.com/GoogleChrome/lighthouse/blob/main/core/test/audits/user-timing-test.js) | seen | mark `startTime`: `684.7999999523163` raw; `688.369` audit | O | docs / ms | measure `duration=6.7` audit; raw B/E `ts=302180404777` / `302180411477` | raw measure `args.startTime=1594.699999988079`; `name="fetch-end"`; mark `name="start"` |
| [Chrome DevTools network protocol](https://raw.githubusercontent.com/ChromeDevTools/devtools-protocol/master/json/browser_protocol.json) / [Lighthouse capture](https://github.com/GoogleChrome/lighthouse/blob/main/core/test/fixtures/traces/cutoff-load-m83.devtoolslog.json) | seen | `timestamp`: `360725.780729` | M | docs / seconds, monotonic | pair `Network.loadingFinished.timestamp=360726.482363` via `requestId` | `wallTime=1585669031.620509` (U, seconds); response `timing.requestTime=360725.781425` (M, seconds), `timing.dnsStart=0.26` (O, ms from request) |
| [Legacy Navigation Timing](https://developer.mozilla.org/en-US/docs/Web/API/PerformanceTiming/navigationStart) | described | `navigationStart`: none seen | U | docs / Unix ms | end `loadEventEnd`: none seen | `fetchStart`, `responseEnd`, `domContentLoadedEventStart`, `domContentLoadedEventEnd`; all legacy epoch ms |

## Numbers with a unit in the name

WPT `load_ms`, `ttfb_ms`, `dns_ms`, `connect_ms`, `ssl_ms`, `download_ms`, `all_ms` are lengths. Lighthouse `lrEndTimeDeltaMs` is an optional end offset (none seen); `lrTCPMs`, `lrRequestMs`, `lrResponseMs` are lengths (none seen). `networkStartTimeTs` ends in `Ts`, not a unit; code multiplies monotonic renderer start by 1000: ms. No `start_ms`, `end_ms`, `start_time_ms` or `startTimeMillis` seen.

## Lengths of spans and runs

- HAR sitespeed: requests 21–468 ms; page start to last request end ≈4,024 ms. WPT HAR: 62–9,012 ms; page `onLoad=13701` ms.
- WPT 2014: requests 66–477 ms; `fullyLoaded=1612` ms. WPT 2016: requests 37–391 ms; `fullyLoaded=1266` ms.
- WPT old timeline, including children: 0–312 ms; minimum positive 1 ms; full span 8,235 ms.
- Lighthouse raw first request 701.634 ms; last `Network.loadingFinished` is 1,552.417 ms after first request. Lighthouse User Timing `fetch-end`: 6.7 ms; marks have no duration.

## Unfinished or missing

- HAR: `-1` for nonapplicable optional timings; `send`, `wait`, `receive` must be nonnegative. WPT HAR: `onContentLoad=-1`, `onLoad=13701`.
- WPT: `dns_ms="-1"`, `ssl_ms="-1"`; reused connection: `connect_start="0"`, `connect_end="0"`, `ssl_start="0"`, `ssl_end="0"`. Lighthouse: missing/invalid end omitted (`undefined`); cutoff request `networkEndTime=1289`, `finished=false`.
- Navigation: `loadEventStart`/`loadEventEnd` zero before corresponding event; `unloadEventEnd` zero if unload incomplete. Resource cross-origin fallback: zero for restricted timestamps/size. WPT timeline: equal present start/end is zero-length, not missing.

## What the rules get wrong

- **1–2:** Identical `startTime` is O (`12.5`, `688.369`) but U (`1348171818584.957`) in WPT timeline; `endTime=1348171818610.957` is U too. No suffix: automatic recognition cannot distinguish; similarly Navigation `startTime=0.000` vs legacy `navigationStart` (Unix ms).
- **1, 4:** WPT `load_start="183"` / `load_end=249` and Lighthouse `networkRequestTime=1` / `networkEndTime=702` are O but lack unit; automatic offset picking misses them.
- **2, 5:** Chrome `timestamp=360725.780729` and `timing.requestTime=360725.781425` are M (seconds); same row `wallTime=1585669031.620509` is U (seconds). Lighthouse `networkStartTimeTs=360725780729` is M in ms. Charting raw would show ~360 million ms; `timing.dnsStart=0.26` instead counts ms from request start.
- **3, 4:** WPT `date=1457419639` (Unix seconds) coexists with O milestones `loadEventStart=1201`, `loadEventEnd=1204`. Choosing `date` could miss O starts; mixing them into a span would be wrong.
- **6:** `loadEventStart=0`/`loadEventEnd=0` can mean event not yet occurred, not an unfinished span; `dns_ms="-1"` is inapplicable, not negative duration.

## Surprises

- HAR `time` is a length; `startedDateTime` is wall time, but `pages[].pageTimings.onLoad` is an offset from page start. `ssl` is included in `connect`, not added twice.
- WPT `load_start="148"` is a string, `load_end=190` a number; `all_ms` mixes strings/numbers. `all_start="107"` precedes `load_start="148"` (connection setup); `load_ms="42"` excludes it.
- WPT `chromeUserTiming` repeats `fetchStart` (`4`, `195`) across redirects; `responseEnd=438` follows `domLoading=445` in array order. `userTimes.headerTime=518`, `logoTime=772` are named marks.
