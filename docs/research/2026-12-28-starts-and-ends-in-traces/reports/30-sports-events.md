# Sports and fitness

## Sources

| Source | Mark | Start column and value | Code | Unit location and unit | End: kind, column and value | Other time columns |
|---|---|---|---|---|---|---|
| [StatsBomb events](https://raw.githubusercontent.com/statsbomb/open-data/master/data/events/8658.json) | seen | `timestamp="00:00:00.000"` | C | values: h:m:s.ms; `duration`: seconds, docs | length `duration=1.412` | `period=2`, `minute=45`, `second=0` |
| [NBA live API fixture](https://raw.githubusercontent.com/swar/nba_api/master/tests/unit/live/endpoints/test_live_playbyplay.py) | seen | `timeActual="2021-01-16T00:40:31.3Z"` | T | values: ISO datetime | next: none seen | `clock="PT11M58.00S"` (remaining), `edited="2021-01-16T00:40:31Z"`, `period=1` |
| [NBA ESPN / hoopR CSV](https://raw.githubusercontent.com/sportsdataverse/hoopR-data/main/nba/pbp/csv/play_by_play_2018.csv.gz) | seen | `start_game_seconds_remaining=2504` | X | name: seconds remaining, countdown | end `end_game_seconds_remaining=2520`; next `clock_display_value="11:38"` | `start_quarter_seconds_remaining=704`, `game_date_time="2018-06-09T01:00:00Z"` |
| [nflverse play-by-play](https://github.com/nflverse/nflverse-data/releases/download/pbp/play_by_play_2023.csv.gz) | seen | `time="15:00"` | X | values: m:s remaining; name: seconds for remaining columns | next `time="14:30"` | `qtr=1`, `quarter_seconds_remaining=900`, `game_seconds_remaining=3600`, `start_time="9/10/23, 13:02:43"` (repeated game start) |
| [NHL play-by-play](https://api-web.nhle.com/v1/gamecenter/2024020001/play-by-play) | seen | `timeInPeriod="00:05"` | C | values: m:s; `secondsRemaining`: name, seconds | next `timeInPeriod="00:08"`; pair `period-start="00:00"`/`period-end="20:00"` | `timeRemaining="19:55"`, `startTimeUTC="2024-10-04T17:00:00Z"`, `periodDescriptor.number=1` |
| [MLB live feed](https://statsapi.mlb.com/api/v1.1/game/745927/feed/live) | seen | `about.startTime="2024-08-09T18:11:24.276Z"` | T | values: ISO datetime | end `about.endTime="2024-08-09T18:12:49.732Z"` | `playEvents[].startTime="2024-08-09T18:11:26.608Z"`, `endTime="2024-08-09T18:11:29.924Z"`, `about.isComplete=true` |
| [F1 laps](https://api.jolpi.ca/ergast/f1/2024/1/laps/1.json) / [results](https://api.jolpi.ca/ergast/f1/2024/1/results.json) | seen | `Laps[].number="1"` (lap index, not moment) | X | `Timings[].time`: m:s.ms in values; `Time.millis`: name, ms | length `Timings[].time="1:37.284"`; race `Time.millis="5504742"` | race `date="2024-03-02"`, `time="15:00:00Z"`; `FastestLap.lap="39"` |
| [FastF1 timing](https://docs.fastf1.dev/time_explanation.html) | seen | telemetry `Time="0 days 00:00:02.984000"` | C | values: days/h:m:s.us; pandas Timedelta | next `Time="0 days 00:00:03.224000"` | `SessionTime="0 days 00:00:02.984000"`, `Date="2020-09-06 12:40:03.180"`; `LapStartTime`/`LapStartDate` documented, values none seen |
| [Strava activity fixture](https://raw.githubusercontent.com/stravalib/stravalib/main/src/stravalib/tests/resources/activity.3.json) / [export help](https://support.strava.com/en-us/articles/15401919-how-do-i-export-my-strava-data) | seen | `start_date="2013-12-12T19:36:41Z"` | T | datetime in values; lengths seconds in [API docs](https://developers.strava.com/docs/reference/) | length `elapsed_time=3140` | `start_date_local="2013-12-12T11:36:41Z"`, `moving_time=2892`; effort `start_index=112`, `end_index=204` |
| [GPX track fixture](https://raw.githubusercontent.com/tkrajina/gpxpy/dev/test_files/track_with_speed.gpx) | seen | `trkpt/time="2009-03-02T14:05:52Z"` | T | values: ISO datetime | next `trkpt/time="2009-03-02T14:05:58Z"` | header `gpx/time="2007-03-02T10:34:03Z"` |
| [FIT compressed fixture CSV](https://raw.githubusercontent.com/dtcooper/python-fitparse/master/tests/files/compressed-speed-distance-records.csv) / [SDK](https://raw.githubusercontent.com/garmin/fit-python-sdk/main/tests/test_encode_activity_recipe.py) | seen | `Timestamp=17217869` (CSV; FIT `timestamp`) | M | docs: seconds; legacy fixture, origin unresolved | next `Timestamp=17217874`; session/lap `total_elapsed_time`/`total_timer_time`, values none seen | SDK session/lap `start_time` is FIT datetime, raw value none seen; `event_type="start"`/`"stop"` |

## Numbers with a unit in the name

NBA: `start_game_seconds_remaining=2504`, `end_game_seconds_remaining=2520`, `start_quarter_seconds_remaining=704`, `end_quarter_seconds_remaining=720`, `start_half_seconds_remaining=1304`, `end_half_seconds_remaining=1320`: countdowns, not Unix/offsets. NFL `quarter_seconds_remaining=900`, `half_seconds_remaining=1800`, `game_seconds_remaining=3600`; NHL `secondsRemaining=0`: same. `elapsed_time=3140`, `moving_time=2892` (Strava); `total_elapsed_time`/`total_timer_time` (FIT): seconds, lengths, not start/end; FIT values none seen. F1 `millis="5504742"`: length in ms, not Unix. Strava `start_index=112`/`end_index=204`: stream positions, not time.

## Lengths of spans and runs

StatsBomb: `0.001–16.56 s`, 491 zeroes; final game `minute=95, second=3` (95m03.760s in its last timestamp). NBA: `11:44` to `11:38` = 6s; final remaining `0:0.0`. NFL: `15:00` to `14:30` = 30s; nominal `3600s`. NHL: 20m periods; 3 periods, final `20:00`. MLB: at-bats `12.681–204.815s`; pitches `3.000–28.054s`; 67 at-bats, 277 pitches; first-to-last at-bat `8752.002s`. F1: driver laps `1:32.608–1:57.854`; 57 laps, race `1:31:44.742`. Strava: activity `3140s`; metric splits `395–631s`, efforts `134–2507s`. GPX: successive points `6s, 7s`; whole fixture `13s`. FIT: sample gap `5s`; CSV spans `3875s`.

## Unfinished or missing

StatsBomb: 747 events omit `duration`; 491 explicitly `0.0` (not unfinished). Strava fixture: `pr_rank=null` (not a time); end-index missing: none seen. MLB: `about.isComplete=true`; unfinished end: none seen. FIT SDK base type invalid `0xFFFFFFFF` for uint32; converted missing fields can be `None`. NHL `timeRemaining="00:00"` and NBA `end_game_seconds_remaining=0` mean completion, not missing.

## What the rules get wrong

- **1/2/4:** ESPN `start_game_seconds_remaining=2504`, `end_game_seconds_remaining=2520`: names supply seconds but not forward offsets; automatic start/end would draw a backward interval, and a 2504 origin is misleading. NFL’s `game_seconds_remaining=3600` and NHL’s `secondsRemaining=0` are countdowns too.
- **1/4:** StatsBomb `timestamp="00:00:00.000"` resets for `period=2`; `minute=45` is game time. No start-like field names; charting by timestamp alone overlaps halves. `duration` has no unit in its name.
- **1/4:** NBA live `clock="PT11M58.00S"` is a remaining duration, not a datetime; `timeActual` is datetime but not named `start`.
- **1/2/5:** FIT `Timestamp=17217869` is seconds, but old fixture is below parser’s `0x10000000` datetime threshold; origin unresolved. Garmin standard `start_time` is seconds since `1989-12-31T00:00:00Z`, not Unix or run-relative. Rule 2 would miss a large `start_time` if a unit suffix were added; rule 5 gives meaningless labels here.
- **3/4:** Strava `start_index=112`/`end_index=204` are stream indices, not start/end times; don’t mix them with `start_date`. F1 `Timings[].time="1:37.284"` is a length; the race’s `time="15:00:00Z"` is time of day.

## Surprises

- Strava `400m` effort: `elapsed_time=134`, `moving_time=136` (moving exceeds elapsed); `start_date_local` is eight hours behind UTC in the fixture.
- FastF1 slices change `Time` origin: `Time="0 days 00:00:00.195000"` and `SessionTime="0 days 01:20:00.195000"` coexist; `Date` stays UTC. GPX fixture header date is 2007, track dates 2009.
