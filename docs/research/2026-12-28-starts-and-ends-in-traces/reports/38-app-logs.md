# Applications' own logs

## Sources

| source with a link | mark | start column and one value as written | start code | unit location/unit | end or length (column/value) | other time columns in same row |
|---|---|---|---|---|---|---|
| [Rust tracing-subscriber, close output](https://api.stackexchange.com/2.3/questions/73718229/answers?site=stackoverflow&filter=withbody) | seen | no start; timestamp `2022-09-14T15:47:01.684149Z` | T | values, date; `ms`, `µs` in lengths | end timestamp (close); length `time.busy=110ms`; `time.idle=5.10µs` | none |
| [Rust tracing JSON](https://github.com/tokio-rs/tracing/blob/master/tracing-subscriber/src/fmt/format/json.rs) | seen | `timestamp="2022-02-15T18:47:10.821315Z"` (event) | T | values, date | pair `fields.message="new"`/`"close"` if enabled; none in sample | `spans[].name="shaving_yaks"` |
| [Rust tracing Uptime](https://github.com/tokio-rs/tracing/blob/master/tracing-subscriber/src/fmt/time/mod.rs) | described | `timestamp` (JSON); none seen | O | values, seconds; nanosecond precision | none | default origin = timer construction; custom `Instant` possible |
| [Python logging / python-json-logger](https://github.com/madzak/python-json-logger) | seen | `relativeCreated=9.100914001464844` (event) | O | docs, ms; `created` seconds | none | `created=1336281068.506248` (U); `msecs=506.24799728393555` |
| [Python Loguru](https://github.com/Delgan/loguru), [serialization](https://github.com/Delgan/loguru/blob/master/loguru/_handler.py) | seen | console `time="2018-07-17 01:38:43.975"` | T | values, date; `elapsed.seconds` docs, seconds | none; `elapsed.seconds` none seen | `elapsed.repr` (since program start) |
| [Python structlog](https://www.structlog.org/en/stable/getting-started.html) | seen | custom `time='2018-01-21T09:37:36.976816'` (event) | T | values, date; default `timestamp` can be Unix seconds | none | `event='hi'` |
| [Go slog](https://pkg.go.dev/log/slog) | seen | `time="2022-11-08T15:28:26.000000000-05:00"` (event) | T | values, date | none | none; `slog.Duration` optional |
| [Go zap](https://github.com/uber-go/zap/blob/master/example_test.go), [defaults](https://github.com/uber-go/zap/blob/master/config.go) | seen | `ts`: none seen; default U | U | docs, float Unix seconds | `backoff="1s"`; `latency="68ms"` (separate example) | `level="info"`; configured fields numeric seconds |
| [Go zerolog](https://github.com/rs/zerolog/blob/master/example.jsonl), [defaults](https://github.com/rs/zerolog#global-settings) | seen | `time="5:41PM"` (sample) | D | `resp_time`: unknown; `Dur`: docs ms | `resp_time=23`; 532 also seen | `method="GET"`; README `time=1516134303` (U, seconds) |
| [Node pino](https://github.com/pinojs/pino/blob/master/docs/api.md), [pino-http](https://github.com/pinojs/pino-http) | seen | `time=1573664685466` (pino event; Unix ms) | U | docs, ms | `responseTime=10` (pino-http; ms) | pino-http: `2016-03-31T16:53:21.087Z`; `req.id=1` |
| [Node Morgan](https://github.com/expressjs/morgan#predefined-formats), [tokens](https://github.com/expressjs/morgan#tokens) | seen | `:date[clf]="27/Nov/2024:06:21:42 +0000"` (combined) | T | `:response-time` docs ms; `ms` literal | `:response-time=0.224` (dev); `:total-time` separate | none (separate formats); `:date` is logging time |
| [Node Winston](https://github.com/winstonjs/winston#profiling), [profiler](https://github.com/winstonjs/winston/blob/master/lib/winston/profiler.js) | seen | `this.start`: none seen (internal) | U | name `durationMs`, ms | `durationMs`: none seen; README `duration=1000ms` | none; `level="info"` |
| [Node performance hooks](https://nodejs.org/api/perf_hooks.html) | described | `startTime`; none seen; `performance.now()` documented `0` at process start | O | docs, ms | `duration`; none seen; marks always `0` | `end` input; global `timeOrigin` Unix ms |
| [Nushell timeit](https://www.nushell.sh/commands/docs/timeit.html) | seen | no start field; none seen | — | values, duration syntax | `time="14µs 328ns"` with `--output` | `output="example text"`; plain `500ms 631µs 800ns` |
| [Nushell debug profile](https://github.com/nushell/nushell/blob/main/crates/nu-protocol/src/debugger/profiler.rs), [docs](https://www.nushell.sh/commands/docs/debug_profile.html) | described | `span.start`: none seen; source offset, not time | X | source offsets, not time; `duration_ms` docs/name ms | `span.end`: none seen; `duration_ms`: none seen | `duration` if `--duration-values`; `span` optional |
| [Nushell Powerline](https://github.com/nushell/nu_scripts/blob/main/modules/prompt/powerline/power.nu) | described | TSV `start`: none seen; wall datetime | T | values for `start`; `duration` values ns | length `duration`: none seen | `message`; parser names columns `start duration message` |

Public samples and fixtures, not live production. [CPython logging units](https://github.com/python/cpython/blob/main/Lib/logging/__init__.py).

## Numbers with a unit in the name

- Nushell `duration_ms`: length, ms, not start or Unix. `span.start`/`span.end` are source offsets; no unit in their names.
- Winston `durationMs`: length, ms. Its hidden `start` uses `Date.now()` (Unix ms); not exported.
- Rust `time.busy`/`time.idle`: lengths in values. Python `relativeCreated`, Go `resp_time` and Node `responseTime`/`startTime` have no unit. No `start_ms`, `end_ms`, `start_time_ms`, `startTimeMillis` or `beginMs` seen.

## Lengths of spans and runs

- Rust: busy 109–220ms; idle 1.60–5.10µs; close-log window 330.697ms. JSON event window 802µs; no complete span seen.
- Morgan: 0.188–0.283ms; pino-http: 10ms; Winston: 1000ms example; zap: 57–79ms latency, 1s backoff; zerolog: 10–532 `resp_time` (unit unknown).
- Nushell: complete timed closures 14.328µs and 500.6318ms; no overall run lengths seen elsewhere.

## Unfinished or missing

- Rust: lifecycle events default off; `close` only on drop; failed timer writes `"<unknown time>"`; disabling time omits `timestamp`.
- Morgan: missing response start emits `"-"` (including immediate mode); aborted status is `"-"`. Pino logs `request aborted` with nonnegative `responseTime`.
- Zap auto `ts` omits zero `time.Time`; performance marks use `duration=0`. Nushell `Span::unknown()` is `(0,0)`, a source sentinel.
- No `null`, `-1`, or extreme-date sentinel observed.

## What the rules get wrong

- **Rule 1:** Node `startTime` and `responseTime=10` have no unit; docs give ms (`performance.now()=0`). Rust `time.busy=110ms` encodes units in values. Zerolog `resp_time=23` has neither; without flags, it stays a plain number.
- **Rule 2:** Pino `time=1573664685466`, zerolog `time=1516134303`, zap `ts` and Python `created=1336281068.506248` are Unix (ms/seconds/float seconds/seconds); names alone would not classify them.
- **Rules 3/4:** Python `created=1336281068.506248` and `relativeCreated=9.100914001464844` coexist: wall time and process-relative event, not endpoints. Rust `fields.message="new"/"close"` is a pair, not automatically picked start/end columns. Nushell `span.start`/`span.end` are source positions.
- **Rule 5:** No public M start observed; Morgan’s `process.hrtime()` is internal only.
- **Rule 6:** Morgan `"-"` means unavailable; Rust no `close` may mean disabled output. Neither proves an open span.

## Surprises

- Python `relativeCreated` and Loguru `elapsed` start at module import; Rust Uptime at timer construction. Not request origins.
- Rust `time.busy` excludes idle; `time.idle` is time not entered. Morgan `:response-time` stops at headers, `:total-time` at completion. `—` in the table means no start field.
- Pino-http logs completion, not request start; `responseTime` is `Date.now()` minus the stored start.
- [Winston logform `ms`](https://github.com/winstonjs/logform/blob/master/ms.js) is previous-log delta, not run duration.
