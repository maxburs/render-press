# Transport

## Sources

| Source | Mark | Start column and value | Code | Unit | End and value | Other time columns |
|---|---|---|---|---|---|---|
| [BART GTFS](https://www.bart.gov/dev/schedules/google_transit.zip) | seen | `arrival_time=18:45:00`; `24:03:00` | C | values/docs: hours:minutes:seconds | end `departure_time=18:46:00`; next stop also possible | `stop_sequence=2` |
| [MBTA predictions](https://api-v3.mbta.com/predictions?filter%5Broute%5D=Red&page%5Blimit%5D=100) | seen | `arrival_time=2026-12-29T00:43:42-05:00` | T | values: datetime | end `departure_time=2026-12-29T00:44:33-05:00` | `arrival_uncertainty=60`, `departure_uncertainty=60` (seconds) |
| [GTFS Realtime example](https://developers.google.com/transit/gtfs-realtime/examples/trip-updates-full) | described | `arrival.time=1656230830` (example) | U | docs: Unix seconds | end `departure.time=1656230890` (example) | `start_time=14:05:00`, `start_date=20220628`, `delay=5` (seconds), header `timestamp=1656230726` |
| [BTS flights notebook](https://github.com/dgamee/Airline-On-Time-Performance/blob/master/Airline%20On-Time%20Performance.ipynb), [dictionary](https://www.transtats.bts.gov/DL_SelectFields.aspx?QO_fu146_anzr=b0-gvzr&gnoyr_VQ=FGJ) | seen | `DepTime=1343.0`; `903.0` | D | docs: local `hhmm` | end `ArrTime=1451.0`; `1203.0`; length `ActualElapsedTime` (none seen) | `CRSDepTime=1325`, `CRSArrTime=1435`, `TaxiIn=4.0`, `TaxiOut=9.0` |
| [Citi Bike January 2024](https://s3.amazonaws.com/tripdata/JC-202401-citibike-tripdata.csv.zip), [schema](https://citibikenyc.com/system-data) | seen | `started_at=2024-01-15 15:18:07` | T | values: datetime, seconds | end `ended_at=2024-01-15 15:32:44` | none |
| [NYC yellow taxi](https://data.cityofnewyork.us/resource/2upf-qytp.json?$limit=3), [2018 sample](https://data.cityofnewyork.us/resource/t29m-gskq.json?$limit=3&$where=tpep_pickup_datetime%20between%20%272018-01-01T00:00:00%27%20and%20%272018-02-01T00:00:00%27) | seen | `tpep_pickup_datetime=2019-01-01T00:46:40.000` | T | values: datetime, milliseconds | end `tpep_dropoff_datetime=2019-01-01T00:53:20.000` | none |
| [Chicago taxi BigQuery output](https://github.com/Laetitia-Deken/Chicago_Taxi_Trips/blob/main/Chicago_Taxi_Trips_BQ_Python_SQL.ipynb), [dictionary](https://data.cityofchicago.org/Transportation/Taxi-Trips-2013/6h2x-drp2) | seen | `trip_start_timestamp=2017-12-31 02:00:00+00:00` | T | values: datetime; docs: rounding to 15 minutes | end `trip_end_timestamp=2017-12-31 02:15:00+00:00`; length `trip_seconds=360` | none |
| [AISHub sample responses](https://www.aishub.net/api?tab=samples#samples-json) | seen | `TIME=2026-10-27 09:50:30 GMT`; raw `TSTAMP=1793094630` | T/U | values/docs: UTC / Unix seconds | `ETA=10-27 09:00`; raw `ETA=711232`; no voyage start column | `DEST=DINTELHAVEN` |
| [NOAA AIS daily ZIP](https://coast.noaa.gov/htdata/CMSP/AISDataHandler/2023/AIS_2023_01_01.zip) | seen | `BaseDateTime=2023-01-01T00:00:05` | T | values: datetime, seconds; no zone suffix | next position per `MMSI`; no end column | `Status=15`, `MMSI=368926035` |
| [UK railway raw CSV](https://raw.githubusercontent.com/Youseff-Elgabry/UK_Train_Rides_Project/main/Raw_Data/railway.csv) | seen | `Departure Time=9:45:00` | D | values: clock, seconds | end `Arrival Time=11:35:00`; `Actual Arrival Time=11:40:00` | `Date of Journey=1/1/2024`, `Time of Purchase=11:23:01` |
| [GBFS alerts](https://github.com/MobilityData/gbfs/blob/v2.3/gbfs.md#system_alertsjson) | described | `start=1604448000` (official example) | U | docs: Unix seconds | end `end=1604674800` (example); optional | `last_updated=1604519393` |

## Numbers with a unit in the name

No time-unit suffix was found on a start/end column in these sources. `trip_seconds` is a **length**, not a start; `ActualElapsedTime`, `CRSElapsedTime`, `AirTime`, `TaxiIn`, `TaxiOut` are also lengths (minutes in BTS docs). `start`, `end`, raw AISHub `TSTAMP` and GTFS `time` are Unix **without** a unit suffix; `DepTime` and `ArrTime` are encoded local clocks, not Unix or offsets.

## Lengths of spans and runs

BART: dwell 0–300 seconds; first-to-last trip 180–6,960 seconds; service extent `04:28:00`–`25:52:00` (21h24m). UK: scheduled 900–16,200 seconds and actual 900–17,280 seconds after rollover; dataset January–April 2024. Chicago notebook: `trip_seconds` 0–86,400 seconds in its displayed summary; actual samples include 0, 360 and 1,680 seconds. Citi sample: 3m22s–14m37s; NYC: 0 and 6m40s–19m12s in fetched samples. MBTA sample: 51 seconds. Flights: no extrema seen; dataset 2004–2008. NOAA: daily file; voyage length none seen. AISHub ETA is an estimate, not a voyage duration.

## Unfinished or missing

MBTA: `departure_time=null` with `arrival_time=2026-12-29T00:54:27-05:00`. UK: empty CSV `Actual Arrival Time` for 1,880 `Cancelled` rows; scheduled `Arrival Time` remains populated. Chicago notebook: 18,436 null `trip_end_timestamp`; 1,302,057 null `trip_seconds`; zero `trip_start_timestamp` nulls. NYC fetched a genuine zero-length trip: identical populated start/end. BART: no empty timing fields in 37,825 rows. GTFS Realtime `SKIPPED` permits both absent; GBFS permits omitted `end` when none planned. AISHub: raw `ETA=0`/`1596` or empty; human `00-00 00:00`/`00-00 24:60`.

## What the rules get wrong

- **1/2:** GBFS `start=1604448000`, `end=1604674800`, AISHub raw `TSTAMP=1793094630`, and GTFS example `time=1656230830` are Unix seconds without a qualifying suffix; the name-only rule would require flags or classify wrongly.
- **3/4:** UK `Departure Time=23:30:00`, `Arrival Time=0:50:00` (961 raw negative differences) are next-day clocks, not a mix; `Date of Journey` is separate. Names do not match automatic start/end words. BART `arrival_time=24:03:00` and `departure_time=24:03:00` likewise don't match the start/end list and exceed 24 hours. Automatic selection could ignore them or treat them as time-of-day.
- **4/6:** MBTA `departure_time=null` at a terminal is not proof of an ongoing span; UK `Actual Arrival Time` empty plus `Journey Status=Cancelled` is not an unfinished journey. Rule 6 would draw them to “now” or imply completion.
- **3/5:** Chicago's `trip_start_timestamp=2017-12-31 02:00:00+00:00`, `trip_end_timestamp=2017-12-31 02:15:00+00:00`, `trip_seconds=360`: rounded clocks imply 900 seconds but the meter says 360; use the explicit length when precision matters.
- **1/4:** BTS `DepTime=903.0` loses `09:03` leading zero in pandas; `ArrTime=1203.0` is destination-local, not necessarily comparable without airport zones. A name-based picker misses them.

## Surprises

- AISHub `ETA=10-27 09:00` is 50m30s **before** position `09:50:30` that same day; stale estimates are not completed voyages.
- GTFS static `arrival_time`/`departure_time` are dwell endpoints at a stop; using next stop instead charts movement. `start_pickup_drop_off_window`/`end_pickup_drop_off_window` are separately defined alternatives. The GTFS anchor is “noon minus 12h,” not midnight on DST days; [service-day issue](https://github.com/northguild/gmt/issues/205).
