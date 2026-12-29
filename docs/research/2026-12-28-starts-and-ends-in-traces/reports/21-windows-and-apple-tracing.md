# Windows and Apple tracing

## Sources

| Source | Mark | Start column and value as written | Code | Unit location; unit | End method, column, value | Other time columns |
|---|---|---|---|---|---|---|
| [Instruments signpost events](https://github.com/robtaylor/apple-profiler/blob/main/tests/fixtures/real/signpost_events.xml) | seen | `Timestamp` (`time`) `573703666`; `fmt="00:00.573.703"` | O | values/docs; ns | pair `Event Type=Begin/End`; `595483166` | `Signpost identifier=125359813`; message `previous_mct=59822839079996` |
| [Instruments signpost intervals](https://github.com/robtaylor/apple-profiler/blob/main/tests/fixtures/real/signpost_intervals.xml) | seen | `Start` (`start`) `573703666` | O | values/docs; ns | length `Duration=21779500` (`21.78 ms`) | `Start Process`, `End Process`, `Start Thread`, `End Thread` |
| [Instruments hangs](https://github.com/robtaylor/apple-profiler/blob/main/tests/fixtures/real/hangs_potential_hangs.xml) | seen | `Start` `597113458` | O | values/docs; ns | length `Duration=2075111540` (`2.08 s`) | `Hang Type=Severe Hang` |
| [Instruments CPU profile](https://github.com/robtaylor/apple-profiler/blob/main/tests/fixtures/real/finder_cpu_profile.xml) | seen | `Sample Time` (`time`) `575214000` | O | values/docs; ns | next row `577307666` (samples, not spans) | `Cycles=837200` (not time) |
| [Instruments run summary](https://github.com/robtaylor/apple-profiler/blob/main/tests/fixtures/real/signpost_toc.xml) | seen | `start-date=2026-03-05T17:52:11.171Z` | T | values; ISO datetime | end `end-date=2026-03-05T17:52:14.760Z` | `duration=3.588782` (seconds); `time-limit=3 seconds` |
| [ETW header](https://learn.microsoft.com/en-us/windows/win32/api/evntrace/ns-evntrace-trace_logfile_header) / [real baseline](https://github.com/microsoft/perfview/blob/main/src/TraceEvent/TraceEvent.Tests/inputs/diaghub-dotnetcore3.1-win-x64-diagsession.baseline.txt) | seen | `StartTime=20/09/14 22:49:57.21...` | T | values; datetime; raw FILETIME docs: 100 ns | end `EndTime=20/09/14 22:50:10.29...` | `BootTime=20/09/14 22:27:01.50...`; `PerfFreq=10,000,000` |
| [ETW clock configuration](https://learn.microsoft.com/en-us/windows/win32/etw/wnode-header) / [PerfView QPC issue](https://github.com/microsoft/perfview/issues/895) | seen | `TimeStampQPC=712230068436` | M | docs; QPC ticks; frequency varies | none seen; `MyStopEvent=712230330989` (separate event) | `TimeStamp=131985856748559146` (FILETIME); `11:47:54.855` |
| [PerfView event output](https://github.com/microsoft/perfview/blob/main/documentation/TraceEvent/TraceEventProgrammersGuide.md) | seen | `MSec="12.8213"` | O | name/docs; ms since session | next `MSec="13.7384"`; no span end | `EventName=MyFirstEvent`; `MyId=1` |
| [WPA columns](https://devblogs.microsoft.com/performance-diagnostics/wpa-table-graph-configurations-part-1/) | described | `Start Time [Min]`: none seen | O | UI format; default seconds since trace start | end `End Time [Max]`; length `Duration [Sum]`; none seen | configurable nanoseconds, microseconds, milliseconds, seconds, local time or UTC |
| [WPA exporter](https://learn.microsoft.com/en-us/windows-hardware/test/wpt/exporter) | described | `-range` start; examples `1s`, `100ms`, `500us` | O | values/default docs; ns if suffix absent | end second `-range` argument; none seen | `-marks`, `-region`; full trace if absent |
| [WPA regions](https://learn.microsoft.com/en-us/windows-hardware/test/wpt/creating-a-regions-of-interest-file) | described | `Start/Event Id="301"` (event selector, not timestamp) | X | docs; configured duration default ms, converted to ns | pair `Stop/Event Id="22"`; or `Duration="HiberHiberFileTime"` `Multiplier="1000000"` | `TID="true"`, `PID="true"`, `AID="true"` matching |
| [PIX timing SQLite](https://learn.microsoft.com/en-us/windows/pix/timing-captures/query-timing-capture-files) | seen | `BeginTimestamp=3527275848` | O | docs; ns | end `EndTimestamp=3543959716`; `Duration=16683868` | `Execution=77058`; `Stall=16606810`; capture `Id=2/24` bounds |
| [MetricKit reporting period](https://nshipster.com/metrickit) | seen | `timeStampBegin="2019-10-21 07:00:00 +0000"` | T | values; datetime with timezone | end `timeStampEnd="2019-10-22 06:59:00 +0000"` | launch and custom histograms in same payload |
| [MetricKit launch histogram](https://nshipster.com/metrickit) | seen | `bucketStart="1,000 ms"` | X | values; ms, bucket boundary | end `bucketEnd="1,010 ms"`; `bucketCount=50` | `histogrammedTimeToFirstDrawKey`; no launch occurrence |
| [MetricKit custom signposts](https://dev.to/mtmorozov/measurements-with-metrickit-4239) | seen | `bucketStart="0 ms"` | X | values; ms, bucket boundary | end `bucketEnd="99 ms"`; `bucketCount=1` | `signpostCumulativeCPUTime="262 ms"`; `totalSignpostCount=2` |

## Numbers with a unit in the name

`MSec` and `TimeStampRelativeMSec` are session offsets; `SessionEndTimeRelativeMSec` is an offset end. `TimeStampQPC` is arbitrary ticks, not Unix, and its unit is not named. `BeginTimestamp`, `EndTimestamp`, `Timestamp`, `Start`, `End`, `Duration`, `StartTime`, `EndTime` and `timeStampBegin/End` have no unit in their names. PIX’s timestamps are capture-relative; ETW `StartTime/EndTime` are Windows FILETIME, epoch 1601 (not Unix); Apple XML raw timestamps are run-relative. MetricKit `bucketStart/End` are duration boundaries.

## Lengths of spans and runs

Apple real signpost fixture: 50 rows; shortest `27167` ns (27.167 µs), longest `184900584` ns (184.900584 ms); fixture envelope `573703666`–`834449875` ns (260.746209 ms); full run `3.588782` s. Hangs: `2.075111540` s; its separate run `2.672225` s. PIX quoted spans: `16683868`–`16734681` ns (16.684–16.735 ms); capture range not shown. MetricKit reporting example: 23h59m; histogram boundaries are not observed individual spans.

## Unfinished or missing

ETW header explicitly says `EndTime=0` for real-time or unfinalized files. Apple `<sentinel/>` occurs for absent messages/backtraces in matched intervals; no unmatched end value seen. PIX SQL filters to capture stop; no unfinished value seen. MetricKit event-only signposts have counts but no interval data; missing histogram buckets are omitted, not zero-filled.

## What the rules get wrong

- **1:** Apple `Start=573703666`, `Duration=21779500` and PIX `BeginTimestamp=3527275848`, `EndTimestamp=3543959716` lack units in names; generic numbers would need flags despite documented ns. `MSec=12.8213` has a name unit but is not a start-like word.
- **2:** `TimeStampQPC=712230068436` is arbitrary, not Unix; `TimeStamp=131985856748559146` is Windows FILETIME, not Unix. Neither unit is named. `BeginTimestamp` does not qualify for the Unix rule and is indeed capture-relative.
- **4:** Apple raw signpost `Timestamp` is not `start` and `Event Type=Begin/End` would require explicit pairing; even beside `Start Process`, that field is a process, not a time. `bucketStart="1,000 ms"` is a length boundary, not an offset; do not plot as a launch at 1 second.
- **5:** Without normalization, Apple raw labels start around `573703666` ns, not zero; PIX starts around `3527275848` ns; QPC starts around `712230068436` ticks, with no meaningful axis origin.

## Surprises

- Apple raw signpost payload also carries `earliest_mct=0` and `previous_mct=59822839079996`, distinct from the `Timestamp` offset; these are embedded metadata, not start/end columns.
- [WPA time formatting](https://github.com/Siemens-Healthineers/ETWAnalyzer/blob/main/ETWAnalyzer/Documentation/DumpProcessCommand.md) defaults to seconds since trace start; it can instead display local/UTC datetime or time of day. Example `51.064` versus `2022-02-04 08:56:34.670`.
- PIX CPU `Duration=16683868` includes `Stall=16606810`; `Execution=77058` is only actual running time.
