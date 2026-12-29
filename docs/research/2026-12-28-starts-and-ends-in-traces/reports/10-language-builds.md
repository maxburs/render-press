# Builds in other languages

## Sources

| Source with link | Mark | Start column and one value as written | Start code | Unit location / unit | How it ends (column and value) | Other time columns in same row |
|---|---|---|---|---|---|---|
| [Cargo `--timings`](https://github.com/rust-lang/cargo/blob/master/src/compiler/timings/mod.rs); [issue](https://github.com/rust-lang/cargo/issues/17212) | seen (issue: duration only) | `start`: none seen; initializer `0.0` | O | docs: seconds | length `duration`: `0.0` (issue, seconds) | `sections[].start/end`, `peak_memory` (bytes) |
| [Gradle `--profile`](https://docs.gradle.org/current/userguide/inspect.html); [model](https://github.com/gradle/gradle/blob/master/platforms/core-runtime/build-profile/src/main/java/org/gradle/profile/BuildProfile.java) | seen (duration only) | `buildStarted`: none seen; printed `Started on:` date | U | docs: epoch milliseconds internally | `buildFinished` internal; `BUILD SUCCESSFUL in 2s` (docs) | `profilingStarted`, `settingsEvaluated`, `projectsLoaded` |
| [Gradle Profiler Chrome](https://github.com/gradle/gradle-profiler/blob/master/subprojects/chrome-trace/src/main/java/org/gradle/trace/DurationEvent.java); [clock](https://github.com/gradle/gradle-profiler/blob/master/subprojects/chrome-trace/src/main/java/org/gradle/trace/util/TimeUtil.java) | described | `ts`: none seen | M | docs: µs (nanotime/1000); `displayTimeUnit: "ns"` conflicts | length `dur`: none seen | `ph:"X"`, `tid` |
| [Maven BuildTime Profiler](https://github.com/khmarbaise/maven-buildtime-profiler#example-output); [clock](https://github.com/khmarbaise/maven-buildtime-profiler/blob/master/src/main/java/com/soebes/maven/extensions/SystemTime.java) | seen (console) | `startTime`: none seen; internal Unix ms | U | docs: ms internally; values: `ms` in output | length `169 ms : clean` (printed) | `stopTime` internal; `ForkTime: 0` |
| [MSBuild Structured Log](https://github.com/KirillOsenkov/MSBuildStructuredLog/blob/main/src/StructuredLogger/Construction/Construction.cs); [XML](https://github.com/KirillOsenkov/MSBuildStructuredLog/blob/main/src/StructuredLogger/Serialization/XmlLogWriter.cs) | described | `StartTime`: none seen | T | values: ISO `DateTime` (`"o"`) | pair `EndTime`: none seen | `Timestamp`, `NodeId`; `Duration` derived |
| [sbt native timings](https://github.com/sbt/sbt/blob/develop/main/src/main/scala/sbt/internal/TaskTimings.scala) | described | internal `start`: none seen; no exported start | M | docs: `System.nanoTime`; output unit configurable | length `Total time` / per-task text: none seen in source | `threshold`, `unit` configuration |
| [sbt-task-timings trace](https://github.com/JetBrains/sbt-task-timings/blob/master/plugin/src/test/scala/sbt/tasktimings/impl/ChromeTraceSpec.scala); [writer](https://github.com/JetBrains/sbt-task-timings/blob/master/plugin/src/main/scala/sbt/tasktimings/impl/ChromeTrace.scala) | seen (fixture) | `ts`: `5000.0` (first `0.0`) | O | docs: µs; `displayTimeUnit:"ms"` | length `dur`: `2000.0` | `startNanos`, `endNanos` internal; `args.scopedKey` |
| [Go `-debug-trace`](https://github.com/golang/go/blob/master/src/cmd/go/internal/trace/trace.go); [schema](https://github.com/golang/go/blob/master/src/internal/trace/traceviewer/format/format.go) | described | `ts`: none seen | U | docs: Unix nanoseconds / 1000 = µs | pair `ph:"B"/"E"`, same `tid`, `name`; end `ts` none seen | `pid`, `tid`, `id` on flow; `dur` schema only |
| [Swift compiler `-driver-time-compilation`](https://github.com/swiftlang/swift/blob/main/test/Driver/driver-time-compilation.swift) | described | no start; `Total Execution Time`: none seen | X | values: `seconds`; `wall clock` | length only; numeric none seen | `---User Time---`, `--System Time--`, `--User+System--`, `---Wall Time---` |
| [Swift driver parsable output](https://github.com/swiftlang/swift-driver/blob/main/Tests/SwiftDriverTests/ParsableMessageTests.swift) | seen (fixture) | no timestamp; `kind:"began"` | X | none: no time | pair `kind:"finished"`, `pid:1` | `exit-status:1`, `process.real_pid:1` |
| [Xcode SLF](https://github.com/MobileNativeFoundation/XCLogParser/blob/master/docs/Xcactivitylog%20Format.md) | seen (documented log) | token for `timeStartedRecording`: `580158292.767495` | M | docs: seconds since 2001-01-01 (fixed non-Unix epoch) | end token `580158295.086277` | `timeEmitted` on messages |
| [Xcode XCLogParser JSON](https://github.com/MobileNativeFoundation/XCLogParser/blob/master/docs/JSON%20Format.md); [model](https://github.com/MobileNativeFoundation/XCLogParser/blob/master/Sources/XCLogParser/parser/BuildStep.swift) | seen (documented JSON) | `startTimestamp`: `1545143336.649699` | U | docs: Unix epoch seconds | end `endTimestamp`: `1545143336.649699`; `duration:5.5941859483718872` | `startDate/endDate`, `compilationEndTimestamp/compilationDuration`, `durationMS` |
| [Xcode task metrics](https://github.com/MobileNativeFoundation/XCLogParser/blob/master/docs/JSON%20Format.md#buildoperationtaskmetrics) | seen (documented JSON) | `wcStartTime`: `793866997013418` | M | docs omit unit; likely ns; no name suffix | length `wcDuration`: `141479` | `utime:1834`, `stime:1723`, `maxRSS:3391488` |

## Numbers with a unit in the name

`startNanos` / `endNanos` / `durationNanos` (sbt plugin): arbitrary `System.nanoTime()` internally; emitted `ts/dur` are offsets in µs. `durationMS` (Xcode): milliseconds, a length; `compilationDuration` is seconds, not a named-unit field. Cargo `start`/`duration` and section `start`/`end` are seconds; no suffix. Go `ts` is Unix µs, not the offset that bare `ts` might imply. Xcode `startTimestamp`/`endTimestamp`/`compilationEndTimestamp` are Unix seconds, not offsets, despite no suffix. No other explicit unit-bearing start/end found.

## Lengths of spans and runs

Cargo `0.0s` for a reported-but-unrun doctest (now excluded); no run length seen. Gradle docs show `2s`; Maven sample phases `14–1109 ms` (installation `0–19 ms`); no whole-run length seen. sbt fixture: `1–2 ms`; whole `6 ms`. Xcode SLF sample: `2.318782s`; JSON target `4s`; JSON detail `5.5941859483718872s` with identical endpoints. Xcode manifest: `46s`. Others: none seen.

## Unfinished or missing

Cargo: missing section end uses next start, else unit end; unstarted/fresh units excluded. MSBuild: target/evaluation `EndTime=StartTime` initially; missing XML dates deserialize to default `DateTime` (year 1); interrupted binlog flagged recovered/partial. Gradle Profiler finalizes unfinished events at `System.nanoTime()`; Gradle profile initializes some fields to `-1L`, substitutes build start after configuration-cache hits. sbt skips unstopped tasks. Swift emits `abnormal-exit`/`signalled`, no sentinel time. Go/Swift compiler/Xcode: none seen.

## What the rules get wrong

- **1/4:** Cargo `start`/`duration` need a flag; `start` is an offset. Section `start`/`end` are relative to each *unit*, not the build.
- **2/5:** Go and Gradle Profiler `ts` are Unix µs and arbitrary monotonic µs respectively; sbt plugin `ts=5000.0` is an offset. The name alone cannot distinguish these. Gradle’s arbitrary origin produces meaningless large axis labels; sbt plugin explicitly rebases to first slice.
- **2/4:** Xcode `startTimestamp=1545143336.649699` / `endTimestamp=1545143336.649699` are Unix seconds without suffix; rule 2 does not identify Unix, and rule 1 needs flags. `startDate`/`endDate` coexist.
- **6:** MSBuild target can show a zero-length bar if end is missing (initialized to start); Xcode JSON detail with identical endpoints and `duration=5.5941859483718872` would show zero if end is preferred. Cargo’s `0.0` doctest was not work.

## Surprises

- Gradle Profiler says `displayTimeUnit:"ns"` but divides actual nanoseconds by 1000 for `ts`/`dur`; sbt plugin says `"ms"` but emits µs. Neither means the data field changed units.
- Swift driver output only gives event order and PIDs, no timestamp; batch PIDs are synthetic (`-1000`, `-1001`), paired via `pid`.
- Xcode `compilationEndTimestamp` can precede `endTimestamp` because linking happens later; raw SLF uses Apple’s 2001 reference, not Unix 1970.
