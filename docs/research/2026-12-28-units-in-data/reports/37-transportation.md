# Transportation: where units live

## Sources

| Dataset/API/format | Where | Exact fields and sample values | Evidence |
|---|---|---|---|
| [GTFS Schedule reference](https://gtfs.org/documentation/schedule/reference/) / [official examples](https://gtfs.org/getting-started/example-feed/) | 2, 3, 4 | `headway_secs`: `300`, `180`; `shape_dist_traveled`: `6.8310`, `15.8765`; `fare_attributes.txt`: `price` `0.50`, `2.50` beside `currency_type` `USD`; `arrival_time` `0:06:10` | **docs** |
| [GTFS-Realtime reference](https://gtfs.org/documentation/realtime/reference/) | 2, 4 | `delay`: `30` seconds (example); `time`: POSIX seconds; `speed`: meters/second; `odometer`: meters; `bearing`: `0` north, `90` east; `occupancy_percentage`: `100` | **docs** |
| [EPA vehicles CSV, California mirror](https://publish.data.ca.gov/dataset/vehicle-fuel-economy/resource/f5715940-3fef-4d60-9679-40a11ae6e3fe) / [EPA emissions guide](https://www.epa.gov/greenvehicles/greenhouse-gas-emissions-typical-passenger-vehicle) | 2, 4 | `city08`: `18`, `20`; `highway08`: `25`, `26`; `comb08`: `21`, `22` (mpg); `co2TailpipeGpm`: `423.1904762`, `403.9545455` (grams/mile); `fuelCost08`: `1900`, `1850`; `fuelType1`: `Regular Gasoline` | **seen** (CSV); primary [fuel download](https://www.fueleconomy.gov/feg/download.shtml) was down |
| [FAA airport status XML](https://nasstatus.faa.gov/api/airport-status-information) | 1 | `Avg`: `1 hour and 30 minutes`, `36 minutes`; `Max`: `3 hours and 18 minutes`, `1 hour and 17 minutes`; `Min`: `31 minutes` | **seen** |
| [BTS On-Time CSV, January 2024](https://transtats.bts.gov/PREZIP/On_Time_Reporting_Carrier_On_Time_Performance_1987_present_2024_1.zip) / [field definitions](https://transtats.bts.gov/DL_SelectFields.aspx?gnoyr_VQ=FGJ&QO_fu146_anzr=b0-gvzr) | 4 | `DepDelay`: `-5.00`, `-6.00`; `ArrDelay`: `-11.00`, `-28.00`; `AirTime`: `184.00`, `168.00`; `Distance`: `1148.00`; delays/air time/taxi minutes, distance miles | **seen** |
| [OpenSky state vectors](https://openskynetwork.github.io/opensky-api/rest.html) / [documented example](https://openskynetwork.github.io/opensky-api/index.html) | 4 | `velocity`: `230` m/s; `true_track`: `30` degrees; `latitude`: `51.89`; `baro_altitude`: `11500` meters; `geo_altitude`: meters; `vertical_rate`: m/s | **docs** (example, not authenticated API response) |
| [NHTSA FARS 2022 CSV](https://static.nhtsa.gov/nhtsa/downloads/FARS/2022/National/FARS2022NationalCSV.zip) | 1, 4 | `TRAV_SP`: `65`, `55`; `TRAV_SPNAME`: `065 MPH`, `055 MPH`; `VSPD_LIMNAME`: `65 MPH`, `35 MPH`; `DR_WGTNAME`: `238 lbs.`, `135 lbs.`; `UNITTYPE`: `1`; `UNITTYPENAME`: `Motor Vehicle In-Transport (Inside or Outside the Trafficway)` | **seen** |
| [Citi Bike trip CSV](https://s3.amazonaws.com/tripdata/202401-citibike-tripdata.zip) / [system data](https://citibikenyc.com/system-data) | 4 | `started_at`: `2024-01-24 09:03:33.533`; `ended_at`: `2024-01-24 09:06:53.535`; `start_lat`: `40.7869946`; `rideable_type`: `classic_bike`; historic `Trip Duration (seconds)` documented | **seen** |
| [Divvy trip CSV](https://divvy-tripdata.s3.amazonaws.com/202401-divvy-tripdata.zip) / [system data](https://divvybikes.com/system-data) | 4 | `started_at`: `2024-01-12 15:30:27`; `ended_at`: `2024-01-12 15:37:59`; `start_lat`: `41.903267384`; `member_casual`: `member`; `rideable_type`: `electric_bike` | **seen** |
| [NYC yellow taxi API](https://data.cityofnewyork.us/resource/4b4i-vvec.json?$limit=1) / [dictionary](https://data.cityofnewyork.us/api/views/4b4i-vvec) | 4 | `trip_distance`: `0.97` (explicitly miles); `fare_amount`: `9.3`; `total_amount`: `14.3`; `store_and_fwd_flag`: `N`; fare values have no currency symbol | **seen** |
| [Caltech ACN-Data public session export](https://ev.caltech.edu/dataset) | 2, 4 | `kWhDelivered`: `13.504`; `WhPerMile`: `438`; `kWhRequested`: `35.04`; `milesRequested`: `80`; `timezone`: `America/Los_Angeles` | **seen** (public web export, not the authenticated API) |

## Unit columns

The only separate unit-like column found was GTFS `currency_type`: ISO 4217 codes (`USD`; reference also lists `CAD`, `EUR`, `JPY`). No exact `unit`, `units`, `unit_of_measurement` or `uom` column appeared. FARS `TRAV_SPNAME`/`VSPD_LIMNAME`/`DR_WGTNAME` are companion **measurement-and-unit** columns, not unit-only: `065 MPH`, `65 MPH`, `238 lbs.`; `TRAV_SPNAME` also contains `Stopped Motor Vehicle In-Transport`. Across these 11 sources, 2 explicitly embed units in values (FAA, NHTSA), 1 has a separate currency unit column, and 10 use schema/metadata; categories overlap. This is a convenience sample, not a prevalence estimate.

## False positives

- FARS `UNITTYPE`/`UNITTYPENAME`: categorical vehicle/unit type, not measurement; `1` and the vehicle-type label above.
- NYC `store_and_fwd_flag`: `N` is not newtons; `ratecodeid` is a rate category, not a unit. Bike `member_casual`: `member`/`casual`, not units.
- EPA `fuelType1`: `Regular Gasoline` is fuel type; `mpgData` is a flag, not a value in mpg. GTFS `route_type`: `3` is bus, not a measurement. ACN `timezone` is a timezone, not a unit.

## Temperatures and surprises

- No temperature values, `temp_c`/`tempF` variants, or temperature differences observed. FAA `WeatherDelay` is delay minutes, not temperature; FARS `WEATHERNAME` includes `Clear`, not a temperature.
- FAA embeds hours/minutes in values; BTS gives bare signed minutes. GTFS-Realtime gives signed seconds. These are duration differences, not temperature deltas.
- GTFS `shape_dist_traveled` uses the same units in two files but the spec does not mandate which distance unit; its example is kilometers. `headway_secs` is explicitly seconds.
- ACN has mixed-case embedded units (`WhPerMile`, `kWhDelivered`); the website’s public export returns JSON, not CSV. NHTSA’s paired `NAME` columns sometimes contain both amount and suffix; those columns are not interchangeable with a unit column.
