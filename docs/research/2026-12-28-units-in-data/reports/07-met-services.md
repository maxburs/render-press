# National meteorological services and personal weather stations

Numbers in **Where**: 1 values, 2 names, 3 same-table unit column, 4 external metadata, 5 nowhere. **Seen** means fetched; **docs** means documentation or its example, not a live observation. Sources are official unless identified as a third-party client. No login was used.

Of 17 formats sampled: 13 use external metadata, 8 names, 1 has a field with no unit shown, 0 use value-embedded units or same-table per-row units (categories overlap).

## Sources

| Dataset/API/format | Where | Exact names and sample values | Evidence |
|---|---|---|---|
| [NOAA GHCN-Daily station CSV](https://www.ncei.noaa.gov/pub/data/ghcn/daily/by_station/USW00094728.csv.gz), [field definitions](https://www.ncei.noaa.gov/pub/data/ghcn/daily/by_station/readme-by_station.txt), [element units](https://www.ncei.noaa.gov/pub/data/ghcn/daily/readme.txt) | 4 | `ELEMENT`=`TMAX`, `TMIN`; `DATA VALUE`=`83`, `17` (tenths °C); headerless CSV | **seen** |
| [NOAA/NCEI Climate Data Online daily summaries CSV](https://www.ncei.noaa.gov/access/services/data/v1?dataset=daily-summaries&stations=USW00094728&startDate=2024-01-01&endDate=2024-01-02&format=csv&units=metric&dataTypes=TMAX,TMIN,PRCP), [standard CSV](https://www.ncei.noaa.gov/access/services/data/v1?dataset=daily-summaries&stations=USW00094728&startDate=2024-01-01&endDate=2024-01-02&format=csv&units=standard&dataTypes=TMAX,TMIN,PRCP), [metadata](https://www.ncei.noaa.gov/access/services/support/v3/datasets/daily-summaries.json) | 4 | `TMAX`=`8.3` metric, `47` standard; `TMIN`=`1.7`/`35`; `PRCP`=`0.8`/`0.03` | **seen** |
| [NOAA ISD/Global Hourly CSV](https://www.ncei.noaa.gov/access/services/data/v1?dataset=global-hourly&stations=72503014732&startDate=2024-01-01&endDate=2024-01-01&format=csv&units=metric&dataTypes=TMP,DEW), [fixed-width](https://www.ncei.noaa.gov/pub/data/noaa/2024/725030-14732-2024.gz), [format PDF](https://www.ncei.noaa.gov/pub/data/noaa/isd-format-document.pdf) | 4 | `TMP`=`+0061,1`, `+0061,5`; `DEW`=`-0044,1`; PDF: °C, factor 10, quality code after comma | **seen** |
| [UK Met Office historic station data](https://www.metoffice.gov.uk/pub/data/weather/uk/climate/stationdata/oxforddata.txt) | 2,4 | `tmax`, `tmin` with second header line `degC`, `degC`; values `8.4`, `2.7`; `rain`=`62.8`, `mm` | **seen** |
| [Met Office HadEWP daily rainfall](https://www.metoffice.gov.uk/hadobs/hadukp/data/daily/HadEWP_daily_totals.txt) | 4 | `Date`, `Value`; file preamble `Daily England & Wales precipitation (mm)`; `0.56`, `2.14` | **seen** |
| [DWD hourly temperature ZIP](https://opendata.dwd.de/climate_environment/CDC/observations_germany/climate/hourly/air_temperature/historical/stundenwerte_TU_00003_19500401_20110331_hist.zip), [official PDF](https://opendata.dwd.de/climate_environment/CDC/observations_germany/climate/hourly/air_temperature/DESCRIPTION_obsgermany_climate_hourly_air_temperature_en.pdf) | 4 | `TT_TU`=`5.7`, `5.6`; `RF_TU`=`83.0`; `QN_9`=`5`; ZIP metadata `Einheit`=`°C`, `%` | **seen** |
| [Environment and Climate Change Canada hourly CSV](https://climate.weather.gc.ca/climate_data/bulk_data_e.html?format=csv&stationID=27174&Year=2024&Month=1&Day=1&timeframe=1) | 2,5 | `Temp (°C)`=`-10.8`, `-10.5`; `Rel Hum (%)`=`91`; `Wind Chill`=`-19` (unit not in name) | **seen** |
| [Environment and Climate Change Canada daily CSV](https://climate.weather.gc.ca/climate_data/bulk_data_e.html?format=csv&stationID=27174&Year=2024&Month=1&Day=1&timeframe=2) | 2 | `Max Temp (°C)`=`-1.4`, `-0.4`; `Heat Deg Days (°C)`=`24.1`; `Cool Deg Days (°C)`=`0.0` | **seen** |
| [BOM daily Melbourne CSV](https://reg.bom.gov.au/climate/dwo/202612/text/IDCJDW3033.202612.csv) | 2 | `Minimum temperature (°C)`=`10.2`; `Maximum temperature (°C)`=`27.4`; `9am relative humidity (%)`=`55` | **seen** |
| [BOM Sydney current JSON](https://reg.bom.gov.au/fwo/IDN60901/IDN60901.94768.json) | 2,4 | `air_temp`=`27.8`, `28.2`; `delta_t`=`3.3`, `3.9`; `wind_spd_kmh`=`15`; `wind_spd_kt`=`8` | **seen** |
| [KNMI daily](https://www.daggegevens.knmi.nl/klimatologie/daggegevens?stns=260&vars=TG:TN:TX&start=20240101&end=20240102), [hourly CSV](https://www.daggegevens.knmi.nl/klimatologie/uurgegevens?stns=260&vars=T:TD&start=2024010100&end=2024010101) | 4 | `TG`=`74`, `105`; `TN`=`64`, `68`; `T`=`78`, `76`; comments: `0.1 degrees Celsius` | **seen** |
| [MeteoSwiss SwissMetNet CSV](https://data.geo.admin.ch/ch.meteoschweiz.ogd-smn/abo/ogd-smn_abo_t_now.csv), [parameter metadata](https://data.geo.admin.ch/ch.meteoschweiz.ogd-smn/ogd-smn_meta_parameters.csv) | 4 | `tre200s0`=`1`, `1.5`; `ure200s0`=`78`; `parameter_unit`=`°C`, `%`, `m/s` | **seen** |
| [JMA Tokyo daily table](https://www.data.jma.go.jp/stats/etrn/view/daily_s1.php?prec_no=44&block_no=47662&year=2024&month=1&day=&view=a2) | 2 | `気温(℃)` → `平均`=`9.2`, `最高`=`12.5`, `最低`=`4.4`; `湿度(％)`=`48` | **seen** |
| [Weather Underground / Weather Company PWS current API docs](https://docs.google.com/document/d/1KGb8bTVYRsNgljnNH67AMhckY8AQT2FVwZ9urj8SWBs/export?format=txt), [7-day docs](https://docs.google.com/document/d/1OlAIqLb8kSfNV_Uz1_3je2CGqSnynV24qGHHrLWn7O8/export?format=txt) | 4 | `imperial.temp`=`53`; `imperial.dewpt`=`44`; `metric.tempHigh`=`21`, `metric.tempLow`=`11`; grouping key comes from `units` request | **docs** |
| [Davis WeatherLink v2 API sample](https://weatherlink.github.io/v2-api/api-response), [sensor catalog](https://weatherlink.github.io/v2-api/sensor-catalog) | 2,4 | `temp`=`73.3`, `temp_out`=`55.4`; `rainfall_year_in`=`1.17`, `rainfall_year_mm`=`29.718`; metadata `units`=`degrees Fahrenheit`, `percent` | **docs** |
| [Ambient Weather official API docs](https://github.com/ambient-weather/api-docs/blob/master/docs/device-data.md), [sample JSON](https://github.com/ambient-weather/api-docs/blob/master/docs/rest-api.md) | 2,4 | `tempf`=`66.9`, `66.7`; `humidity`=`30`; `windspeedmph`=`0.9`; `soiltemp1` is ºF despite lacking `f` | **docs** |
| [Netatmo Weather API official schema](https://dev.netatmo.com/apidocumentation/weather) (public `POST /api/getdocumentationjson`, `fileName=Weather`) | 4 | `Temperature`=`23.7`; `min_temp`=`21.2`, `max_temp`=`27.4`; `Humidity`=`41`; `Pressure`=`997.6` (mbar) | **docs** |

## Unit columns

- MeteoSwiss metadata `parameter_unit`: `°C`, `%`, `m/s`, `hPa`, `No` (count), `mm/h`; `parameter_shortname` identifies the field.
- DWD ZIP parameter sidecar `Einheit`: `°C`, `%`; `Parameter` identifies `TT_TU`, `RF_TU`. Official PDF uses `uom` as a documentation-table heading, not a CSV field.
- NOAA daily metadata: `units`=`celsius`, `millimeters`, `percent`, `days`; `metricOutputUnits`/`standardOutputUnits`=`celsius`/`fahrenheit`, `millimeters`/`inches`.
- Davis sensor catalog: `units`=`degrees Fahrenheit`, `percent`, `seconds`, `none`, plus literal enum descriptions; `depth_unit`=`in`.
- No separate per-row unit column found in the observation tables. WU `imperial`, `metric`, `metric_si`, `uk_hybrid` are grouping keys, not unit values. Netatmo `unit_system`, `unit_pressure`, `unit_wind` are integer user preferences (ranges 0–1, 0–2, 0–4), not observation-unit columns.

## False positives

- NOAA `CTRY`=`AF`, `NO`; GHCN `S-FLAG`=`W`; NCEI `TMAX_ATTRIBUTES`=`,,W`: source/quality flags, not units. ISD `SOURCE`=`4`, `7`.
- Canada `Temp Flag`=`M`, `Max Temp Flag`=`M`: missing flags; not metres. BOM `9am wind direction`=`N`, `NW`, `Calm`: compass labels. DWD `eor` is a row terminator, not a unit. KNMI `T` is a temperature field, not Tesla; `TD` dew point, not a unit. MeteoSwiss `parameter_granularity`=`D`, `H`, `T` is day/hour/10-minute; `No` means count. Netatmo `temp_trend`=`up`/`down`/`stable` is not a temperature unit.

## Temperatures and differences

- Actual spellings include `degC`, `°C`, `℃` (JMA), `ºF` (Ambient), `degrees Fahrenheit` (Davis), `celsius`/`fahrenheit` (NOAA). Ambient’s `tempf` and `tempinf` explicitly encode Fahrenheit; `soiltemp1` does not. WU’s `temp` relies on `imperial`/`metric` grouping; Netatmo’s `Temperature` is documented °C.
- Canadian `Heat Deg Days (°C)` and `Cool Deg Days (°C)` explicitly name degree-day quantities but use `°C`, not `°C·day`. BOM `delta_t` is not explicitly unit-marked; values `3.3`, `3.9`. No explicit Δ/K difference convention observed; minimum/maximum labels are extrema, not differences.

## Surprising

- NOAA daily `TMAX` switches between `8.3` and `47` for the same date solely through `units=metric` versus `standard`, with identical column names; ISD `TMP` stayed `+0061,1` for either setting. A header-only unit guess would be wrong.
- BOM CSV bytes are ISO-8859-1 in this response (UTF-8 decoding gives `�C`); the HTML shows `&deg;C`. The CSV values themselves contain no symbols. No observed raw meteorological values had embedded units in this slice.
