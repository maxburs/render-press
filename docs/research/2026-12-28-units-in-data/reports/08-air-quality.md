# Air quality: where units live

## Sources

`1` = in value; `2` = name; `3` = separate column/field; `4` = external metadata; `5` = nowhere. **seen** = fetched actual data; **docs** = fetched documentation/schema; **unverified** = secondary source.

| Dataset/API/format | Where | Exact names | Sample values as shown | Evidence |
|---|---|---|---|---|
| [OpenAQ v2 measurements / CSV implementation](https://github.com/openaq/openaq-api/blob/fix/v2-country/openaq_fastapi/openaq_fastapi/routers/measurements.py) | 3 | `unit`, `parameter`, `value`; `preferredUnit` in [parameters schema](https://github.com/openaq/openaq-api/blob/fix/v2-country/openaq_fastapi/openaq_fastapi/models/responses.py) | `µg/m³`, `ppm` in [secondary format documentation](https://github.com/Nathan-Omenge/Open-AQ-Dataset/blob/master/README.md) | **unverified** for sample values; official implementation confirms names; live endpoint: HTTP 410, retired |
| [OpenAQ v3 parameters](https://docs.openaq.org/resources/parameters) | 3 | `units`, `name`, `displayName` | `µg/m³`, `pm25`, `PM2.5` | **docs** (official example) |
| [OpenAQ v3 measurements](https://docs.openaq.org/resources/measurements) | 3 | `parameter.units`, `value` | `ppm`, `0.043` | **docs** (official example); API without key returned 401 |
| [OpenAQ S3 archive, actual gzip CSV](https://openaq-data-archive.s3.amazonaws.com/records/csv.gz/locationid=2178/year=2023/month=02/location-2178-20230222.csv.gz) | 3 | `units`, `parameter`, `value` | `µg/m³`, `14.0`, `4.0` | **seen**; decompressed; [schema](https://docs.openaq.org/aws/about) inconsistently calls it `unit` in prose but `units` in example and [Athena DDL](https://docs.openaq.org/aws/athena-guide) |
| [EPA AQS hourly ozone CSV](https://aqs.epa.gov/aqsweb/airdata/hourly_44201_2024.zip) | 3 | `Units of Measure`, `Sample Measurement` | `Parts per million`, `0.062`, `0.029` | **seen** (CSV inside ZIP) |
| [EPA AQS hourly temperature CSV](https://aqs.epa.gov/aqsweb/airdata/hourly_TEMP_2024.zip) | 3 | `Units of Measure`, `Parameter Name`, `Sample Measurement` | `Degrees Fahrenheit`, `Outdoor Temperature`, `38.8` | **seen** |
| [EPA AQS daily ozone CSV](https://aqs.epa.gov/aqsweb/airdata/daily_44201_2024.zip) | 3 | `Units of Measure`, `Arithmetic Mean`, `AQI` | `Parts per million`, `0.024706`, `28` | **seen**; same unit column in [annual CSV](https://aqs.epa.gov/aqsweb/airdata/annual_conc_by_monitor_2024.zip) |
| [EPA AQS unit reference CSV](https://aqs.epa.gov/aqsweb/documents/codetables/units.csv) | 3 | `Unit Code`, `Units` | `Degrees Centigrade`, `Degrees Kelvin`, `No Units` | **seen** |
| [AirNow reporting-area file](https://files.airnowtech.org/airnow/today/reportingarea.dat) | 4/5 | No header; pipe-separated records; pollutant and index appear positionally | `PM2.5`, `19`, `Good` | **seen**; [FAQ](https://docs.airnowapi.org/faq) calls it `reportingarea.dat`; AQI is external [index definition](https://docs.airnowapi.org/aq101) |
| [AirNow hourly observations fact sheet](https://files.airnowtech.org/airnow/docs/HourlyAQObsFactSheet.pdf) | 3 | `PM25_Unit`, `OZONE_Unit`, `NO2_Unit`, `CO_Unit`, `SO2_Unit`, `PM10_Unit` | `UG/M3`, `PPB`, `3.7` | **docs**; official sample; [searchable PDF](https://s3-us-west-1.amazonaws.com/files.airnowtech.org/airnow/docs/HourlyAQObsFactSheet.pdf) |
| [EEA E1a/E2a Parquet schema](https://eeadata.github.io/AQ.Documentation.AggregationGuide/chapters/02_raw_data.html) | 3 | `Unit`, `Value`, `Pollutant`, `AggType` | `µg/m³`, `mg/m³`, `hour` | **docs**; official EEA guide; [dataset index](https://www.eea.europa.eu/en/datahub/datahubitem-view/3b390c9c-f321-490a-b25a-ae93b2ed80c1) |
| [PurpleAir API data fields](https://api.purpleair.com/api_data.js) | 4 | `temperature`, `temperature_a`, `temperature_b`, `humidity`, `pressure`; `pm2.5` in stats | `F`, `%`, `µg/m³` (documented; not embedded) | **docs**; API implementation documentation, not live keyed data |
| [Sensor.Community live SDS011 API](https://data.sensor.community/airrohr/v1/filter/type=SDS011) | 4 | `value_type`, `value`; `P1`, `P2` | `P1`=`15.60`, `P2`=`10.90` | **seen**; `value_type` is a measurement type, not a unit |
| [Sensor.Community live BME280 API](https://data.sensor.community/airrohr/v1/filter/type=BME280) | 4 | `value_type`, `value`; `temperature`, `humidity`, `pressure`, `pressure_at_sealevel` | `temperature`=`10.14`, `humidity`=`72.24`, `pressure`=`100280.13` | **seen**; [export schema](https://github.com/opendata-stuttgart/feinstaub-api/blob/master/feinstaub/sensors/management/commands/export_as_csv.py) uses names without units |
| [Sensor.Community firmware format](https://github.com/opendata-stuttgart/meta/wiki/EN-data-format-description) | 2/4 | `SDS_P1`, `SDS_P2`, `BME280_pressure`, `min_micro`, `max_micro` | `26.83`, `243`, `27694` | **docs**; wiki explicitly says pressure is `Pa`; the latter two are microseconds |
| [IQAir/AirVisual API](https://api-docs.iqair.com/) | 4 | `units.p2`, `units.p1`, `units.o3`, `units.n2`, `units.s2`, `units.co`; `tp`, `tp_min`, `heatIndex` | `ugm3`, `ppb`, `ppm`; `tp`=`36` | **docs** (official response example; API requires key) |
| [UK DEFRA UK-AIR site data](https://uk-air.defra.gov.uk/data/site-data?f_site_id=MY1&view=last_hour) | 3 | `Unit`, `Measurement`, `Pollutant` | `µg/m3`, `mg/m3`, `µg/m3 (Ref.eq)` | **seen**; latest public HTML table; also `µg/m3 (BAM)` |

## Unit columns

Exact names found: `unit`, `units`, `Units of Measure`, `Units`, `Unit`, `Unit Code` (codes, not symbols), `PM25_Unit`, `OZONE_Unit`, `NO2_Unit`, `CO_Unit`, `SO2_Unit`, `PM10_Unit`, and IQAir’s nested `units` object keyed by pollutant. Values include symbols, English words, and codes such as `UG/M3`, `PPB`, `ugm3`, `ppm`. EPA’s `Units` also contains `No Units`. PurpleAir and Sensor.Community do not provide a separate unit field in the examined responses. The exact-name heuristic would miss EPA’s plural `Units of Measure`, `Unit` is supported case-insensitively only, and AirNow’s suffixed names; it would see OpenAQ v2 `unit`, S3 `units`, and EEA `Unit` when normalizing case.

## False positives

AirNow `NO2` is nitrogen dioxide, not a unit; EPA `POC` is Parameter Occurrence Code, and `Method Type`=`FEM` is not Fahrenheit. Sensor.Community `P1`/`P2` are pollutant selectors (PM10/PM2.5); `pin`=`1`/`11` identifies device pins. EEA `Validity` and `Verification` are flags, not units. DEFRA `Period`=`Hourly` and `Unit`=`µg/m3 (BAM)` mixes unit and method. IQAir `ic`=`01n` is a weather icon; `mainus`/`maincn`=`p1` are pollutant selectors, not units.

## Temperatures

EPA spells `Degrees Fahrenheit`, `Degrees Centigrade`, `Degrees Kelvin`; distinct codes `116`=`Temp Difference, Centigrade` and `117`=`Temp Difference, Fahrenheit` explicitly mark differences. PurpleAir docs say housing temperature is `F`, not ambient, and may be null; Sensor.Community uses `temperature`/`BME280_temperature`, no suffix; IQAir uses `tp`, `tp_min`, `heatIndex`, explicitly Celsius in docs, no unit in values. No difference convention seen in the latter three.

## Surprises

- In the examined formats, values were generally bare; row-wise units are common, not universal. No representative prevalence estimate is implied.
- OpenAQ v3’s [latest endpoint](https://docs.openaq.org/resources/latest) returns `value` and `sensorsId`, but omits units; join the sensor/parameter metadata.
- IQAir notes CO can vary between `µg/m3` and `ppm`; PM2.5/PM10 always `µg/m3`. Its `units` object is per pollutant, not per row.
- EPA [file documentation](https://aqs.epa.gov/aqsweb/airdata/FileFormats.html) says submitted units are converted to standard units; the reference table separately enumerates `0 C`, `21.1C` and `25 C` concentration conditions.
