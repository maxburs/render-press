# JavaScript build and bundling tools

## Sources

| Source | Mark | Start column and value | Code | Unit location/unit | End: kind, column, value | Other time columns |
|---|---|---|---|---|---|---|
| [webpack stats fixture](https://github.com/webpack/webpack-bundle-analyzer/blob/main/test/stats/webpack-5-bundle-with-single-entry/stats.json) | seen | none (start not exported) | X | docs: ms | length `time:152` (end `builtAt:1604594809350`) | `builtAt` (Unix ms) |
| [webpack module profile](https://webpack.js.org/api/stats/#module-objects) | described | none | X | docs: ms | length `profile.building:73`, `profile.factory:11`, `profile.dependencies:242` | `profile.total`, `resolving`, `restoring`, `integration`, `storing`, `additionalResolving`, `additionalIntegration` ([schema](https://github.com/webpack/webpack/blob/main/lib/stats/DefaultStatsFactoryPlugin.js)) |
| [Vite build issue](https://github.com/vitejs/vite/issues/11752) | seen | none | X | values: `ms` | length text `Vite server built in 1133ms` | `11:58:41` (time of day); `Nitro built in 328 ms` |
| [Vite transform docs](https://vite.dev/guide/performance) | seen | none | X | values: `ms` | length text `28.72ms /@vite/client` | `+1ms`; `62.95ms` and `102.54ms` for other paths |
| [esbuild CLI issue](https://github.com/evanw/esbuild/issues/1619) | seen | none | X | values: `ms` | length `⚡ Done in 14ms` | [another build](https://github.com/evanw/esbuild/issues/3422): `1071ms` |
| [esbuild metafile](https://esbuild.github.io/api/#metafile) | described | none | X | none; `bytes` are not time | none | `bytes`, `bytesInOutput` only |
| [Rollup timing](https://github.com/rollup/rollup/blob/master/src/utils/timers.ts) | described | no exported start; internal `startTime` = none seen | X | values/CLI `ms` | length `getTimings()[label][0]` = none seen; keys `# BUILD`, `# GENERATE` ([test](https://github.com/rollup/rollup/blob/master/test/function/samples/adds-timings-to-bundle/_config.js)) | array `[time,memory,totalMemory]` |
| [Rspack Rust logger](https://github.com/web-infra-dev/rspack/blob/main/crates/rspack_tracing/src/stdout.rs) | described | `timestamp`: none seen; emitted at **close** | T | values: RFC3339, µs | length `fields["time.busy"]`: none seen; `fields["time.idle"]`: none seen | `fields.message:"close"`, `span.name`; logger [schema](https://rspack.rs/contribute/development/tracing.md) |
| [Rspack stats](https://github.com/web-infra-dev/rspack/blob/main/packages/rspack/src/stats/DefaultStatsFactoryPlugin.ts) | described | none | X | docs: ms | `time = endTime - startTime`, none seen; `builtAt = endTime` | `builtAt` |
| [Next.js real trace](https://gist.github.com/iUsemws/d60713bdf1b53c3465b33a63c9960b87) | seen | `timestamp:283700793547` | M | docs: µs | length `duration:108` | `startTime:1738944150905` (Unix ms); `name:"hot-reloader"` |
| [TypeScript real trace](https://github.com/microsoft/TypeScript/issues/58863) ([JSON](https://github.com/user-attachments/files/15842388/trace.json)) | seen | `ts:88517.29202270508` | O | docs: µs | pair `ph:"E"`, `ts:90184.08298492432`; also `ph:"X"`, `dur:8954.9999833107` | `cat:"parse"`, `name:"createSourceFile"`, `pid:1`, `tid:1` |
| [npm issue log](https://github.com/npm/cli/issues/6821) | seen | none | X | values: `ms` | length `npm timing action: extract Completed in 712ms` | no timestamp in quoted output |
| [npm timing file](https://github.com/npm/cli/blob/latest/lib/utils/timers.js) | described | none for finished timers; `unfinishedTimers[name][0]`: none seen | O | docs: ms | length `timers[name]`: none seen; unfinished pair `[relative start, global end]` | `metadata`, `unfinishedTimers` |
| [pnpm summary docs](https://pnpm.io/cli/run#--report-summary) | seen | none | X | [code](https://github.com/pnpm/pnpm/blob/v10.12.1/exec/plugin-commands-script-runners/src/exec.ts): ms | length `duration:1861.143042` | `status:"passed"`; second `duration:1865.914958` |

## Numbers with a unit in the name

None of these sources exposed a **start/end** name with a numeric unit (`start_ms`, `start_time_ms`, etc.). Rspack's `fields["time.busy"]`/`fields["time.idle"]` are lengths without named units; Rust formats strings such as `1.23ms`. npm's `unfinishedTimers` relative pair is unnamed and has no suffix. Next `startTime` is Unix **ms** without a suffix; TypeScript `ts` and `dur` are process-relative **µs** without suffix; Next `timestamp` is arbitrary **µs**, not Unix. Webpack `builtAt` is Unix **ms** without a suffix.

## Lengths of spans and runs

Next: 2,859 spans; min `0` µs (`get-options`), max `32,072,175` µs (`handle-request`), trace extent `1,082,924,187` µs (18m 2.924s); `start-dev-server` `2,266,580` µs. TypeScript: min `7.91698694229126` µs, max `177,311.87504529953` µs (`createProgram`); extent `270,288.0000472069` µs (~270ms). Webpack: `152ms` and `116ms` in [another real fixture](https://github.com/webpack/webpack-bundle-analyzer/blob/main/test/stats/webpack-5-bundle-with-concatenated-entry-module/stats.json). Vite: `1133ms`; esbuild: `14ms`/`1071ms`; npm: `712ms`; pnpm: `1861.143042ms`/`1865.914958ms`. Others: none seen.

## Unfinished or missing

Next test [expects](https://github.com/vercel/next.js/blob/canary/packages/next/src/trace/trace.test.ts) `duration:0` and `5`; real `0` is a completed `get-options`, not an unfinished sentinel. Next emits on completion; failed spans set `tags.failed:true`. npm's unfinished timers explicitly become `[relative start, global end]`, not `null`. pnpm statuses include `queued`, `running`, `skipped`; failed entries carry `duration`. TypeScript emits B/E separately for spans that may never terminate; [analyzer](https://github.com/microsoft/typescript-analyze-trace/blob/main/src/parse-trace-file.ts) reports `unclosedStack` and `unmatchedEndEvents`. Rspack Rust logger emits only close; no unfinished sentinel documented.

## What the rules get wrong

- **1/2/4:** Next `timestamp:283700793547` is arbitrary monotonic µs; `startTime:1738944150905` is Unix ms, despite `startTime` having no `unix`/unit and `timestamp` no suffix. With `--start timestamp --duration duration --unit us` it plots the arbitrary clock; `startTime` plus `duration` would need separate units (rule 3's same-kind start/end is not the issue).
- **1/4/5:** TypeScript `ts:88517.29202270508` (and `ts` in X events) is process-relative, not Unix; initial metadata `ts:86933.58302116394` is ~87ms, not near zero. B/E pairing is required; dropping E leaves `createSourceFile` open, and ordinary `ts`/`dur` auto-picking fails.
- **2/4:** Webpack `builtAt:1604594809350` is Unix ms, but lacks `unix`, `epoch`, `timestamp` or a unit. `time:152` is a length, not a start; treating it as a start beside `builtAt` is wrong.
- **4:** Rspack `timestamp` is a datetime at **close** for Rust spans; `fields["time.busy"]` is busy time, not wall length, so treating `timestamp` as start misplaces it. `fields["time.idle"]` is separate.

## Surprises

- TypeScript [sampling](https://github.com/microsoft/TypeScript/blob/v5.8.3/src/compiler/tracing.ts) emits X only when an interval crosses a 10ms sampling point; B/E is used for special cases. Its [timestamp](https://github.com/microsoft/TypeScript/blob/v5.8.3/src/compiler/performanceCore.ts) falls back to `Date.now` if no native performance API exists: then `ts` is Unix **ms**, multiplied by 1,000 for the trace.
- Next `timestamp` is `process.hrtime.bigint()` / 1,000; `startTime` is `Date.now()`; `duration` is integer µs. It [explicitly documents](https://github.com/vercel/next.js/blob/canary/packages/next/src/trace/trace.ts) arbitrary origin. Rspack’s JavaScript bridge, unlike its Rust close logs, emits a start-wall timestamp for paired JS events.
