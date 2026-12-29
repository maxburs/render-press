# Data processing engines

## Sources

| Source | Mark | Start column and value | Start code | Unit location/unit | End representation | Other time columns |
|---|---|---|---|---|---|---|
| [Spark event log, jobs](https://github.com/apache/spark/blob/master/core/src/test/resources/spark-events/app-20161116163331-0000) | seen | `Submission Time` `1479335616467` | U | docs: ms since epoch | pair: `Completion Time` `1479335617480`, joined by `Job ID` | `Timestamp` `1479335609916` (application start) |
| [Spark event log, tasks](https://github.com/apache/spark/blob/master/core/src/test/resources/spark-events/app-20161116163331-0000) | seen | `Launch Time` `1479335616657` | U | docs: ms since epoch | end: `Finish Time` `1479335617470`; separate task-end event | `Getting Result Time` `0` |
| [Spark history API fixture](https://github.com/apache/spark/blob/master/core/src/test/resources/HistoryServerExpectations/application_list_json_expectation.json) | seen | `startTimeEpoch` `1782235854003`; `startTime` `2026-06-23T17:30:54.003GMT` | U/T | name: epoch, docs: ms; values: datetime | end: `endTimeEpoch` `1782236075148`; `endTime` `2026-06-23T17:34:35.148GMT`; length `duration` `221145` | `lastUpdatedEpoch` `0` |
| [Flink REST job](https://github.com/Mahmoud-910/flink-ecommerce-pipeline/blob/main/output/flink_job_status.json) | seen | `start-time` `1789327570524` | U | docs: ms since epoch | end: `end-time` `1789327571620`; length `duration` `1096` | `now` `1789328096233`; `timestamps.RUNNING` `1789327570661` |
| [Dask task-stream issue output](https://github.com/dask/distributed/issues/6820) ([clock](https://github.com/dask/distributed/blob/main/distributed/metrics.py#L96-L103)) | seen | `start` `1659464678.2094538` | U | docs: seconds since Unix epoch | end: `stop` `1659464678.2094707` | `startstops[].action` `compute` |
| [Ray timeline issue output](https://github.com/ray-project/ray/issues/27921) ([writer](https://github.com/ray-project/ray/blob/master/python/ray/_private/profiling.py#L198-L210)) | seen | `ts` `1653340563774941.8` | U | docs: µs; old output is fractional | length: `dur` `32946611.642837524` | `pid` `127.0.0.1`; `tid` `worker:…` |
| [Trino query issue output](https://github.com/trinodb/trino/issues/10971) | seen | `createTime` `2022-02-08T14:46:39.724Z` | T | values: RFC3339 | end: `endTime` `2022-02-08T14:46:43.289Z`; `elapsedTime` `3.57s` | `executionStartTime` `2022-02-08T14:46:40.171Z`; `queuedTime` `117.04us` |
| [Presto query REST example](https://prestodb.github.io/docs/current/rest/query.html) | seen | `createTime` `2013-12-29T16:17:32.027-05:00` | T | values: RFC3339 | end: `endTime` `2013-12-29T16:17:32.152-05:00`; `elapsedTime` `125.00ms` | `executionStartTime` `2013-12-29T16:17:32.086-05:00`; `session.startTime` `1388351852026` (U, docs: ms) |
| [BigQuery audit example](https://googleapis.github.io/google-cloudevents/examples/structured/audit/LogEntryData-bigqueryjobcompleted.json) | seen | `startTime` `2021-11-25T21:55:59.956Z` | T | values: RFC3339 | end: `endTime` `2021-11-25T21:56:00.236Z` | `createTime` `2021-11-25T21:55:59.872Z`; `totalSlotMs` `"123"` |
| [BigQuery stage SDK fixture](https://github.com/googleapis/python-bigquery/blob/main/tests/unit/job/test_query.py#L375-L410) | seen | `startMs` `"1522540800000"` | U | name: ms; [docs: epoch](https://cloud.google.com/bigquery/docs/reference/rest/v2/Job#ExplainQueryStage) | end: `endMs` `"1522540804000"` | `waitMsAvg` `"33"`; `readMsAvg` `"45"` |
| [BigQuery timeline SDK fixture](https://github.com/googleapis/python-bigquery/blob/main/tests/unit/job/test_query.py#L683-L706) | seen | `elapsedMs` `1` | O | name: ms; docs: since execution start | next sample; no end in row (none seen) | `activeUnits` `22`; `totalSlotMs` `101` |
| [Snowflake query history](https://docs.snowflake.com/en/sql-reference/account-usage/query_history) | described | `start_time`; none seen | T | name: no unit; schema: `TIMESTAMP_LTZ` | end: `end_time`; none seen; length `total_elapsed_time`, `execution_time` (ms) | `queued_provisioning_time`, `queued_repair_time`, `compilation_time` (ms) |
| [Hadoop job history file](https://github.com/apache/hadoop/blob/trunk/hadoop-mapreduce-project/hadoop-mapreduce-client/hadoop-mapreduce-client-hs/src/test/resources/job_1329348432655_0001-1329348443227-user-Sleep%2Bjob-1329348468601-10-1-SUCCEEDED-default.jhist) | seen | `startTime` `1329348448373` (task) | U | docs: ms since epoch | pair: `finishTime` `1329348462562`, same `taskid` | job `submitTime` `1329348443227`; `launchTime` `1329348448308`; job `finishTime` `1329348468601` |
| [Hadoop REST job](https://hadoop.apache.org/docs/stable/hadoop-mapreduce-client/hadoop-mapreduce-client-core/MapredAppMasterRest.html#Job_API) | seen | `startTime` `1326238769379` | U | docs: ms since epoch | end: `finishTime` `0` while `RUNNING`; length `elapsedTime` `59437` | `state` `RUNNING` |

## Numbers with a unit in the name

BigQuery `startMs`/`endMs`: Unix, not offsets (explicit docs and quoted numeric fixture); `elapsedMs`: offset; REST job `startTime`/`endTime`: Unix-ms strings. Spark `startTimeEpoch`/`endTimeEpoch`: Unix; no unit in names, but `Epoch` and REST docs establish ms. Flink `start-time`/`end-time` have no unit in name; `duration` is ms from [handler](https://github.com/apache/flink/blob/master/flink-runtime/src/main/java/org/apache/flink/runtime/rest/handler/job/JobDetailsHandler.java). Ray [GCS node protobuf](https://github.com/ray-project/ray/blob/master/src/ray/protobuf/gcs.proto#L365-L369) explicitly calls `start_time_ms`/`end_time_ms` Unix; none seen. No arbitrary-origin field observed.

## Lengths of spans and runs

Spark example: tasks 10–813 ms (24 end events, includes attempts); job 1,013 ms; application 10,671 ms. Hadoop file: tasks 13,563–20,212 ms; job 25,374 ms. Flink: 1,096 ms job, 832 ms each of two vertices. BigQuery stage: 4,000 ms; audit job 280 ms. Trino query: 3.57 s; Presto: 125 ms. Dask issue: spans roughly 10–17 µs; another [issue](https://github.com/dask/distributed/issues/7200) shows 934 µs. Ray issue: 0.715 µs–59,997,653.484 µs (excerpt only). Snowflake: none seen.

## Unfinished or missing

Spark `Finish Time` `0` in task-start rows; `Getting Result Time` `0` means not fetched separately. Flink `end-time` `-1` for running; `timestamps` unused states `0` ([running example](https://frego-dev.github.io/flink-rest-client/usage_examples.html)); vertex with no start: `start-time`, `end-time`, `duration` all `-1`. Hadoop REST running job `finishTime` `0`; history parser defaults job/task starts and ends to `-1`. BigQuery REST only includes `startTime` after PENDING and `endTime` when DONE; absent, not `0`. Trino `endTime` is nullable; Snowflake history includes running queries but no explicit sentinel seen.

## What the rules get wrong

- **1/2:** BigQuery `startMs` `"1522540800000"`/`endMs` `"1522540804000"` are unequivocally Unix, but would be offsets; chart would show epoch-scale offsets, not dates. Ray `start_time_ms`/`end_time_ms` are also explicitly Unix in protobuf (none seen).
- **1/2/5:** Dask `start` `1659464678.2094538`/`stop` `1659464678.2094707` are Unix seconds but have no unit; rule 1 requires a flag and rule 2 cannot infer Unix. Hadoop `startTime` `1326238769379` likewise needs a flag, despite being Unix ms.
- **6:** Flink `end-time` `-1`, Hadoop REST `finishTime` `0`, and Spark `Finish Time` `0` would not be empty and could yield negative or epoch-zero ends. Spark task-start rows are paired with task-end rows; do not treat a start row's `0` as finished.
- **4:** BigQuery `elapsedMs` `1` is a real offset but not named like a start; with no `start`/`end` it would not auto-select. Spark `Submission Time`/`Completion Time` are not `start`/`end` words; joining paired events is also needed. Trino and Presto `createTime` names a start; `executionStartTime` is a distinct later start.

## Surprises

- Trino/Presto durations carry units in values (`3.57s`, `125.00ms`, `117.04us`); don't assume numeric milliseconds.
- BigQuery audit JSON uses datetime text whereas REST jobs use strings of epoch-ms; `totalSlotMs` is resource consumption, not a length of wall time.
- Presto's sample `lastHeartbeat` is later than `endTime` (12 seconds later); it is not an end.
- No C/D/X seen.
