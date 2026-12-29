# Observability SaaS: where units live

Scope: public documentation, OpenAPI examples and documented sample events; no authenticated tenant data. “Seen” means fetched/read; “docs” means official documentation seen via search snippets but the page itself returned HTTP 403. Numbers are not frequency estimates.

## Sources

| Source | Where | Exact names | Sample values | Evidence |
|---|---|---|---|---|
| [Datadog metric metadata](https://docs.datadoghq.com/api/latest/metrics/get-metric-metadata/) | 4 | `unit`, `per_unit` | `"byte"`, `"second"`, `"operation"` (described) | seen |
| [Datadog timeseries](https://docs.datadoghq.com/api/latest/metrics/query-timeseries-points/) | 4; 5 if no metadata | `series[].unit[]`: `name`, `short_name`, `family`; `pointlist` | `"percent"`, `"%"`, `77.62145685254418` | seen |
| [Datadog units](https://docs.datadoghq.com/metrics/units/) | 4; 1 for UI display only | metric-unit vocabulary | `"degree celsius (°C)"`, `"degree fahrenheit (°F)"`, `"decidegree celsius (d°C)"` | seen |
| [New Relic NerdGraph NRQL](https://docs.newrelic.com/docs/apis/nerdgraph/examples/nerdgraph-nrql-tutorial/) | 5 in response | `results[].count` | `1000` | seen |
| [New Relic data dictionary](https://docs.newrelic.com/attribute-dictionary/?event=Transaction&attribute=duration); [historical export](https://docs.newrelic.com/docs/apis/nerdgraph/examples/nerdgraph-historical-data-export/) | 4; 2 for `duration.ms`; 5 in raw export | `duration`, `duration.ms` (Span); `attributes.duration` | `"seconds (s)"`, `"milliseconds (ms)"`; `36`, `3` in export | seen |
| [Dynatrace metric descriptor](https://docs.dynatrace.com/latest/reference/api-environment-v2/metrics/metrics-metric-key-get) | 4 | `unit`, `unitDisplayFormat` | `"Percent"`, `"binary"`, `"decimal"` | seen |
| [Dynatrace metric query](https://docs.dynatrace.com/latest/reference/api-environment-v2/metrics/metrics-query-get) | 5 in result; 4 via descriptor | `metricId`, `values`, `resolution` | `"builtin:host.disk.avail"`, `11.1`, `"1h"` | seen |
| [Dynatrace units API](https://docs.dynatrace.com/latest/reference/api-environment-v2/metrics/units-get) | 4 | `units[].unitId`, `symbol`, `displayName` | `"BytePerSecond"` / `"B/s"`, `"BytePerMinute"` / `"B/min"` | seen |
| [Honeycomb trace event](https://docs.honeycomb.io/get-started/honeycomb/traces-metrics-logs) | 2 | `duration_ms`, `process.uptime_seconds`, `http.response_content_length` | `11.668`, `2298`, `2326` | seen |
| [Honeycomb query result OpenAPI](https://docs.honeycomb.io/api/openapi-public.yaml) | 2; 5 for opaque calculations | `P99(duration_ms)`, `COUNT`, `FormulaName` | `210`, `857.0309715273646`, `0.85` | seen |
| [Honeycomb count telemetry](https://docs.honeycomb.io/send-data/telemetry-pipeline/processors/count-telemetry) | 4 | `Metric Units` (configuration), `status_code` (attribute) | UCUM link; `500`, `"POST"` | seen |
| [Splunk `fieldformat`](https://help.splunk.com/en/splunk-enterprise/spl-search-reference/10.4/search-commands/fieldformat) | 1 only in rendered output; 5 for exports | `totalCount`, `Count` | `39532` → `39,532`; `112421` → `112,421` | docs |
| [Splunk CIM Web](https://help.splunk.com/en/data-management/common-information-model/8.8/data-models/web) | 4; 2 for `bytes_in`, `bytes_out` | `duration`, `response_time`, `bytes` | milliseconds (duration/response), bytes (transfer); no sample rows published | docs |
| [Elastic Kibana field formatters](https://www.elastic.co/docs/explore-analyze/find-and-organize/data-views/field-formatters) | 4; 1 for display | field-level format, `Input format`, `Output format` | `5150000` → `4.9MB`; `0.256` → `25.6%`; `5150` ms → `5.15 seconds` | seen |
| [Elastic ECS event](https://www.elastic.co/docs/reference/ecs/ecs-event), [host](https://www.elastic.co/docs/reference/ecs/ecs-host) | 2, 4 | `event.duration`, `host.cpu.usage`, `host.disk.read.bytes` | nanoseconds; CPU `0`–`1`, scaling factor `1000`; bytes | seen |
| [Sentry performance measurements](https://docs.sentry.io/platforms/powershell/tracing/instrumentation/performance-metrics/) | 3, 4 | measurement `name`, `value`, `unit` (SDK arguments); `memory_used`, `user_profile_loading_time` | `64` + `Megabyte`; `1.3` + `Second`; `4` + default `none` | seen |
| [Sentry transaction payload](https://develop.sentry.dev/sdk/foundations/envelopes/event-payloads/transaction/) | 3, 4 | `measurements.<name>.value`, `measurements.<name>.unit`, `start_timestamp` | `lcp: {value:100}`; `my.custom.metric: {value:456, unit:"millisecond"}` | seen |
| [Sentry Explore table API](https://docs.sentry.io/api/explore/query-explore-events-in-table-format/) | 4; 5 if field unit not present | `data`, `meta.fields`; selected `field` | `"integer"`, `"number"`, `"string"` | seen |
| [Sentry Explore timeseries](https://docs.sentry.io/api/explore/query-explore-events-in-timeseries-format/) | 4 | `timeSeries[].meta.valueUnit`, `valueType` | `null`, `"integer"`, `3600` (interval) | seen |
| [Sentry trace-metrics list](https://docs.sentry.io/api/explore/list-an-organizations-trace-metrics/) | 3, 4 | `name`, `type`, `unit` | `"millisecond"`, `null`; `"checkout.latency"`, `"cart.items"` | seen |

## Unit columns and false positives

- Datadog `unit`/`per_unit`: metadata, not measurement rows; values are words, e.g. `byte`, `second`. Timeseries instead has unit-object arrays; the second object can be null. Sentry `unit`/`metric.unit`: words (`millisecond`, `byte`, `ratio`), arbitrary SDK units or empty/`none`; `unit:null` is explicitly shown. Sentry’s [metric event documentation](https://docs.sentry.io/product/metrics/) also shows `usd`, `ms`, `bytes`; [metric properties](https://docs.sentry.io/concepts/search/searchable-properties/metrics/) show canonical words.
- Dynatrace `unit` in descriptors uses IDs (`Percent`), not symbols; `units[].symbol` supplies `B/s`, `B/min`. `unitDisplayFormat` is **not** a unit; `binary`/`decimal` are display policies. Datadog `type:"count"` is a metric type, not a unit; Dynatrace also lists `"count"` as an actual unit. Honeycomb `test.status:"passed"` and Sentry `metric.type:"gauge"`/`"distribution"` are not units. Splunk `Count` is a numeric field, not a unit; Sentry `span.status:"internal_error"` is a status.

## Temperatures

Datadog explicitly lists `°C`, `°F` and `d°C`; [Dynatrace’s unit reference](https://developer.dynatrace.com/develop/reference/metric-units/) lists `K`, `°C`, `°F`, `°R` (kelvin, degree celsius, degree fahrenheit, degree rankine). No `°K`, `temp_c`/`tempF`, or explicit marking of temperature **differences** was found in this slice. No measured temperature samples were seen.

## Surprises

- Splunk `fieldformat` explicitly does **not** affect `outputcsv`/`outputlookup`; use `eval` to change exported values. Sentry’s [Explore docs](https://docs.sentry.io/product/explore/#save-a-query) say export format/limits vary by dataset; its table API explicitly says it is **not** for a full export.
- New Relic’s `Span.duration` is seconds but `Span.duration.ms` is milliseconds; `Transaction.duration` is seconds. ECS `event.duration` is nanoseconds; Honeycomb `duration_ms` is milliseconds. Similar names do not imply compatible axes.
- Datadog’s units list labels gibibyte `GB` but gives `GiB` in formatting examples; it also displays `3G` for unset units. Sentry’s performance measurements do not aggregate `60 second` and `3 minute` together; use a consistent unit at ingestion.
