# Workflow orchestrators

## Sources

| Source | Mark | Start column and one value as written | Code | Unit location/unit | End: kind, column, value | Other time columns |
|---|---|---|---|---|---|---|
| [Airflow task instances](https://github.com/apache/airflow/blob/main/airflow-core/tests/unit/api_fastapi/core_api/routes/public/test_task_instances.py#L456) | seen | `start_date` = `2020-01-02T00:00:00Z` | T | values: ISO datetime | end `end_date` = `2020-01-03T00:00:00Z`; length `duration` = `10000.0` | `logical_date`, `queued_when`, `scheduled_when` |
| [Dagster events](https://github.com/dagster-io/dagster/blob/master/python_modules/dagster/dagster_tests/storage_tests/test_event_log.py#L468) | seen | `timestamp` = `1738790993.7522137` | U | docs: Unix seconds | pair `STEP_WORKER_STARTING` → `STEP_UP_FOR_RETRY`, `1738791010.1940305` | `step_key`, `run_id` |
| [Dagster GraphQL stats](https://github.com/dagster-io/dagster/blob/master/python_modules/dagster-graphql/dagster_graphql/schema/logs/events.py#L817) | described | `startTime`: none seen | U | docs: Unix seconds (underlying float) | end `endTime`: none seen; `attempts[]` markers | `enqueuedTime`, `launchTime` |
| [Prefect flow/task API](https://github.com/PrefectHQ/prefect/blob/main/src/prefect/client/schemas/objects.py#L635) | described | `start_time`: none seen | T | values: datetime | end `end_time`: none seen; length `total_run_time` default `0.0` | `expected_start_time`, `next_scheduled_start_time`, `estimated_run_time` |
| [Prefect task API fixture](https://github.com/PrefectHQ/prefect/blob/main/tests/server/orchestration/api/test_task_runs.py#L718) | seen | `start_time`: none seen | T | values: datetime | length `total_run_time` = `10.0`; end `end_time`: none seen | `estimated_start_time_delta` = `5.0` |
| [Prefect history API fixture](https://github.com/PrefectHQ/prefect/blob/main/tests/server/orchestration/api/test_run_history.py#L750) | seen | `interval_start` = `to_utc(datetime(2021, 7, 1, 0, 0))` | T | values: datetime (fixture) | end `interval_end` = `to_utc(datetime(2021, 7, 1, 0, 5))` | `history_start`, `history_end`, `history_interval_seconds` |
| [Argo workflow/nodes](https://github.com/argoproj/argo-workflows/blob/main/workflow/controller/testdata/dag/dag-http-children-assigned.yaml#L31) | seen | `startedAt` = `2021-10-27T13:46:08Z` | T | values: RFC3339 | end `finishedAt` = `null` (node phase `Succeeded`) | `creationTimestamp`, `estimatedDuration` |
| [Argo completed node](https://github.com/argoproj/argo-workflows/blob/main/workflow/controller/testdata/steps/resource-duration-metric-node-status.yaml#L1) | seen | `startedAt` = `2020-06-02T16:04:21Z` | T | values: RFC3339 | end `finishedAt` = `2020-06-02T16:04:50Z` | `resourcesDuration.cpu` = `33`, `memory` = `24` |
| [Temporal history](https://github.com/temporalio/sdk-go/blob/master/internal/testdata/sampleHistory.json) | seen | `eventTime` = `2020-07-30T00:30:02.971655189Z` | T | values: RFC3339 | pair `WorkflowExecutionStarted` → `WorkflowExecutionCompleted`, same timestamp; activity IDs `6` → `7` | `workflowRunTimeout`/`workflowTaskTimeout` = `60s`; `eventId`, `scheduledEventId`, `startedEventId` |
| [Luigi DB history](https://github.com/spotify/luigi/blob/master/luigi/db_task_history.py#L215), [fixture](https://github.com/spotify/luigi/blob/master/test/db_task_history_test.py#L85) | seen | `ts`: none seen; `event_name` = `RUNNING` | T | docs: SQL TIMESTAMP (naive) | pair `event_name` = `DONE`/`FAILED`; timestamp none seen | `task_id`, `id`; UI `datetime`, `timestamp` |
| [dbt run results](https://docs.getdbt.com/reference/artifacts/run-results-json#compile-model-results) | seen | `started_at` = `2023-10-12T16:35:28.510434Z` | T | values: ISO datetime | end `completed_at` = `2023-10-12T16:35:28.519086Z`; length `execution_time` = `0.0408780574798584` | `elapsed_time`, `metadata.generated_at` |
| [Nextflow trace](https://docs.seqera.io/nextflow/reports#trace-file) | seen | `submit` = `2014-10-23 16:33:16.288` | T | values: local datetime | length `duration` = `1m`, `realtime` = `5s` | `start`, `complete` selectable; `time` resource limit |
| [Nextflow raw numeric trace](https://github.com/nextflow-io/nextflow/blob/master/modules/nextflow/src/test/groovy/nextflow/trace/TraceRecordTest.groovy#L31) | seen | `submit` = `1412596982622` | U | docs: Unix milliseconds (raw/`num`) | length `duration` = `2000` milliseconds | `start`, `complete`; rendered `submit` = `2014-10-06 12:03:02.622` |
| [Snakemake benchmark](https://github.com/snakemake/snakemake/blob/main/tests/test_benchmark/expected-results/test.benchmark_shell.txt) | seen | no span start; `s` = `10.0037` is a length | X | docs: `s` = seconds; `h:m:s` clock format | length `s` = `10.0037`, `h:m:s` = `0:00:10`; no end | `cpu_time` = `19.73` seconds |
| [Snakemake 7 stats](https://github.com/snakemake/snakemake/blob/v7.32.4/snakemake/stats.py) | described | `start-time`: none seen | T | values: `time.ctime()` for `start-time`; docs: Unix seconds internally | end `stop-time`: none seen; `duration` seconds | `starttime` internal Unix float; `total_runtime`, `min-runtime`, `max-runtime`, `mean-runtime` |

## Numbers with a unit in the name

No unit-bearing start/end names seen. `history_interval_seconds` is a bin length; `estimatedDuration` is seconds (docs). `startTime`, `endTime`, `starttime`, `start-time` and `stop-time` lack units. Dagster `timestamp`: Unix seconds; Nextflow raw `submit`: Unix milliseconds; raw `duration`: milliseconds.

## Lengths of spans and runs

Airflow fixture: `duration=10000.0s` conflicts with 24h start/end; whole run none seen. Argo node 29s. Temporal fixture: 0s (11 events); not representative. dbt: compile 8.652ms, execute 8µs; `elapsed_time` none seen. Nextflow: durations 29s–10m2s, `realtime` 238ms–9m16s; submit spread 41m10.851s; whole run none seen. Snakemake: 1.0338–10.0050s. Prefect: 1µs collision, task lengths 5s–10m. Dagster: event spread 43.2101853s (retry at 16.4418168s). Luigi: none seen.

## Unfinished or missing

Airflow: `start_date`, `end_date`, `duration` can be `null`. Argo: `finishedAt: null` even with `phase: Succeeded`; unfinished nodes may omit it. Prefect: `None`/`null`; running `total_run_time=0.0`. dbt: timing defaults `None`; message conversion omits unset dates. Nextflow: `-`. Snakemake benchmark: `NA` for unsampled metrics; `-` for TSV `None`. Temporal: running end event absent. Luigi/Dagster: unfinished end absent; Dagster stats end nullable.

## What the rules get wrong

- Rule 1: Airflow `duration=10000.0`, dbt `execution_time=0.0408780574798584`, Snakemake `s=10.0037`, Nextflow raw `duration=2000` need docs for units. Snakemake `s` would need explicit selection.
- Rule 2: Dagster `startTime`/`endTime` are Unix floats without unit or `unix/epoch/ts/timestamp` in their names; explicit numeric selection would label them offsets. Dagster `timestamp=1738790993.7522137` is Unix seconds without suffix; Nextflow raw `submit=1412596982622` is Unix milliseconds.
- Rule 4: Nextflow `submit` is start-like but not named like a start; neither are Dagster/Luigi `timestamp` or Temporal `eventTime`. Event-pair linking (`eventId`, `startedEventId`) is unavailable.
- Rule 6: Argo `finishedAt: null`, `phase: Succeeded` would show still running. Luigi `PENDING` does not mean running.

## Surprises

- dbt nests `compile`/`execute` timing rows; result `execution_time` is separate, not necessarily their sum.
- Prefect retry totals sum attempts; `start_time`/`end_time` need not bound `total_run_time`. [Timestamp collision issue](https://github.com/PrefectHQ/prefect/issues/22511) documents Windows clock resolution and 1µs correction.
- Snakemake 7 writes ctime strings, not ISO; `--stats` differs from current benchmark TSV. Current metadata `starttime`/`endtime`: Unix floats; no values seen.
- Luigi UI `timestamp`: integer epoch seconds via `time.mktime`; `datetime`: SQL timestamp text. Temporal JSON camelCase differs from proto snake_case.
