# Astronomy, space and earth science

## Sources

| source with a link | mark | start column and one value as written | start code | unit location and unit | end/length/next/pair, column and value | other time columns in same row |
|---|---|---|---|---|---|---|
| [HST MAST CSV](https://archive.stsci.edu/hst/search.php?sci_data_set_name=J8D101010&outputformat=CSV) | seen | `Start Time`=`2002-11-24 19:26:20` | T | values; datetime | end `Stop Time`=`2002-11-24 20:13:09`; length `Exp Time`=`2280.000` | `Release Date`=`2003-11-25 00:52:52` |
| [Swift master](https://heasarc.gsfc.nasa.gov/W3Browse/all/swiftmastr.html); [query rows](https://heasarc.gsfc.nasa.gov/db-perl/W3Browse/w3query.pl?tablehead=name%3Dswiftmastr&Action=Query&Coordinates=Equatorial&Fields=All&sortvar=start_time&ResultMax=3) | seen | `start time`=`2004-11-21 06:00:00` | T | values; datetime | end `stop time`=`2004-11-21 12:00:00`; length `xrt exposure`=`0.00000` | `archive date`=`2004-11-28`; `processing date`=`2006-11-14` |
| [Fermi monitored sources](https://heasarc.gsfc.nasa.gov/W3Browse/all/fermilasp.html); [query rows](https://heasarc.gsfc.nasa.gov/db-perl/W3Browse/w3query.pl?tablehead=name%3Dfermilasp&Action=Query&Coordinates=Equatorial&Fields=All&sortvar=time&ResultMax=3) | seen | `met start`=`239673600.0000`; `time`=`2008-08-05 23:59:59.00` | M; T | docs, seconds since 2001.0 excluding leap seconds | end `met end`=`240278400.0000`; `end time`=`2008-08-12 23:59:59.00`; `duration`=`6.0480e+05` | simultaneous UTC and mission time |
| [Kepler MAST CSV](https://archive.stsci.edu/kepler/data_search/search.php?ktc_kepler_id=757076&action=Search&outputformat=CSV) | seen | `Actual Start Time`=`2009-05-02 00:54:56.370` | T | values; datetime | end `Actual End Time`=`2009-05-11 17:51:31.210` | `Release Date`=`2010-06-15 00:00:00.000` |
| [N2YO satellite passes](https://www.n2yo.com/api/) | seen | `startUTC`=`1521368025` | U | docs, Unix seconds (`UTC` is not a unit) | end `endUTC`=`1521368660`; length `duration`=`485` (visual passes) | `maxUTC`=`1521368345`; `startAz`=`307.21` degrees |
| [RINEX 2.11 GPS](https://geodesy.noaa.gov/CORS/RINEX211.txt) | described | `Toe Time of Ephemeris`=`.409904000000D+06` (published example) | M | docs, seconds of GPS week | no span end; `Transmission time of message`=`.406800000000D+06` | `GPS Week # (to go with TOE)`=`.102500000000D+04`; `Toc`=`99 9 2 17 51 44.0` |
| [NOAA GOES historical flares](https://www.ngdc.noaa.gov/stp/space-weather/solar-data/solar-features/solar-flares/x-rays/goes/xrs/goes-xrs-report_2016.txt); [format](https://www.ngdc.noaa.gov/stp/space-weather/solar-data/solar-features/solar-flares/x-rays/goes/xrs/documentation/miscellaneous/software/xraydatareports.pro) | seen | `Start time of x-ray event`=`0438` (fixed-width, no header) | D | docs, `hhmm` UTC; date in same record | end `End time`=`0451`; peak `Max time`=`0441` | date encoded `31777160101` (2016-01-01); no datetime column |
| [NOAA SWPC GOES JSON](https://services.swpc.noaa.gov/json/goes/primary/xray-flares-7-day.json) | seen | `begin_time`=`2026-12-27T00:37:00Z` | T | values; ISO UTC | end `end_time`=`2026-12-27T00:43:00Z` | `time_tag`=`2026-12-27T00:37:00Z`; `max_time`=`2026-12-27T00:40:00Z`; `max_ratio_time` can be null |
| [NOAA Storm Events 1972 CSV](https://www.ncei.noaa.gov/pub/data/swdi/stormevents/csvfiles/StormEvents_details-ftp_v1.0_d1972_c20260323.csv.gz); [README](https://www.ncei.noaa.gov/pub/data/swdi/stormevents/csvfiles/README) | seen | `BEGIN_DATE_TIME`=`18-JUN-72 15:17:00`; `BEGIN_TIME`=`1517` | T; D | values, date and `hhmm`; timezone separate | end `END_DATE_TIME`=`18-JUN-72 15:17:00`; `END_TIME`=`1518` | `CZ_TIMEZONE`=`CST`; `BEGIN_YEARMONTH`=`197206`; `BEGIN_DAY`=`18` |
| [USGS earthquake CSV](https://earthquake.usgs.gov/fdsnws/event/1/query?format=csv&starttime=2024-01-01&endtime=2024-01-02&minmagnitude=5) | seen | `time`=`2024-01-01T07:10:09.476Z` | T | values; ISO UTC | no end/length; `next` only if chosen | `updated`=`2026-12-23T11:05:45.235Z` |
| [EMSC QuakeML picks](https://www.seismicportal.eu/fdsnws/event/1/query?format=xml&eventid=20240101_0000088&includeallorigins=true&includearrivals=true) | seen | `pick/time/value`=`2024-01-01T07:10:27.7Z` | T | values; ISO UTC | no end/length; linked `arrival/pickID`, `phase`=`Pb` | `origin/time/value`=`2024-01-01T07:10:10.91Z`; `creationTime`=`2024-01-01T10:18:27.239189Z` |
| [Paleobiology geological intervals](https://paleobiodb.org/data1.2/intervals/list.json?scale=1&show=colls); [fields](https://paleobiodb.org/data1.2/intervals/list_doc.html) | seen | `eag`=`23.04` (`b_age`, base) | X | docs, Ma (millions of years before present) | `lag`=`2.58` (`t_age`, top) | `nam`=`Neogene`; `itp`=`period` |
| [IERS Bulletin B](https://hpiers.obspm.fr/iers/bul/bulb_new/bulletinb.dat); [MJD definition](https://docs.astropy.org/en/stable/api/astropy.time.TimeMJD.html) | seen | `MJD`=`61315` | X | name, days since 1858-11-17 midnight | next row `MJD`=`61316` (daily sampling) | `DATE`=`2026 10 2`; `UT1-UTC`=`-23.0892` ms |

## Numbers with a unit in the name

`MJD` is a standardized non-Unix epoch (days); `eag`/`lag` are Ma ages, not offsets or arbitrary. `startUTC`/`endUTC`/`maxUTC` are Unix seconds despite no `unix` or unit; `MET_Start`/`MET_End` are fixed mission-relative seconds (not Unix), with no explicit unit suffix. The GPS `Toe` and transmission names have no unit suffix; docs say seconds of GPS week. No `start_time_ms`/`end_ms`-style field was seen.

## Lengths of spans and runs

HST: exposure 2,280 s; wall span 2,809 s. Fermi: 604,800 s (7 d). Kepler: 18 quarters, shortest 9.706 d, longest 97.652 d; whole 2009-05-02–2013-05-11. GOES 2016: 1,194 flares, 2–435 min; SWPC 7-day: 42 flares, 6–236 min. N2YO visual examples: 325–485 s; row `endUTC-startUTC` is 635 s vs reported `duration` 485 s. NOAA 1972: 2,168 zero-length same-day rows; nonzero same-day rows were 1, 4, 6 min. EMSC: 3,958 picks over 1,632.81 s (not an earthquake duration). PBDB Neogene: 20.46 Ma; IERS: 1 d sampling.

## Unfinished or missing

Swift: `xrt exposure`=`0.00000`; docs say zero if no science mode, not unfinished. NOAA 1972: 2,171 date-pairs, no empty endpoints, many equal starts/ends; that is not evidence of ongoing activity. SWPC: 4/42 `max_ratio_time`=`null`; no missing begin/end in that file. Others: none seen; no observed `-1` or zero-date sentinel.

## What the rules get wrong

- **1/2:** N2YO `startUTC=1521368025` is Unix seconds, not a unitless plain number or offset. Fermi `met start=239673600.0000` is not an offset from this observation: a 2001 origin needs a flag, not an assumed 0.
- **3:** NOAA’s `BEGIN_DATE_TIME=18-JUN-72 15:17:00` and `END_DATE_TIME` repeat, while numeric `BEGIN_TIME=1517` and `END_TIME=1518` differ. It is not a datetime/offset mix; they are separate clock fields with inconsistent precision.
- **4:** Fermi’s `time` (datetime) and `end time` (datetime) coexist with named `met start`/`met end`; the latter are not near zero. USGS `time` is a start semantically but not named like a start; `updated` is not an end.
- **5:** MJD `61315` is meaningful standard time; Fermi `239673600` means 2008 in mission time, not an observation-relative offset. Geology would show `23.04→2.58` backwards if fed as start/end.
- **6:** NOAA’s equal start/end means a point, not proof of an ongoing span; Swift zero exposure means no science mode.

## Surprises

- GOES `2310→0101` crosses midnight; dates are separate. HST `Exp Time` excludes overhead. N2YO `duration` is visible time, not full pass time.
- QuakeML arrivals reference picks; there is no end event. `timeResidual=-1.700` is not a span length. GPS `Toe` is reference time for an ephemeris, not a pass start.
