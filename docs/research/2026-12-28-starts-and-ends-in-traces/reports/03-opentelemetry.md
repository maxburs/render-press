# OpenTelemetry

## Sources

| Source | Mark | Start column and value as written | Code | Unit location / unit | End type, column and value | Other time columns in same row |
|---|---|---|---|---|---|---|
| [OTLP trace](https://github.com/open-telemetry/opentelemetry-proto/blob/main/examples/trace.json) | seen | `startTimeUnixNano="1544712660000000000"` | U | name / ns | end `endTimeUnixNano="1544712661000000000"` | none; events have `timeUnixNano` |
| [OTLP log JSON](https://github.com/open-telemetry/opentelemetry-proto/blob/main/examples/logs.json) | seen | `timeUnixNano="1544712660300000000"` (event) | U | name / ns | none; point event | `observedTimeUnixNano="1544712660300000000"` |
| [Collector debug](https://github.com/open-telemetry/opentelemetry-collector/blob/main/exporter/debugexporter/README.md) | seen | `Start time: 2025-04-17 08:40:44.555461596 +0000 UTC` | T | values / ns | end `End time: 2025-04-17 08:40:44.555584596 +0000 UTC` | outer log prefix `2025-04-17T10:40:44.560+0200` |
| [Collector file](https://github.com/open-telemetry/opentelemetry-collector-contrib/blob/main/exporter/fileexporter/README.md) | described | `startTimeUnixNano`: none seen | U | name / ns | end `endTimeUnixNano`: none seen | OTLP; JSONL batches |
| [ClickHouse traces](https://github.com/open-telemetry/opentelemetry-collector-contrib/blob/main/exporter/clickhouseexporter/exporter_traces_integration_test.go) | seen (fixture) | `Timestamp`: [`time.Unix(1703498029, 0).UTC()`](https://github.com/open-telemetry/opentelemetry-collector-contrib/blob/main/exporter/clickhouseexporter/integration_test.go) | T | [schema](https://github.com/open-telemetry/opentelemetry-collector-contrib/blob/main/exporter/clickhouseexporter/internal/sqltemplates/traces_table.sql) / ns | length `Duration=60000000000` | `Events.Timestamp` same |
| [ClickHouse lookup](https://github.com/open-telemetry/opentelemetry-collector-contrib/blob/main/exporter/clickhouseexporter/internal/sqltemplates/traces_id_ts_lookup_mv.sql) | described | `Start`: none seen | T | schema / seconds | end `End`: none seen | min/max of span starts |
| [ClickHouse logs](https://github.com/open-telemetry/opentelemetry-collector-contrib/blob/main/exporter/clickhouseexporter/exporter_logs.go) | described | `Timestamp`: none seen | T | schema / ns | none; point event | observed fallback; no separate column |
| [Python console](https://opentelemetry.io/docs/languages/python/getting-started/) | seen | `start_time="2023-10-10T08:14:32.630332Z"` | T | values / µs | end `end_time="2023-10-10T08:14:32.631523Z"` | logs `timestamp` separate |
| [JavaScript console](https://opentelemetry.io/docs/languages/js/getting-started/nodejs/) | seen | `timestamp: 1755719307777000` | U | docs/code / µs | length `duration: 4705.75` | events/links empty |
| [Go stdout](https://github.com/open-telemetry/opentelemetry-go/blob/main/exporters/stdout/stdouttrace/trace_test.go) | described | `StartTime`: none seen (`now` in test) | T | values / Go JSON time | end `EndTime`: none seen | `Events[].Time` |
| [Java logging](https://opentelemetry.io/docs/languages/java/getting-started/) | seen | none seen; logger prefix `2023-04-24 17:33:54:567 +0200` | X | values / ms (logger only) | none seen; no span end/duration | none |
| [.NET console](https://opentelemetry.io/docs/languages/dotnet/getting-started/) | seen | `Activity.StartTime: 2023-10-23T12:13:30.2163005Z` | T | values / 100 ns | length `Activity.Duration: 00:00:00.0585187` | logs `LogRecord.Timestamp` separate |
| [Ruby console](https://opentelemetry.io/docs/languages/ruby/getting-started/) | seen | `start_timestamp=1683555544407294000` | U | [code](https://github.com/open-telemetry/opentelemetry-ruby/blob/main/sdk/lib/opentelemetry/sdk/trace/span_data.rb) / ns | end `end_timestamp=1683555544464308000` | events/links absent |
| [PHP console](https://opentelemetry.io/docs/languages/php/getting-started/) | seen | `start: 1684749478068582482` | U | [code](https://github.com/open-telemetry/opentelemetry-php/blob/main/src/SDK/Trace/SpanExporter/FriendlySpanConverter.php) / ns | end `end: 1684749478072715774` | logs `timestamp`, `observed_timestamp` separate |
| [Rust stdout](https://opentelemetry.io/docs/languages/rust/getting-started/) | seen | `Start time: 2025-03-11 00:47:26.687497` | T | values / µs | end `End time: 2025-03-11 00:47:26.687653` | none |
| [Erlang/Elixir stdout](https://opentelemetry.io/docs/languages/erlang/getting-started/) | seen | record `start_time`: `-576460729549928500` | M | docs / native ticks | end record `end_time`: `-576460729491912750` | none; positional |
| [C++ ostream fixture](https://github.com/open-telemetry/opentelemetry-cpp/blob/main/exporters/ostream/test/ostream_span_test.cc) | seen (fixture) | `start: 0` (default) | U | [code](https://github.com/open-telemetry/opentelemetry-cpp/blob/main/api/include/opentelemetry/common/timestamp.h) / ns | length `duration: 0`; another fixture `duration: 100` | event `timestamp` dynamic |

## Numbers with a unit in the name

OTLP `startTimeUnixNano`, `endTimeUnixNano`, `timeUnixNano`, `observedTimeUnixNano`: Unix ns. ClickHouse metric `StartTimeUnix`/`TimeUnix`: Unix, SQL `DateTime` (seconds). No `start_ms`/`end_ms` seen. Ruby `start_timestamp`/`end_timestamp`, PHP `start`/`end`, JS `timestamp`: Unix despite missing unit names. Erlang `start_time`/`end_time`: arbitrary native ticks. ClickHouse `Duration`: ns length; lookup `Start`/`End`: second-resolution datetimes.

## Lengths of spans and runs

Shortest: C++ fixture `0` ns (also `100` ns); longest: ClickHouse fixture 60 s. OTLP 1 s; Python 1.191 ms, nested 1.329 ms/299 µs; JS 4.70575/2.8015 ms; .NET 58.5187 ms; Ruby 57.014 ms; PHP 4.133292 ms; Rust 156 µs; Collector two spans 123 µs each. Erlang 58,015,750 native ticks (unit not fixed). Whole runs: Python nested 1.329 ms; JS parent/child 4.70575 ms; Collector pair 123 µs. No production minima/maxima seen.

## Unfinished or missing

OTLP [trace schema](https://github.com/open-telemetry/opentelemetry-proto/blob/main/opentelemetry/proto/trace/v1/trace.proto) requires start/end; protobuf default/omission is `0`, not explicitly unfinished. [Logs schema](https://github.com/open-telemetry/opentelemetry-proto/blob/main/opentelemetry/proto/logs/v1/logs.proto): `0` means unknown for both times. Go `WithoutTimestamps` sets both to zero `time.Time` (`0001-01-01T00:00:00Z`), not running. Python missing start/end: `null`. Erlang: `undefined`. PHP [`toSpanData()`](https://github.com/open-telemetry/opentelemetry-php/blob/main/src/SDK/Trace/Span.php) substitutes `0` for null end. No unfinished span examples seen.

## What the rules get wrong

- **1:** PHP `start=1684749478068582482`/`end=1684749478072715774`; Ruby `start_timestamp=1683555544407294000`; JS `timestamp=1755719307777000`: Unix despite plain names; chart requires flags.
- **2:** JS `timestamp=1755719307777000` is Unix µs without a following unit; Ruby `start_timestamp=1683555544407294000` is Unix ns; PHP `start`/`end` have no hints.
- **3/4:** .NET `Activity.Duration: 00:00:00.0585187` is a length, not a time-of-day end; JS `timestamp: 1755719307777000` is not a start word, so auto-picking would miss it; ClickHouse `Timestamp` is also not a start word. Collector `Start time`/`End time` are human labels.
- **5:** Erlang `start_time=-576460729549928500` plots huge negative labels; only differences matter. ClickHouse lookup `End` is latest *start*, not latest end; could omit last span’s ending.
- **6:** OTLP logs `timeUnixNano="0"` means unknown; Go’s zero date is an option, not unfinished. ClickHouse uses unsigned subtraction; negative intervals are invalid, not running.

## Surprises

- Java prints no span times; logger prefix is export time. SDK exposes `getStartEpochNanos`/`getEndEpochNanos`.
- PHP log `timestamp=1687323704059648000`, `observed_timestamp=1687323704060784128`: lag 1.136128 ms. OTLP prefers event time, observed fallback.
- [File framing](https://github.com/open-telemetry/opentelemetry-collector-contrib/blob/main/exporter/fileexporter/README.md#file-format): one OTLP JSON batch per line, not one span.
- [JS exporter](https://github.com/open-telemetry/opentelemetry-js/blob/main/packages/sdk-trace/src/export/ConsoleSpanExporter.ts) converts `startTime`/`duration` to µs; omits `endTime`.
- Erlang [clock](https://github.com/open-telemetry/opentelemetry-erlang/blob/main/apps/opentelemetry_api/src/opentelemetry.erl) calls `erlang:monotonic_time()` and converts to POSIX for external export.
- [.NET issue](https://github.com/open-telemetry/opentelemetry-dotnet/issues/5920) distinguishes human console output from proposed machine-readable file export.
- No next-row or begin/end-event pairing seen; no same-row datetime-plus-offset pair seen.
