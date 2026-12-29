# Metrics conventions and exports

## Sources

“Seen” = fetched public artifact; “docs” = official documentation/example, not a live API call. Locations: 1 values, 2 names, 3 separate column, 4 external metadata, 5 nowhere. No frequency estimate is implied.

| Dataset/API/format | Where | Exact names and sample values | Status |
|---|---|---|---|
| [Prometheus naming](https://prometheus.io/docs/practices/naming/) | 2,5 | `http_request_duration_seconds`, `process_cpu_seconds_total`, `node_memory_usage_bytes`; `http_requests_total` (unitless count) | docs |
| [Prometheus `/api/v1/query`](https://prometheus.io/docs/prometheus/latest/querying/api/#instant-queries) | 2,4,5 | `metric.__name__="up"`, `metric.job="prometheus"`, `value=[1435781451.781,"1"]`; no unit field | docs |
| [Prometheus `/api/v1/metadata`, `/api/v1/targets/metadata`](https://prometheus.io/docs/prometheus/latest/querying/api/#querying-metric-metadata) | 4 | `data.http_requests_total[].unit=""`, `type="counter"`, `help="Number of HTTP requests"`; target example `go_goroutines`, `unit=""` | docs |
| [Prometheus type/unit labels](https://prometheus.io/docs/prometheus/latest/feature_flags/#type-and-unit-labels) | 4 | Opt-in `__unit__`, `__type__`; sourced from scrape/ingestion metadata; `__unit__="seconds"` shown in [issue](https://github.com/prometheus/prometheus/issues/21062) | docs |
| [OpenMetrics 1.0](https://prometheus.io/docs/specs/om/open_metrics_spec/#metricfamily-metadata) | 2,4 | `# UNIT acme_http_router_request_seconds seconds`; `# UNIT process_cpu_seconds seconds`; `# UNIT foo_seconds seconds` | docs |
| [node_exporter end-to-end fixture](https://github.com/prometheus/node_exporter/blob/master/collector/fixtures/e2e-output.txt) | 2 | `node_hwmon_temp_celsius{chip="hwmon4",sensor="temp1"} 55`; `sensor="temp2"` → `54`; `node_bcache_cache_available_percent` → `100` | seen |
| [OpenTelemetry general semantic conventions](https://opentelemetry.io/docs/specs/semconv/general/metrics/) | 4 | `Cel`, `s`, `ms`, `By`, `MiBy`, `1`, `{request}`, `{packet}`; names SHOULD NOT encode unit when metadata has it | docs |
| [OTel metrics API](https://opentelemetry.io/docs/specs/otel/metrics/api/#instrument-unit), [data model](https://opentelemetry.io/docs/specs/otel/metrics/data-model/) | 4 | `unit` is optional, case-sensitive ASCII; metric stream `unit` is identifying; `ms` vs `s` can conflict | docs |
| [OTel HTTP](https://opentelemetry.io/docs/specs/semconv/http/http-metrics/) / [system conventions](https://opentelemetry.io/docs/specs/semconv/system/system-metrics/) | 4 | `http.server.request.duration` → `s`; `system.cpu.time` → `s`; `system.cpu.physical.count` → `{cpu}`; `system.cpu.utilization` → `1` | docs |
| [OTel hardware temperature](https://opentelemetry.io/docs/specs/semconv/hardware/temperature/) | 4 | `hw.temperature` / `hw.temperature.limit` → `Cel`; `hw.limit_type`: `low.critical`, `high.critical` | docs |
| [StatsD metric types](https://github.com/statsd/statsd/blob/master/docs/metric_types.md), [namespacing](https://github.com/statsd/statsd/blob/master/docs/namespacing.md) | 2,4,5 | `glork:320\|ms`; `gorets:1\|c`; `gaugor:333\|g`; `uniques:765\|s`; Graphite `stats.timers.$KEY.mean_$PCT` | docs |
| [Prometheus StatsD exporter](https://github.com/prometheus/statsd_exporter/blob/master/README.md) | 2,4 | StatsD timers `ms` → Prometheus seconds; `h`/`d` not converted; `test.web-server.foo.bar` → `test_web_server_foo_bar` | docs |
| [collectd naming](https://github.com/collectd/collectd/wiki/Naming-schema), [types.db](https://github.com/collectd/collectd/blob/main/src/types.db.pod) | 2,4,5 | `leeloo/cpu-0/cpu-idle`, `alyja/memory/memory-used`; `duration seconds:GAUGE:0:U`; `temperature value:GAUGE:U:U` | docs |
| [collectd sensor source](https://raw.githubusercontent.com/collectd/collectd/main/src/sensors.c) | 4 | `hw.temperature` `.unit="Cel"`; `hw.fan.speed` `.unit="rpm"`; `hw.humidity` `.unit="1"`; humidity divided by 100 | seen |
| [collectd CSV writer](https://raw.githubusercontent.com/collectd/collectd/main/src/csv.c), [types](https://raw.githubusercontent.com/collectd/collectd/main/src/types.db) | 2,5 | Header `epoch` plus data-source names: `value`, `read`, `write`, `seconds`; `percent value:GAUGE:0:100.1` | seen |
| [Telegraf sensors](https://github.com/influxdata/telegraf/blob/master/plugins/inputs/sensors/README.md) | 2,3,5 | OpenBSD tag `unit=degC` / `Hz` / `VDC` / `%` / `secs`; field `value=36`, `27.8`; Linux `temp_input=29`, `temp_crit_hyst=65` | docs |
| [Telegraf CPU](https://github.com/influxdata/telegraf/blob/master/plugins/inputs/cpu/README.md), [CSV serializer](https://docs.influxdata.com/telegraf/v1/data_formats/output/csv/) | 2,5 | `usage_idle=98.5`, `usage_user=1.2`; documented percent; header `timestamp,name,host,usage_idle,usage_user` | docs |
| [Telegraf Prometheus serializer](https://github.com/influxdata/telegraf/blob/master/plugins/serializers/prometheus/README.md) | 2,5 | Measurement + field becomes `cpu_time_guest`, `cpu_time_system`; `prometheus_string_as_label=false` discards strings | docs |
| [Grafana inspector](https://grafana.com/docs/grafana/latest/visualizations/panels-visualizations/panel-inspector/), [CSV implementation](https://github.com/grafana/grafana/blob/main/packages/grafana-data/src/utils/csv.ts), [tests](https://github.com/grafana/grafana/blob/main/public/app/features/inspector/utils/download.test.ts) | 1,2,4,5 | CSV header `"time","name","value"`; row `100,Åäö中文العربية,1`; formatting can embed units, but the default header exports names, not field `unit` metadata | docs/seen |
| [Grafana standard options](https://grafana.com/docs/grafana/latest/visualizations/panels-visualizations/configure-standard-options/), [Prometheus editor](https://grafana.com/docs/grafana/latest/datasources/prometheus/query-editor/) | 1,2,4 | Panel `Unit`, `Display name`; legend `Error rate %`, `{{instance}}`; example explicitly multiplies ratio by `100` | docs |

## Unit columns

Only Telegraf’s OpenBSD sensor tag `unit` is an observed separate per-row unit field: `degC`, `Hz`, `RPM`, `VDC`, `%`, `secs`; omitted for drive/indicator/generic integer sensors. Telegraf CSV keeps this tag as `unit` by default, or `tag_unit` with `csv_column_prefix=true`. Prometheus `unit` is a metadata object property, not a query-result column; examples are blank. OTel `unit` is metric-level metadata; OpenMetrics `UNIT` is a family directive, not a column. Collectd `unit` is a metric-family property, not a CSV column; its CSV columns are generic data-source names.

## False positives

StatsD `s` is a set (vs seconds); `g` is gauge (vs grams); `ms` is timer type (not gauge value). Prometheus `le="0.05"` / `quantile="0.95"` are boundaries, not unit columns; `up` is a boolean-like metric. Telegraf `status` (`OK`, `WARNING`), `state` (`On`, `Off`), `type` (`temp`, `drive`) are not units; collectd `U` means unbounded, and `value` is a generic field name. Grafana `Value` is generic and `time` is a timestamp. The `unit` field in Telegraf can legitimately mix units, so it must not be interpreted as a table-wide unit.

## Temperatures and surprises

Prometheus recommends `celsius` (Kelvin acceptable); fixture `node_hwmon_temp_celsius` emits bare `55`/`54`. OTel uses `Cel`; collectd’s new sensor family also uses `Cel`; Telegraf OpenBSD uses `degC` (`36`, `27.8`). Linux Telegraf names `temp_input`, `temp_crit`, `temp_crit_hyst`; `hyst` is a threshold, not an explicitly marked temperature difference. No convention above explicitly marks a temperature delta. `°K`/Fahrenheit were not seen; Prometheus docs prefer Celsius.

- [OTel–Prometheus compatibility](https://opentelemetry.io/docs/specs/otel/compatibility/prometheus_and_openmetrics/) maps `seconds`↔`s`, `celsius`↔`Cel`, `bytes`↔`By`, `percent`↔`%`; it drops `{packet}` annotations and should add unit suffixes when exporting. OpenMetrics 1.0 requires a nonempty unit to be the metric-name suffix.
- Prometheus API numeric samples are quoted strings, including `"1"`; timestamps are Unix seconds. Grafana CSV uses field display names and may output formatted strings, e.g. test `1589455688623` → `2020-05-14 11:28:08`; raw values and formatted values can differ.
