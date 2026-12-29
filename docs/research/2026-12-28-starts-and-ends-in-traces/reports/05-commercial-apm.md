# Commercial APM and error tracking

## Sources

| Source | Mark | Start column and value as written | Code | Unit location; unit | End/length/next/pair | Other time columns |
|---|---|---|---|---|---|---|
| [Datadog Agent API](https://docs.datadoghq.com/tracing/guide/send_traces_to_agent_by_api/) | seen | `start`: `0` | U | docs; ns | length `duration`: `12345` | none |
| [Datadog Python fixture](https://github.com/DataDog/dd-trace-py/blob/main/tests/snapshots/tests.contrib.fastapi.test_fastapi.test_background_task.json) | seen | `start`: `1776177938310717180` | U | docs; ns | length `duration`: `703250` | none |
| [New Relic Trace API](https://docs.newrelic.com/docs/distributed-tracing/trace-api/report-new-relic-format-traces-trace-api/) | seen | `timestamp`: `1603336834823` | U | docs; ms | length `attributes.duration.ms`: `750` | none |
| [Honeycomb batch API](https://docs.honeycomb.io/api/events/create-events) | seen | `time`: `2006-01-02T15:04:05.99Z` | T | values; RFC3339 | length `data.duration_ms`: `32` | second event: `duration_ms: 40` |
| [Honeycomb Beeline Go](https://github.com/honeycombio/beeline-go/blob/main/trace/trace.go) | described | wire `time` / Go `Timestamp`: none seen | T | code: `time.Now()`; wire RFC3339 | length `duration_ms`; none seen | `trace.trace_id`, `trace.parent_id` are IDs, not times |
| [Elastic intake span fixture](https://github.com/elastic/apm-server/blob/main/testdata/intake-v2/transactions_spans.ndjson) / [schema](https://github.com/elastic/apm-server/blob/9.0/docs/spec/v2/span.json) | seen | `start`: `2.83092`; `timestamp`: `1496170407154000` | O; U | docs; ms offset, µs epoch | length `duration`: `3.781912` | `transaction_id`; `timestamp` also present |
| [Elastic intake transaction fixture](https://github.com/elastic/apm-server/blob/main/testdata/intake-v2/transactions_spans.ndjson) / [schema](https://github.com/elastic/apm-server/blob/9.0/docs/spec/v2/transaction.json) | seen | `timestamp`: `1496170407154000` | U | docs; µs | length `duration`: `32.592981` ms | none |
| [Dynatrace global fields](https://docs.dynatrace.com/latest/reference/semantic-dictionary/fields) | described | `start_time`: `1649822520123123123` | U | docs; ns | end `end_time`: `1649822520123123165`; length `duration`: `42` | `timestamp`: `1649822520123123123` |
| [Dynatrace DQL output](https://docs.dynatrace.com/latest/observe/distributed-tracing/use-cases/advanced-tracing-analytics) | seen | `start_time`: `2025-05-27T08:04:04.229120000+02:00` | T | values; RFC3339 display | length `duration`: bucket `300.00ms`, not an individual span | `trace.id` |
| [Sentry span protocol](https://develop.sentry.dev/sdk/foundations/envelopes/event-payloads/span/) | seen | `start_timestamp`: `1588601261.481961` | U | docs; seconds, fractional | end `timestamp`: `1588601261.488901` | none |
| [Azure Application Insights REST query](https://learn.microsoft.com/en-us/rest/api/application-insights/query/execute) | seen | `timestamp`: `2018-02-02T05:00:00Z` | T | values; datetime | none; `count_`: `255` is not duration | aggregation bin: 1h, not a span |
| [Azure AppRequests](https://learn.microsoft.com/en-us/azure/azure-monitor/reference/tables/apprequests) / [legacy fields](https://learn.microsoft.com/en-us/azure/azure-monitor/app/data-model-complete#request-telemetry) | described | `TimeGenerated`; legacy `timestamp`: none seen | T | docs; datetime | length `DurationMs`; legacy `duration`: none seen | `OperationId`, `ParentId` are IDs |
| [Azure AppDependencies](https://learn.microsoft.com/en-us/azure/azure-monitor/reference/tables/appdependencies) / [legacy fields](https://learn.microsoft.com/en-us/azure/azure-monitor/app/data-model-complete#dependency-telemetry) | described | `TimeGenerated`; legacy `timestamp`: none seen | T | docs; datetime | length `DurationMs`; legacy `duration`: none seen | `OperationId`, `ParentId` are IDs |

“Seen” means published example data/fixture; not necessarily production traffic. No M, C, D, X, next-row or begin/end-event pairs seen.

## Numbers with a unit in the name

- `data.duration_ms` (Honeycomb), `duration_ms` (Beeline), `attributes.duration.ms` (New Relic), `DurationMs` (Azure): lengths in milliseconds, not starts/ends or Unix times.
- `start_time`/`end_time` (Dynatrace): Unix nanoseconds despite no unit suffix; `duration` is also nanoseconds, explicitly typed.
- No observed start/end named `start_ms`, `start_time_ms`, `startTimeMillis`, `endTimeInMillis` or `beginMs`. `start`, `timestamp` and `start_timestamp` have no unit suffix.

## Lengths of spans and runs

- Datadog fixture: shortest `42083` ns; request `703250` ns; background `2006324612` ns. Its two trace IDs are separate; combined fixture extent `2008157529` ns, not a single trace.
- Elastic: shortest `3.5642981` ms, longest `32.592981` ms; that transaction/fixture extent is `32.592981` ms.
- New Relic: `2.97`–`750` ms; explicit parent/child example extent `826` ms.
- Sentry: `6.94`/`8.81` ms; no trace extent shown. Honeycomb: `32`/`40` ms; Dynatrace: `42` ns; DQL `84.28 ms` average, `78.11 ms` median, not extrema. Azure: none seen.

## Unfinished or missing

- Datadog documents `start: 0` as Unix epoch, not missing. New Relic `timestamp` is optional and defaults to current UTC; `attributes.parent.id: null` denotes a root, not a missing end.
- Elastic `start`/`timestamp` permit null individually but schema requires one; `duration` minimum `0`. Sentry requires both ends and discards `start_timestamp > timestamp`; SDK `finish()` supplies current time when no end is given. No unfinished sentinel seen.
- Honeycomb `time` omitted defaults to API receipt; its Go event omits a zero `time.Time`. Azure request duration must be positive, under 1000 days; SDK defaults to `TimeSpan.Zero` when not explicitly set. Other sentinel values: none seen.

## What the rules get wrong

- Rule 1/2: Datadog `start: 1776177938310717180` and `duration: 703250` are Unix ns and length ns, without unit; New Relic `timestamp: 1603336834823` is Unix ms, Sentry `start_timestamp: 1588601261.481961` is Unix seconds, and `timestamp: 1588601261.488901` its end. Bare names require flags or risk meaningless raw units. Dynatrace `start_time`/`end_time` are Unix ns without suffix.
- Rule 1/4: Elastic puts offset `start: 2.83092` and `timestamp: 1496170407154000` on the same span; `start` is relative to transaction timestamp, not Unix. With flags it shows at `2.83092` ms; auto selection cannot identify that `start`’s unit, and substituting `timestamp` produces an epoch axis.
- Rule 4: Honeycomb `time: 2006-01-02T15:04:05.99Z` is the event/span start but isn’t named like a start; `data.duration_ms: 32` is a length. The API also calls `1452759330927` “seconds since 1970”; it is 13 digits and would be a nonsensical seconds axis (rule 2/5).
- Rule 4: Azure `TimeGenerated`/legacy `timestamp` is not start-named; `DurationMs` is a length. An auto picker may fail to infer it as a start; `count_` from the REST example must not become a length.

## Surprises

- Sentry accepts RFC3339 strings or numeric Unix seconds for both columns; `timestamp` is **end** on spans, unlike New Relic/Elastic where it is start.
- Honeycomb’s `duration_ms` and identifiers are configurable dataset definitions; the Go Beeline calculates duration using `time.Since` and emits `trace.span_id`, `trace.trace_id`, `trace.parent_id`. Azure legacy `duration` is `DD.HH:MM:SS.MMMMMM`; Kusto `DurationMs` is numeric milliseconds.
