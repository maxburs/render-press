# Counterexamples: `offset`, `ts`, `t`, `time` and `onset`

## Sources

| Source | Mark | Start column and value as written | Code | Unit location/unit | End representation and value | Other time columns |
|---|---|---|---|---|---|---|
| [BIDS ds001 events](https://github.com/bids-standard/bids-examples/blob/master/ds001/sub-01/func/sub-01_task-balloonanalogrisktask_run-01_events.tsv) / [spec](https://bids-specification.readthedocs.io/en/stable/modality-agnostic-files/events.html) | seen | `onset=0.061` | O | docs: seconds | length `duration=0.772` | `response_time=2.420` |
| [Chrome 116 trace](https://github.com/jlfwong/speedscope/blob/main/sample/profiles/Chrome/116/Trace-20230603T221323.json) / [field docs](https://github.com/jlfwong/speedscope/blob/main/src/import/trace-event.ts) | seen | `ts=9632390457` | M | docs: µs | length `dur=55`; B/E also use `ts` | `tts=15636384`, `tdur=48`; thread clock |
| [SimpleTrace fixture](https://github.com/ryanswann-amd/SimpleTrace/blob/main/examples/fuller.trace.json) / [docs](https://github.com/ryanswann-amd/SimpleTrace/blob/main/docs/TRACE_FORMAT.md) | seen | `ts=0` | O | docs: µs | length `dur=16000`; pair `ts=1000`/`4000` | `displayTimeUnit="ms"` is display-only |
| [Pino API](https://github.com/pinojs/pino/blob/main/docs/api.md) | seen | `time=1573664685466` | U | docs: Unix ms by default | none seen | `time=1573664685469` on next log |
| [Bunyan README](https://github.com/trentm/node-bunyan#introduction) | seen | `time="2013-01-04T18:46:23.851Z"` | T | values: ISO UTC | none seen | next `time="2013-01-04T18:46:23.853Z"` |
| [JMeter public JTL](https://github.com/basmamhmd/performance-testing-jmeter/blob/main/results.jtl) / [docs](https://jmeter.apache.org/usermanual/listeners.html) | seen | `timeStamp=1768342171943` | U | docs: Unix ms | length `elapsed=376` (ms) | `Latency=373`, `Connect=115`, `IdleTime=0` |
| [Kafka tutorial output](https://github.com/karansingh1911/Kafka/blob/main/kafka-internals/lesson-wise-steps%26Commands/04_how_to_print_timestamp.md) / [Kafka docs](https://github.com/apache/kafka/blob/trunk/docs/implementation/log.md) | seen | `Offset:0` | X | docs: partition position | none seen | `CreateTime:1747300000000` (Unix ms), `Partition:0` |
| [Heroku logs](https://devcenter.heroku.com/articles/logging) | seen | `at=info` | X | not time: log level | none seen | datetime prefix `2010-09-16T15:13:46.723498+00:00`; `connect=1ms`, `service=18ms` |
| [WebVTT W3C examples](https://www.w3.org/TR/webvtt1/) | described | cue start `00:00:00.000`; `position:10%` | C / X | values: clock; `position` is viewport % | end `00:00:04.000` | `position:90%`, `align:left`, `size:35%` |
| [YouTube Node live output](https://cleantranscript.com/guides/youtube-transcript-api) / [parser](https://github.com/Kakulukian/youtube-transcript/blob/master/src/index.ts) | seen | `offset=1360` | O | docs: ms in srv3; seconds in classic XML | length `duration=1680` | raw srv3 `t` and `d` (docs: ms); `lang='en'` |
| [Wireshark tshark output](https://gitlab.com/DannyYDT/tshark-frame-epoch-example/-/raw/master/README.md) / [fields](https://www.wireshark.org/docs/dfref/f/frame.html) | seen | `frame_frame_time_relative="0.000000000"` | O | docs: seconds since first/reference frame | none; next event if requested | `frame_frame_time_epoch="1230954314.000000000"`, `frame_frame_time_delta="0.000000000"` |
| [Encrypted traffic CSV](https://github.com/UUuUUuUUo/Video-traffic-dataset/blob/main/Dataset/Youtube/1080/1080_merged_001.csv) / [schema](https://github.com/UUuUUuUUo/Video-traffic-dataset) | seen | `rel_ts_us=0` | O | name/docs: µs since first packet | next row `rel_ts_us=77`; no explicit end | `len=1292` (bytes; sign encodes direction) |
| [PEAK CAN trace](https://github.com/martonmiklos/peak_trc_samples/blob/master/v1.2.trc) | seen | `Time Offset (ms)=1059.900` | O | name: ms | none; next event `1283.231` | `Start time: 06.03.2009 16:15:12.317.3` |
| [TimeLogic timezone API](https://timelogicapi.com/guides/timezone-api/) | described | `offset=120` | X | docs: minutes UTC offset | none | `utc="2026-05-06T18:43:47Z"`, `unix_ms=1778093027712` |
| [Spotify seek API](https://developer.spotify.com/documentation/web-api/reference/seek-to-position-in-currently-playing-track) | described | `position_ms=25000` | O | name/docs: ms from track start | none; seek point, not span | `device_id` (not time) |
| [GuideLLM replay](https://vllm-project.github.io/guidellm/0.7.0/reference/guidellm/utils/trace_io/) | described | `t0`: none seen; local variable, not column | O | docs: output seconds, first `0.0` | none | input column default `timestamp`; `t0=timestamps[0]` |

## Numbers with a unit in the name

`Time Offset (ms)` and `rel_ts_us`: offsets, milliseconds and microseconds respectively. `position_ms`: offset in milliseconds; not an end. `unix_ms`: Unix milliseconds. `tts`/`tdur` and `ts`/`dur` have no unit in their names; Chrome documents µs. No exact `offset_ms`, `t0_ms`, `elapsed_ms` or `relative_time_ms` column was seen. The YouTube `t` raw attribute has no unit suffix; parser documents milliseconds.

## Lengths of spans and runs

BIDS: 158 rows, all `0.772s`; first `0.061s`, last end `601.181s`. Chrome: `1–25665µs` spans; `314498µs` across recorded events. SimpleTrace: `900–16000µs` complete spans, pair `3000µs`; run `16000µs`. JMeter: `251–5246ms`; `130167ms` first start to latest end (800 rows). PEAK: `292.843ms` first-to-last event; no span lengths. Traffic: first session `0–30931949µs`, gaps include `0` and `6696674µs`. WebVTT example: `2.5–4s`, `0–6.5s`; YouTube: `1680ms`, whole run not shown. Others: none seen.

## Unfinished or missing

BIDS: `n/a` onset unknown; `n/a` duration unavailable, `0` instantaneous, negative `onset` allowed (spec). JMeter: `IdleTime=0` is a measured duration, not missing; blank `failureMessage` is unrelated. SimpleTrace: unmatched `E` ignored; missing `ts`/`dur` behavior not shown. Chrome: instant `I` has no `dur`; `tts`/`tdur` may be absent. Others: none seen.

## What the rules get wrong

- **1/2:** `ts=9632390457` (Chrome) is arbitrary, not a Unix time; `ts=1716000000.123` (Squid, [issue](https://github.com/github/gh-aw-firewall/issues/3787), described) *is* Unix seconds. `ts=0` (SimpleTrace) is an offset. Rule 1 rejects bare `ts`; rule 2 would classify `ts` as Unix only with a unit in its name, and neither rule distinguishes these.
- **1/4:** `onset=0.061` and `duration=0.772` are real starts/lengths, but lack name units; `onset` is not a start word. Even with a flag, the table alone cannot give seconds. `offset=1360`/`duration=1680` likewise are not named start/end and have no unit suffix.
- **2:** `time=1573664685466` is Unix ms (Pino), yet bare `time` has no unit; Bunyan's `time="2013-01-04T18:46:23.851Z"` is T. `position_ms=25000` is an offset, not a Unix time.
- **4:** `Offset:0` beside `CreateTime:1747300000000` is a Kafka position, not a start; `at=info` is not a time. An `offset` heuristic must not promote either.
- **5:** Chrome would show meaningless `9632390457–9632675772µs`, not elapsed from trace start; `tts=15636384` is a separate clock, not interchangeable with `ts`.

## Surprises

- The same Node package can return `offset=1360` in ms from srv3 or seconds from classic XML; raw `t` is an offset, but no actual raw `t` value was seen. The parser's `t`/`d` are separate from output `offset`/`duration`.
- Wireshark puts `0.000000000` in both relative and delta fields; `frame_frame_time_relative` can instead reference a manually selected frame. A literal `relative_time` column and an exact `at` timestamp were not observed.
