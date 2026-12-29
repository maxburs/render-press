# Load tests and benchmarks

## Sources

| Source | Mark | Start column and one value as written | Code | Unit location / unit | End: kind, column, value | Other time columns in row |
|---|---|---|---|---|---|---|
| [JMeter CSV](https://github.com/apache/jmeter/blob/master/src/core/src/test/java/org/apache/jmeter/save/TestCSVSaveService.java) | seen | `timeStamp=1000` | U | docs: ms | length `elapsed=2`; `Latency=12`, `Connect=14` | `IdleTime=13` |
| [JMeter XML](https://jmeter.apache.org/usermanual/listeners.html#xmlformat2.1) | seen | `ts="1144371014619"` | U | docs: ms | length `t="1392"` | `lt="351"` |
| [Gatling 3.12.1 binary fixture](https://github.com/gatling/gatling/blob/main/gatling-charts/src/test/resources/known_stats/simulation.log) / [writer](https://github.com/gatling/gatling/blob/main/gatling-core/src/main/scala/io/gatling/core/stats/writer/LogFileDataWriter.scala) | seen | request `startTimestamp=655` (decoded; no textual headers) | O | docs/code: ms | end `endTimestamp=1023` | none in request record |
| [k6 JSON](https://grafana.com/docs/k6/latest/results-output/real-time/json/) / [metric docs](https://grafana.com/docs/k6/latest/using-k6/metrics/reference/) | seen | `data.time="2017-05-09T14:34:45.239531499+02:00"` (end, not start) | T | values: RFC3339; `data.value` ms in docs | length `data.value=459.865729` for `metric="http_req_duration"` | `data.tags` has method/status; no explicit start |
| [Locust per-request CSV](https://github.com/locustio/locust/blob/master/locust/contrib/csv_request_logger.py) / [fixture](https://github.com/locustio/locust/blob/master/locust/test/test_csv_request_logger.py) | seen | `timestamp=9999999.123456` (fixture) | U | docs: seconds | length `response_time_ms=123.45` | none |
| [Locust stats history](https://github.com/locustio/locust/blob/master/locust/stats.py) | described | `Timestamp`, none seen | U | docs/code: seconds | next interval (not request end); no end column | `Total Median Response Time`, `Total Min Response Time`, `Total Max Response Time` |
| [ApacheBench `-g`](https://raw.githubusercontent.com/apache/httpd/trunk/support/ab.c) / [manual](https://httpd.apache.org/docs/2.4/programs/ab.html) | described | `starttime`, none seen; `seconds`, none seen | T/U | values: ctime text; `seconds` Unix seconds in code | length `ttime`, none seen | `ctime`, `dtime`, `wait` (all ms) |
| [hyperfine JSON fixture](https://github.com/sharkdp/hyperfine/blob/master/tests/snapshots/integration_tests__json_export_basic.snap) / [schema](https://github.com/sharkdp/hyperfine/blob/master/src/export/json/metadata.rs) | seen | per-run start absent; metadata `start_time="[start_time]"` (redacted) | X | values: `unit="second"` on measurements | no end; `time_wall_clock.value=1.0` is a length | `time_cpu`, `time_user`, `time_system`; all `0.0` |
| [fio v3 iolog fixture](https://github.com/axboe/fio/blob/master/t/jobs/t0038.iolog) / [writer](https://github.com/axboe/fio/blob/master/iolog.c) | seen | positional `timestamp=30` | O | docs/code: µs | next event `10731` (file `open`); no I/O duration | `offset=0`, `length=4096` are bytes |
| [fio latency logs](https://fio.readthedocs.io/en/latest/fio_doc.html#log-file-formats) / [implementation](https://github.com/axboe/fio/blob/master/stat.c) | described | positional `time`, none seen | O | docs: ms, default zero-based | length `value`, none seen; latency ns | optional `issue time` ns; `offset` bytes |
| [wrk output](https://github.com/wg/wrk/blob/master/README.md) / [Lua API](https://github.com/wg/wrk/blob/master/SCRIPTING) | seen | no per-request start; `Running 30s test` | X | values: `635.91us`, `12.92ms`; Lua µs in docs | aggregate `Latency Max=12.92ms`; no per-request end | Lua `summary.duration`; `latency.min/max` |
| [Vegeta JSON summary](https://github.com/tsenart/vegeta/blob/master/README.md#report--typejson) / [raw results](https://github.com/tsenart/vegeta/blob/master/lib/results.go) | seen | aggregate `earliest="2015-09-19T14:45:50.645818631+02:00"` | T | values: RFC3339; raw `latency` ns in code | aggregate `end="2015-09-19T14:45:51.639325797+02:00"`; raw `latency` none seen | aggregate `latest`, `duration=989999944`, `wait=3507222`; raw `timestamp`, `latency` |

## Numbers with a unit in the name

Locust `response_time_ms=123.45` is a **length**, not a start/end; `start_time` (no unit) is Unix seconds internally. Gatling binary `startTimestamp/endTimestamp` carry Unix ms in memory, but serialize as **offsets**. Separate run `start=1730757531501` is Unix ms; user-event `timestamp=641` is an offset. No other explicit unit-bearing start/end names found. ApacheBench `starttime` has no unit; `seconds` is Unix seconds. fio `issue time` is a job-relative ns offset; `log_alternate_epoch` changes **time**, not `issue time`.

## Lengths of spans and runs

Gatling fixture: requests 87–368 ms; first/last event 641–17717 ms (17.076 s apart); fixture test asserts 87/368. JMeter example: 2 ms (CSV); XML 170–1392 ms, including 0 ms in another sample. k6 example: 459.865729 ms; run none seen. Locust fixture: 123.45 ms; run none seen. wrk: mean 635.91 µs, max 12.92 ms, run 30.00 s; minimum none seen. hyperfine: 1–2 s; total none seen. fio iolog: adjacent events 1–10701 µs; 10862 µs between first/last fixture events, not an I/O duration. Vegeta aggregate: 1.949582–3.660505 ms; attack 989.999944 ms plus 3.507222 ms wait. ApacheBench: none seen.

## Unfinished or missing

JMeter: uninitialized `timeStamp`, `startTime`, `endTime` are `0`. Locust CSV: `response_time_ms` is empty for `None`; failures without a response give `status_code=0`; `last_request_timestamp=None`. fio: optional issue time is `0` in non-clat/slat logs and windowed logs; windowed `block size`/`offset` also `0`. hyperfine single-run `stddev=null`. Gatling: unmatched incoming response is recognized when `endTimestamp=Long.MinValue`; none seen in fixture. wrk: standard output reports timeout counts, not unfinished spans.

## What the rules get wrong

- **1/2/4:** JMeter `timeStamp=1000` is Unix ms, but has no unit in its name, no start word, and `elapsed=2` has no unit; auto-selection cannot infer these. XML `ts=1144371014619`/`t=1392` likewise need flags.
- **1/4:** k6 `data.time="2017-05-09T14:34:45.239531499+02:00"` is the **end** of `http_req_duration=459.865729`; treating it as a start plots 459.865729 ms too late, with no explicit end.
- **1/2/4:** Locust `timestamp=9999999.123456` is Unix seconds without a unit in its name; `response_time_ms=123.45` is a length, not an end. `Timestamp` history is also Unix seconds, but `N/A` percentiles and aggregate times are not spans.
- **1/4:** Gatling `startTimestamp=655`/`endTimestamp=1023` are offsets, but unit is absent from names; binary columns are positional, not CSV.
- **4:** wrk's `Latency Max=12.92ms` and hyperfine's `time_wall_clock.value=1.0` are summaries/lengths, not starts; rendering as spans would invent starts.
- **3:** Vegeta raw JSON `timestamp` is a datetime, `latency` a length (allowed); CSV encodes Unix ns positionally, with no header. Aggregate `duration=989999944` excludes `wait=3507222`.

## Surprises

- ApacheBench `starttime` is a ctime string and `seconds` separately repeats it as Unix seconds; `ttime` is total, `dtime` is `ttime-ctime`; `wait` is request-to-first-response, not total.
- [Gatling 3.9.5 writer](https://github.com/gatling/gatling/blob/v3.9.5/gatling-core/src/main/scala/io/gatling/core/stats/writer/LogFileDataWriter.scala) wrote tab-separated textual records; the 3.12.1 fixture is binary. k6’s JSON `data.value` is metric-dependent, so a `metric` filter is essential.
- JMeter `sampleresult.timestamp.start=false` makes `timeStamp` an end instead; default is true.
