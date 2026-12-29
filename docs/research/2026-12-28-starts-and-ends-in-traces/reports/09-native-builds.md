# C and C++ builds

## Sources

| Source | Mark | Start column and value as written | Code | Unit location / unit | End (column, value) | Other time columns |
|---|---|---|---|---|---|---|
| [Ninja `.ninja_log`](https://raw.githubusercontent.com/it-lianye/esp32-drone-code/main/.ninja_log) | seen | field 1 (unnamed): `15` | O | docs; ms | end field 2: `10395` | field 3 `mtime`: `8046922839298624` (platform-dependent file time) |
| [Clang 11 fixture](https://raw.githubusercontent.com/aras-p/ClangBuildAnalyzer/main/tests/clang11-pid-45/test.json) | seen | `ts`: `11` (`ExecuteCompiler`) | O | docs; µs | length `dur`: `7270` | root `beginningOfTime`: `1587922998882842` (Unix µs) |
| [Clang 19 fixture](https://raw.githubusercontent.com/aras-p/ClangBuildAnalyzer/main/tests/self-win-clang-19.1/main.json) | seen | `ts`: `4947` (`ph:"b"`) | O | docs; µs | pair `ph:"e"`, `ts`: `6088`; separate `dur`: `569486` for `ExecuteCompiler` | `beginningOfTime`: `1736075080262243`; `pid`, `tid`, `id` |
| [CMake snippet, Kitware](https://www.kitware.com/new-cmake-instrumentation-feature-provides-detailed-timing-of-builds/) | seen | `timeStart`: `1744104808532` | U | docs; ms since system epoch | length `duration`: `1303` | `dynamicSystemInformation` (no time fields); `version` |
| [CMake Google trace](https://cmake.org/cmake/help/latest/manual/cmake-instrumentation.7.html#google-trace-file) | described | `ts`: none seen | U | docs; µs | length `dur`: none seen | `args.timeStart`, `args.duration` (ms); `pid:0`, synthetic `tid` |
| [GNU Make `--trace`](https://www.gnu.org/software/make/manual/html_node/Options-Summary.html), [real `--debug` output](https://github.com/travisvroman/kohi/issues/252) | seen | no timestamp; `Must remake target 'scaffold'.` | X | none; no timestamp | event `Successfully remade target file 'scaffold'.`; no time | none |
| [Meson setup log](https://gist.githubusercontent.com/JustCauseWhyNot/0cf9725abd267b96ae42d2ebed7efc42/raw) | seen | `Build started at`: `2023-11-29T18:04:55.786114` | T | values; ISO datetime (no zone) | none seen | command `-> 0` is exit status, not time |
| [Meson `--profile-self`](https://raw.githubusercontent.com/mesonbuild/meson/master/mesonbuild/msetup.py), [logger](https://raw.githubusercontent.com/mesonbuild/meson/master/mesonbuild/mlog.py) | described | unnamed `[{:.3f}]` prefix: none seen | O | values/docs; seconds | `meson setup completed`: value none seen; otherwise next log entry | also `Build started at` (T) |
| [Meson current `testlog.json`](https://raw.githubusercontent.com/mesonbuild/meson/master/mesonbuild/mtest.py) | described | `starttime`: none seen (`time.time()`) | U | docs/code; seconds, fractional | length `duration`: none seen | none |
| [Meson 2019 `testlog.json` output](https://github.com/mesonbuild/meson/issues/5458) | seen | `starttime`: none seen (absent) | X | docs; seconds for length | length `duration`: `0.4834` | none |
| [distcc job summary](https://wiki.netbsd.org/tutorials/pkgsrc/cross_compile_distcc/) | seen | no start timestamp seen | X | values: `ms` in `time:57ms` | length `time`: `57ms` | none |
| [ccache debug log](https://interrupt.nordicsemi.com/blog/ccache-debugging/) | seen | bracket prefix: `2022-09-30T14:58:02.527849` | T | values; timestamp, local/no zone | next log event; `Result: primary_storage_miss`: `2022-09-30T14:58:02.545443` | PID `137617` |
| [ccache stats log](https://raw.githubusercontent.com/ccache/ccache/master/src/ccache/core/statslog.cpp), [fixture](https://raw.githubusercontent.com/ccache/ccache/master/unittest/test_core_statslog.cpp) | described | none; `# foo.c` is a filename | X | none | no end; `cache_miss` is a counter | none |

## Numbers with a unit in the name

No observed start/end field has a unit suffix; no M/C starts seen. CMake `timeStart`/`args.timeStart` are Unix ms; Meson `starttime` is Unix seconds. Ninja’s fields are unnamed offsets in ms. Clang `ts`/`dur` are offset/length in µs; CMake `ts`/`dur` are Unix/length in µs. Distcc’s `dcc_longest_job_time_msecs` is a length, not a moment; `time:57ms` puts the unit in the value. [Ninja](https://raw.githubusercontent.com/ninja-build/ninja/master/src/build.cc), [Clang](https://raw.githubusercontent.com/llvm/llvm-project/main/llvm/lib/Support/TimeProfiler.cpp), [distcc](https://raw.githubusercontent.com/distcc/distcc/master/src/stats.c).

## Lengths of spans and runs

Ninja: main run 25–59,905 ms; earliest `111`, latest `214296` (extent 214,185 ms); separate `build.ninja` row `15–10395` is 10,380 ms. Incremental starts reset to `407`, `54`. Clang: 11 fixture `ExecuteCompiler` 7,270 µs; 19 fixture 500–569,486 µs (non-total events). CMake: `31` ms in schema example, `1303` ms captured; whole run none seen. Distcc: `40`, `57`, `172` ms; ccache excerpt 17.594 ms; Meson example `0.4834` s; others: none seen.

## Unfinished or missing

Ninja returns before logging failed commands. Clang `ph:"i"` has no `dur`; `ph:"M"` is metadata. Clang 19 aggregate `dur:0` is valid; writer requires scopes ended before writing. CMake: `result:null` for role `build`, `traceFile:null` if no trace, optional `interruptSignal`. Meson `starttime` is `None` until started; skipped tests set it to now; separate text `start time:` uses UTC `HH:MM:SS` (D). Distcc stats resets longest time to `-1`; normal job summary has `COMPILE_ERROR`/`COMPILE_TIMEOUT`.

## What the rules get wrong

1. **Rule 1:** CMake `timeStart:1744104808532`, `duration:1303` need docs to identify ms; Clang `ts:11`, `dur:7270` need docs for µs. Without flags these are untyped; Ninja’s unnamed `15,10395` also need mapping.
2. **Rule 2:** CMake trace `ts` is Unix; Clang `ts:11` is offset. `ts` alone cannot distinguish them; CMake’s `args.timeStart` is Unix ms despite lacking `unix`.
3. **Rule 3:** Clang `beginningOfTime:1587922998882842` (U) and `ts:11` (O) coexist as metadata/row data, not a mixed span; flattening them would misinterpret. Ninja’s `mtime` is file metadata, not an end.
4. **Rule 4:** Ninja has no headers; nothing auto-picks. Meson `starttime` is not a recognized `start` word (value none seen). GNU Make and distcc have no start timestamp.
5. **Rule 5:** Ninja resets to `407`, `54` after `214296`. One axis would overlap different runs; [ninjatracing](https://raw.githubusercontent.com/nico/ninjatracing/master/ninjatracing) defaults to the last run. CMake `ts` would show large Unix µs (actual wall times).
6. **Rule 6:** Clang `ph:"i"` without `dur` is instant; `ph:"M"` is metadata. CMake `result:null` is not an empty end.

## Surprises

- Ninja `mtime` `8046922839298624` matches Windows 100-ns ticks since 2000; POSIX uses Unix ns. [Disk implementation](https://raw.githubusercontent.com/ninja-build/ninja/master/src/disk_interface.cc).
- Clang `-ftime-trace`: `Total` events are synthetic aggregates (`ts:0`); async `Source` events all use `id:0`, so pair by nesting. CMake trace `pid:0` and `tid` are synthetic.
- Distcc logs elapsed time only; [ccache stats](https://raw.githubusercontent.com/ccache/ccache/master/unittest/test_core_statslog.cpp) records filename and counters, not timestamps. Meson normal setup log starts with a datetime; `--profile-self` adds offsets.
- GNU Make `--trace` prints recipes and reasons, not timestamps. Meson’s `testlog.json` is JSON Lines (one object per test).
