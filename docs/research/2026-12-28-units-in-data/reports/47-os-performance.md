# OS performance and power logs

## Sources

`seen` = fetched; `docs` = documentation only; `unverified` = not fetched. `1–5` are the brief’s locations. Frequencies are qualitative.

| Dataset/API/format | Units | Exact names and quoted examples | Evidence |
|---|---|---|---|
| [macOS powermetrics manpage](https://www.manpagez.com/man/1/powermetrics/) | 1, 4 | `CPU die temperature` and `GPU die temperature` in [newer help](https://hanifi.ca/commands/macos/powermetrics/); `MHz`, `5000ms`, `us`, `> 100%`. | **seen**; labels/flags, no captured sample |
| [macOS powermetrics plist reader](https://raw.githubusercontent.com/janaSunrise/mactop/main/app/lib/data.py) | 2, 4 | `cpu_power`, `gpu_power`, `ane_power`, `combined_power`; `freq_hz`, `idle_ratio`; `0.0` busy, `1.0` idle. | **seen**; parser: mW, Hz (GPU handling differs). |
| [Android Batterystats history fixture](https://raw.githubusercontent.com/google/battery-historian/master/parseutils/human_readable_test.go) | 2, 4, 5 | `Bt`, `Bv`, `Bl`, `Bs`: `Bt=283`, `Bv=4057`, `Bl=85`, `Bs=d`. `9,h,10000,Bl=85,Bs=d,Bh=g,Bp=n,Bt=283,Bv=4057,+r,wr=92`. | **seen**; raw `9,h` check-in fixture, not CSV. |
| [Android Trade Federation battery temperature](https://android.googlesource.com/platform/tools/tradefederation/+/refs/heads/main/src/com/android/tradefed/device/BatteryTemperature.java) | 2, 4 | `temperature: 512` means `51.2°C`; integer `512` is tenths of a degree. | **seen**; official example |
| [Battery Historian CSV writer](https://raw.githubusercontent.com/google/battery-historian/master/csv/csv.go) and [fixture](https://raw.githubusercontent.com/google/battery-historian/master/csv/events_test.go) | 2, 4, 5 | `metric,type,start_time,end_time,value,opt`; `Mobile network type,string,…,hspa,`; `Charging status,string,…,c,`; `Reboot,bool,…,true,`. | **seen**; data types, not units; `opt` is service UID when relevant. |
| [Battery Historian power monitor](https://raw.githubusercontent.com/google/battery-historian/master/powermonitor/power_monitor_test.go) | 1, 2, 4 | `Power Monitor (mA)`, `Power Monitor (mW)` are `metric` values, not columns; output `4.262`, `0.018`; raw `1433786060 0.004262 0.004262` (epoch seconds, amps, optional volts). | **seen**; public fixture |
| [Android Batterystats proto](https://raw.githubusercontent.com/google/battery-historian/master/pb/batterystats_proto/batterystats.proto) | 2, 4 | `computed_power_mah`, `power_ma_ms`, `user_time_ms`, `system_time_ms`, `battery_realtime_msec`, `estimated_battery_capacity_mah`, `min_learned_battery_capacity_uah`, `total_mah`, `start_level`, `current_level`; `-1` means unavailable remaining time. | **seen**; schema, no sample values |
| [Windows typeperf actual console output](https://techcommunity.microsoft.com/blog/askperf/two-minute-drill-typeperf/373909) | 2 | `(PDH-CSV 4.0)` timestamp column; `\\2K8SRV\processor(_Total)\% Processor Time`: `2.509119`, `0.754295`; `\\2K8SRV\memory\Available Bytes`: `12821381120.000000`. | **seen**; published Microsoft examples |
| [Windows PerfMon binary-to-CSV](https://learn.microsoft.com/en-us/windows/win32/perfctrs/transferring-data-from-a-perfmon-format-log-file-to-a-csv-format-log-file) | 2, 4 | `\Processor(0)\% Processor Time`; `PDH_LOG_TYPE_CSV`; no rows shown. | **docs** |
| [Windows logman create counter](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/logman-create-counter) | 2, 4 | `\Processor(_Total)\% Processor time`; `perf_log`; `-f csv`; `-max 10`. | **docs** |
| [Linux perf stat manpage](https://man7.org/linux/man-pages/man1/perf-stat.1.html) | 3, 4 | CSV positional `unit of the counter value or empty`, `unit of metric`; JSON `unit`, `metric-unit`; `task-clock:u (msec)`, `1.004 CPUs utilized`, `2.742 GHz`, `0.000 K/sec`, `2.98% of all branches`. | **seen**; published command example plus schema |
| [Linux turbostat manpage](https://www.mankier.com/8/turbostat) | 2, 4 | `CoreTmp`, `PkgTmp` are degrees Celsius; `PkgWatt`, `CorWatt`, `GFXWatt`, `RAMWatt` are Watts; `Busy%`: `12.48`, `12.52`; `Avg_MHz`: `524`, `525`. | **seen**; output uses tabs; `--Joules` changes power to energy. |
| [Turbostat Sandy Bridge fixture](https://raw.githubusercontent.com/BlackDark/prometheus_turbostat_exporter/main/data/sandy-bridge.tsv) | 2 | `CoreTmp`: `54`, `47`; `PkgTmp`: `55`, `52`; `PkgWatt`: `37.55`, `18.42`; `Busy%`: `2.29`, `1.89`. | **seen**; actual tab-delimited fixture |
| [Xcode Instruments legacy CSV export](https://leopard-adc.pepas.com/documentation/DeveloperTools/Conceptual/InstrumentsUserGuide/SavingTraceTemplates/SavingTraceTemplates.html) | 4 | `Instrument > Export Data for: <Instrument Name>`; latest run only; not all support CSV. | **docs**; Apple 2008 guide mirror |
| [Xcode Instruments xctrace](https://keith.github.io/xcode-man-pages/xctrace.1.html) and [CPU Profiler XML schema](https://github.com/CharlesWiltgen/Axiom/blob/main/axiom-codex/skills/axiom-performance/skills/xctrace-ref.md) | 1, 2, 4 | `Sample Time`, `Cycles`, `State`, `Backtrace`; `weight`; `Running`, `Blocked`; time filters `500ms`, `1s`. XML export, not CSV. | **seen**; Apple manpage mirror and secondary schema example |
| [Apple Power Profiler](https://developer.apple.com/documentation/xcode/measuring-your-app-s-power-use-with-power-profiler.md) | 4 | System power: fraction of total battery energy per hour; `0` while charging; impact lanes: `CPU`, `GPU`, `display`, `networking`. | **docs**; UI, not CSV |

## Unit columns

Only `perf stat` explicitly has a per-row unit field: JSON `unit` and `metric-unit` may be empty; ordinary CSV has **no names/header** and separate positional counter and metric unit fields. Linux `perf list` also prints `Unit: cpu_atom`/`Unit: cpu_core`, which is a PMU label, **not** a physical unit. Battery Historian’s `type` is `string`, `bool`, `float`, `group`, `int`, `service`, `summary`; `opt` is optional data (e.g. UID). No separate `unit` column appeared in Windows, macOS plist, or Android history CSV. Android power-monitor `metric` values are names with embedded parenthesized units, not a pure unit column.

## False positives

`perf` event names `cpu-clock`, `task-clock`, `cycles`, `instructions`; `cpu_atom`/`cpu_core` as `Unit:` (above); Android `type` values `int`, `service`, `bool`; Android `opt` values `10051` or blank; Windows `(_Total)` and `(0)` are instance names, not units; turbostat `Core`, `CPU`, `Package`, `Module`, `-` summary rows, `CoreThr` (count), and `C1`, `C3`, `C6` are IDs/states, not temperatures or units. `mAh` vs `mA` vs `mW` are distinct; Android `power_ma_ms` is milliampere-milliseconds, not mAh or mW.

## Temperatures

macOS SMC spells out `CPU die temperature`/`GPU die temperature`; I did not obtain a raw temperature sample. Android history `Bt=283` and `Bt=285` are raw values; official Android output separately documents `temperature: 512` = `51.2°C` (tenths); `Bv=4057` is a separate voltage field. Turbostat uses `CoreTmp`/`PkgTmp` bare Celsius values `34`, `35`, and [older hardware output](https://raw.githubusercontent.com/BlackDark/prometheus_turbostat_exporter/main/data/turbostat-2026-module.tsv) `36`, `37`. No explicit temperature-difference field, `°K`, or `tempF` found; turbostat documents `--TCC` as an absolute thermal-control threshold, not a difference field.

## Surprises

- Windows counter names are entire paths and are localized; percent is in the name (`% Processor Time`), not values; `Bytes` is spelled out. `PDH-CSV 4.0` identifies a format, not a unit.
- Turbostat rows can have fewer fields when a value is shared across cores; blanks are structural, not zero. Summary `-` is not a numeric value.
- Battery Historian’s `metric` column holds *event names*, not units; Android `Battery Level` is a percent concept with a bare integer, and `Coulomb charge` is separately mAh. Apple’s Power Profiler impact values are not comparable across device models; Apple explicitly reports `0` while charging.
