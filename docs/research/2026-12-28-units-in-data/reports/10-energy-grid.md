# Energy and grid: where units live

## Sources

`seen` = fetched and read (official example/sample if stated); `docs` = documentation only. 1=values, 2=names, 3=separate column, 4=metadata, 5=nowhere. Counts are not population estimates.

| Dataset/API/format | Where | Exact names / sample values | Evidence |
|---|---|---|---|
| [EIA v1 electricity series](https://www.eia.gov/opendata/v1/commands.php) | 4 | `units`: `"thousand megawatthours"`; `unitsshort`: `""`; `data`: `["2012",6979.39223]` | seen, official example |
| [EIA v2 retail electricity](https://www.eia.gov/opendata/documentation.php) | 3,4 | `price-units`: `"cents per kilowatthour"`; `revenue-units`: `"million dollars"`; `price`: `"7.47"`, `"7.37"` | seen, official examples |
| [ENTSO-E Transparency API](https://documenter.getpostman.com/view/7009892/2s93JtP3F6) | 3,4 | `quantity_Measure_Unit.name`: `"MAW"`, `"MWH"`; `price_Measure_Unit.name`: `"MWH"`; `currency_Unit.name`: `"EUR"`; `quantity`: `5929`, `6628` | seen, official XML examples |
| [Electricity Maps carbon intensity](https://api.electricitymaps.com/v3/openapi.json) | 4 | `carbonIntensity`: `318`; description: `"gCO2eq/kWh"`; `emissionFactorType`: `"lifecycle"` | seen, schema example |
| [Electricity Maps load and price](https://api.electricitymaps.com/v3/openapi.json) | 3 | Load `unit`: `"MW"`, `value`: `4321`; price `unit`: `"EUR/MWh"`, `value`: `100` | seen, schema examples |
| [CAISO daily renewables](https://www.caiso.com/documents/daily-renewable-report-dec-27-2026.html) | 2 | `curt_daily_econ_local_mwh`: `10730`, `6548`; `curt_daily_econ_local_mw`: `4769`, `2262`; chart axes also say `"MWh"`, `"MW"` | seen |
| [ERCOT weather-zone actual loads](https://www.ercot.com/content/cdr/html/actual_loads_of_weather_zones.html) | 5 | `COAST`: `12023.50`, `11913.31`; `TOTAL`: `52593.05`, `52310.36`; no unit in table | seen |
| [PJM instantaneous load](https://dataminer2.pjm.com/feed/inst_load/definition) | 4 | `instantaneous_load`: `1149.952640`, `17037.166000`; `area`: `"AE"`, `"AEP"`; public [metadata](https://api.pjm.com/api/v1/inst_load/metadata) says “load MW” | seen |
| [PJM real-time hourly LMP](https://dataminer2.pjm.com/feed/rt_hrl_lmps/definition) | 5 | `total_lmp_rt`: `20.814639`, `18.878852`; `system_energy_price_rt`: `20.76`; public [metadata](https://api.pjm.com/api/v1/rt_hrl_lmps/metadata) does not say price unit | seen |
| [NESO/ESO historic demand](https://www.neso.energy/data-portal/historic-demand-data/historic_demand_data_2025) | 4 | `ND`: `21043`; `TSD`: `24680`; `EMBEDDED_WIND_GENERATION`: `2815`; each documented `"MW"` | seen |
| [Elexon demand outturn](https://data.elexon.co.uk/bmrs/api/v1/demand/outturn) | 4 | `initialDemandOutturn`: `25260`, `25920`; `initialTransmissionSystemDemandOutturn`: `27187`, `27852`; [OpenAPI](https://data.elexon.co.uk/swagger/v1/swagger.json) says MW | seen |
| [Elexon generation summary](https://data.elexon.co.uk/bmrs/api/v1/generation/outturn/summary) | 5 | `fuelType`: `"BIOMASS"`, `"WIND"`; `generation`: `534`, `16847`; schema does not state a unit | seen |
| [Octopus electricity/gas consumption](https://docs.oegb-kraken.energy/rest/guides/endpoints/) | 4 | `consumption`: `0.045`, `0.078`; docs say electricity `"0.001kwh"`, gas `"kwh"` (SMETS1) vs `"cubic meters"` (SMETS2) | seen, official example |
| [Octopus Agile prices](https://docs.oegb-kraken.energy/rest/guides/endpoints/) | 4 | `value_exc_vat`: `23.4`, `26`; `value_inc_vat`: `24.57`, `27.3`; docs describe conversion to `"p/kwh"` | seen, official example |
| [Green Button ESPI](https://www.greenbuttonalliance.org/poweroftenmultiplier) | 3,4 | `uom`: `72` = `"Wh"`; `powerOfTenMultiplier`: `3`, `0`; `value`: `4321`, `4321000` are equivalent | seen, official XML |
| [OPSD time series](https://data.open-power-system-data.org/time_series/2020-10-06/) | 4 | `AT_load_actual_entsoe_transparency`: `"MW"`; `AT_price_day_ahead`: `"EUR"`; `DE_solar_profile`: `"fraction"`; [metadata](https://data.open-power-system-data.org/time_series/2020-10-06/datapackage.json) | seen |
| [OPSD weather](https://data.open-power-system-data.org/weather_data/2020-09-16/) | 4 | `AT_temperature`: `-3.6400`, `-3.8030`; `BE_temperature`: `-0.7200`; [metadata](https://data.open-power-system-data.org/weather_data/2020-09-16/datapackage.json) says `"degrees C"` | seen |

## Unit columns

EIA: `units`, `unitsshort` (blank!), `price-units`, `revenue-units` (spelled-out words); the v2 field is also a per-row key, not a single global `units` column. ENTSO-E: `quantity_Measure_Unit.name`, `price_Measure_Unit.name`, `energyPrice_Measure_Unit.name`, `measure_Unit.name`; code strings `MAW`, `MWH`; `currency_Unit.name` carries `"EUR"`. Its XML `unit` attribute also has `"KVT"` and `"MAW"`. Electricity Maps: literal `unit` with `"MW"` or `"EUR/MWh"`. Green Button: literal `uom`, numeric code `72`; the multiplier is separate. NESO puts the unit in column documentation, not a data column. No `UNIT_MEASURE`, `unit_desc`, `valueuom` or `UnitOfMeasure` found in this slice.

## False positives

- EIA `f: "A"` means annual; `stateid: "AZ"`/`"AR"` are geography, not units. EIA `unitsshort` can be blank even when `units` is populated.
- Octopus `standard_unit_rate_exc_vat` and `standard_unit_rate_inc_vat` are numeric prices, not unit columns (official example `17.77`, `18.6585`); `consumption_standard` is not a unit column.
- Elexon `fuelType: "OIL"`/`"WIND"` and PJM `area: "AE"`/`"AEP"` are categories. ENTSO-E `psrType: "B04"` is a production-type code. Electricity Maps `zone: "DK-DK2"` is geography.
- CAISO `curt_monthly_ytd_perc_mwh`: `0.8`, `0.68`; despite `_mwh`, the chart defines these as percentages.

## Temperatures

OPSD uses `AT_temperature`, `BE_temperature` (no `temp_c`, `tempF`, `maxtempC`, `°K` observed); data is numeric, unit in sidecar description, `"degrees C"`. No explicit temperature-difference field or notation found. ERCOT “Weather Zones” are regions, not temperature values.

## Surprising

- Grid power and energy are distinct: ENTSO-E’s `"MAW"` is MW; `"MWH"` is MWh. Elexon explicitly divides half-hour MW demand by two to get daily MWh.
- Green Button’s `72` alone is ambiguous without `powerOfTenMultiplier`; same consumption can be `4321` with `3` or `4321000` with `0`. Currency `124` = CAD is separate from `uom`.
- Octopus gas consumption can differ by meter generation; electricity export is also named `consumption`.
- OPSD price metadata says `"EUR"` (not EUR/MWh); that is what is published, not an inferred correction.
- EIA, ENTSO-E and Electricity Maps demonstrate that name-only exact matching misses common unit fields; values-only matching would miss numeric ESPI codes and spelled-out EIA units.
