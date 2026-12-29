# Games and graphics

## Sources

`X` below means an aggregate, a length, or an API-order ID rather than a timestamp; `none seen` means no observed numeric value.

| Source | Mark | Start column and value as written | Start code | Unit location and unit | How it ends (column/value) | Other time columns in the same row |
|---|---|---|---|---|---|---|
| [Tracy CPU CSV](https://github.com/wolfpld/tracy/blob/master/csvexport/src/csvexport.cpp) | described | `ns_since_start`: none seen | O | name: ns | length `exec_time_ns`: none seen | `thread`; `value` is optional |
| [Tracy GPU CSV](https://github.com/wolfpld/tracy/blob/master/csvexport/src/csvexport.cpp) | described | `Time from start of program`: none seen | O | docs/source: ns | length `GPU execution time`: none seen | none |
| [Tracy frame CSV](https://github.com/wolfpld/tracy/blob/master/csvexport/src/csvexport.cpp) | described | no start; `frame_set`: none seen | X | name: ns | aggregate `min_ns`, `max_ns`: none seen | `total_ns`, `mean_ns`, `frames`, `counts` |
| [Tracy Python frame boundaries](https://github.com/wolfpld/tracy/blob/master/manual/tracy.tex) | described | tuple `start_ns`: none seen | O | name: ns | end tuple `end_ns`: none seen | none |
| [PresentMon 1.x](https://github.com/GameTechDev/PresentMon/blob/v1.9.2/README.md#csv-columns) | described | `TimeInSeconds`: none seen | O | name: seconds | previous `msBetweenPresents`: none seen; `msUntilDisplayed`: none seen | `msInPresentAPI`, `msBetweenDisplayChange`, `Dropped` |
| [PresentMon 2.3 issue data](https://github.com/GameTechDev/PresentMon/issues/388) | seen | `TimeInSeconds`: `0.0`, `0.0195659` (normalized) | O | name: seconds | previous `MsBetweenPresents`: `19.4536`, `0.0` (ms) | `CPUStartQPCTime` (same as previous; value none seen) |
| [PresentMon QPC modes](https://github.com/GameTechDev/PresentMon/blob/main/README-ConsoleApplication.md#csv-columns) | described | `CPUStartQPC`, `CPUStartQPCTime`: none seen | M | docs: QPC ticks; converted QPC is ms | next `MsBetweenAppStart`: none seen; `MsCPUBusy`: none seen | default `CPUStartTime` (O, ms); `CPUStartDateTime` (T); `MsCPUWait` |
| [Unity raw samples](https://docs.unity.com/en-us/engine/6000.7/script-reference/unityeditor/profiling/rawframedataview/getsamplestarttimems) | described | `GetSampleStartTimeMs`/`GetSampleStartTimeNs`: none seen | M | name: ms/ns | length `GetSampleTimeMs`/`GetSampleTimeNs`: none seen | frame/thread indices; `frameStartTimeMs`/`frameStartTimeNs` |
| [Unity job timeline](https://docs.unity.com/en-us/engine/6000.7/manual/analysis/profiler/visualizing-data/cpu/cpu/timeline) | described | `Minimum Start Time`: none seen (length) | X | docs: ms | `Minimum Time`, `Maximum Time`: none seen (lengths) | `Minimum Wait Time` (length) |
| [Unreal timer statistics](https://dev.epicgames.com/documentation/en-us/unreal-engine/using-the-timers-and-counters-tabs-in-unreal-insights-for-unreal-engine) | described | no timestamp; `Name`: none seen | X | docs: ms | aggregate `Incl`, `Excl`: none seen | `Count`, `I.Min`, `I.Max`, `I.Avg`, `I.Med` |
| [RenderDoc events](https://renderdoc.org/docs/window/event_browser.html) / [counter CSV](https://renderdoc.org/docs/window/performance_counter_viewer.html) | described | `EID`: none seen (API order) | X | values: `Duration (ms/µs/ns)` header suffix | length `Duration`: none seen | `Name` |
| [OCAT PresentMon fork](https://github.com/GPUOpen-Tools/ocat/blob/master/PresentMon/README.md#comma-separated-value-csv-file-output) | described | `TimeInSeconds`: none seen | O | name: seconds | previous `MsBetweenPresents`: none seen; length `MsUntilDisplayed`: none seen | `MsInPresentAPI`, `MsBetweenDisplayChange`, `Dropped` |
| [CapFrameX import](https://github.com/CXWorld/CapFrameX/blob/master/source/CapFrameX.Data/RecordManager.cs) / [issue data](https://github.com/CXWorld/CapFrameX/issues/504) | seen | `TimeInSeconds`, `AppRenderStart`, `TimeInMs`: none seen | O | name: seconds/ms; import normalizes to first row | previous `MsBetweenPresents`: `~2550 ms` (issue prose) | `FrameTime`, `CPUStartQPCTimeInMs`, `CPUStartTimeInMs` |

## Numbers with a unit in the name

Tracy `ns_since_start`, `start_ns`, `end_ns`: offsets; `exec_time_ns`, `total_ns`, `min_ns`, `max_ns`, `mean_ns`: lengths (ns). PresentMon `TimeInSeconds`: seconds offset; `CPUStartQPCTimeInMs` (CapFrameX header): QPC-derived arbitrary origin; `CPUStartTimeInMs`: capture-relative. `TimeInMs`: CapFrameX normalizes to the first row. Unity `GetSampleStartTimeMs/Ns`: machine-boot monotonic origin; `frameStartTimeMs/Ns`: origin unspecified; `GetSampleTimeMs/Ns`: lengths. `MsBetweenPresents`/`msBetweenPresents`: ms lengths.

## Lengths of spans and runs

PresentMon #388: nonzero gaps `19.4536`–`21.3202` ms; generated-frame `0.0` ms; shown normalized start reaches `0.24468810000000002` s, not a full run. CapFrameX #504: `~10 s` capture logged `7.5 s`; `~2550 ms` gap. OCAT default capture: `60` seconds (`0` disables timer). Others: shortest/longest/whole run none seen. Tracy `min_ns`/`max_ns` and Unreal `I.Min`/`I.Max` are statistic columns, not observed extrema.

## Unfinished or missing

PresentMon: `DisplayedTime=NA` if not displayed; v1 `Dropped=1` gives `msUntilDisplayed=0`. Generated-frame `0.0` is not unfinished. CapFrameX: empty/unsupported embedded sensor cells become `NaN`; layer index `-1` means no known layer. Tracy zone end internally starts as `-1`; CSV subtracts raw end, potentially negative if unresolved; frame fallback uses trace end. Unity `invalidSampleIndex=-1` means no matching sample. Unreal/RenderDoc missing markers: none seen.

## What the rules get wrong

- **1:** `CPUStartTime`/`CPUStartQPCTime` are ms without a suffix; `Time from start of program`/`GPU execution time` are ns without one.
- **2:** Unity `GetSampleStartTimeMs/Ns` explicitly uses a machine-start clock; PresentMon `CPUStartQPCTime` is QPC-based. Both are arbitrary, not offsets; Unity labels could be huge.
- **4:** PresentMon `TimeInSeconds=0.0` has no start-word; `MsBetweenPresents=19.4536` no end-word: auto-picker misses them. Unity `Minimum Start Time` is scheduling-to-start delay; `Minimum Time` is a length. Unreal `Incl`/`Excl` and Tracy frame stats are aggregates.
- **5:** Unity’s boot clock and QPC do not begin at the recording’s first frame; rule 5 preserves meaningless labels.
- **6:** PresentMon `0.0`/`NA` and Unity `-1` are not empty ends: interpreting them as still-going misrepresents generated/dropped frames and invalid indices.

## Surprises

- PresentMon #388: generated frames duplicate `TimeInSeconds=0.0`, then `0.0195659`; `MsBetweenPresents=0.0`. PresentMon v1 `msUntilRenderStart` can be negative: GPU work precedes `Present()`.
- Tracy CPU start is relative to initialization; `-u` emits zones, default CSV is statistics. Continuous frames end at the next frame; discontinuous frames use explicit end or trace end.
- Unreal regions use paired `TRACE_BEGIN_REGION`/`TRACE_END_REGION`; timer statistics lack timestamps. RenderDoc `EID` starts at `1`, increments per API call, not time.
