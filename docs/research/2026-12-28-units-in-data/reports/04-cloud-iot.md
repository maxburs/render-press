# Cloud IoT services and digital twins: unit placement

## Sources

Categories: **1** in values, **2** in names, **3** separate column/field per row, **4** external metadata, **5** nowhere. A field attached to a nested value is noted separately from a flat table column. Samples below are public examples or simulated data, not production telemetry.

| Dataset/API/format | Where | Exact names and sample values | Evidence |
|---|---|---|---|
| [AWS SiteWise measurement](https://docs.aws.amazon.com/iot-sitewise/latest/userguide/measurements.html) / [asset property API](https://docs.aws.amazon.com/iot-sitewise/latest/APIReference/API_AssetProperty.html) | 2,4 | `name`: `"Temperature C"`; `unit`: `"Celsius"`, `"Newtons"`, `"RPM"`; `unit` optional | **seen** |
| [AWS SiteWise transforms](https://docs.aws.amazon.com/iot-sitewise/latest/userguide/transforms.html) | 2,4 | `Temperature_C`, `Temperature_F`; formula `Temperature_F = 9/5 * Temperature_C + 32` | **seen** |
| [AWS SiteWise latest value API](https://docs.aws.amazon.com/iot-sitewise/latest/APIReference/API_GetAssetPropertyValue.html) | 5 in response; 4 via separate property definition | `propertyValue.value.doubleValue`, `propertyValue.quality`: placeholders `number`, `"string"`; no unit in response | **seen** |
| [AWS IoT Core → Timestream](https://docs.aws.amazon.com/timestream/latest/developerguide/IOT-Core.html) | 5 (possibly 2 for `temperature` as quantity, not scale) | `temperature`: `24.04`; `humidity`: `43.605`; `pressure`: `101082`; `rssi`: `-88`; `battery`: `3007`. Rule maps `temperature` to measure name `temp` via `AS` | **seen** |
| [Azure IoT Hub Python quickstart](https://raw.githubusercontent.com/Azure-Samples/azure-iot-samples-python/master/iot-hub/Quickstarts/simulated-device/SimulatedDeviceAsync.py) | 5 | `temperature`: base `20.0`, plus random `0–15`; `humidity`: base `60`, plus random `0–20`; `temperatureAlert`: `"true"`, `"false"` (application property) | **seen** |
| [Azure DTDL v2 Thermostat model](https://raw.githubusercontent.com/Azure/opendigitaltwins-dtdl/master/DTDL/v2/samples/Thermostat.json) | 4 | `temperature`, `targetTemperature`, `maxTempSinceLastReboot`: each has `unit`: `"degreeCelsius"`; `maxTemp`, `minTemp`, `avgTemp`: plain `double`, no unit | **seen** |
| [Azure DTDL v3 quantitative types](https://raw.githubusercontent.com/Azure/opendigitaltwins-dtdl/master/DTDL/v3/DTDL.quantitativeTypes.v1.md) | 4 | `unit`: `"degreeCelsius"`, `"degreeFahrenheit"`, `"kelvin"`; `"millibar"`, `"percent"`, `"metrePerSecond"`; numeric `schema` required | **seen** |
| [Azure Data Explorer historical CSV](https://raw.githubusercontent.com/Azure/ADXIoTAnalytics/main/config/Thermostat_January2022.csv) / [schema and extraction](https://raw.githubusercontent.com/Azure/ADXIoTAnalytics/main/config/configDB.kql) | 5 | `Temp`: `"59.6"`, `"69.1"`; `Humidity`: `"56.9"`, `"67.3"`; `BatteryLevel`: `"53"`, `"39"`. No unit column; KQL maps `telemetry.temp` to `Temp` | **seen** |
| [Google Cloud IoT Arduino ESP8266 sample](https://raw.githubusercontent.com/GoogleCloudPlatform/google-cloud-iot-arduino/master/examples/Esp8266-lwmqtt/esp8266_mqtt.h) | 1 | `getDefaultSensor()`: `"Wifi: " + String(WiFi.RSSI()) + "db"`; exact literals `"Wifi: "`, `"db"`; numeric RSSI varies | **seen** |
| [Google IoT Nirvana city fixture](https://raw.githubusercontent.com/indragmx/GoogleCloudPlatform/main/examples/iot-nirvana/common/src/main/resources/cities.json) / [BigQuery schema](https://raw.githubusercontent.com/indragmx/GoogleCloudPlatform/main/examples/iot-nirvana/pipeline/src/main/java/com/google/cloud/demo/iot/nirvana/pipeline/MessageToTableRow.java) | 5 | `avgTemperature`: `"18"`, `"23"`, `"-1"`; output `Temperature` is BigQuery `STRING`, with no unit; mirror of a sample with Google Inc. copyright | **seen** |
| [Eclipse Ditto Features](https://eclipse.dev/ditto/basic-feature.html) | 3 (nested sibling field), 5 in another example | `properties.value`: `23.5`; `properties.unit`: `"Celsius"`; another example has `properties.temperature`: `21.5` with no unit | **seen** |
| [Eclipse Ditto WoT example](https://eclipse.dev/ditto/basic-wot-integration-example.html) | 4 | action input `unit`: `"time:seconds"`; `title`: `"Duration in seconds"`, `type`: `"integer"` | **seen** |
| [FIWARE NGSI-LD CRUD tutorial](https://raw.githubusercontent.com/FIWARE/tutorials.CRUD-Operations/NGSI-LD/README.md) | 3 (nested sibling metadata), 5 in simplified responses | `temperature.value`: `25`, `21`, `27`; `temperature.unitCode`: `"CEL"`; `batteryLevel.value`: `0.9`, `0.8`; `batteryLevel.unitCode`: `"C62"`. `format=simplified` returns bare `temperature`: `25` without unit | **seen** |
| [Smart Data Models Device NGSI-LD CSV](https://raw.githubusercontent.com/smart-data-models/dataModel.Device/master/Device/examples/example-normalized.jsonld.csv) | 3 | `batteryTemperature__value`: `"34.1"`; `batteryTemperature__unitCode`: `"CEL"`; `batteryLevel__value`: `"0.75"` (no unit) | **seen** |
| [Smart Data Models WeatherObserved NGSI-LD JSON](https://raw.githubusercontent.com/smart-data-models/dataModel.Weather/master/WeatherObserved/examples/example-normalized.jsonld) / [CSV](https://raw.githubusercontent.com/smart-data-models/dataModel.Weather/master/WeatherObserved/examples/example-normalized.jsonld.csv) | 5 (temperature) | `temperature.value`: `3.3`; CSV `temperature__value_`: `"3.3"`; no temperature unit in either; `relativeHumidity.value`: `1` | **seen** |

## Unit columns / fields

- Exact: `unit` (SiteWise, DTDL, Ditto; arbitrary text in SiteWise, structured vocabulary in DTDL, `"Celsius"` in Ditto); `unitCode` (NGSI-LD, code strings `"CEL"`, `"C62"`); flattened `batteryTemperature__unitCode` (CSV).
- No `units`, `uom`, `UNIT_MEASURE`, `unit_desc` or `valueuom` seen in this slice. No blank unit observed; SiteWise explicitly allows omission. Ditto’s `unit` is a property convention, not a built-in typed field.

## False positives and temperatures

- AWS IoT Core `measure_name`/rule alias `temp` are **measure identifiers**, not units; `temperature` and `humidity` are quantities. AWS `rssi` and `battery` have no unit in the sample. Azure `temperatureAlert` is `"true"`/`"false"`, not a unit field. Ditto’s `unit` could be application-defined; FIWARE `deviceCategory__value__0` = `"sensor"` and `controlledProperty__value__1` = `"temperature"` are categorical, not units (sources above).
- No in-slice `sex`/size/country-code collision seen; FIWARE Weather’s `address__value__addressCountry_` = `"ES"` is a country code, not an example of a known unit from the proposal. `C62` in FIWARE is a code, not a symbol; it is used for battery level `0.9`/`0.8`.
- Scales explicitly seen: `Temperature C`/`Temperature_C`/`Temperature_F`, `degreeCelsius`/`degreeFahrenheit`/`kelvin`, `"Celsius"`, `"CEL"`. Generic `temperature`, `Temp`, `temp` and `avgTemperature` often omit scale. No `°K` or explicit delta-temperature unit seen. AWS transforms distinguish Celsius vs Fahrenheit; DTDL `minTemp`/`maxTemp` are extrema without unit, not marked differences. The NGSI-LD tutorial explicitly describes `25`/`"CEL"` as `25°C`.

## Surprising

- The same FIWARE API can expose a unit in normalized output and silently discard it in `format=simplified`. The actual flattened Smart Data Models CSV exports `batteryTemperature__unitCode`, not `unit`.
- In this slice, model metadata and nested sibling fields dominate explicit unit placement; plain telemetry and CSV often omit it. The one literal inline unit seen is Google Arduino’s lowercase `"db"` (not `dB`). This is a qualitative observation, not a frequency estimate for all IoT data.
