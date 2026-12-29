# Open tracing backends' JSON

## Sources

| source with a link | mark | start column and one value as written | start code | unit location / unit | how it ends: column and value | other time columns in same row |
|---|---|---|---|---|---|---|
| [Jaeger legacy UI fixture](https://github.com/jaegertracing/jaeger-ui/blob/main/packages/jaeger-ui/src/model/legacy/transform-trace-data.test.ts) / [model](https://github.com/jaegertracing/jaeger-ui/blob/main/packages/jaeger-ui/src/model/legacy/types.ts) | seen | `startTime`: `1586160015434000` | U | docs: µs | length `duration`: `34000` | `logs[].timestamp` (none seen) |
| [Jaeger OTLP UI fixture](https://github.com/jaegertracing/jaeger-ui/blob/main/packages/jaeger-ui/src/api/v3/v3-trace-input.json) | seen | `startTimeUnixNano`: `"1786934400000000000"` | U | name: ns; quoted decimal | end `endTimeUnixNano`: `"1786934400001000000"` | `events[].timeUnixNano`: `"1786934400000500000"` |
| [Zipkin v2 trace](https://github.com/openzipkin/zipkin/blob/master/zipkin-lens/testdata/ascend.json) / [spec](https://github.com/openzipkin/zipkin-api/blob/master/zipkin2-api.yaml) | seen | `timestamp`: `1531282088548312` | U | docs: µs | length `duration`: `20333` | none |
| [Zipkin v2 annotations](https://github.com/openzipkin/zipkin/blob/master/zipkin-lens/testdata/smartthings-mobile-web-install.json) | seen | `timestamp`: `1543549826259342` | U | docs: µs | length `duration`: `2120` | `annotations[].timestamp`: `1543549826261000` |
| [Tempo trace by ID fixture](https://github.com/grafana/tempo/blob/main/pkg/tempopb/trace.json) / [API](https://grafana.com/docs/tempo/latest/api_docs/) | seen | `startTimeUnixNano`: `"1544712660000000000"` | U | name: ns; quoted decimal | end `endTimeUnixNano`: `"1544712661000000000"` | none |
| [Tempo search response](https://grafana.com/docs/tempo/latest/api_docs/#search) | seen | `startTimeUnixNano`: `"1684778327699392724"` | U | name: ns; quoted decimal | length `durationMs`: `557` | nested `startTimeUnixNano`: `"1684778327735077898"`; `durationNanos`: `"446979497"` |
| [SkyWalking native protocol](https://github.com/apache/skywalking-data-collect-protocol/blob/master/language-agent/Tracing.proto) / [query](https://github.com/apache/skywalking-query-protocol/blob/master/trace.graphqls) / [E2E](https://github.com/apache/skywalking/blob/master/test/e2e-v2/cases/simple/expected/traces-v2-list.yml) | described | `startTime`: none seen | U | docs: ms; `starttime` in CLI YAML | end `endTime`: none seen; E2E only checks `>0` | `logs[].time`; `parentSpanId`: `-1` (E2E) |
| [SkyWalking attached events](https://github.com/apache/skywalking-data-collect-protocol/blob/master/language-agent/Tracing.proto) / [instant](https://github.com/apache/skywalking-data-collect-protocol/blob/master/common/Common.proto) | described | `startTime`: `{seconds, nanos}`; none seen | U | names `seconds`, `nanos`: epoch seconds + ns remainder | end `endTime`: same shape; optional; none seen | `summary` (not time) |
| [AWS X-Ray segment](https://docs.aws.amazon.com/xray/latest/devguide/xray-api-segmentdocuments.html) | seen | `start_time`: `1.478293361271E9` | U | docs: floating epoch seconds | end `end_time`: `1.478293361449E9` | `trace_id`: `1-581cf771-a006649127e371903a2de979` |
| [AWS X-Ray embedded subsegment](https://docs.aws.amazon.com/xray/latest/devguide/xray-api-segmentdocuments.html#api-segmentdocuments-subsegments) | seen | `start_time`: `1461096053.37769` | U | docs: floating epoch seconds | end `end_time`: `1461096053.40379` | parent `start_time`: `1461096053.37518`; `end_time`: `1461096053.4042` |
| [Pinpoint call-stack offsets fixture](https://github.com/pinpoint-apm/pinpoint/blob/master/web-frontend/src/main/v3/packages/ui/src/components/Transaction/call-tree/timeline.test.ts) / [serializer](https://github.com/pinpoint-apm/pinpoint/blob/master/web/src/main/java/com/navercorp/pinpoint/web/trace/view/TransactionCallTreeViewModel.java) | seen | `beginOffsetNanos`: `200` (fixture) | O | name: ns; relative to earliest aligned record | end `endOffsetNanos`: `600` | `begin`: `200`; `end`: `600` (fixture); `elapsedTimeNanos`, `gapNanos`, `executionNanos` |
| [Pinpoint trace-viewer fixture](https://github.com/pinpoint-apm/pinpoint/blob/master/web-frontend/src/main/v3/packages/ui/src/components/Transaction/timeline/TimelineCore.test.tsx) / [writer](https://github.com/pinpoint-apm/pinpoint/blob/master/web/src/main/java/com/navercorp/pinpoint/web/trace/model/TraceViewerData.java) | seen | `ts`: `1_000` (fixture) | U | docs: µs; writer multiplies record `begin` by 1000 | length `dur`: `5_000`; `ph`: `X` | `callStackStart`: `1`; `callStackEnd`: `6`; async `s`/`f` event pair |

## Numbers with a unit in the name

Jaeger/Tempo `startTimeUnixNano`, `endTimeUnixNano`, event `timeUnixNano`: Unix ns; Tempo `durationMs`/`durationNanos`: lengths. SkyWalking `startTime`/`endTime`: Unix ms (no unit in name); attached `startTime.seconds`/`nanos`: Unix epoch seconds plus remainder. X-Ray `start_time`/`end_time`: Unix seconds despite no unit in name. Pinpoint `beginOffsetNanos`/`endOffsetNanos`: offsets; `callTreeTimelineDurationNanos`, `elapsedTimeNanos`, `gapNanos`, `executionNanos`: lengths. Pinpoint `begin`/`end` are Unix ms, and `callStackStart`/`callStackEnd` are Unix ms, verified in [record creation](https://github.com/pinpoint-apm/pinpoint/blob/master/web/src/main/java/com/navercorp/pinpoint/web/trace/callstacks/RecordFactory.java) and [timeline service](https://github.com/pinpoint-apm/pinpoint/blob/master/web/src/main/java/com/navercorp/pinpoint/web/trace/service/TransactionInfoServiceImpl.java). No arbitrary origin found; SkyWalking `parentSpanId=-1` is an ID sentinel, not time.

## Lengths of spans and runs

Zipkin ascend: `863`–`38793` µs; trace `38793` µs. Zipkin messaging: `13`–`2839` µs; trace `3357` µs. Jaeger legacy fixture: `34000` µs; OTLP fixture: `100000`–`1000000` ns; trace `1000000` ns. Tempo by-ID: `1,000,000,000` ns; search: `557` ms trace, `446979497` ns nested. X-Ray: minimal segment `178` ms; embedded parent `29.02` ms, child `26.10` ms; whole sample `29.02` ms. Pinpoint stepped fixture: child `400` ns, whole `1000` ns; async child `400` ns under `100` ns parent. SkyWalking: none seen.

## Unfinished or missing

Zipkin: `timestamp`/`duration` may be absent (not `0`); first `smartthings` span omits both. Minimum `1` µs; shorter rounds up. Jaeger legacy: missing/NaN/`0` start inherits parent, or root `0`; unusable root with valid children stretches range to epoch. Jaeger unfinished value: none seen. X-Ray: omit `end_time`, set `in_progress: true`; resend complete document to overwrite. SkyWalking attached `endTime` optional; native sentinel none seen. Pinpoint offsets: `null` when unavailable/non-method; `-1` internally unset, empty list gives `0`. Call-stack array is positional; metadata maps names to indexes.

## What the rules get wrong

- **1/2/4:** Zipkin `timestamp=1531282088548312`, `duration=20333`; Jaeger `startTime=1586160015434000`, `duration=34000`; SkyWalking `startTime`/`endTime`; X-Ray `start_time=1.478293361271E9`: no unit in names; Unix documented, not flagged. Rules require flags or read plain numbers. Pinpoint `beginOffsetNanos=200`/`endOffsetNanos=600` do match `begin`/`end` words, but `callStackStart=1700000000000` lacks a unit; rule 1 would not identify it as Unix automatically.
- **3:** Pinpoint carries Unix `callStackStart=1700000000000` alongside offsets `beginOffsetNanos=200`/`endOffsetNanos=600` (separate fixture files); choosing both as one span would violate rule 3. `ts=1_000` plus `dur=5_000` are separate trace-viewer representation.
- **5:** Jaeger/Tempo/Zipkin native Unix values plot at epoch-scale labels without subtracting an origin. Pinpoint’s UI subtracts `callStackStart` from absolute `ts` for display.
- **6:** X-Ray `in_progress:true` explicitly means unfinished, not an empty end; Zipkin can omit timing for lost events, not necessarily unfinished work.

## Surprises

- Tempo search has both trace-level and nested span-level timing in one response; only the nested span has `durationNanos`.
- Zipkin v2 `shared:true`: client/server spans share an ID; ascend repeats IDs with differing starts/durations. Zipkin allows children longer than parents, as Pinpoint’s fixture demonstrates.
- SkyWalking `SpanAttachedEvent` uses nanoseconds; native `SpanObject` uses milliseconds. Its Zipkin compatibility adds `attachedEvents`.
