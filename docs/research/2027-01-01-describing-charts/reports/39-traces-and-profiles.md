# 1. Sources

All rows **seen**: opened documentation, source, or output. No blind-reader study found.

| Name | Link | Kind | Charts covered | Status |
|---|---|---|---|---|
| Chrome Performance | [Chrome](https://developer.chrome.com/docs/devtools/performance/reference) | tool; example | Flame, timeline, line (CPU/NET) | seen |
| Chrome assistive navigation | [Chrome](https://developer.chrome.com/docs/devtools/accessibility/navigation) | tool | Performance panel | seen |
| Firefox UI panels | [Firefox](https://profiler.firefox.com/docs/guide-ui-tour-panels.md) | tool | Flame graph, stack chart, timeline | seen |
| Firefox call trees | [Firefox](https://profiler.firefox.com/docs/guide-stack-samples-and-call-trees.md) | tool; example | Sampled flame/call tree | seen |
| Jaeger UI configuration | [Jaeger](https://www.jaegertracing.io/docs/2.23/deployment/frontend-ui/#critical-path) | tool | Trace timeline | seen |
| Jaeger critical path | [GitHub raw](https://raw.githubusercontent.com/jaegertracing/jaeger-ui/main/packages/jaeger-ui/src/components/TracePage/CriticalPath/index.ts) | tool source | Trace timeline | seen |
| Honeycomb Explore Traces | [Honeycomb](https://docs.honeycomb.io/investigate/analyze/explore-traces.md) | tool; example | Flame/waterfall | seen |
| Honeycomb large/missing traces | [Honeycomb](https://docs.honeycomb.io/troubleshoot/common-issues/data-in-honeycomb.md) | tool; examples | Waterfall | seen |
| Datadog Trace View | [Datadog](https://docs.datadoghq.com/tracing/trace_explorer/trace_view.md) | tool | Flame, waterfall, span list, map | seen |
| pprof report formats/UI | [GitHub](https://github.com/google/pprof/blob/main/doc/README.md) | tool; output | Sampled flame, call graph, table | seen |
| Go profiling | [Go blog](https://go.dev/blog/pprof) | tool; output | Sampled profile, table | seen |
| Linux perf-report | [man7](https://man7.org/linux/man-pages/man1/perf-report.1.html) | tool; output | Sampled profile, call graph | seen |
| Cargo build timings | [Rust](https://doc.rust-lang.org/cargo/reference/timings.html) | tool | Timeline, concurrency line | seen |
| Bazel JSON trace profile | [Bazel](https://bazel.build/advanced/performance/json-trace-profile) | tool; JSON | Timeline, critical path | seen |
| Perfetto SQL | [Perfetto](https://perfetto.dev/docs/analysis/perfetto-sql-getting-started) | tool; SQL/output | Timeline/slices, sampled profile | seen |

# 2. What descriptions say

- **Traces/flame — seen:** Datadog starts with root service/resource, trace ID, end-to-end duration and start; then flame, span list, waterfall or map. Waterfall: relative/absolute duration, service/resource, status, expandable descendants. Honeycomb: span count, root timestamp, total duration, then relationship/name/duration; error count is navigable. Example: `ticketBackend` calls `mysql` repeatedly; selecting a span shows its query.
- **Profiles — seen:** Chrome: Call tree (roots causing most work), Bottom-up (aggregate direct time), Event log (chronology), Heaviest stack (selected activity’s longest children). Example: `wait` first in Bottom-up; `Minor GC` next. Firefox: `B` has 5 ms running/2 ms self; `C` 3 ms running/0 ms self. Go `top10` sorts direct samples; `top5 -cum` sorts cumulative. These are sampled flame **graphs**, not timestamped flame **charts**.
- **Builds — seen:** Cargo: units, maximum concurrency, build time/compiler version; unit timeline and total/codegen table. Bazel: separate `Critical Path` row; example action `Compiling foo/bar.c`. Perfetto: timestamp, duration, name; example SQL `ts, dur, name`.

# 3. Long series and many items

**Seen:** Chrome’s Event log filters under 1 or 15 ms; default All. Honeycomb: summary 6 levels; waterfall 32,000 spans closest to root, breadth-first, with labeled omitted groups loadable. Datadog: >100 MB preview retains service-entry, error, long-running and linked spans; omitted groups expand. pprof `topN`/`-nodecount` reduce; `-peek` prints all predecessors/successors untrimmed. `perf report`: call-graph threshold 0.5%, unlimited entries per histogram entry; stack depth 127. These are UI/data limits, not reader-tested text limits.

# 4. Length and layout

**Seen:** Chrome/Honeycomb offer short overview plus selectable detail; Datadog offers tabs, focus and expansion; pprof offers text, graph and source views. Honeycomb supports keyboard expansion by depth/name and shows dependency counts. No source prescribes spoken length or single-line-per-root format.

# 5. Numbers, dates and lengths of time

**Seen:** Chrome: `1573.0 ms` relative to recording start; `488.53ms`. pprof: `840ms`, `6.17s`; `unit=sec` forces seconds. Datadog: absolute milliseconds/relative percentages. Honeycomb: `head.startQuery` 2.533 ms; three `FetchPartial` children over 2.5 seconds. Perfetto: nanoseconds internally; UI defaults to trace-relative time; `to_timecode()` formats `HH:MM:SS mmm uuu nnn`. No speech-pronunciation tests found.

# 6. Evidence from readers

**Seen:** Chrome says Performance may move focus into content on activation; the panel name is announced afterward, making it easy to miss. Accessibility is called work-in-progress. No reader counts, comparison or outcome metrics; examples above are tool behavior, not reader evidence.

# 7. Against the draft

- **P1/P4:** moderate support for duration, span count and long spans; no support for shortest spans as primary facts.
- **P5/P6:** no evidence for 10/100 spoken items; UI limits differ. pprof offers untrimmed inspection; Honeycomb/Datadog expose omitted groups.
- **P7:** moderate support for one row per span/activity; no evidence for a single text line per top span.
- **P9:** strong support for longest descendants (Chrome) and errors (Honeycomb/Datadog); strong counterevidence to longest child as critical path. Jaeger recursively chooses the *last-finishing* child, then walks backward to children finishing just before it starts. Longest is not necessarily last. No fixed two-descendant-depth evidence.
- **P10:** supports explicit units/relative times, not exact abbreviations/precision. **P12:** weak counterevidence: pprof compares profiles; Chrome/perf distinguish self/total, perf CPU/wall-clock overhead. Not evidence blind readers want chart series compared.

# 8. Anything surprising

- **Seen:** Honeycomb: children can outlive parents (async) or start before them (clock skew); missing spans become placeholders. Firefox: sampling can make short sequential calls look like one long call.
- **Seen:** Jaeger filters non-blocking subtrees; supports multiple roots and can return partial results plus errors.
