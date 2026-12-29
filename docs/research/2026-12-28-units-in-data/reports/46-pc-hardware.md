# PC hardware monitoring: units in real logs

## Sources

Locations: 1=value, 2=column name, 3=separate column, 4=metadata, 5=nowhere. Counts are not population frequencies; examples were selected to cover these formats.

| Dataset/API/format | Where | Exact names / sample values | Evidence |
|---|---|---|---|
| [HWiNFO English CSV](https://raw.githubusercontent.com/chanduchowdary8978/Performance-Aware-Thermal-Throttling-Prediction-using-System-Telemetry/main/Idle20Min.CSV) | 2 | `CPU Package [°C]`: `41`, `40`; `P-core 0 Distance to TjMAX [°C]`: `69`, `72`; `Core Thermal Throttling (avg) [Yes/No]`: `No` | **seen** |
| [HWiNFO German CSV](https://raw.githubusercontent.com/weberjonathan/HWiNFO_Plotter/main/example_data.csv) | 2 | `CPU [°C]`: `64.9`, `76.0`; `CPU [RPM]`: `659`, `656`; `Thermische Drosselung (HTC) [Yes/No]`: `Nein` | **seen** |
| [MSI Afterburner HML](https://raw.githubusercontent.com/Zodijackyl98/afterburner-data-analyzer/main/examples/texts/HMW_MHW.txt) | 4 | `GPU temperature`, `GPU usage`, `Power`; `03` metadata field: `°C`, `%`, `W`; `80` values: `59.000`, `87.000`, `146.607` | **seen** |
| [GPU-Z 2013 log](https://gist.github.com/bogdan-dumitrescu/8183425) | 2 | `GPU Temperature [°C]`: `44.0`, `43.0`; `GPU Load [%]`: `0`; `VDDC [V]`: `0.8870` | **seen** |
| [GPU-Z 2026 log](https://gist.github.com/jeff9926/23ec4e8ef1d0bea2e6e6d10202d4901e) | 2 | `Hot Spot [°C]`: `57.0`, `56.7`; `Board Power Draw [W]`: `22.8`, `23.1`; `PerfCap Reason []`: `16` | **seen** |
| [LibreHardwareMonitor data.json fixture](https://raw.githubusercontent.com/Sab44/librehardwaremonitor-api/main/tests/fixtures/librehardwaremonitor_0.9.7_nightly.json) | 1, 4 | `Text`: `CPU`; `Type`: `Temperature`; `Value`: `55,0 \u00B0C`, `42,5 \u00B0C`; `RawValue`: `55`, `42.5` | **seen** |
| [LibreHardwareMonitor API client](https://github.com/Sab44/librehardwaremonitor-api/blob/main/README.md) | 3 | `name`: `Package Power`; `value`: `25.6`; `unit`: `W`; `type`: `Power` | **docs** (example in client README) |
| [LibreHardwareMonitor CSV logger](https://raw.githubusercontent.com/LibreHardwareMonitor/LibreHardwareMonitor/master/LibreHardwareMonitor.Windows.Forms/Utilities/Logger.cs) | 4, 5 | First header row: identifiers such as `/lpc/nct6687d/0/temperature/0` (path from fixture); second: `Time`, sensor names; numeric values without units | **docs** (implementation) |
| [lm-sensors `-j` output](https://github.com/lm-sensors/lm-sensors/issues/121) | 2, 5 | `temp1_input`: `56.500`, `25.000`; `fan1_input`: `5985.000`; `temp1_crit_alarm`: `0.000` | **seen** |
| [lm-sensors new `-J` output](https://github.com/lm-sensors/lm-sensors/issues/477) | 3 | `quantity`: `temperature`; `unit`: `°C`; `value`: `43.8`, `42.8`; `unit`: `A`, `V` for current/voltage | **seen** (issue sample); [official implementation](https://raw.githubusercontent.com/lm-sensors/lm-sensors/master/prog/sensors/chips.c) |
| [smartctl NVMe JSON](https://raw.githubusercontent.com/prometheus-community/smartctl_exporter/master/testdata/INTEL_SSDPE2KX080T8_1.json) | 2, 4 | `temperature.current`: `29`; `power_on_time.hours`: `12164`; `nvme_smart_health_information_log.temperature`: `29` | **seen** |
| [smartctl SATA JSON](https://raw.githubusercontent.com/prometheus-community/smartctl_exporter/master/testdata/SAMSUNG_MZ7WD240HAFV-00003_21.json) | 1, 2, 4 | `temperature.current`: `27`; `name`: `Airflow_Temperature_Cel`; `raw.value`: `27`; `interface_speed.current.string`: `6.0 Gb/s` | **seen** |
| [nvidia-smi CSV](https://raw.githubusercontent.com/zzenii/GPU-benchmarking-tool/main/monitor_output.csv) | 1, 2, 5 | `temperature.gpu`: `67`; `power.draw [W]`: `56.64 W`; `utilization.gpu [%]`: `1 %`; `memory.used [MiB]`: `608 MiB` | **seen** |
| [Intel Power Gadget CSV](https://raw.githubusercontent.com/5hade5layer/IRIS-Dataset/main/intel_power_gadget_log.csv) | 2 | `Package Temperature_0(C)`: `73`, `72`; `Processor Power_0(Watt)`: `4.330`, `5.568`; `Cumulative Processor Energy_0(mWh)`: `0.126`, `0.300` | **seen** |

## Unit columns

- lm-sensors `-J`: nested exact `unit`, per subfeature, with symbols `°C`, `A`, `V`; official code emits `°F` with `-f` and omits `unit` for booleans. The older `-j` emits bare numbers, not a unit column. `quantity` is a category (`temperature`, `voltage`, `current`), not a unit.
- LibreHardwareMonitor client: exact `unit`: `W` in its example; **not** present in the native `data.json` fixture (its `Type`: `Temperature`/`Voltage` is a category). `Min`, `Value`, `Max` are headings in the native root, not a unit column.
- Afterburner: positional, unnamed unit field in `03` records, indexed by metric, not a per-sample column; holds `°C`, `%`, `W`, `MB`, `MHz`, `RPM`, `FPS`, `ms`, and blanks. The [parser](https://raw.githubusercontent.com/Zodijackyl98/afterburner-data-analyzer/main/afterburner_parser.py) confirms field 3 (zero-based) is unit; `02` names metrics and `80` holds samples.

## False positives

- HWiNFO `[Yes/No]` (`Yes`/`No` or `Ja`/`Nein`) is a boolean domain, not a unit; `[]` is empty, `[x]` ratio and `[T]` memory timing are not conventional physical-unit suffixes. Duplicate names `CPU Package [°C]` occur; disambiguate by sensor grouping/position.
- GPU-Z `PerfCap Reason []`: `16`, a reason code; Afterburner `Temp limit`/`Power limit`: empty unit, values `0.000`/`1.000`, not temperatures/power. Intel `Package Hot_0`: `0`; `RDTSC`: cycle counter; `N/A` is missing data, not a unit.
- lm-sensors `Adapter`: `Virtual device`, `ISA adapter`; `label`: `Package id 0`; `quantity`: `temperature`; Libre `Type`: `Temperature`, `Voltage`. These are metadata categories, not unit values; an unrestricted unit-value heuristic should not treat words as units without context.

## Temperatures

HWiNFO uses bracketed `°C`; `Distance to TjMAX [°C]` explicitly names a difference but still uses `°C`, not `Δ°C`. GPU-Z uses `GPU Temperature [°C]`, `Hot Spot [°C]`; Intel uses plain `(C)` for Celsius. Afterburner uses `°C` in metadata, Libre formatted values use `°C` (with decimal comma) and native raw values are Celsius; [its UI](https://raw.githubusercontent.com/LibreHardwareMonitor/LibreHardwareMonitor/master/LibreHardwareMonitor.Windows.Forms/UI/SensorNode.cs) supports `°F`. lm-sensors `-j` has no unit, but `temp1_input` is Celsius by default; `-J` supplies `°C`/`°F`. smartctl JSON has bare temperature numbers; [official NVMe code](https://raw.githubusercontent.com/smartmontools/smartmontools/main/src/nvmeprint.cpp) converts Kelvin to Celsius. NVIDIA’s `temperature.gpu` header/value have no unit; [official documentation](https://docs.nvidia.com/deploy/nvidia-smi/index.html) states degrees C. No `°K` or explicit delta marker observed.

## Surprises

- Both HWiNFO files and Afterburner use Windows-1252 for `°`; UTF-8 decoding showed `�C`. `HWiNFO` also has repeated headers, hardware-description rows and duplicate names (see [dashboard parser](https://github.com/jordan-drake/HWiNFO-Dashboard)).
- NVIDIA values redundantly include units in some columns (`56.64 W`, `1 %`), but not temperature; `nounits` is documented to suppress numerical value units. Intel logs append one-field summary lines such as `Average Package Power_0 (Watt) = 4.392029`.
- Libre formatted throughput can change scale (`KB/s`/`MB/s`) while `RawValue` is always `B/s` (official [HTTP implementation](https://raw.githubusercontent.com/LibreHardwareMonitor/LibreHardwareMonitor/master/LibreHardwareMonitor.Windows.Forms/Utilities/HttpServer.cs)). GPU-Z spells `MB`, NVIDIA `MiB`: do not silently equate them.
