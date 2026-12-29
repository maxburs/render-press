# Counterexamples: arbitrary origins and values that mean none

## Sources

| Source | Mark | Start column and value as written | Code | Unit location / unit | End (kind, column, value) | Other time columns |
|---|---|---|---|---|---|---|
| [Python `time`](https://docs.python.org/3/library/time.html#time.perf_counter) | described | `perf_counter()` return: none seen | M | docs: seconds; `perf_counter_ns`: name `ns` | second call; none seen | `monotonic()` |
| [Java `System.nanoTime`](https://docs.oracle.com/en/java/javase/17/docs/api/java.base/java/lang/System.html#nanoTime()) | described | `nanoTime()` return: none seen | M | name `nano` + docs: ns | second call; none seen | `currentTimeMillis()`; wall time |
| [Linux ftrace](https://www.kernel.org/doc/html/latest/trace/ftrace.html#examples-of-using-the-tracer) | seen | `TIMESTAMP`: `17284.993652` | M | docs: µs | next event `17284.993653`; nested function return also shown | `trace_clock`; `uptime` is since boot |
| [PresentMon CSV](https://raw.githubusercontent.com/GameTechDev/PresentMon/main/Tests/Gold/test_case_0.csv) / [docs](https://github.com/GameTechDev/PresentMon/blob/main/README-ConsoleApplication.md#csv-columns) | seen | `CPUStartQPC`: `2076511276` | M | name QPC: counts; separate frequency | length `MsCPUBusy=16.3000`; next `CPUStartQPC=2076675169` | `TimeInQPC=2076674276`; `MsUntilDisplayed=16.4296` |
| [RTP fixture](https://github.com/wireshark/wireshark/blob/master/test/captures/file_rtpdump_coverage.rtp.gz) / [RFC](https://www.rfc-editor.org/rfc/rfc3550.html#section-5.1) | seen | `timestamp`: `0` | M | docs: payload clock, e.g. audio sampling ticks | next `timestamp=160`; no explicit end | `sequence number=100`; separate `NTP timestamp` in RTCP |
| [FFmpeg ffprobe](https://raw.githubusercontent.com/FFmpeg/FFmpeg/master/tests/ref/fate/ffprobe_json) / [packet API](https://raw.githubusercontent.com/FFmpeg/FFmpeg/master/libavcodec/packet.h) | seen | `pts_time`: `"0.000000"` | O | values: decimal seconds; `pts` uses `time_base` | length `duration_time="0.023220"` | `dts_time="0.000000"`; `pts=0`; `time_base="1/44100"`; `start_time="0.000000"` |
| [CSGO demo output](https://github.com/saul/demofile#running-the-examples) / [code](https://raw.githubusercontent.com/saul/demofile/master/src/demo.ts) | seen | `currentTick`: none seen; `playbackTicks=328880` is a total | X | name: ticks; `currentTime` docs: seconds | none seen; header `playbackTime=2569.375` | `playbackFrames=164271`; `tickInterval` |
| [Tracy](https://github.com/wolfpld/tracy/blob/master/server/TracyWorker.cpp#L4887) / [conversion](https://github.com/wolfpld/tracy/blob/master/server/TracyWorker.hpp#L1091) | described | `ZoneEvent.Start()`: none seen | O | code: stored ns; raw TSC origin arbitrary | pair `QueueZoneEnd.time`: none seen; internal `End()=-1` | `QueueZoneBegin.time`; `baseTime` capture origin; `epoch` capture wall time |
| [Docker service issue](https://github.com/moby/moby/issues/31115) | seen | `StartedAt`: `"2017-02-17T11:12:39.4027968Z"` | T | values: RFC3339 | end `CompletedAt="1970-01-01T00:00:00Z"` | `State="updating"`; `Message="update in progress"` |
| [Kubernetes issue](https://github.com/kubernetes/kubernetes/issues/125050) | seen | `StartedAt`: `"2024-05-23T09:51:39.597072426Z"` | T | values: RFC3339 | end `FinishedAt="0001-01-01T00:00:00Z"` | `CreatedAt="2024-05-23T09:51:39.467094463Z"`; `State="running"` |
| [.NET `DateTime.MinValue`](https://learn.microsoft.com/en-us/dotnet/api/system.datetime.minvalue?view=net-9.0) | seen | uninitialized `DateTime`: `1/1/0001 12:00:00 AM` (printed) | T | values: date/time | none seen | `DateTime.MaxValue` |
| [PostgreSQL regression output](https://raw.githubusercontent.com/postgres/postgres/master/src/test/regress/expected/timestamp.out) / [docs](https://www.postgresql.org/docs/current/datatype-datetime.html#DATATYPE-DATETIME-SPECIAL-VALUES) | seen | `d1`: `-infinity` | T | values: special timestamp strings | no end column; `infinity` is a separate row | `epoch` outputs `Thu Jan 01 00:00:00 1970` |
| [ClickHouse issue](https://github.com/ClickHouse/ClickHouse/issues/138034) | seen | `d`: `9999-12-31 23:59:59` (input) | T | values: civil datetime; `DateTime64(6)` specifies precision | no end column; reports end-of-time sentinel | `toUnixTimestamp64Micro` expected `253402318799000000` |

## Numbers with a unit in the name

`perf_counter_ns`: arbitrary; `nanoTime`: arbitrary ns. `CPUStartQPC`/`TimeInQPC`: arbitrary counts, not Unix; `--qpc_time_ms` converts to ms but the actual column is `CPUStartQPCTime` (no `ms`). `playbackTicks`, `currentTick`: game ticks, not Unix; `playbackFrames`: frames. FFmpeg `pts`/`dts`/`duration` have units only in `time_base`; `pts_time`/`duration_time` are seconds, not Unix. `currentTime` is seconds since demo start; `playbackTime` is total seconds. No `start_ms`/`end_ms` was seen in these sources.

## Lengths of spans and runs

FFmpeg fixture: 0.008912–0.040000 s packets; file 0.120000 s. CSGO: 2569.375 s, 328880 ticks, 164271 frames, 128 ticks/s. PresentMon: 357 rows; `CPUStartQPC` 2076511276–2127815316; `MsBetweenAppStart` 0.2503–440.0199 ms, `MsCPUBusy` 0.0000–22.0425 ms. RTP: 8 packets, timestamp 0–1120, step 160; no packet end supplied. ftrace excerpt: 6 µs. Kubernetes: 1.011665396 s from start to `FinishedAt="2024-05-23T09:51:40.608737822Z"`. Other whole runs: none seen.

## Unfinished or missing

Docker: `StartedAt=CompletedAt="0001-01-01T00:00:00Z"` before start; `CompletedAt="1970-01-01T00:00:00Z"` during updating. Kubernetes: running container `FinishedAt="0001-01-01T00:00:00Z"`; [API serializer](https://raw.githubusercontent.com/kubernetes/apimachinery/master/pkg/apis/meta/v1/time.go) encodes zero as `null`. Tracy internal end `-1` explicitly means waiting for the paired end; CSGO `currentTick=-1` initially, `tickInterval=NaN` initially. FFmpeg API: packet `duration=0` means unknown; `pts`/`dts=AV_NOPTS_VALUE` means not stored; [constant](https://raw.githubusercontent.com/FFmpeg/FFmpeg/master/libavutil/avutil.h) is `INT64_MIN`. PresentMon: `NA` means no value (e.g. `MsUntilDisplayed`). PostgreSQL `infinity` and ClickHouse `9999-12-31 23:59:59` are real sentinel bounds, not SQL null.

## What the rules get wrong

- **1/4:** PresentMon `CPUStartQPC=2076511276` has a start word but QPC is counts; `CPUStartQPCTime` lacks literal `ms`. `MsCPUBusy=16.3000` is ms, not an end; without conversion the chart would combine incompatible units.
- **5:** ftrace `TIMESTAMP=17284.993652` and RTP `timestamp=0,160,320` are arbitrary-clock data. Rule 5 would display raw labels; RTP’s RFC says initial value SHOULD be random and streams have independent random offsets. The fixture starts at zero, not proof of run origin.
- **6:** Kubernetes `FinishedAt="0001-01-01T00:00:00Z"` while `State="running"` would be a datetime end before start, not still going. Docker `CompletedAt="1970-01-01T00:00:00Z"` with `Message="update in progress"` is likewise a false end. Treating every empty end as still going is insufficient for these explicit sentinels.
- **3/4:** PostgreSQL `-infinity`/`infinity` and ClickHouse `9999-12-31 23:59:59` are strings, not ordinary datetime parses; if accepted literally the axis can become enormous.

## Surprises

- Java docs say `nanoTime` may be negative and different JVMs may have different origins; Python says only differences between calls are valid. Neither is Unix.
- FFmpeg `pts` is presentation and `dts` decompression: equal in this fixture but may differ; a packet is not inherently a span between them.
- PostgreSQL’s `epoch` is deliberately `1970-01-01`, not missing; Docker uses the same spelling as unfinished. `0001` versus `1970` can distinguish stages in that Docker example.
- ClickHouse’s issue shows actual `253402318799`, not expected `253402318799000000`, for the sentinel input when scaled parsing fails.
