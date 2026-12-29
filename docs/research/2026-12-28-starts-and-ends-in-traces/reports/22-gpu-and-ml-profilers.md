# GPU and machine learning profilers

## Sources

| Source | Mark | Start column and value as written | Code | Unit location and unit | End/length/next/pair | Other time columns |
|---|---|---|---|---|---|---|
| [PyTorch NVIDIA fixture](https://github.com/facebookresearch/HolisticTraceAnalysis/blob/main/tests/data/ns_resolution_trace/rank-0.Apr_03_18_51_38.1102.pt.trace.json.gz) | seen | `ts`: `1712195495505582.988` | U | docs: µs, fractional ns; `displayTimeUnit` says `ns` | length `dur`: `4.928` | `args.queued`: `0` |
| [PyTorch AMD fixture](https://github.com/facebookresearch/HolisticTraceAnalysis/blob/main/tests/data/amd_trace/mi250_minitoy_train_ROCm6_2_kineto.json.gz) | seen | `ts`: `4203669603771.648` | M | docs: µs; `displayTimeUnit`: `ms` | length `dur`: `6.880` | `baseTimeNanoseconds`: `1735632360000000000` |
| [TensorFlow/XProf converter fixture](https://github.com/openxla/xprof/blob/master/plugin/xprof/convert/trace_events_json_test.py) | seen | `timestamp_ps`: `100000` | O | name: ps; JSON `ts`: `0.1` µs | length `duration_ps`: `10000`; JSON `dur`: `0.01` | none |
| [XLA/TensorFlow XPlane schema](https://github.com/openxla/xla/blob/main/third_party/tsl/tsl/profiler/protobuf/xplane.proto) | described | `offset_ps`: none seen | O | name: ps | length `duration_ps`: none seen | `timestamp_ns`: line Unix epoch (ns); `duration_ps`: line capture |
| [Nsight SQLite kernel](https://docs.nvidia.com/nsight-systems/AnalysisGuide/index.html#sqlite-schema-reference) | described | `start`: none seen | O | docs: ns, trace-relative | end `end`: none seen | `rawTimestamp` in some other tables; metadata `startTime`/`stopTime`: wall clock |
| [Nsight CUDA API CSV report](https://docs.nvidia.com/nsight-systems/AnalysisGuide/index.html#cuda-api-trace-cuda-api-trace) | described | `Start`: none seen | O | docs: ns default; `--timeunit` configurable | length `Duration`: none seen | none |
| [CUPTI activity API](https://docs.nvidia.com/cupti/api/structCUpti__ActivityAPI.html) / [kernel](https://docs.nvidia.com/cupti/api/structCUpti__ActivityKernel11.html) | described | `start`: `0` (sentinel only) | M | docs: ns, normalized common clock; origin not specified | end `end`: `0` sentinel; `completed`: unknown sentinel | kernel `queued`, `submitted` (when enabled) |
| [rocprofv3 HIP](https://rocm.docs.amd.com/projects/rocprofiler-sdk/en/latest/how-to/using-rocprofv3.html#hip-trace) | seen | `Start_Timestamp`: `1055015439953054` | M | docs: ns; not run-relative | end `End_Timestamp`: `1055015439976484` | `Correlation_Id`: `1` |
| [rocprofv3 kernel](https://rocm.docs.amd.com/projects/rocprofiler-sdk/en/latest/how-to/using-rocprofv3.html#kernel-trace) | seen | `Start_Timestamp`: `1550151853029637` | M | docs: ns | end `End_Timestamp`: `1550151853042437` | `Correlation_Id`: `1` |
| [rocprofv3 Kokkos markers](https://rocm.docs.amd.com/projects/rocprofiler-sdk/en/latest/how-to/using-rocprofv3.html#kokkos-trace) | seen | `Start_Timestamp`: `56728499773965` | M | docs: ns | end `End_Timestamp`: `56728499773965` | none |
| [legacy rocprof kernel](https://rocm.docs.amd.com/projects/rocprofiler/en/latest/how-to/using-rocprof.html#output-file) | seen | `BeginNs`: `87851334047658` | M | name: ns | end `EndNs`: `87851334141098` | `DispatchNs`: `87851328156768`; `CompleteNs`: `87851334732528` |
| [VTune imported intervals](https://www.intel.com/content/www/us/en/docs/vtune-profiler/user-guide/2024-2/examples-of-csv-format-and-imported-data.html) | seen | `start_tsc.TSC`: `419280823342846` | X | name suffix: CPU TSC ticks | end `end_tsc`: `419280876920231` | `pid`, `tid` |
| [VTune imported UTC](https://www.intel.com/content/www/us/en/docs/vtune-profiler/user-guide/2024-2/examples-of-csv-format-and-imported-data.html) | seen | `start_tsc.UTC`: `2013-08-28 01:02:03.0004` | T | values: datetime | end `end_tsc`: `2013-08-28 01:02:03.0005` | `pid`: `1234`; `tid`: `1235` |
| [VTune timeline bins](https://www.intel.com/content/www/us/en/docs/vtune-profiler/user-guide/2024-2/timeline-report.html) | seen | `Bin Start Time`: `0.000` | O | docs: seconds default | end `Bin End Time`: `7.440` | `CPU Time:Self`: `621.445s` (aggregate) |
| [Intel unitrace JSON](https://github.com/intel/pti-gpu/blob/master/tools/unitrace/README.md#output-format) | described | `ts`: none seen | U | docs: epoch µs, floating point | length `dur`: none seen | none |

## Numbers with a unit in the name

`timestamp_ps`, `duration_ps`, `offset_ps` (TensorFlow/XLA): offsets/lengths in picoseconds; `timestamp_ns` in XPlane: Unix nanoseconds. `BeginNs`, `EndNs`, `DispatchNs`, `CompleteNs`: legacy rocprof clock values, not run offsets; `baseTimeNanoseconds`: Unix nanoseconds (PyTorch). `Start_Timestamp`/`End_Timestamp` contain no unit; `start_tsc.UTC` has a clock suffix, not a unit. `start_tsc.TSC` is ticks, not time; `start_tsc.QPC` is a performance counter (`2` seen), not assumed seconds.

## Lengths of spans and runs

PyTorch NVIDIA: 0.033–578888.534 µs, whole complete-event envelope 590344.203 µs; AMD: 0.251–9761.878 µs, envelope 9761.878 µs. AMD GPU kernel `6.880` µs. rocprofv3 HIP example: 23430 ns; kernel: 12800 ns. Legacy rocprof kernel: 93440 ns; dispatch-to-completion 6575760 ns. VTune bin: 7.440 s; full 5-bin example: 37.198 s. VTune imported UTC interval: 0.0001 s. XProf fixture: 0.01 µs; full run not supplied. Other full runs: none seen.

## Unfinished or missing

CUPTI: both `start` and `end` equal `0` means unavailable; `CUPTI_TIMESTAMP_UNKNOWN` is a distinct invalid/unknown sentinel. Kineto: trace-span `endTime=0` emits `dur=0`; negative relative timestamps clamp to zero. ROCm Kokkos markers genuinely have equal starts/ends. VTune empty `pid`/`tid` means frame, not missing time. No other sentinel seen.

## What the rules get wrong

- **1, 2, 4, 5:** PyTorch NVIDIA `ts=1712195495505582.988` is Unix µs and `ts=4203669603771.648` in AMD is relative to `baseTimeNanoseconds=1735632360000000000`, not the run. The latter's first event is billions of µs after that baseline. The proposed flags do not fix mixed origins automatically. AMD is relative to a global quarter boundary, chosen for cross-rank synchronization, not the process start; `ts` is not `offset_ms`.
- **1, 4:** `Start_Timestamp=1550151853029637`/`End_Timestamp=1550151853042437` and `start`/`end` in Nsight have no unit in their names; the former is M, the latter O. Rule 1 rejects them without flags.
- **2:** `timestamp_ps=100000` (XProf) is relative to tracing start despite `timestamp`; the unit is in the name, but rule 2 would call it Unix. `offset_ps` is explicitly relative in XPlane.
- **3:** XPlane puts `timestamp_ns` (Unix) and `offset_ps` (relative) in different, linked rows (XLine/XEvent); flattening loses the relationship.
- **5:** ROCm `Start_Timestamp=1055015439953054` gives a meaningless axis near 1 quadrillion ns; VTune `start_tsc.TSC=419280823342846` is CPU ticks, not seconds.
- **6:** CUPTI `start=0,end=0` means timestamp collection failed, not an ongoing span; ROCm equal marker ends really mean zero-duration events.

## Surprises

- PyTorch `displayTimeUnit` says `ns` in the NVIDIA fixture yet its values are epoch µs with nanosecond precision; AMD says `ms` but its `ts`/`dur` are also µs. The [Kineto exporter](https://github.com/pytorch/kineto/blob/main/libkineto/src/output_json.cpp) and [baseline](https://github.com/pytorch/kineto/blob/main/libkineto/src/output_json.h) explain global quarter rounding and `us.fractional` serialization.
- Intel unitrace explicitly says Chrome JSON epoch µs cannot preserve ns resolution and back-to-back events may look overlapping. ROCm [legacy tracer](https://github.com/ROCm/roctracer/blob/amd-master/inc/roctracer.h) calls its timestamp a system-clock timestamp.
