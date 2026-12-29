# Batch schedulers and published cluster traces

## Sources

| Source | Mark | Start column and value | Code | Unit | End: kind, column and value | Other time columns in row |
|---|---|---|---|---|---|---|
| [Slurm `sacct`](https://slurm.schedmd.com/sacct.html#SECTION_EXAMPLES) | seen | `Start`=`2014-07-03T11:33:16` | T | values, datetime | end `End`=`2014-07-03T11:59:01`; length `Elapsed`=`00:01:30` (separate example) | — |
| [PBS/LPC archive](https://www.cs.huji.ac.il/labs/parallel/workload/l_lpc/LPC-EGEE-2004-0old.pbs.gz), [converter](https://www.cs.huji.ac.il/labs/parallel/workload/l_lpc/pbs2swf/index.html) | seen | `start`=`1091615534` | U | docs, Unix seconds | end `end`=`1091615535`; length `resources_used.walltime`=`00:00:01` | `ctime`=`1091615532`, `qtime`=`1091615532`, `etime`=`1091615532` |
| [PBS `qstat -f`](https://cetus.hpc.uts.edu.au/faq/pbs/) | seen | `ctime`=`Mon Oct 10 21:52:20 2022` (creation) | T | values, datetime | length `resources_used.walltime`=`41:20:27`; start/end not shown | `qtime`=`Mon Oct 10 21:52:20 2022`, `mtime`=`Wed Oct 12 15:12:47 2022` |
| [LSF `bjobs -o`](https://www.ibm.com/docs/en/spectrum-lsf/10.1.0?topic=options-o) | described | `start_time`=none seen | T | docs, “time stamp” | end `finish_time`=none seen; length `run_time`=none seen (seconds) | `submit_time`, `estimated_start_time`, `specified_start_time` |
| [LSF allocation plan](https://www.ibm.com/docs/en/spectrum-lsf/10.1.0?topic=reservations-plan-based-allocations) | seen | `START_TIME`=`1522351070` | U | docs/paired values, Unix seconds | end `FINISH_TIME`=`1522351670` | `START_TIME_H`=`Mar 29 15:17:50 2018`, `FINISH_TIME_H`=`Mar 29 15:27:50 2018` |
| [SWF/NASA archive](https://www.cs.huji.ac.il/labs/parallel/workload/l_nasa_ipsc/NASA-iPSC-1993-3.swf.gz), [format](https://www.cs.huji.ac.il/labs/parallel/workload/swf.html) | seen | `Submit Time`=`0` (actually start here) | O | docs, seconds | length `Run Time`=`1451`; `Wait Time`=`-1` | `UnixStartTime`=`749458803` (header) |
| [Google 2009/v1](https://raw.githubusercontent.com/google/cluster-data/master/TraceVersion1.md), [data](https://commondatastorage.googleapis.com/clusterdata-misc/google-cluster-data-1.csv.gz) | seen | `Time`=`90000` | O | docs, seconds | next/length: each row covers 5 minutes; no end column | — |
| [Google 2011 events](https://storage.googleapis.com/clusterdata-2011-2/schema.csv), [data](https://storage.googleapis.com/clusterdata-2011-2/task_events/part-00000-of-00500.csv.gz), [docs](https://raw.githubusercontent.com/google/cluster-data/master/ClusterData2011_2.md) | seen | `time`=`0` | O | docs/values, microseconds | pair `event type`=`0`; next counterpart none seen | `missing info`=`2` |
| [Google 2011 usage](https://storage.googleapis.com/clusterdata-2011-2/schema.csv), [data](https://storage.googleapis.com/clusterdata-2011-2/task_usage/part-00000-of-00500.csv.gz) | seen | `start time`=`600000000` | O | docs/values, microseconds | end `end time`=`900000000` | — |
| [Google 2019/v3 proto](https://raw.githubusercontent.com/google/cluster-data/master/clusterdata_trace_format_v3.proto) | described | `start_time`=none seen | O | docs, microseconds | end `end_time`=none seen | event table has `time`, `type`=`SCHEDULE`/`FINISH` (enum, not rows) |
| [Alibaba 2017](https://raw.githubusercontent.com/alibaba/clusterdata/master/cluster-trace-v2017/trace_201708.md), [schema](https://raw.githubusercontent.com/alibaba/clusterdata/master/cluster-trace-v2017/schema.csv) | described | `start_timestamp`=`0` (documented sentinel) | O | docs, seconds | end `end_timestamp`=`0` (sentinel) | `status` (not a time) |
| [Alibaba 2018](https://raw.githubusercontent.com/alibaba/clusterdata/master/cluster-trace-v2018/trace_2018.md), [schema](https://raw.githubusercontent.com/alibaba/clusterdata/master/cluster-trace-v2018/schema.txt) | described | `start_time`=none seen; origin `0` | O | docs, seconds | end `end_time`=none seen | `time_stamp` (other tables) |
| [Alibaba GPU 2020](https://raw.githubusercontent.com/alibaba/clusterdata/master/cluster-trace-gpu-v2020/README.md), [data](https://aliopentrace.oss-cn-beijing.aliyuncs.com/v2020GPUTraces/pai_job_table.tar.gz) | seen | `start_time`=`1104396.0` | M | docs, seconds | end `end_time`=`1140852.0` | — |
| [Alibaba GPU 2023](https://raw.githubusercontent.com/alibaba/clusterdata/master/cluster-trace-gpu-v2023/csv/openb_pod_list_default.csv), [docs](https://raw.githubusercontent.com/alibaba/clusterdata/master/cluster-trace-gpu-v2023/README.md) | seen | `creation_time`=`9437497` | O | docs, seconds | end `deletion_time`=`10769854` | `scheduled_time`=`9437497` |
| [Azure VMs 2019](https://raw.githubusercontent.com/Azure/AzurePublicDataset/master/AzurePublicDatasetV2.md), [notebook output](https://raw.githubusercontent.com/Azure/AzurePublicDataset/master/analysis/Azure%202019%20Public%20Dataset%20V2%20-%20Trace%20Analysis.ipynb) | seen | `vmcreated`=`558300` | O | docs, seconds | end `vmdeleted`=`1673700`; `lifetime`=`309.833333` hours | — |
| [Azure packing 2020](https://raw.githubusercontent.com/Azure/AzurePublicDataset/master/AzureTracesForPacking2020.md) | described | `starttime`=`2.5` (docs example) | O | docs, fractional days | end `endtime`=`NULL` (documented) | — |

## Numbers with a unit in the name

None found: these starts/ends have no explicit unit suffix. `start_timestamp`/`end_timestamp` are seconds from trace origin, not Unix. PBS `start`/`end` and LSF `START_TIME`/`FINISH_TIME` are Unix seconds despite names not saying Unix; LSF `_H` fields are paired human-readable datetimes. Alibaba 2020 subtracts a constant, preserving time-of-day and weekday, not the real date.

## Lengths of spans and runs

SWF/NASA: minimum `0`, maximum `62643` seconds; 42,264 jobs; published October–December 1993. PBS/LPC old partition: walltime `0–259305` seconds; published ten months. Google v1: observed `90000–112500` seconds (6h15), published 7h. Google 2011 usage shard: `1–300` seconds; published 29 days. Google v3: typically 300 seconds; published month. Alibaba 2017: 12h usage, 24h collection; 2018: 8 days; 2020: July–August, spans `0–639766` seconds, starts `494319–6451081`. Alibaba 2023: `0–12537496` seconds; final `deletion_time` `12902960`. Azure V2: 30 days; example lifetimes `0.166667–719.833333` hours. Azure packing: 14-day collection; ends capped at 90 days.

## Unfinished or missing

Slurm `End`=`Unknown` for `RUNNING`; `-T` supplies window end `2014-07-03T12:00:00`. PBS E records contain `end`; Q/S need not. SWF `-1` means irrelevant/unknown; canceled jobs may have `0` or `-1` runtime. Alibaba 2017: ready/waiting timestamps `0`; running/failed end `0`; negatives denote pre-trace events. Alibaba 2020: empty `end_time` for Running/Failed/Waiting. Alibaba 2023: `scheduled_time` empty for 897 records (e.g. `Pending`, `creation_time`=`10001278`, `deletion_time`=`10001403`). Azure packing: `NULL` means alive beyond cap. Google 2011 `missing info` can be nonempty; v3 defines `missing_type`.

## What the rules get wrong

- **1/4:** Google `start time`=`600000000`, `end time`=`900000000`; Alibaba `start_time`=`1104396.0`, `end_time`=`1140852.0`; Azure `vmcreated`=`558300`, `vmdeleted`=`1673700`: no unit in names, so flags are needed; Azure names do not match start/end tokens.
- **2:** PBS `start`=`1091615534`, `end`=`1091615535`; LSF `START_TIME`=`1522351070`, `FINISH_TIME`=`1522351670`: Unix despite no `unix`/`epoch`; rule 1 would require flags and rule 2 would not infer Unix from these names.
- **4/5:** Google v1 `Time`=`90000` is an interval start, not named `start`; Google v3 events `time` plus `type` require pairing. Alibaba 2023 `creation_time`=`9437497`/`scheduled_time`=`9437497` are creation versus scheduling, not interchangeable; `creation_time` is not `created`. Alibaba 2020 `start_time`=`494319` makes the axis start at 494319, not zero.
- **6:** Slurm literal `Unknown` and Azure `NULL` cannot be treated as ordinary empty ends. Alibaba 2017 `end_timestamp`=`0` is not a real end; if rendered, running instances terminate at origin.

## Surprises

- PBS walltime excludes suspension; `end-start` can be larger. NASA SWF `Submit Time` is actually execution start because submission was unavailable.
- Google 2011 events include `time`=`0` while the published trace starts at `600` seconds; v3 `time=0` is explicitly an initial-value sentinel for machine attributes.
- LSF’s bjobs `finish_time` is an estimate for running jobs and a dash for no estimate; it is not always actual completion.
