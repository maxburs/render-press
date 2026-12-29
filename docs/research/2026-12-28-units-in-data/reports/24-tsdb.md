# Time-series databases and query output

## Sources

`seen` = fetched actual data/API; `docs` = official documentation/sample output; `5` = not stated in the output. Values are quoted verbatim.

| Dataset/API/format | Units | Exact column/field names | Sample values | Evidence |
|---|---|---|---|---|
| [InfluxDB annotated CSV](https://docs.influxdata.com/influxdb/v2/reference/syntax/annotated-csv/) | 1, 2, 4, 5 | `_field`, `_value`, `#datatype`, `dur` | `_field=mem`, `_value=15.43`; `1ms`, `2us` | docs |
| [InfluxDB schema/line protocol](https://docs.influxdata.com/influxdb/v2/write-data/best-practices/schema-design/) | 2, 5 | `humidity`, `temperature`, `temp` | `humidity=35.0658`, `temperature=21.667`; `temp=50.1` | docs |
| [Home Assistant InfluxDB](https://www.home-assistant.io/integrations/influxdb/) / [writer source](https://raw.githubusercontent.com/home-assistant/core/dev/homeassistant/components/influxdb/__init__.py) | 2, 3, 4 | `unit_of_measurement`, `value`, `_measurement`, `entity_id` | `"°C"`, `"%"`; `value` is numeric | docs |
| [Telegraf sensors](https://docs.influxdata.com/telegraf/v1/input-plugins/sensors/) | 2, 3, 5 | `unit`, `type`, `value`, `temp_input`, `temp_crit_hyst`, `state` | `unit=degC`, `unit=Hz`, `unit=VDC`; Linux `temp_input=29` | docs |
| [Telegraf temperature plugin](https://docs.influxdata.com/telegraf/v1/input-plugins/temp/) | 2, 4 | `sensor`, `temp` | `temp=100`, `sensor=coretemp_physicalid0_input`; docs say `celsius` | docs |
| [Telegraf CPU](https://docs.influxdata.com/telegraf/v1/input-plugins/cpu/) | 2, 4 | `usage_user`, `usage_idle`, `time_user` | `usage_user=25.000000002273737`, `usage_idle=68.7500000181899`; docs say percent | docs |
| [Timescale/Tiger energy](https://www.tigerdata.com/docs/learn/tutorials/analyze-energy-consumption) | 2, 4, 5 | `type_id`, `value`, `kwh_day_by_day`, `kwh_hour_by_hour` | `type_id=5`; `23.1`, `19.5` | docs |
| [Timescale/Tiger NYC taxi](https://www.tigerdata.com/docs/learn/tutorials/analyze-transport-data) | 5 | `trip_distance`, `fare_amount`, `total_amount`, `rate_code`, `num_trips` | `num_trips=2266401`, `54832`; distance/fare units unstated | docs |
| [Timescale/Tiger conditions](https://www.tigerdata.com/docs/build/how-to/your-first-hypertable) | 5 | `temperature`, `humidity` | `22.1`, `22.3`; `45.0`, `44.8` | docs |
| [QuestDB demo trades](https://demo.questdb.io/exec?query=select%20*%20from%20trades%20limit%202) | 2, 5 | `symbol`, `side`, `price`, `amount` | `ETH-USD`, `BTC-USD`; `2615.54`, `39269.98` | seen |
| [QuestDB demo trips](https://demo.questdb.io/exec?query=select%20*%20from%20trips%20limit%202) | 5 | `trip_distance`, `fare_amount`, `total_amount`, `payment_type` | `0.9`, `1.3`; `Cash` | seen |
| [VictoriaMetrics concepts](https://docs.victoriametrics.com/victoriametrics/keyconcepts/) / [Prometheus naming](https://prometheus.io/docs/practices/naming/) | 2 | `__name__`, `request_duration_seconds_sum`, `process_resident_memory_anon_bytes` | `0.5` for a duration; `celsius`, `kelvin` (documented base units) | docs |
| [VictoriaMetrics Influx import/export](https://docs.victoriametrics.com/victoriametrics/integrations/influxdb/) | 2, 5 | `__name__`, `values`, `timestamps` | `measurement1_field1`, `123`; `measurement1_field2`, `1.23` | docs |
| [Graphite render API](https://graphite.readthedocs.io/en/latest/render_api.html) / [tags](https://graphite.readthedocs.io/en/latest/tags.html) | 2, 5 | `target`, `datapoints`, `name`, `rack` | `entries`, `1.0`; `disk.used`, `a1`, `b2` | docs |
| [OpenTSDB query](https://opentsdb.net/docs/build/html/api_http/query/index.html) | 2, 5 | `metric`, `tags`, `dps` | `tsd.hbase.puts`, `25595461080`; `sys.cpu.0` | docs |
| [OpenTSDB time-series metadata](https://opentsdb.net/docs/build/html/api_http/uid/tsmeta.html) | 4 | `units`, `dataType` | `Mbps`; example response has `units: ""`, `dataType: "absolute"` | docs |
| [Kusto StormEvents CSV](https://kustosamples.blob.core.windows.net/samplefiles/StormEvents.csv) | 5 | `DamageProperty`, `DamageCrops`, `BeginLat`, `BeginLon`, `State` | `0`, `2000`; `35.52`, `-81.63`; `NORTH CAROLINA` | seen |
| [Kusto/AzureMetrics](https://learn.microsoft.com/en-us/azure/azure-monitor/reference/tables/azuremetrics) / [queries](https://learn.microsoft.com/en-us/azure/azure-monitor/reference/queries/azuremetrics) | 2, 3 | `UnitName`, `MetricName`, `Average`, `Total`, `TimeGrain` | `Seconds`, `Percent`, `Bytes`; `PT1M`, `cpu_percent` | docs |
| [Kusto/Perf](https://learn.microsoft.com/en-us/azure/azure-monitor/reference/queries/perf) | 2, 3 | `CounterName`, `CounterValue`, `InstanceName` | `% Processor Time`, `Free Megabytes`, `cpuUsageNanoCores` | docs |
| [Azure Monitor Metrics REST](https://learn.microsoft.com/en-us/rest/api/monitor/metrics/list?view=rest-monitor-2023-10-01) | 4 | `unit`, `name.value`, `average` | `Count`, `Bytes`; `BlobCount`, `BlobCapacity` | docs |

## Unit columns

- `unit_of_measurement`: Home Assistant default uses it as the **measurement name** (`"°C"`, `"%"`), not a field; when `measurement_attr` is overridden it can instead be a field, string `unit_of_measurement_str` for nonnumeric units. It can be explicitly promoted to a tag via `tags_attributes`.
- `unit`: Telegraf OpenBSD tag; `degC`, `Hz`, `RPM`, `VDC`, `%`, `secs`; omitted for drive/indicator and generic integers. Azure REST `unit` is outside the table: `Count`, `Bytes`.
- `units`: OpenTSDB time-series metadata, not a query-result column; example `Mbps`, blank in sample response.
- `UnitName`: AzureMetrics; docs list `Seconds`, `Percent`, `Bytes`. It is not `unit`/`units` exactly, and contains **words**, not symbols.
- `CounterName` is a metric identifier, not a dedicated unit column; it embeds `%`, `Megabytes`, `MBytes`, `NanoCores`.

## False positives and temperatures

- Telegraf `type=temp`, `state=On/Off/online/failed` and `status=OK/WARNING/CRITICAL/UNKNOWN` are not units; `temp1` is a sensor identifier/index, not a temperature unit. `temp_crit_hyst=65` is a hysteresis threshold, not an explicitly marked temperature difference; no `Δ`/`°K` observed. OpenBSD `timedelta` is time, not temperature.
- Graphite `rack=a1/b2`, `datacenter=dc1/dc2`; Quest `side=buy/sell`, `payment_type=Cash`; Kusto `State=NORTH CAROLINA`; Influx `#datatype=duration` and `#default=mean` are not unit columns. OpenTSDB `tags.host` is not units.
- `temperature`/`temp` alone in Influx/Timescale gives no temperature scale; Telegraf explicitly documents Celsius and spells it `degC` on OpenBSD. Home Assistant uses literal `°C`. Prometheus prefers `celsius`, permits `kelvin` for special cases. No explicit temperature-difference convention seen.

## Surprises

- Influx annotated CSV's `1ms`/`2us` are **duration values**; numeric fields use bare numbers. Flux often puts a field key in `_field` and its value in `_value`; an output-wide `_value` cannot imply a single unit.
- In Timescale energy data, the view name `kwh_day_by_day` carries unit; the returned column is merely `value`. OpenTSDB explicitly separates `units` from normal query output. AzureMetrics puts unit in a per-row column named `UnitName`.
- This slice favors units in names, words in metadata, or no explicit unit; unit-bearing values were exceptional (`1ms`/`2us`). Not a prevalence estimate across the world.
