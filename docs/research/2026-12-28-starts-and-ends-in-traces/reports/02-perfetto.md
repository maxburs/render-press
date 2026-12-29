# Perfetto

## Sources

| Source | Mark | Start column and value as written | Start code | Unit: where / which | How it ends (column and value) | Other time columns in same row |
|---|---|---|---|---|---|---|
| [Perfetto SQL shell: slice](https://perfetto.dev/docs/analysis/trace-processor#shell) | seen | `ts` = `261187017446933` | M | docs / ns | length `dur` = `358594` | none shown |
| [ATrace SQL: Android slices](https://perfetto.dev/docs/data-sources/atrace#slices) | seen | `ts` = `261190068051612` | M | docs / ns | length `dur` = `623021` | none shown |
| [Android scheduler CSV](https://github.com/google/perfetto/blob/main/test/trace_processor/diff_tests/parser/parsing/sched_slices_sched_switch_original.out), [query](https://github.com/google/perfetto/blob/main/test/trace_processor/diff_tests/parser/parsing/tests.py) | seen | `ts` = `807082865062402` | M | docs / ns | length `dur` = `34948`; end `ts_end` = `807082865097350` | `ts_end` |
| [Legacy systrace HTML: scheduler CSV](https://github.com/google/perfetto/blob/main/test/trace_processor/diff_tests/parser/parsing/systrace_html.out), [query](https://github.com/google/perfetto/blob/main/test/trace_processor/diff_tests/parser/parsing/tests.py) | seen | `ts` = `6824711826499000` | M | docs / ns | length `dur` = `20000`; end `ts_end` = `6824711826519000` | `ts_end` |
| [Android thread-state flattened CSV](https://github.com/google/perfetto/blob/main/test/trace_processor/diff_tests/tables/thread_state_flattened_csv.out), [query](https://github.com/google/perfetto/blob/main/test/trace_processor/diff_tests/tables/tests.py) | seen | `ts` = `1738888555782` | M | docs / ns | length `dur` = `12607` | none shown |
| [Android ftrace event CSV](https://github.com/google/perfetto/blob/main/test/trace_processor/diff_tests/tables/tests_sched.py) | seen | `ts` = `1735489788930` | M | docs / ns | event only; `sched_waking`, no end in row | none shown |
| [Raw systrace B/E fixture](https://github.com/google/perfetto/blob/main/test/trace_processor/diff_tests/parser/atrace/bad_print.systrace), [SQL output](https://github.com/google/perfetto/blob/main/test/trace_processor/diff_tests/parser/atrace/tests_error_handling.py) | seen | unnamed timestamp `10852.771242` | M | values / seconds (six decimals); [parser](https://github.com/google/perfetto/blob/main/src/trace_processor/importers/systrace/systrace_line_tokenizer.cc) | pair `B|598|some event` / `E|598` at `10852.771245`; SQL `dur` = `3000` ns | none |
| [ATrace async S/F fixture](https://github.com/google/perfetto/blob/main/test/trace_processor/diff_tests/parser/atrace/tests.py), [SQL output](https://github.com/google/perfetto/blob/main/test/trace_processor/diff_tests/parser/atrace/process_track_slices_android_async_slice.out) | seen | `timestamp` = `74289018336` | M | docs / ns | pair `S|1204|launching: com.android.chrome|0` / `F|1204|launching: com.android.chrome|0` at `74662603008`; SQL `dur` = `373584672` | none |
| [ATrace counters](https://perfetto.dev/docs/data-sources/atrace#counters) | seen | `ts` = `261193227069635` | M | docs / ns | next row can define a state interval; no end supplied | none shown |
| [Relative SQL aliases / bounds](https://perfetto.dev/docs/analysis/perfetto-sql-getting-started#timestamps) | described | `rel_ts_ms`: none seen; `start_ts`: none seen | O / M | name / ms for `rel_ts_ms`; docs / ns for `start_ts` | `end_ts`: none seen; `trace_end()` / `trace_dur()` | `dur_ms`, `rel_timecode` |

## Numbers with a unit in the name

- `rel_ts_ms`: offset, explicitly `time_to_ms(ts - trace_start())`; `dur_ms`: length, explicitly `time_to_ms(dur)`. Neither has a published result value here.
- `start_ts`, `end_ts`: boot/primary-clock timestamps, not offsets; `_ts` does not spell out the unit (docs: nanoseconds). `ts` and `dur` likewise have no unit suffix; `ts_end` has no suffix. These are not Unix timestamps on default Android/Linux.
- Raw systrace’s timestamp has no column name; decimal seconds are in the values. The fixture’s `timestamp` field has no unit in its name (ns from its proto). No `start_ms`, `end_ms`, `start_time_ms` or `startTimeMillis` was seen in Perfetto’s native SQL or Android text formats.

## Lengths of spans and runs

- Android scheduler CSV: 76 nonnegative spans, shortest `14792` ns, longest `83901102` ns; displayed range `170435225` ns.
- Legacy systrace scheduler CSV: 3,691 nonnegative spans, shortest `4000` ns, longest `899199000` ns; displayed range `1808474000` ns.
- Flattened Android thread-state CSV: 125 spans, shortest `2000` ns, longest `1328150` ns; displayed range `11854918` ns.
- ATrace docs: shown spans `30312`–`2269428` ns; shell slice example `153`–`358594` ns. Raw synthetic B/E example: `3000` ns; synthetic instant: `0` ns. Complete real-run bounds: none seen; CSV ranges above are not asserted to be whole runs.

## Unfinished or missing

- Scheduler: real CSV `ts=807083032487315`, `dur=-1`, `ts_end=807083032487314`, `end_state="[NULL]"`. The end is literally one nanosecond before start. [Scheduling docs](https://perfetto.dev/docs/data-sources/cpu-scheduling#decoding-end-state) say `dur=-1` and `end_state=NULL` when the trace ended while running. [Thread-state tracker](https://github.com/google/perfetto/blob/main/src/trace_processor/importers/common/thread_state_tracker.cc) also inserts `dur=-1`; it can retain it on data loss. [SQL guide](https://github.com/google/perfetto/blob/main/ai/skills/perfetto/infra-references/querying.md) says `slice.dur=-1` is open at trace end; `0` is an instant.
- Missing starts / end sentinels other than `-1`: none seen. Flattened CSV prints optional fields as `"[NULL]"`, e.g. `cpu`, `io_wait`, `waker_utid`.

## What the rules get wrong

- **1:** `ts=261187017446933`, `dur=358594` are plain numbers under the rule; Perfetto documents them as nanoseconds, so default selection would require a flag despite an established format.
- **2:** `rel_ts_ms` is explicitly an offset, but its final `ts_ms` could trigger the Unix rule; it would be wrongly interpreted as Unix milliseconds. Raw `ts=807082865062402` is boot-time, not Unix; bare `ts` is not an explicitly declared unit.
- **4:** `ts` is not named like a start and `dur` is not named like an end; `ts=1738888555782`, `dur=12607` would not auto-select. `ts_end` is an end-shaped name but lacks a unit suffix. The raw `timestamp` field likewise is not start-shaped.
- **5:** Without subtracting `trace_start()`, `ts=6824711826499000` gives an enormous meaningless axis, not a trace-relative one. Perfetto’s UI subtracts by default; SQL does not.
- **6:** An empty end is not Perfetto’s sentinel: `dur=-1` should not be treated as an ordinary negative length or as empty; the real `ts_end=807083032487314` would place the end before its start.

## Surprises

- `slice.thread_ts` / `thread_dur` are optional independent thread-clock fields; [SQL schema](https://perfetto.dev/docs/analysis/sql-tables#slice). The SQL guide also offers `abs_time_str(ts)` (ISO wall time) and `to_realtime(ts)`: one row can project wall time and boot/relative time, but they are different clocks.
- Synchronous ATrace uses `B`/`E` on the same thread; async `S`/`F` and `G`/`H` use cookies, so matching event names alone is insufficient. `I` and `N` are instants. [ATrace API](https://perfetto.dev/docs/getting-started/atrace).
- [GitHub issue on off-CPU tracing](https://github.com/google/perfetto/issues/7381) confirms native `thread_state` D/S regions are used to align blocked intervals.
