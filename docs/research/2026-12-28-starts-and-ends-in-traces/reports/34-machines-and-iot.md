# Machine states and home automation

## Sources

| Source | Mark | Start column and value | Code | Unit location / unit | End: kind, column and value | Other time columns |
|---|---|---|---|---|---|---|
| [Home Assistant history](https://community.home-assistant.io/t/rest-api-history-and-current-state/823650) / [REST](https://contributors.home-assistant.io/core/internals/rest-api/#get-apihistoryperiodtimestamp) | seen (pasted output) | `last_changed` = `2025-01-06T19:55:10.384827+00:00` | T | values / ISO seconds | next: `last_changed`, none seen | `last_updated` = same; `last_reported` in [state model](https://contributors.home-assistant.io/data/reference/data-model/) |
| [Home Assistant logbook](https://www.withone.ai/knowledge/home-assistant/conn_mod_def%3A%3AGM9IMSFXc6g%3A%3Abev4VbQBTbe2XxGmPZpgSg) / [schema](https://raw.githubusercontent.com/home-assistant/core/dev/homeassistant/components/logbook/const.py) | seen (documented response) | `when` = `2020-06-20T16:44:26.127295+00:00` | T | values / ISO seconds | next/pair: `when` = `2020-06-21T02:59:06.015463+00:00` | `end_time` query bound; state in `message` |
| [Brick plant downtime](https://zenodo.org/records/17855209/files/DowntimeDataset.csv?download=1) | seen | `StopStartTime` = `2025-09-22 07:15` | T | values / minutes; timezone absent | end `StopEndTime` = `2025-09-22 10:31`; length `StopDuration(min)` = `196.9` | `Date` = `9/22/25` |
| [Brick plant after LSS](https://zenodo.org/records/17855209/files/DowntimeDataset_afterLSS.csv?download=1) | seen | `Stop start time` = `2026-01-30 07:15` | T | values / minutes; timezone absent | end `Stop end time` = `2026-01-30 07:23`; length `Stop duration (min) (TTR)` = `9` | `Date` = `1/30/26` |
| [Soda batch productivity](https://raw.githubusercontent.com/safiramadania/Manufacture-KPI-Dashboard/main/data_raw/line-productivity.csv) | seen | `Start Time` = `22:55:00` | D | values / HH:MM:SS; separate date | end `End Time` = `1900-01-01 01:05:00` | `Date` = `2024-09-03` |
| [Discrete manufacturing company A](https://raw.githubusercontent.com/HumanCenteredTechnology/SME-Manufacturing-Dataset/main/company_A.csv) / [schema](https://github.com/HumanCenteredTechnology/SME-Manufacturing-Dataset) | seen | `ts` = `2021-03-30 10:39:11+00:00` | T | values / ISO seconds | next: `ts` = `2021-03-30 10:39:12+00:00` | `status_time` = `1.0`; `cycle_time` = `0.0` (docs: seconds) |
| [ALPI packaging alarms](https://data.mendeley.com/public-files/datasets/4nhx2x67cd/files/1c780d52-c22c-42f9-9880-89b97fa0b9cc/file_downloaded) | seen (provider's raw-row example) | `timestamp` = `2019-02-21 19:57:57.532` | T | values / milliseconds; timezone unspecified | next event if requested; none seen | `alarm` = `139`; `serial` = `4` |
| [WinCC alarm CSV](https://docs.tia.siemens.cloud/r/en-us/v21/working-with-alarms-basic-panels-panels-comfort-panels-rt-advanced-rt-professional/reference-basic-panels-panels-comfort-panels-rt-advanced-rt-professional/structure-of-.csv-files-that-contain-alarms-panels-comfort-panels-rt-advanced-rt-professional) | seen (official sample via search) | `Time_ms` = `37986550590,27` | X | name misleading; docs: divide by 1,000,000 for days | pair: `StateAfter` = `1` (incoming); next value `37986550682,87` | `TimeString` = `30.06.99 13:12:51`; `MsgNumber` = `110001` |
| [Ignition tag historian](https://forum.inductiveautomation.com/t/mssql-datevalue-null/103442) | seen (SQL output) | `t_stamp` = `1741086679216` | U | docs / Unix milliseconds | next: none seen; no end in shown row | `datevalue` = NULL; `intvalue` (none seen) |
| [Ignition historian scan periods](https://www.docs.inductiveautomation.com/docs/8.1/appendix/reference-pages/ignition-database-table-reference#sqlth_sce) | described | `start_time` (none seen) | U | docs / Unix milliseconds | end `end_time` (none seen) | `rate` ms; also `sqlth_partitions.start_time`/`end_time` |
| [Ignition alarm journal](https://www.docs.inductiveautomation.com/docs/8.1/appendix/reference-pages/ignition-database-table-reference#alarm_events) | described | `eventtime` (none seen) | T | docs / datetime | pair: `eventtype` `0` active, `1` cleared, `2` acknowledged | `eventid` groups them; no end column |
| [OpenPLC telemetry (synthetic)](https://raw.githubusercontent.com/davidivory/ICS-Telemetry-Dataset/main/openplc/normal/openplc_normal.csv) | seen | `timestamp` = `2025-08-01T08:00:26Z` | T | values / seconds | pair: `event_type` = `cycle_start` / `cycle_end`; end `2025-08-01T08:00:36Z` (different device) | `device_id`; `cycle` = `90` / `50` |
| [EAGLE-I county outages](https://ndownloader.figshare.com/files/42547717) / [metadata](https://api.figshare.com/v2/articles/24237376) | seen | `run_start_time` = `2014-11-01 04:00:00` | T | docs / UTC; 15-minute sampling | next snapshot, none seen; no explicit end | `customers_out` = `12` |

## Numbers with a unit in the name

`Time_ms`: **not Unix, offset or duration**; fixed 1899 date serial scaled by 1,000,000 (days). `StopDuration(min)` and `Stop duration (min) (TTR)` are lengths. `status_time` has no named unit; README omits it. Ignition's `start_time`/`end_time` and `t_stamp` lack suffixes but are Unix milliseconds.

## Lengths of spans and runs

Brick downtime (635 rows): `3.1`–`276.8` min; run `2025-09-22 07:15`–`2025-12-18 09:19`. After LSS (540): `2`–`480` min; `2026-01-30 07:15`–`2026-04-03 15:00`. Soda batches (31): `60`–`205` min; cross-midnight `22:55:00`–`01:05:00` = `130` min; file `2024-08-29`–`2024-09-03`. Company A: adjacent `1`/`3` s; extrema none seen. ALPI: `2019-02-21`–`2020-06-17`, no spans. WinCC pair: `8` s. Ignition/HA/outages: extrema none seen; EAGLE-I cadence `15` min.

## Unfinished or missing

Ignition `datevalue` is NULL for non-date tag values; `retired` is NULL while active. Soda downtime has empty factor cells; `End Time` sentinel `1900-01-01` is a placeholder. Brick `ExtraText` can be empty or `-`; no empty start/end in 635/540 checked rows. HA history may omit the last state; logbook has no end. Ignition alarm absence of `1` (cleared) is not a timestamp sentinel. Other conventions: none seen.

## What the rules get wrong

- **1:** `Time_ms` = `37986550590,27` would be milliseconds; divide by `1,000,000` for days. `t_stamp` = `1741086679216` is Unix ms despite lacking a unit or `ts`/`timestamp`; a flag would be required.
- **2:** Ignition `start_time`/`end_time` are Unix ms without suffixes; renaming to `start_time_ms` would explicitly misclassify as offsets. No numeric span values seen.
- **3:** Soda `Start Time` = `22:55:00` plus `End Time` = `1900-01-01 01:05:00`: strict matching would reject the time-of-day/datetime sentinel mix, although its next-day meaning is clear.
- **4:** HA `last_changed`/`when` are not start words; company A's `ts` and ALPI's `timestamp` are T but excluded as starts. Point events need a flag or next-row logic.
- **6:** HA history/logbook and alarms are point events; absent end does not prove continued running. Ignition `2` acknowledges, not clears.

## Surprises

- HA `last_changed` tracks state, `last_updated` state or attributes, `last_reported` reports; `last_updated` can move without the state changing.
- WinCC adjacent sample numeric values differ by `92.60` scaled days (~8 s), matching displayed clocks; the official sample's displayed `30.06.99` and conversion example's `12/31/2003` for `37986` should not be conflated.
- EAGLE-I reports county customer counts, not individual outage durations; `0` is not an end marker.
