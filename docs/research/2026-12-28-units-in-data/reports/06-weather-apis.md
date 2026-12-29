# Commercial and free weather APIs: where units live

## Sources

`seen` = fetched actual data; `docs` = official published example/schema (not a live keyed call). `2` = name, `3` = separate field/column (nested fields are noted), `4` = metadata/schema, `5` = not in data.

| Dataset/API/format | Where | Exact names and quoted sample values | Evidence |
|---|---|---|---|
| [Open-Meteo forecast JSON](https://api.open-meteo.com/v1/forecast?latitude=52.52&longitude=13.41&hourly=temperature_2m,relative_humidity_2m,wind_speed_10m&forecast_days=1) | 4 | `hourly_units`: `temperature_2m:"°C"`, `relative_humidity_2m:"%"`, `wind_speed_10m:"km/h"`; `temperature_2m:4.4` | seen |
| [Open-Meteo forecast CSV](https://api.open-meteo.com/v1/forecast?latitude=52.52&longitude=13.41&hourly=temperature_2m,relative_humidity_2m,wind_speed_10m&forecast_days=1&format=csv) | 2 | `temperature_2m (°C)`: `4.4`; `relative_humidity_2m (%)`: `78`; `wind_speed_10m (km/h)`: `14.1` | seen |
| [OpenWeatherMap current JSON](https://openweathermap.org/api/current) | 5 | `main.temp:298.48`, `main.feels_like:298.74`, `main.humidity:64`; units only in request/docs: Kelvin default, metric °C, imperial °F | docs |
| [OpenWeatherMap current XML](https://openweathermap.org/api/current) | 3/4 | `temperature unit="kelvin"`, `humidity unit="%"`, `pressure unit="hPa"`; `precipitation unit="1h"` | docs |
| [Weatherbit current](https://www.weatherbit.io/api/weather-current) | 5 | `temp:24.8`, `app_temp:24.5`, `rh:42`; docs say `C`, `%`; default metric, `I/M/S` request options | docs |
| [Weatherbit daily forecast](https://www.weatherbit.io/api/weather-forecast-16-day) | 5 | `max_temp:25.5`, `min_temp:15.2`, `high_temp:25.5`; docs say `C` by default | docs |
| [Weatherbit energy](https://www.weatherbit.io/api/weather-energy) | 4 | `threshold_units:"C"`, `threshold_value:18.33`, `data[].cdd:12.2` | docs |
| [Tomorrow.io realtime](https://docs.tomorrow.io/reference/realtime-weather), [field descriptors](https://docs.tomorrow.io/reference/weather-data-layers) | 4/5 | `temperature:1.88`, `temperatureApparent:-0.69`, `humidity:96`; descriptors: `"Celcius"` (sic), `"Fahrenheit"`, `"%"` | docs |
| [Visual Crossing Timeline JSON](https://weather.visualcrossing.com/VisualCrossingWebServices/rest/services/timeline/London,UK/2025-01-01?unitGroup=metric&include=days&elements=datetime,tempmax,tempmin,temp,humidity) | 5 | `tempmax:12.6`, `tempmin:5.8`, `temp:9.6`; request `unitGroup=metric` | seen |
| [Visual Crossing Timeline CSV](https://weather.visualcrossing.com/VisualCrossingWebServices/rest/services/timeline/London,UK/2025-01-01?unitGroup=metric&include=days&elements=datetime,tempmax,tempmin,temp,humidity&contentType=csv) | 5 | `tempmax:12.6`, `tempmin:5.8`, `humidity:83.5`; plain headers, no units | seen |
| [Meteostat point daily JSON](https://meteostat.net/docs/api/point/daily) | 5 | `tavg:11.4`, `tmin:7.8`, `tmax:12.8`; `units` request is metric/imperial/scientific | docs |
| [Meteostat station daily CSV](https://data.meteostat.net/daily/2024/10637.csv.gz), [schema](https://meteostat.net/docs/parameters) | 5 | `temp:7.3`, `tmin:6.0`, `tmax:8.5`; fixed `°C`; `temp_source:"dwd_daily"` | seen |
| [WeatherAPI.com current](https://www.weatherapi.com/), [schema](https://www.weatherapi.com/docs/realtime-api/) | 2 | `temp_c:9.2`, `feelslike_c:6.8`, `wind_kph:17.6`; schema also `temp_f`, `feelslike_f`, `wind_mph` | docs |
| [wttr.in JSON](https://wttr.in/London?format=j1) | 2 | `temp_C:"6"`, `temp_F:"44"`, `precipMM:"0.0"`; `maxtempC`, `maxtempF` daily | seen |
| [wttr.in terminal](https://wttr.in/London?m&format=%25t), [default](https://wttr.in/London?format=%25t) | 1 | `+6°C` (metric), `+44°F` (default as fetched); no columns | seen |
| [Pirate Weather JSON](https://docs.pirateweather.net/en/latest/API/response-example/), [units](https://docs.pirateweather.net/en/latest/API/) | 4/5 | `flags.units:"ca"`, `currently.temperature:-5.9`, `currently.humidity:0.84`; temperatures °C for `ca` | docs |
| [NWS observations](https://api.weather.gov/stations/KTOP/observations/latest) | 3/4 | `temperature:{unitCode:"wmoUnit:degC",value:4}`, `windSpeed:{unitCode:"wmoUnit:km_h-1",value:7.416}`, `windGust:{unitCode:"wmoUnit:km_h-1",value:null}` | seen |
| [NWS period forecast](https://api.weather.gov/gridpoints/TOP/31,80/forecast), [SI variant](https://api.weather.gov/gridpoints/TOP/31,80/forecast?units=si) | 1,3,4 | `temperatureUnit:"F"` / `"C"`; `temperature:49` / `9`; `windSpeed:"5 mph"` / `"10 km/h"` | seen |
| [NWS grid forecast](https://api.weather.gov/gridpoints/TOP/31,80) | 3/4 | `temperature.uom:"wmoUnit:degC"`; `temperature.values[0].value:2.2222222222222223`; `elevation:{unitCode:"wmoUnit:m",value:456.8952}` | seen |

Across these 19 formats/endpoints (not a market-wide sample), 2 embed units in values, 3 put them in field names, 4 offer separate/nested unit fields, 8 use metadata, and 9 omit units from data (overlapping categories).

## Unit columns / fields

- Exact proposed names: OpenWeather XML `unit` (words/symbols: `kelvin`, `%`, `hPa`, `m/s`); NWS grid `uom` (WMO codes); NWS forecast `units` (`us`/`si`, system selector, not physical units); Pirate `flags.units` (`ca`, not `°C`).
- Other names: NWS `unitCode` and `temperatureUnit`; Weatherbit `threshold_units`. No plain `unit_of_measurement` found. NWS `unitCode` is per measurement, even when `value:null`; grid `uom` is once per series, not per row. WMO codes also include `wmoUnit:percent`, `wmoUnit:Pa`, `wmoUnit:mm`, `wmoUnit:degree_(angle)`.
- Open-Meteo `hourly_units` is a metadata object, not a data column; its keys mirror field names. Tomorrow explicitly omits repetitive descriptors; its docs supply words and symbols. No UCUM `Cel` or SDMX `PC` observed; NWS uses WMO identifiers.

## False positives

NWS `windDirection:"NW"/"S"`; Weatherbit `wind_cdir:"SSE"/"NE"` and `pod:"d"`; OpenWeather documents `sys.country` examples `"GB","JP"`; these are compass/day/country codes, not units. `S` could be seconds and `GB` gigabytes under a permissive recognizer; `F`/`C` alone are also ambiguous (NWS temperature values versus compass letters). Meteostat `temp_source:"dwd_daily"` is not a unit. OpenWeather XML precipitation `unit="1h"` is an interval; field documentation says mm, not a physical unit in that attribute.

## Temperatures

Names: `temp_c`/`temp_f`, `temp_C`/`temp_F`, `tempC`/`tempF`, `maxtempC`/`maxtempF`, `temperature_2m (°C)`, `tempmax`/`tempmin`, `tavg`/`tmin`/`tmax`, `max_temp`/`min_temp`, `temperatureMin`/`temperatureMax`, `temperatureUnit`. OpenWeather and Visual Crossing document Kelvin (`K`); no `°K` or explicit `Δ°C`/`Δ°F` observed. Weatherbit distinguishes midnight-to-midnight max/min from daytime high/nighttime low; these are temperatures, not deltas. Weatherbit energy has `hdd`/`cdd` degree-days and `threshold_units:"C"`; WeatherAPI climate documents `hdd_base_c`/`cdd_base_c` and degree-day differences, not a separate delta-unit marker.

## Surprises

- Units move between JSON metadata and CSV headers in Open-Meteo; Visual Crossing’s CSV and JSON both omit units even though selectable.
- WeatherAPI and wttr expose both metric and imperial temperature fields simultaneously; OpenWeather defaults to Kelvin, unlike most others. Pirate’s `flags.units` can be `ca`, `si`, `uk`, `us`.
- NWS observations mix raw and calculated values with per-field unit codes; nulls retain codes. Forecast wind speed is prose-like (`"0 to 5 mph"`), not just a number.
