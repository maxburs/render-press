# Time tracking, calendars and schedules

## Sources

| Source with a link | Mark | Start column and one value as written | Start code | Unit location / unit | How it ends (column and value) | Other time columns in the row |
|---|---|---|---|---|---|---|
| [Toggl CSV fixture](https://raw.githubusercontent.com/aamirtechs/toggl-timesheet-doctor/main/examples/sample.csv) | seen | `Start date`=`2026-12-14`; `Start time`=`09:00:00` | D/T | values: date, clock; `Duration` HH:MM:SS | end `End date`=`2026-12-14`, `End time`=`12:00:00`; `Duration`=`03:00:00` | — |
| [Toggl API](https://engineering.toggl.com/docs/track/tracking/) | seen | `start`=`1984-01-30T09:08:04+00:00` | T | values: datetime; docs: `duration` seconds | end `stop`: null in request; length `duration`=`-1` running | `at`=`1984-01-30T09:08:12+00:00` (last update) |
| [Toggl Timeline](https://support.toggl.com/en-us/article/exporting-data-z53uki/) | described | `Start Time UNIX` (human label); none seen | U | docs: Unix seconds, `/86400` | end `End Time UNIX`; none seen | `Duration` derived |
| [Harvest v2](https://help.getharvest.com/api-v2/timesheets-api/timesheets/time-entries/) | seen | `started_time`=`3:00pm` | D | values: 12-hour clock | end `ended_time`=`5:00pm`; length `hours`=`2.11` | `spent_date`=`2017-03-02`; `timer_started_at`=`null`; `created_at`=`2017-06-27T15:50:15Z` |
| [Clockify API example](https://api.stackexchange.com/2.3/questions/60714762?site=stackoverflow&filter=withbody) ([schema](https://docs.clockify.me/openapi.json)) | seen | `timeInterval.start`=`2018-06-12T14:00:37Z` | T | values: datetime; `duration` ISO text | end `timeInterval.end`=`2018-06-12T14:01:41Z`; length `timeInterval.duration`=`PT1M4S` | `timeZone`=`America/New_York` (schema example) |
| [RotaCloud shifts](https://rotacloud-api-docs.netlify.app/openapi.json) ([unit](https://github.com/ChemicalLuck/rotacloud-mcp-node/blob/main/README.md#dates-and-times)) | seen | `start_time`=`1401789600` | U | docs: Unix seconds | end `end_time`=`1401816600`; `minutes_break`=`30` | `created_at`=`1463650395`; `updated_at`=`null`; `claimed_at`=`null` |
| [RotaCloud attendance](https://rotacloud-api-docs.netlify.app/openapi.json) | seen | `in_time`=`1401789600` | U | docs: Unix seconds | end `out_time`=`1401816600`; `hours`=`7` | `minutes_break`=`30`; `hours_auto`=`8`; `in_time_clocked`=`1401789600` |
| [RotaCloud availability](https://rotacloud-api-docs.netlify.app/openapi.json) | seen | `start_time`=`03:15` | D | values: HH:MM | end `end_time`=`09:15` | `date`=`2017-04-03`; `available`/`unavailable` arrays |
| [OSM opening hours](https://raw.githubusercontent.com/opening-hours/opening_hours.js/main/test/test.en.log) ([spec](https://wiki.openstreetmap.org/wiki/Key:opening_hours/specification)) | seen | `opening_hours`=`Mo 15:00-16:00 off` | D | values: HH:MM | end embedded `16:00`; `off`=closed | weekday embedded |
| [iCalendar timed fixture](https://raw.githubusercontent.com/icalendar/icalendar/main/spec/fixtures/two_date_time_events.ics) | seen | `DTSTART;TZID=America/New_York`=`20140714T090000` | T | values: datetime; TZID | end `DTEND;TZID=America/New_York`=`20140714T100000` | `CREATED`=`20140731T162556Z`; `DTSTAMP`=`20140731T164042Z` |
| [iCalendar all-day fixture](https://raw.githubusercontent.com/icalendar/icalendar/main/spec/fixtures/two_day_events.ics) | seen | `DTSTART;VALUE=DATE`=`20140714` | T | values: date; DATE parameter | end `DTEND;VALUE=DATE`=`20140715` exclusive | `CREATED`=`20140731T162556Z` |
| [Swiss Python Summit schedule](https://raw.githubusercontent.com/rnestler/sps-speaker-notes/main/2024/schedule.json) ([schema](https://c3voc.de/schedule/schema.json)) | seen | `date`=`2024-10-17T09:00:00+02:00`; `start`=`09:00` | T/D | values: ISO datetime / clock; `duration` HH:MM | length `duration`=`00:05`; no `end` | `day_start`=`2024-10-17T04:00:00+02:00`; `day_end`=`2024-10-18T03:59:00+02:00` |
| [XMLTV fixture](https://raw.githubusercontent.com/XMLTV/xmltv/master/t/data/test.xml) ([DTD](https://raw.githubusercontent.com/XMLTV/xmltv/master/xmltv.dtd)) | seen | `start`=`200006031633` | T | values: datetime (UTC if no zone); `length units` explicit | length `length units="minutes"`=`60`; DTD example `stop`=`20220331190000 +0000` | `date`=`19901011` (metadata) |
| [FET school timetable](https://raw.githubusercontent.com/npp2000/AGS-Timetable/main/Primary%20School_data_and_timetable.fet) | seen | `Hour/Long_Name`=`08:00-08:40` | D | values: clock | end embedded `08:40`; `P2`=`08:40-09:20` | `Days_List/Day/Name`=`M`; `Hour/Name`=`P1` |
| [Rostera shifts](https://ownware.io/p/rostera/api) | described | `start`=`09:00` (request) | D | values: HH:MM | end `end`=`17:00`; `duration_minutes` derived | `date`=`2026-08-10`; `crosses_midnight` derived |

## Numbers with a unit in the name

RotaCloud `start_time`/`end_time`: Unix **seconds** for shifts, **time-of-day strings** for availability; `in_time`/`out_time`: Unix seconds. No unit-bearing offset starts/ends found. `minutes_break`, `duration_minutes`, `hours`: lengths. Toggl `Start Time UNIX`/`End Time UNIX`: seconds (human labels, not verified JSON keys).

## Lengths of spans and runs

Toggl fixture: 0 seconds, 1 minute nonzero, 25 hours longest; Dec 14–25. Harvest: 1–2 hours; 4 entries across Mar 1–2. Clockify: 64 seconds. RotaCloud: 7h30m elapsed, 30m break; availability 6h; attendance `hours` 7 vs `hours_auto` 8. Summit: 5–45 minutes, 22 events; first 2024-10-17 09:00, last 2024-10-18 17:00; day windows 23h59m each. XMLTV: 60m fixture. iCalendar: timed fixture 1h; all-day fixture 1 day. FET: 08:00–14:30 (6h30m); 30m break, 40m periods/lunch. Rostera: 8h example; DST can produce 7h/9h. Other limits: none seen.

## Unfinished or missing

Toggl: API `stop:null`, `duration:-1` running; CSV empty end/date/duration on two rows, empty start/date on another. Harvest: `ended_time:null` with `is_running:true`; `timer_started_at:null` stopped; duration-only example: `started_time:null`, `ended_time:null`. RotaCloud: `out_time:null` leaves attendance open; availability example `00:00`→`00:00` under `unavailable`, `available:[]`. iCalendar [spec](https://www.icalendar.org/iCalendar-RFC-5545/3-6-1-event-component.html): absent end = zero duration for datetime, one day all-day. XMLTV: optional `stop`, fixture omits it; DTD says next programme’s start normally ends it. Clockify/Rostera/FET missing starts: none seen.

## What the rules get wrong

- **1/2:** RotaCloud `start_time`=`1401789600`, `end_time`=`1401816600` are Unix seconds without `unix/epoch/ts/timestamp`; rule 2 would call them plain numbers. The identical keys `start_time`=`03:15`, `end_time`=`09:15` are clocks in availability.
- **3/4:** Harvest `started_time`=`3:00pm`, `ended_time`=`5:00pm`, `spent_date`=`2017-03-02`; `created_at`=`2017-06-27T15:50:15Z` is not work start. Datetime preference would chart June 27 instead of March 2. `hours`=`2.11` differs from the clock interval.
- **3/4:** Summit `start`=`09:00` is a clock; `date`=`2024-10-17T09:00:00+02:00` supplies the date. `date` is not named like a start; treating `09:00` as an offset gives a meaningless origin. Rule 3 does not explicitly cover split day/date and clock, as in FET/Rostera too.
- **6:** iCalendar missing `DTEND` is not “still going”: datetime ends at start; all-day `DTSTART;VALUE=DATE:20140714` ends a day later. Google Calendar supplies an end even with `endTimeUnspecified:true` ([reference](https://developers.google.com/workspace/calendar/api/v3/reference/events)).

## Surprises

- Clockify’s detailed report has start/end date/time columns; `Duration (decimal)` sample `2.5` is hours ([formatter](https://github.com/tristanpoland/Clockify_CSV_FMT)); API uses ISO duration, but v1’s schema example `"8000"` has no described unit.
- iCalendar `DURATION:PT15M` replaces `DTEND`; `P1D` can span 23/25 hours across DST ([RFC](https://www.icalendar.org/iCalendar-RFC-5545/3-3-6-duration.html)).
- XMLTV intervals are half-closed; OSM uses `24:00` as an end, not 00:00. The conference schema deprecates `start`/`duration` for `date`/`end`; the 2024 export still used them.
- No numeric offsets (O), arbitrary monotonic values (M), or clock offsets (C) were seen; D clocks are wall time, not elapsed time.
