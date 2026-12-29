# Build systems and task runners for monorepos and images

## Sources

| Source | Mark | Start column and one value as written | Code | Unit location/unit | End (column/value) | Other time columns in same row |
|---|---|---|---|---|---|---|
| [Bazel JSON profile](https://bazel.build/advanced/performance/json-trace-profile) | seen | `ts`: `-1306000`; `2685358` | O | docs: µs | length `dur`: `1306000`, `784` | `ph`, `pid`, `tid`; top-level `otherData.date`, `profile_finish_ts` |
| [Bazel BEP](https://github.com/bazelbuild/bazel/blob/master/src/main/java/com/google/devtools/build/lib/buildeventstream/proto/build_event_stream.proto) | described | `startTimeMillis`: none seen; `startTime`: none seen | U/T | name: ms for deprecated `startTimeMillis`; values: Timestamp for `startTime` | pair: `finishTimeMillis`/`finishTime`, none seen | action `startTime`/`endTime`; test `firstStartTimeMillis`/`lastStopTimeMillis` |
| [Buck2 event log](https://github.com/facebook/buck2/blob/main/app/buck2_data/data.proto) | described | `timestamp`: none seen | T | values: protobuf Timestamp | pair: matching `span_id` and `span_end.timestamp`, none seen; also `span_end.duration` | `trace_id`, `parent_id` |
| [Buck2 critical path CSV/JSON](https://github.com/facebook/buck2/blob/main/app/buck2_cmd_log_client/src/critical_path.rs) | seen (test fixture) | `start_offset`: `0` (default) | O | docs: µs; name has no unit | length `total_duration`: `10` (fixture) | `user_duration`, `potential_improvement_duration`, `non_critical_path_time` |
| [Pants workunit JSON](https://github.com/pantsbuild/pants/blob/main/src/python/pants/backend/tools/workunit_logger/rules.py); [conversion](https://github.com/pantsbuild/pants/blob/main/src/python/pants/backend/observability/opentelemetry/workunit_handler.py) | described | `start_secs`: none seen; `start_nanos`: none seen | U | name: seconds + fractional ns; conversion explicitly starts at 1970 | length `duration_secs`/`duration_nanos`: none seen | `span_id`, `parent_id`; separate `started_workunits`/`completed_workunits` callbacks |
| [Nx timings](https://github.com/nrwl/nx/blob/master/packages/nx/src/native/tasks/life_cycles/timings.rs); [task](https://github.com/nrwl/nx/blob/master/packages/nx/src/native/tasks/types.rs) | seen (test fixture) | `start_time`: `1500.0`; `startTime`: `1` in [task fixture](https://github.com/nrwl/nx/blob/master/packages/nx/src/tasks-runner/life-cycles/task-history-life-cycle.spec.ts) | U | docs/code: milliseconds; no unit in names | end `end_time`: `4000.0`; `endTime`: `2` | task ID; timing output `a:build`: `3000` is a length |
| [Turborepo run summary](https://github.com/vercel/turborepo/blob/main/crates/turborepo-run-summary/src/execution.rs) | seen (test fixture) | `startTime`: `123` | U | code: Unix milliseconds; no unit in name | end `endTime`: `234` | `exitCode`: `0`; `error`: `cannot find anything` in failure fixture |
| [Nix build result](https://github.com/NixOS/nix/blob/master/src/libstore-tests/data/build-result/success.json); [schema](https://github.com/NixOS/nix/blob/master/doc/manual/source/protocols/json/schema/build-result-v1.yaml) | seen (test fixture) | `startTime`: `30` | U | docs: Unix timestamp; `time_t`: seconds | end `stopTime`: `50` | `cpuUser`: `500000000`; `cpuSystem`: `604000000`; `timesBuilt`: `3` |
| [BuildKit vertex/status](https://github.com/moby/buildkit/blob/master/client/graph.go); [progress](https://github.com/moby/buildkit/blob/master/solver/progress.go) | described | `started`: none seen | T | values: Go `time.Time`/protobuf Timestamp | end `completed`: none seen | `timestamp`; vertex `cached`, `skipped`; status `started`/`completed`/`timestamp` |
| [Docker buildx console](https://github.com/docker/buildx/blob/master/README.md) | seen (documented console output) | none: elapsed `Building 8.4s` | X | values: seconds; elapsed, not start | none; `23/32` is steps, not time | no timestamp in console row |

## Numbers with a unit in the name

Bazel `startTimeMillis`/`finishTimeMillis`, `firstStartTimeMillis`/`lastStopTimeMillis`, and `lastActionStartTimeInMs` are Unix milliseconds (deprecated except the last); `collectTimeInMs` is Unix too. Bazel profile `ts`/`dur` are offsets/lengths in µs, not Unix. Pants `start_secs` is Unix seconds, `start_nanos` the fractional remainder; `duration_secs`/`duration_nanos` are lengths. Buck2 `start_offset` is a build offset in µs, despite no unit suffix; `total_duration` etc. are lengths. Nix CPU fields are lengths in µs, not moments.

## Lengths of spans and runs

Bazel sample: `784` µs (package), `11000` µs (GC), `357594` µs (compile), `1306000` µs (launch); sandbox output `6378–15520` µs. Whole run: none seen. Buck2 fixture: `10`–`20` µs (whole: none seen). Nx fixture: `500`–`3000` ms (whole: none seen). Turbo fixture: `111` ms (whole: none seen). Nix fixture: `20` s; CPU: `500`/`604` s, not wall time. Docker reports `8.4s` at 23/32; total: none seen. Pants/BuildKit: none seen.

## Unfinished or missing

Bazel emits `ph:"i"` and omits `dur` for zero duration; a negative task duration is clamped to zero in the writer. Buck2 has `span_cancelled`; truncated logs are tolerated. Pants JSON logger collects only completed workunits; streaming has separate started events. Nx timing output uses `null` for never-ended tasks; Nx history falls back to now for missing ends. Turbo omits `execution` for dry runs; failed executed tasks still have timestamps. Nix fixtures have `startTime:0`, `stopTime:0` on failed results; BuildKit omits nil timestamps, but its final stream fills running vertices’ `completed` with now and sets `Error` to `context canceled` when appropriate; skipped vertices can get equal start/end and `cached:true`, `skipped:true`.

## What the rules get wrong

- **1:** Bazel `ts:-1306000`/`dur:1306000` and Buck2 `start_offset:0`/`total_duration:10` are real times/offsets despite no unit in their names. Pants `start_secs`/`start_nanos` are two fields, not independent moments.
- **2:** Bazel `lastActionStartTimeInMs` is explicitly Unix but has no `unix`, `epoch`, `ts` or `timestamp`; rule would call it an offset. Nix `startTime:30`/`stopTime:50` are Unix seconds but lack a unit and would require a flag. Nx and Turbo `startTime`/`endTime` are likewise Unix milliseconds, not offsets (fixtures `1`/`2` and `123`/`234`).
- **3:** Bazel profile `ts` is an offset while top-level `profile_finish_ts` is a wall-time string in the documentation (`1677666095162000`); these are separate levels, not a conflicting start/end. Buck2 `timestamp` is wall time, while `start_offset` is a build offset in a different output.
- **4:** Bazel flattened `ts`/`dur` is not selected without flags; Buck2 `start_offset` is not named like a start and `total_duration` is a length. A bare `start_offset` row would be ignored even though it is a real offset.
- **6:** BuildKit `completed` may be absent while running; the finalizer can instead assign now plus cancellation. Docker `8.4s` is an elapsed value, not a span start/end.

## Surprises

- Bazel profile starts can precede zero (`-1306000`, launch); current writer [subtracts its profile start](https://github.com/bazelbuild/bazel/blob/master/src/main/java/com/google/devtools/build/lib/profiler/TaskData.java), so this is not an arbitrary-origin timestamp.
- Nix `timesBuilt:3` does not mean three summed intervals: schema says `startTime`/`stopTime` describe one round if repeated.
- Buck2 critical-path CSV can leave optional length columns blank; JSON serializes them as `null`. It is not an end column.
