# Solar and battery systems: units

Values are examples, not prevalence estimates. `seen`: fetched cited text; `docs`: cited page documents it, no export/response available. No login. `3`: unit beside a measurement in a structured record, not necessarily a table column.

## Sources

| Dataset/API/format | Where | Exact names | Sample values as shown | Evidence |
|---|---|---|---|---|
| [SMA Sunny Portal export manual](https://manuals.sma.de/SPortal/en-US/17361323659.html) | 5 (export headers unshown) | No column names published on this page; “grid-supplied power”, “grid feed-in”, “self-consumption” are labels | “daily and monthly”, “intraday power curves” (not data values) | docs |
| [SMA Sunny Portal release notes](https://www.sma.de/en/products/energy-management/sunny-portal) | 2 (UI labels), 5 (CSV headers unshown) | “Total energy”; “state of charge (SoC) [%]”; “specific yield” | `0.05 kWh/kWp`, `1 kWh/kWp` | docs |
| [Enphase Enlighten v2 summary](https://developer.enphase.com/docs/quickstart.html) | 2/4 | `size_w`, `current_power`, `energy_today`, `energy_lifetime` | `6270`, `271`, `30030` | docs |
| [Enphase Enlighten v2 stats](https://developer.enphase.com/docs) | 2/4 | `powr`, `enwh`, `devices_reporting`, `wh_del`, `curr_w` | `173`, `14`, `27` (first interval); `120`, `200` (`curr_w`) | docs |
| [SolarEdge v2 site overview](https://raw.githubusercontent.com/EVWorth/solaredge/main/specs/basic-monitoring-api.yaml) (official-spec mirror; [vendor portal](https://api-docs.solaredge.com/)) | 3/4 | `production.unit`, `consumption.unit`, `total` | `18.01`, `20.41`, `WH` | seen |
| [SolarEdge v2 storage telemetry](https://raw.githubusercontent.com/EVWorth/solaredge/main/specs/basic-monitoring-api.yaml) | 3/4 | `chargePower.unit`, `stateOfEnergy.unit`, `value` | `W`, `PERCENTAGE`, `65.2` | seen |
| [Fronius Solar API common inverter, GEN24 recording](https://raw.githubusercontent.com/farmio/fronius-solarapi/main/tests/fixtures/gen24/GetInverterRealtimeData_Device_1.json) | 3 | `PAC.Unit`, `PAC.Value`, `FAC.Unit`, `TOTAL_ENERGY.Unit` | `W`, `37.320449829101562`, `Hz`, `Wh` | seen |
| [Fronius Solar API power flow, Symo recording](https://raw.githubusercontent.com/farmio/fronius-solarapi/main/tests/fixtures/symo/GetPowerFlowRealtimeData.json) | 4/5 | `P_Grid`, `P_Load`, `P_PV`, `rel_Autonomy`, `rel_SelfConsumption` | `1703.74`, `-2814.7399999999998`, `39.4707859340472` | seen |
| [Fronius Solar API storage spec sample](https://raw.githubusercontent.com/farmio/fronius-solarapi/main/tests/fixtures/spec_listings/GetStorageRealtimeData_Device_0.json) | 4/5 | `Temperature_Cell`, `StateOfCharge_Relative`, `Capacity_Maximum` | `27.550000000000001`, `56`, `9800` | seen |
| [Fronius Solar.web cloud portal](https://www.fronius.com/en/solar-energy/solar-solutions/apps-software/solar-web) | 5 (export headers unshown) | UI labels “PV generation”, “consumption”, “production and consumption curves”; no CSV field names | `2 days` (forecast); `x` (feature availability) | docs |
| [Tesla Powerwall Gateway simulator](https://raw.githubusercontent.com/jasonacox/pypowerwall/main/pwsimulator/stub.py) | 2/4 | `max_system_energy_kWh`, `nominal_system_power_kW`, `instant_power`, `frequency` | `27`, `10.8`, `6500` | seen |
| [Tesla Gateway strings and temperatures](https://github.com/jasonacox/pypowerwall/blob/main/API.md) | 2/4/5 | `PVAC_PVCurrent_*`, `HVP_PackTempMax`, `HVP_PackTempMin`, `PCH_AmbientTemp` | `W`, `degrees C` (documentation, not response values) | docs |
| [Victron VRM diagnostics](https://vrm-api-docs.victronenergy.com/docs/Commands/Installation/docs/DiagnosticsCommand.yaml) | 1/3/4 | `rawValue`, `formattedValue`, `formatWithUnit`, `code` | No samples in schema; field types: `string`, `integer`, `string` | docs |
| [Victron VRM data attributes](https://vrm-api-docs.victronenergy.com/docs/Commands/docs/DataAttributesCommand.yaml) | 4 | `idDataAttribute`, `code`, `dataType`, `formatWithUnit` | No samples; format string with unit | docs |
| [Victron VRM reports export](https://vrm-reports-api.victronenergy.com/docs/openapi-spec) | 2/4/5 | `solarYield`, `gridYield`, `batteryCharge`, `gensetRunHours` | `log`, `kwh`, `csv` (export parameter values; no report rows) | docs |
| [PVOutput Add Status/Get Status](https://www.pvoutput.org/help/api_specification.html) | 4/5 | `v1`–`v6`; positional CSV: Energy Generation, Power Generation, Temperature | `359`, `731`, `21.4` | docs |
| [PVOutput extended unit configuration](https://www.pvoutput.org/help/api_specification.html#post-system-service) | 3/4 | `v7u`–`v12u`; `v8l`, `v8u`, `v8g` | `Battery Charge`, `%`, `area` | docs |
| [PV-Logger CSV (Chint/EATON PHOENIXTEC)](https://raw.githubusercontent.com/hvegh/PV-Logger/master/tools/example-datafile.csv) | 5 (external [field definitions](https://raw.githubusercontent.com/hvegh/PV-Logger/master/lib/DeviceCMS2000.pm)) | `time`, `TEMP`, `VPV1`, `IPV1`, `ETODAY`, `PAC`, `ETOTAL`, `HTOTAL`, `MODE` | `19.1`, `308.7`, `0`, `3271.9` | seen |

## Unit columns

- SolarEdge: `unit` is repeated once per metric, not per measurement row; observed `WH`, `W`, `PERCENTAGE`. The v2 spec also allows `KW`, `MW`, `KWH`, `MWH`. Codes are uppercase and do not always match conventional spelling.
- Fronius: `Unit` inside each channel record; `W`, `VA`, `A`, `V`, `Hz`, `Wh`; `null` values still carry units (e.g. `DAY_ENERGY`). System scope can use a shared `Unit` per channel; third-party parser [checks exact case](https://raw.githubusercontent.com/farmio/fronius-solarapi/main/fronius_solarapi/parsers.py).
- PVOutput: `v7u`–`v12u` are configuration parameters, not CSV columns; `v8u=%` is the explicit example. Blank extended labels/units are documented. Victron `formatWithUnit` is a format string, not a bare unit; no literal examples shown. PV-Logger’s `unit` is code metadata, not a CSV field.

## False positives

- PVOutput orientation `N`/`W` is a compass direction; Tesla `site_info.country=US` and `state=CA` are geography; PV-Logger `MODE=0/1` is operating mode, `ERR_TEMP` a fault field, not temperature.
- SolarEdge `unit` in a query selects the unit; in a response it reports it. Victron `idDataAttribute` is an identifier, not a unit. Tesla `grid_code` is an interconnection configuration, not frequency even though it contains `60Hz_240V`.

## Temperatures

PVOutput names `Temperature`, `Min Temp`/`Max Temp` (`tm`/`tx`), and `Temperature Min/Max/Average`; values like `10`, `30`, `20` are Celsius per docs, not temperature differences. Fronius `T_AMBIENT` is `°C` in a [parser test](https://raw.githubusercontent.com/farmio/fronius-solarapi/main/tests/test_units.py); `Temperature_Cell` is a raw reading (unit outside its response). Tesla reports degrees C, including `HVP_PackTempMax/Min`; no explicit delta marker found. PV-Logger `TEMP` is `C` in source code, numeric in CSV; no delta marker. SMA documents module/outside temperature but does not expose headers.

## Surprises

- PVOutput positional responses have no headers; field order and units are in docs. `NaN` marks missing numeric values, not a unit. Its `v5` and `v6` are temperature/voltage, unlike `v7`–`v12`, whose meanings/units are configurable.
- Battery direction differs: Tesla `instant_power`/PVOutput `b1` can be signed; SolarEdge splits `chargePower`/`dischargePower` (both positive). Tesla `percentage` includes a 5% reserve by default; the library can scale it to app-style usable percentage. Do not assume 0–100 shares semantics.
- Fronius Solar API above is local/device-side, distinct from Solar.web’s cloud portal; no public cloud CSV headers were verified. No flat CSV unit column was seen in PV-Logger; its source dictionary is external. No literal suffix was seen in that file’s numeric data.
