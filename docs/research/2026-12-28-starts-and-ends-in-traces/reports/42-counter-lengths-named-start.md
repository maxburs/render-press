# Counterexamples: lengths named like starts and ends

## Sources

| Source | Mark | Start column and one value as written | Start code | Unit location and unit | How it ends (column and value) | Other time columns in same row |
|---|---|---|---|---|---|---|
| [Roundup cold-start climb](https://github.com/saadshahd/roundup/issues/10185#issuecomment-7752716877) | seen | `cold_start_ms`: `166` (before) | X | name: ms; length | length itself; `14.6` after, not an end | none seen |
| [Catalog benchmark](https://github.com/Tonmai-sai/cocom-ghnav-mirror/issues/46) | seen | `COLD_START_MS`: `291` | X | name: ms; length | length itself; `316` staging | none seen |
| [AWS Lambda benchmark CSV](https://github.com/Rishav-10/cold_start_benchmark/blob/main/results/results.csv) | seen | `timestamp_utc`: `2026-11-28T23:27:37+00:00` | T | values: ISO datetime | `init_duration_ms`: `105.24`; `duration_ms`: `2.35` (both lengths) | `cold_start`: `True` (boolean); `client_latency_ms`: `317.89`; `billed_duration_ms`: `108.0` |
| [Cloudflare Workers benchmark JSON](https://gist.github.com/jahands/f7b2b5ed68846f755f93e0e9814b0d27/raw/3a60948bb033c7b5df0594cec781043bdf88b051/results.json) | seen | `startup_time_ms`: `9` (W036 median) | X | name: ms; upload-time length | length itself; `min`: `8` | `samples`: `7`; strategy/Worker keys |
| [Curvine worker start](https://github.com/CurvineIO/curvine/pull/3001) | described | `startup_time_ms`: `0` (legacy/default; nonzero value: none seen) | U | name: ms; Unix epoch, wall clock | no end seen; `last_update` is heartbeat | `last_update` (master clock); `start_ms` internal stamp |
| [Talent Scout voice fixture](https://github.com/aangwijaya/talent-scout-client/blob/main/src/lib/voice/answer.test.ts) | seen | `start_latency_ms`: `900` (test fixture) | X | name: ms; difference between moments | length itself; `duration_ms`: `29100` | `speaking_ms`: `17500`; `rerecord_count`: `2` |
| [Nexus dispatch issue](https://github.com/Ansygroup/nexus/issues/235) | seen | `end_to_end_ms`: `1094` | X | name: ms; length | length itself; `dispatch_ms`: `1094` | `program_ms`: `5`; `tool_ms`: `2`; `overhead_ms`: `1089` |
| [Forwarding probe issue](https://github.com/iluobei/miaomiaowuX/issues/10) | seen | `end_to_end_ms`: `232` | X | name: ms; length | length itself; `to_next_ms`: `118 + 114` (displayed separately) | `rtt_ms`: `117–120`; `e2e_ms` (trend) |
| [Loomarr maintenance issue](https://github.com/loomarr/loomarr/issues/4428) | seen | `backend_ms`: `60777` | X | name: ms; step length | length itself; claim `0 ms` | separate `media source`/`claim`/`reconcile`: `0 ms` |
| [RapidTransSrv response](https://github.com/RapidAI/RapidTransSrv/issues/1) | seen | `backend_ms`: `6546` | X | name: ms; backend duration | length itself; `elapsed_ms`: `6548` | `time`: `2026-07-08T11:35:39.9986647+08:00` in separate log |
| [PM2 restart config](https://github.com/Unitech/pm2/issues/5349) / [schema](https://github.com/Unitech/pm2/blob/master/lib/API/schema.json) | seen | `restart_delay`: `3000` | X | docs/schema: ms; interval | delay itself; `60000` in second app | `exp_backoff_restart_delay`: `3000` |
| [BOM radar config](https://github.com/AshtonAU/bom-radar-card/issues/30) / [docs](https://github.com/AshtonAU/bom-radar-card/blob/main/README.md) | seen | `restart_delay`: `1500` | X | docs: ms; final-frame pause | delay itself; none seen | `frame_delay`: `500`; `frame_count`: `9` |
| [Godot dialogue probe](https://github.com/slice-soft/ss-gameforge-godot/issues/75) | seen | `time_to_start`: `0` | X | docs/issue: seconds; delay | delay itself; `5 s` observed when zero | `hold_after_line`: `0`; `text_speed` (unit documented incorrectly) |
| [CliAgent log design](https://github.com/abd-works/abd-context-driven-delivery/issues/42#issuecomment-5466031550) | described | `since_last_s`: `2.1` (illustrative line) | X | name: seconds; gap to prior record | gap itself; `duration_s`: `498.2` | `ts_ms`: `…` (epoch ms, placeholder); `kind`: `job_finished` |

## Numbers with a unit in the name

`cold_start_ms`, `COLD_START_MS`: lengths; `startup_time_ms`: length in Cloudflare but Unix time in Curvine; `start_latency_ms`, `end_to_end_ms`, `backend_ms` (not the word `end`), `since_last_s`: lengths. Also `init_duration_ms`, `client_latency_ms`, `billed_duration_ms`, `duration_ms`, `speaking_ms`, `dispatch_ms`, `program_ms`, `tool_ms`, `overhead_ms`, `to_next_ms`, `rtt_ms`, `e2e_ms`, `elapsed_ms`, `duration_s`, `frame_delay`, `restart_delay`, `time_to_start` are lengths. `ts_ms` in CliAgent is an epoch timestamp. No arbitrary-origin field observed. These two `startup_time_ms` meanings are confirmed; prevalence cannot be inferred.

## Lengths of spans and runs

Roundup: `14.6–215 ms`; catalog: `291–316 ms`; AWS init: `62.3–400.68 ms` (400 rows); CSV run: `23:27:37–23:58:48 UTC` (31m11s). Deno [CSV](https://github.com/denoland/serverless-coldstart-benchmarks/blob/main/raw_results/express/deno-docker-x86_64.csv): `288.43–423.53 ms` (20 rows). Cloudflare: W036 median `9 ms`, min `8 ms`; 103 Workers’ median-of-medians `13 ms`. Nexus: `1094 ms`, program `5 ms`; forwarding: `6–304 ms` (some double-counted); Loomarr: `45.6–60.8 s`; Rapid: `6546 ms`; PM2: `3000/60000 ms`; radar: `1500 ms` (minimum `500 ms`); Godot default: `5 s`. CliAgent example: `2.1 s` gap, `498.2 s` job; real extrema none seen.

## Unfinished or missing

AWS warm: `cold_start=False`, empty `init_duration_ms`, `duration_ms=1.39`. Curvine: `0` or missing renders `N/A`. Godot `time_to_start=0` accidentally waits `5 s`. CliAgent’s illustrative `ts_ms:…` is an ellipsis, not a sentinel. [Temporian](https://temporian.readthedocs.io/en/stable/reference/temporian/operators/since_last/) returns `nan` for `since_last` without a previous timestamp (no unit in name); `0` for duplicate timestamps.

## What the rules get wrong

- **1:** `restart_delay=3000` and `time_to_start=0` have no unit in the name; PM2/radar and Godot docs say ms/seconds. The rule requires a flag.
- **2/5:** Curvine `startup_time_ms` is Unix; Cloudflare’s same spelling is a duration (W036 `9`), not an offset. Rule 2 treats both as offsets: Curvine would show meaningless large labels; Cloudflare would plot cost as a moment.
- **4:** `cold_start_ms=166` and `start_latency_ms=900` are lengths, not starts; with no datetime/end, either could be picked as a start. `since_last_s=2.1` could be picked if `ts_ms` is removed; with it, rule 4 can ignore the gap. `end_to_end_ms=1094` matches end, not start; `backend_ms=6546` does not match `end` as a whole word.

## Surprises

- GitHub public-issue counts: `cold_start_ms` 116, `startup_time_ms` 72, `start_latency_ms` 3, `end_to_end_ms` 34, `since_last_s` 3, `backend_ms` 19, `restart_delay` 414, `time_to_start` 18. Not prevalence: `start_latency_ms` hits were all Talent Scout; `since_last_s` mostly CliAgent; `restart_delay` includes unrelated projects.
- `cold_start` in AWS is boolean; `timestamp_utc` is a real moment. `COLD_START_MS` is an uppercase variant. X above denotes a length, not a span start.
