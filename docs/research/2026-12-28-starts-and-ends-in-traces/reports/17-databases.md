# Databases

## Sources

| Source | Mark | Start column and value | Code | Unit location/unit | End: mode, column, value | Other time columns |
|---|---|---|---|---|---|---|
| [PostgreSQL pg_stat_activity](https://www.postgresql.org/docs/current/monitoring-stats.html#MONITORING-PG-STAT-ACTIVITY-VIEW) | described | `query_start`: none seen | T | values: timestamp | no end; `state_change`: none seen | `backend_start`, `xact_start` |
| [PostgreSQL EXPLAIN](https://www.postgresql.org/docs/current/using-explain.html#USING-EXPLAIN-ANALYZE) | seen | `actual time` first value `0.017` | O | values/docs: ms | end: second value `0.051` | `Planning Time: 0.485 ms`, `Execution Time: 0.073 ms` |
| [PostgreSQL pg_stat_statements](https://www.postgresql.org/docs/current/pgstatstatements.html#PGSTATSTATEMENTS-SAMPLE-OUTPUT) | seen | `stats_since`: none seen | T | docs: ms for durations | length: `total_exec_time=25565.855387` (aggregate) | `min_exec_time`, `max_exec_time`, `minmax_stats_since` |
| [PostgreSQL logs](https://www.postgresql.org/docs/current/runtime-config-logging.html#RUNTIME-CONFIG-LOGGING-CSVLOG) | described | CSV `log_time`/JSON `timestamp`: none seen | T | docs: ms; `%n` Unix epoch | length: `duration` in message, none seen | `session_start_time`/`session_start` |
| [MySQL Performance Schema](https://docs.oracle.com/cd/E17952_01/mysql-8.0-en/performance-schema-timing.html) / [fixture](https://github.com/mysql/mysql-server/blob/8.0/mysql-test/suite/perfschema/r/statement_program_nested.result) / [profiling](https://docs.oracle.com/cd/E17952_01/mysql-8.0-en/performance-schema-query-profiling.html) | seen | `TIMER_START=NULL` | M | docs: picoseconds | end: `TIMER_END=NULL`; length: `TIMER_WAIT=NULL` | `END_EVENT_ID` |
| [MySQL slow log fixture](https://github.com/percona/percona-toolkit/blob/3.x/t/pt-query-digest/samples/slow006-first2.txt) / [docs](https://docs.oracle.com/cd/E17952_01/mysql-8.0-en/slow-query-log.html) | seen | `# Time: 071218 11:48:27` | T | docs: seconds | length: `Query_time: 0.000012`; optional `End:` none seen | `Lock_time: 0.000000`; `Start:`/`End:` extra fields |
| [SQL Server requests](https://learn.microsoft.com/en-us/sql/relational-databases/system-dynamic-management-objects/sys-dm-exec-requests-transact-sql) | described | `start_time`: none seen | T | docs: ms | length: `total_elapsed_time`: none seen | `wait_time`, `cpu_time`, `estimated_completion_time` |
| [SQL Server sessions](https://learn.microsoft.com/en-us/sql/relational-databases/system-dynamic-management-objects/sys-dm-exec-sessions-transact-sql) | described | `last_request_start_time`: none seen | T | docs: ms | end: `last_request_end_time`: none seen | `login_time`, `total_elapsed_time` |
| [SQL Server query stats](https://learn.microsoft.com/en-us/sql/relational-databases/system-dynamic-management-objects/sys-dm-exec-query-stats-transact-sql) | described | `last_execution_time`: none seen | T | docs: µs (ms accuracy) | length: `last_elapsed_time`: none seen | `creation_time`, `total_elapsed_time` |
| [SQL Server Query Store](https://learn.microsoft.com/en-us/sql/relational-databases/system-catalog-views/sys-query-store-runtime-stats-transact-sql) | described | `first_execution_time`: none seen | T | docs: µs for durations | end: `last_execution_time`: none seen (end, not start) | `last_duration` |
| [Oracle V$SQL](https://docs.oracle.com/en/database/oracle/oracle-database/19/refrn/V-SQL.html) | described | `FIRST_LOAD_TIME`: none seen | T | docs: µs | length: `ELAPSED_TIME`: none seen | `LAST_ACTIVE_TIME`, `CPU_TIME` |
| [Oracle ASH](https://docs.oracle.com/en/database/oracle/oracle-database/19/refrn/V-ACTIVE_SESSION_HISTORY.html) | described | `SQL_EXEC_START`: none seen | T | docs: µs for waits | next: `SAMPLE_TIME`: none seen | `USECS_PER_ROW`, `TIME_WAITED`, `WAIT_TIME` |
| [Oracle ASH report](https://oracle-base.com/articles/10g/images/ash/ashrpt.txt) | seen | `Analysis Begin Time: 06-Jun-13 16:30:00` | T | values: clock, `Elapsed Time` mins | end: `Analysis End Time: 06-Jun-13 17:00:00` | `Elapsed Time: 30.0 (mins)` |
| [Oracle 10046 trace](https://oracle-base.com/articles/misc/sql-trace-10046-trcsess-and-tkprof) / [official](https://docs.oracle.com/en/database/oracle/oracle-database/19/tgsql/performing-application-tracing.html) | seen | `tim=11746409761792` | M | docs: µs for `e`, `ela` | length: `e=1024`; next event `tim=11746417122304` | header `2005-04-05 09:46:51.499`; `WAIT ela=7358464` |
| [MongoDB profiler](https://www.mongodb.com/docs/manual/reference/database-profiler/#example-systemprofile-document) | seen | `ts: ISODate("2019-01-14T16:57:33.450Z")` | T | values: ISO; name: `millis` (ms), `Micros` (µs) | length: `millis: 69132` | `planningTimeMicros: 129`, `execStats.executionTimeMillisEstimate: 0`, lock wait `69130694` µs |
| [MongoDB currentOp](https://www.mongodb.com/docs/manual/reference/operator/aggregation/currentop/) | described | `currentOpTime`: none seen | T | values: datetime; name: `secs`/`microsecs` | length: `secs_running`/`microsecs_running`: none seen | `transaction.startWallClockTime` |
| [MongoDB slow log](https://www.mongodb.com/docs/manual/reference/log-messages/) | seen | `t.$date: 2024-06-01T13:24:10.034+00:00` | T | values: ISO; name: `Millis` | length: `durationMillis: 101` | `workingMillis: 89`, `planningTimeMicros: 87`, `cpuNanos: 20987385` |
| [Redis SLOWLOG](https://redis.io/docs/latest/commands/slowlog-get/) | seen | positional field 2: `1752422400` | U | docs: Unix seconds | length: field 3 `21` µs | field 1 ID `12` |
| [Redis LATENCY HISTORY](https://redis.io/docs/latest/commands/latency-history/) | seen | positional first: `1405067822` | U | docs: Unix seconds | length: second `251` ms | second pair `1405067941`, `1001` |

## Numbers with a unit in the name

MongoDB `millis`, `workingMillis`, `durationMillis` are lengths (ms); `planningTimeMicros`, `timeAcquiringMicros`, `timeOpenMicros` are lengths (µs); `secs_running`/`microsecs_running` are elapsed, not starts. Oracle `USECS_PER_ROW` is a µs sample interval; `TIME_WAITED`/`WAIT_TIME` lack units. No native `start_time_ms`/`startTimeMillis`/`start_ms`/`beginMs` seen. Redis Unix fields are positional.

## Lengths of spans and runs

PostgreSQL serial: nodes `0`–`0.034 ms`; execution `0.073 ms`, planning `0.485 ms`; parallel `11.858 ms`. MySQL slow: `0.000012 s` each, 38 s between first/last headers; profiling stages `0.000000`–`0.027759 s`, statement `0.028310 s`. Mongo profiler `69132 ms`; slow log `101 ms`. Redis `21 µs`; latency `251`–`1001 ms`, 119 s apart. Oracle trace `e=0`–`91136 µs`, `ela` up to `8560640 µs`; ASH report 30 minutes. Others: none seen.

## Unfinished or missing

PostgreSQL `xact_start=NULL` without transaction; `wait_event=NULL` when not waiting. MySQL `END_EVENT_ID=NULL` while running, but `TIMER_END` holds the current timer; untimed instruments set all timers `NULL`. SQL requests omit finished rows; session `last_request_end_time` is nullable; unlogged-in sessions: `login_time=1900-01-01`. Oracle `WAIT_TIME=0` means waiting; `TIME_WAITED` may be unavailable for latest sample. Mongo `secs_running`/`microsecs_running` require `active=true`. Redis has no end.

## What the rules get wrong

- **1:** MySQL `TIMER_START`/`TIMER_END` and Oracle `tim` lack units. PostgreSQL `actual time=0.017..0.051` is also unitless in node text; `cost=0.00..4.36` is arbitrary, not milliseconds.
- **2/5:** Redis `1752422400` is Unix seconds but positional; MySQL’s counter is baseline-relative to Performance Schema initialization (server startup), not query start; Oracle `tim=868373970961` is not Unix (2014 header). Unconverted labels are meaningless.
- **4:** PostgreSQL [JSON keys](https://github.com/postgres/postgres/blob/master/src/backend/commands/explain.c) `Actual Startup Time`/`Actual Total Time` are not start/end words; `query_start`/`state_change` are not reliable span boundaries. SQL Server `last_request_start_time` may be running while `last_request_end_time` refers to its predecessor; Query Store `first_execution_time`/`last_execution_time` are completion times; DMV `last_execution_time` is start.
- **6:** MySQL `END_EVENT_ID=NULL` flags unfinished despite populated `TIMER_END`: chart to it is elapsed-so-far, not completion.

## Surprises

- PostgreSQL `actual time` is per-loop average; child/parent timings overlap. Oracle `V$SQL.ELAPSED_TIME` includes parallel workers; can exceed wall time.
- MongoDB `ts` is documented only as operation timestamp; profiler `millis` and slow-log `workingMillis`/`durationMillis` differ.
- MySQL slow log: `SET timestamp` changed from completion to start in 8.0.14.
