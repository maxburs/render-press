# Profilers for languages

## Sources

| Source | Mark | Start column and value as written | Code | Unit location and unit | How it ends (column and value) | Other time columns in same row |
|---|---|---|---|---|---|---|
| [speedscope evented](https://github.com/jlfwong/speedscope/blob/main/sample/profiles/speedscope/0.0.1/simple.speedscope.json) | seen | `at`: `0` (`type:"O"`) | X | values: `unit:"none"` | pair: `at:2`, `type:"C"`, same `frame:2`; profile `endValue:14` | `startValue:0`, `endValue:14` |
| [speedscope sampled](https://github.com/jlfwong/speedscope/blob/main/sample/profiles/speedscope/0.1.2/simple-sampled.speedscope.json) | seen | `startValue`: `0` | O | values: `unit:"seconds"` | end `endValue:14`; samples advance by `weights`, first `1` | `weights:[1,1,4,3,5]` |
| [V8 Chrome CPU profile](https://github.com/jlfwong/speedscope/blob/main/sample/profiles/Chrome/65/simple.cpuprofile), [V8 API](https://github.com/v8/v8/blob/main/include/v8-profiler.h) | seen | `startTime`: `163140599286` | M | docs: microseconds since unspecified origin | end `endTime:163140647178`; samples use next `timeDeltas:11575` | `timeDeltas:[11575,1060,1045,…]` |
| [Firefox Gecko profile](https://github.com/jlfwong/speedscope/blob/main/sample/profiles/Firefox/59/simple-firefox.json), [docs](https://github.com/firefox-devtools/profiler/blob/main/docs-developer/gecko-profile-format.md) | seen | `samples.data[][1]` (`time`): `0.9106829999946058` | O | docs: milliseconds since `meta.startTime` | next sample `2.03845799996634`; markers pair `177314.727175` → `177314.759572` | `meta.startTime:1523986294997.0308` (Unix ms); `registerTime:23.535361` |
| [Firefox processed fixture](https://github.com/firefox-devtools/profiler/blob/main/src/test/fixtures/upgrades/processed-3.json), [marker schema](https://github.com/firefox-devtools/profiler/blob/main/src/types/profile.ts) | seen | marker payload `startTime`: `3` | O | docs: milliseconds | end `endTime:13`; `time:[4,5]` with `interval:"start"/"end"` is a separate pair | `domainLookupStart:4`, `domainLookupEnd:5`, `requestStart:10`, `responseStart:11`, `responseEnd:12` |
| [pprof binary fixture](https://github.com/google/pprof/blob/main/internal/report/testdata/sample.cpu), [schema](https://github.com/google/pprof/blob/main/proto/profile.proto) | seen | `time_nanos`: `1506718679257235370` | U | name: nanoseconds since epoch | length `duration_nanos:2002012950`; samples have aggregate `value`, no timestamp | `period_type`/`period` |
| [py-spy speedscope writer](https://github.com/benfred/py-spy/blob/master/src/speedscope.rs) | described | `startValue`: none seen; writer sets `0.0` | O | values: `unit:"seconds"` | `endValue`: none seen; count/sample rate; weights `1/sample_rate` | `samples`, `weights` |
| [VizTracer real JSON](https://github.com/gaogaotiantian/viztracer/blob/master/example/json/async_simple.json), [clock](https://github.com/gaogaotiantian/viztracer/blob/master/src/viztracer/modules/quicktime.h) | seen | `ts`: `81995533209.122` | M | docs/format: microseconds; monotonic clock | length `dur:1.839` | `pid:222311`, `tid:222311`; [multithread metadata](https://github.com/gaogaotiantian/viztracer/blob/master/example/json/multithread.json) `baseTimeNanoseconds:1767325615896926964` |
| [Go wire fixture](https://github.com/golang/go/blob/master/src/cmd/trace/testdata/go122.test), [raw clock](https://go.dev/src/internal/trace/event.go) | seen | batch `time`: `7689670869319`; first event `dt:409` | M | values/docs: ticks; `Frequency freq=15625000` | next event/state; `GoStart dt=31`, `GoStop dt=291990` (same `g=34`) | `m:1709048`, `gen=1`; event deltas `dt` |
| [Go JSON exporter](https://github.com/golang/go/blob/master/src/internal/trace/traceviewer/emitter.go), [format](https://github.com/golang/go/blob/master/src/internal/trace/traceviewer/format/format.go) | described | `ts`: none seen | O | docs: elapsed microseconds; `displayTimeUnit:"ns"` | `dur` (none seen); `b`/`e` pairs | `pid`, `tid` |
| [JFR/JMC JSON fixture](https://github.com/openjdk/jmc/blob/master/core/tests/org.openjdk.jmc.flightrecorder.serializers.test/src/main/resources/iitemcollection.json), [API](https://docs.oracle.com/en/java/javase/21/docs/api/jdk.jfr/jdk/jfr/consumer/RecordedEvent.html) | seen | instant event `"(endTime)"`: `1524063405360722000`; `startTime` absent in export | U | docs: Unix nanoseconds; `startTime` equals end for instant events | instant end `"(endTime)":1524063405360722000`; API supplies `getDuration()` | `state:"STATE_RUNNABLE"` |
| [async-profiler JFR spans](https://github.com/async-profiler/async-profiler/blob/master/src/jfrMetadata.cpp), [test](https://github.com/async-profiler/async-profiler/blob/master/test/test/span/SpanTests.java) | described | `startTime`: none seen | M | docs: `F_TIME_TICKS`; native clock, not necessarily nanoseconds | length `duration`: none seen; test asserts `busyRequest` >200 ms | `tag` (test: `busyRequest`); `eventThread` |
| [async-profiler collapsed output](https://github.com/async-profiler/async-profiler/blob/master/docs/OutputFormats.md) | seen | no timestamp; `none seen` | X | docs: counter, not a time unit | none; final counter `21` | frame names only |

## Numbers with a unit in the name

- pprof `time_nanos` is Unix (seen); `duration_nanos` is a length. No `start_ms`/`end_ms` equivalents seen.
- Firefox `startTimeAsClockMonotonicNanosecondsSinceBoot` and `startTimeAsMachAbsoluteTimeNanoseconds` are arbitrary clocks (schema only; no values seen). `profilingStartTime`/`profilingEndTime` are offsets in ms (schema only).
- VizTracer `baseTimeNanoseconds` is epoch-minus-monotonic offset, not a span start; [writer](https://github.com/gaogaotiantian/viztracer/blob/master/src/viztracer/modules/quicktime.c).
- V8 `timeDeltas` has no named unit; `startTime`/`endTime` are arbitrary, not Unix. Go `dt` is ticks.

## Lengths of spans and runs

- speedscope: event spans 2, 3, 4, 14 (unitless); sampled weights 1–5 s; run 14 s.
- V8: start-to-end 47,892 µs; sample deltas 1,020–11,575 µs, not function durations.
- Firefox: paired Paint spans 0.032397 and 0.042201 ms; wrapper `duration:74.11410099998466` ms.
- pprof: 2.00201295 s whole profile; no individual span timestamps. [Separate fixture](https://github.com/google/pprof/blob/main/profile/testdata/go.crc32.cpu.string): 10,000,000 ns sample period.
- VizTracer: 0.018–12,251.098 µs; observed run 12,251.098 µs. [Multithread fixture](https://github.com/gaogaotiantian/viztracer/blob/master/example/json/multithread.json): minimum 0.021701963 µs.
- Go: wire batch range 2,321,237 ticks = 148.559168 ms. JMC: `ExecutionSample` timestamps 6.002456064 s apart, not spans. Py-spy/async spans: none seen.

## Unfinished or missing

Firefox: `unregisterTime:null`, `shutdownTime:null`; `pausedRanges.startTime`/`endTime:null` if already/still paused at capture. Current marker schema says unused start/end values are meaningless and arbitrary. Speedscope: [invalid fixture](https://github.com/jlfwong/speedscope/blob/main/sample/profiles/speedscope/invalid/incomplete-trace.json) has open `at:0`, `endValue:100`, no close; invalid, not still-running. Go exporter substitutes trace end for missing goroutine/task end; summary uses `0` for no end. JFR instant events have equal start/end and zero duration; other missing starts/ends: none seen. VizTracer: `overflow:false`; async-profiler optional spans can be omitted; `tag` can be `null`.

## What the rules get wrong

- **1/4:** `ts:81995533209.122`/`dur:1.839` (VizTracer) and Go `ts`/`dur` require flags; no auto-start. V8 `startTime:163140599286`/`endTime:163140647178` are unitless names: without flags, plain numbers.
- **2:** pprof `time_nanos:1506718679257235370` is Unix despite lacking `unix`, `epoch`, `ts` or `timestamp`. Firefox metadata `startTime:1523986294997.0308` is Unix ms; marker payload `startTime:3` is an offset.
- **5:** V8 arbitrary `startTime:163140599286` and VizTracer `ts:81995533209.122` would label the axis with huge meaningless values. Go raw `time:7689670869319` is likewise arbitrary, but measured in ticks.
- **6:** speedscope `endValue:100` does not mean open: it is the profile boundary; the unclosed event is invalid. A missing close must not silently become a span to 100.

## Surprises

- V8 explicitly says its `startTime`/`endTime` are not synchronized to Perfetto’s trace `ts` clock; do not mix them.
- Go exporter emits elapsed times divided by `time.Microsecond` but sets `displayTimeUnit:"ns"`; do not trust that label as input units.
- VizTracer’s clock is monotonic (Linux `CLOCK_MONOTONIC`, macOS `CLOCK_MONOTONIC_RAW`); its base metadata can align it with Unix time.
- JMC emits `"(endTime)"`, with parentheses; async-profiler native JFR spells it `startTime` and `duration`. pprof and collapsed async-profiler have no per-sample timestamps.
