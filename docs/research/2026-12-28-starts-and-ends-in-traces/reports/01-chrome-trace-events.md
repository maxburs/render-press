# Chrome's Trace Event Format and the tools that write it

## Sources

| Source | Mark | Start column and one value as written | Start code | Unit location / unit | How it ends (column and value) | Other time columns in same row |
|---|---|---|---|---|---|---|
| [Trace Event specification](https://docs.google.com/document/d/1CvAClvFfyA5R-PhYUmn5OOQtYMH4h6I0nSsKchNAySU/export?format=txt) | described | `ts`: `123` (illustration) | M | docs: µs | pair `B`/`E`: `ts:145`; length `dur:234` | `tts`; `tdur` |
| [Catapult trivial fixture](https://raw.githubusercontent.com/catapult-project/catapult/main/tracing/test_data/trivial_trace.json) | seen | `ts`: `9524` | M | docs: µs | pair `E.ts:9560` | none |
| [Catapult X fixture](https://raw.githubusercontent.com/catapult-project/catapult/main/tracing/test_data/x_event_trace.json) | seen | `ts`: `172187584349` | M | docs: µs | length `dur:732` | none |
| [Catapult unclosed capture](https://raw.githubusercontent.com/catapult-project/catapult/main/tracing/test_data/main_thread_has_unclosed_slices.json) | seen | `ts`: `714008209348` | M | docs: µs | pair `E.ts:714008210256`; unmatched `B` | none |
| [Catapult nanoseconds fixture](https://raw.githubusercontent.com/catapult-project/catapult/main/tracing/test_data/nanoseconds.json) | seen | `ts`: `3.011` | O | docs: µs; display `ns` | pair `E.ts:3.013` | none |
| [Catapult nested async fixture](https://raw.githubusercontent.com/catapult-project/catapult/main/tracing/test_data/nestable_async.json) | seen | `ts`: `10` | O | docs: µs | pair `e.ts:100`; unmatched `b:80`, `e:130` | none |
| [Catapult flow fixture](https://raw.githubusercontent.com/catapult-project/catapult/main/tracing/test_data/flow_simple.json) | seen | `ts`: `3002` | O | docs: µs | `X.dur:10`; flow `s:3002`, `f:3330` | none |
| [Catapult thread-time capture](https://raw.githubusercontent.com/catapult-project/catapult/main/tracing/test_data/thread_time_visualisation.json.gz) | seen | `ts`: `452159465357` | M | docs: µs | length `dur:489`, `tdur:458` | `tts:43070068` |
| [uftrace issue, Chrome output](https://github.com/namhyung/uftrace/issues/1292); [writer](https://raw.githubusercontent.com/namhyung/uftrace/master/cmds/dump.c); [clock options](https://raw.githubusercontent.com/namhyung/uftrace/master/doc/uftrace-record.md) | seen | `ts`: `12840727020291.567` | M | docs/code: µs; values: 3 decimal places; display `ns` | pair `E.ts:12840727022369.275` | none |
| [Rust tracing-chrome writer](https://raw.githubusercontent.com/thoren-d/tracing-chrome/develop/src/lib.rs) | described | `ts`: none seen | O | code: ns/1000 = µs | pair `B`/`E`, or `b`/`e` | none |
| [chrome-trace-event writer](https://raw.githubusercontent.com/samccone/chrome-trace-event/master/lib/trace-event.ts) | described | `ts`: none seen | M | code: `process.hrtime()` → µs | pair `B`/`E`; `X` accepts fields | none |
| [.NET Chromium writer](https://raw.githubusercontent.com/microsoft/perfview/main/src/TraceEvent/Stacks/ChromiumStackSourceWriter.cs); [relative times](https://raw.githubusercontent.com/microsoft/perfview/main/src/TraceEvent/Stacks/StackSourceWriterHelper.cs) | described | `ts`: none seen | O | code: relative ms × 1000 → µs; display `ms` | pair `B`/`E`; closes remaining samples | `sf` is a frame ID, not time |
| [kram-profile output, issue](https://github.com/jlfwong/speedscope/issues/524) | seen | `ts`: `0` | O | docs: µs; display `ms` | length `dur:5593344` | none |
| [MabuTrace exporter](https://raw.githubusercontent.com/mabuware/MabuTrace/master/src/mabutrace_export.c); [clock](https://raw.githubusercontent.com/mabuware/MabuTrace/master/src/mabutrace.c) | described | `ts`: none seen | M | code: µs; display `ms` | length `dur`, none seen | none |
| [Catapult Python writer](https://raw.githubusercontent.com/catapult-project/catapult/main/common/py_trace_event/py_trace_event/trace_event_impl/log.py); [clock](https://raw.githubusercontent.com/catapult-project/catapult/main/common/py_trace_event/py_trace_event/trace_time.py) | described | `ts`: none seen | M | code: platform monotonic seconds × 1e6 → µs | pair `B`/`E` | none |

## Numbers with a unit in the name

None of the output starts/ends found has a unit in its name: `ts`, `tts`, `dur`, `tdur` are bare. Internal names: MabuTrace `time_stamp_begin_microseconds` (M, ESP boot timer, stored as `uint32_t`), `time_duration_microseconds` (length); Python `benchmark_start_time_us` and `story_run_time_us` (M, passed in; exporter converts to ms in metadata), not `ts`.

## Lengths of spans and runs

Trivial: 2–36 µs; run 107 µs. Nanoseconds fixture: 0.002–1.1 µs; run 3.021 µs. Nested async: shortest 10 µs, longest 90 µs; run 190 µs. Flow fixture: 10–500 µs; run 3,731 µs. X capture: 0–27,255 µs (991 zero spans); run 1,652,495 µs, excluding metadata. Thread-time capture: 0–98,999 µs (3,682 zero spans), shortest positive 30 µs; run 9,927,582 µs. Unclosed capture: nonmetadata extent 5,051,809 µs; individual lengths not measured. uftrace filtered example: main 2,077.708 µs; usleep 2,065.449 µs; filtered run 2,077.708 µs. kram-profile: 5,593,344 µs; whole run not shown. Others: none seen.

## Unfinished or missing

Real unclosed capture: 1,684 `B`, 1,680 `E`, 22 `M`; last event `B.ts:714012742060` has no `E`; four net-unclosed events across two threads. Nested async fixture: `b:80` and `e:130` are explicitly unmatched. The specification warns for missing async partners. Catapult [autoclosing tests](https://raw.githubusercontent.com/catapult-project/catapult/main/tracing/tracing/extras/importer/trace_event_importer_test.html) show lone `B.ts:1` gets `didNotFinish=true`, duration 0; with another thread ending at 2, it autocloses at 1 (µs). Real X rows explicitly hold `dur:0`; it is a real zero-length span, not a missing sentinel. No null/−1/date sentinel seen.

## What the rules get wrong

- **1, 4:** `ts`/`dur` are not start-like names and have no unit in their names. Defaults cannot discover `ts:172187584349`, `dur:732`; flags still need the documented µs. `tts` is a separate thread-clock timestamp, not a replacement.
- **2:** uftrace’s bare `ts:12840727020291.567` is M, not Unix; its 2021 issue’s raw clock is ~148 days. Current uftrace also supports `--clock=realtime` and a UTC-offset adjustment, so this identical name can instead be U; origin is not encoded in the row.
- **5:** `ts`’s raw axis would label 714 million/172 billion/452 billion µs, not elapsed capture time. uftrace would label ~12.8 billion µs. Metadata `ts:0` can coexist and must not be confused with the first real start.
- **6:** unmatched B/E and async pairs are not empty end columns; ignoring them or treating every `E` as a new span would misdraw them.

## Surprises

- `displayTimeUnit:"ns"` is display-only, not an override: `ts:3.011` to `3.013` is 2 ns; `displayTimeUnit:"ms"` likewise does not make 5,593,344 milliseconds.
- The same `ts` name holds offsets in Rust and arbitrary origins in uftrace; the format does not mandate a single origin.
- B/E may nest and `E.name` may be empty; async `b/e` pair by category/ID and can cross processes/threads; flow `s/t/f` links slices rather than necessarily forming a span. The [specification](https://docs.google.com/document/d/1CvAClvFfyA5R-PhYUmn5OOQtYMH4h6I0nSsKchNAySU/export?format=txt) permits out-of-order event arrays.
