# RFC: Local time zones

**Status:** proposed, 2026-12-18.

`render` draws times that have an offset, such as `Z` or `-07:00`, in UTC, and
labels the axis "(UTC)". This RFC proposes drawing them in the local time zone
instead: the one `TZ` names, else the system's. Times without an offset stay
as written.

Accepting this RFC means:

1. Charts show times with an offset in the local time zone, inline and in
   files. `TZ=UTC` gives UTC.
2. Positions and lengths stay in real time; only ticks, labels and calendar
   checks use local time.
3. The axis names the zone, such as "(PST)", and `--explain` says which zone
   it used.
4. A new dependency, chrono-tz, for zone names and rules.
5. `render --help` and the skill say how times are drawn, replacing today's
   note that they're drawn in UTC.

## Why

An agent used `render` in a Home Assistant repo to chart when each device was
offline, and its downtime and errors per day or week. Nushell writes local
times with their offset, such as `2026-09-04T20:15:06-07:00`, so:

- The axis said "(UTC)", and each local midnight was drawn at 07:00 or 08:00.
  Ticks fell on UTC midnights, so each day's point sat 7 or 8 hours past its
  date's tick.
- To get local times, the agent wrote times without an offset, which `render`
  draws as written. Then the 2026-11-01 fall-back change broke them: an outage
  under an hour that crossed the repeated hour ended before it started, and
  was left out with a warning, and other spans across the change looked an
  hour shorter than they were.

The skill now says to keep the offsets, but then the charts are in UTC. Most
questions are about the reader's own day, such as when a device was down last
night, or which day a build started failing.

## Proposal

**The zone.** If `TZ` is set and not empty, it must name a zone that
chrono-tz knows, after dropping a leading `:` as in `TZ=:America/Denver`.
Otherwise, the system's zone, from iana-time-zone, which chrono already
depends on. If a chart uses the zone and it's unknown, such as a misspelled
`TZ`, `render` uses UTC and warns. `TZ=UTC render …` gives today's charts.

**Real time for positions.** Times stay instants, as they are today. A day
with a daylight saving change is 23 or 25 hours wide, and spans keep their
real length. Drawing local wall-clock times instead would be simpler, but it
brings back the bugs above.

**Times without an offset.** These ignore the zone and are drawn as written,
as today, with no zone on the axis. A column with some times with an offset
and some without reads the ones without as UTC today; it should read them as
local time, so they're drawn as written too. A local time that occurs twice
reads as the earlier instant, and one that doesn't exist as the instant after
the gap. The same goes for a timeline whose start has offsets and whose end
doesn't, or the other way round. So reading the table needs the zone too, not
just drawing it.

**Local time for ticks and labels.**

- Ticks of a day or more fall on local midnights, months and years. Where
  midnight occurs twice, the tick goes at the earlier one; where a change
  skips midnight, as in some zones, it goes at the start of that local day,
  such as 01:00.
- Ticks of 2, 3, 6 or 12 hours fall on local boundaries, such as 00:00, 06:00,
  12:00 and 18:00. A local time that occurs twice gets the earlier tick, and
  one that doesn't exist is skipped.
- Hourly and finer ticks step in real time from a local boundary, so at a
  fall-back change the labels go 00:00, 01:00, 01:00, 02:00.

**Local time for calendar checks.** The plan asks two calendar questions:

- Are all the times at local midnight? Then labels are dates, such as
  "Jan 05", even on spans of two days or less. Today the line chart, timeline
  and flame chart each check for UTC midnights.
- Is a line chart's series on a regular grid, such as hourly or daily? Then
  it's drawn as lines, with gaps for missing points, instead of steps. Today
  the step is in real milliseconds, so a daily series across a change has
  steps of 23, 24 and 25 hours, and is drawn as irregular steps. If the local
  wall-clock times form a grid with a step of a day or more, that should
  count. Otherwise the check stays in real time, so an hourly series across a
  change stays regular, with no gap at the skipped hour.

**Naming the zone.** The axis label gives the zone's abbreviations across
the axis, in order and without repeats, such as "(PST)", or "(PDT/PST)" from
summer into winter. Some zones have none, and chrono-tz gives an offset, such
as `-03` for America/Sao_Paulo; the label then reads "(UTC-03)". In
`--explain`, `time_zone` is "UTC" today, and becomes the zone's name, such as
`America/Los_Angeles`. For times without an offset it stays "none, shown as
written".

**Tests.** `Options` takes the zone, and defaults to UTC, so tests give the
same results on every machine. `main` passes the local zone. New tests use a
named zone, `America/Los_Angeles`, and data across the 2026-11-01 fall-back
change: a daily series stays regular, an outage across the change keeps its
real length, ticks fall on local midnights, and the label reads "(PDT/PST)".

## Choosing a library

chrono parses and formats times today. Three ways to add local time:

| | chrono's `Local` | chrono-tz | jiff |
|---|---|---|---|
| New dependency | None | chrono-tz | jiff |
| Follows `TZ` | Yes | We read `TZ`, then iana-time-zone | Yes |
| Names zones, as in "PST" | No: `%Z` gives `-07:00` | Yes | Yes |
| A named zone for tests, or a flag later | No | Yes | Yes |
| Zone data | The system's | Built in | The system's; built in on Windows |
| Fits the code | Yes | Yes: chrono's `TimeZone` trait | A second date library, or a move to it |

Checked on macOS on 2026-12-18 with chrono 0.4.46, chrono-tz 0.10.4, jiff
0.2.46 and iana-time-zone 0.1.65. All of them follow `TZ=Asia/Kolkata`. With
`%Z`, chrono's `Local` prints `+05:30`, and chrono-tz and jiff print `IST`.
chrono-tz gives `PDT` and `CET` for Los Angeles and Berlin, `-03` and `+08`
for Sao Paulo and Singapore, and rejects `America/Los_Angels`.

**Recommended: chrono-tz.** It names zones for the labels, lets tests use a
named zone without setting `TZ` in a running test, which Rust 2024 marks
unsafe, and keeps the code on one date library. Its built-in data behaves the
same on every system, which helps if Windows support comes later. jiff is the
alternative if more of the time code moves to it later.

## Alternatives

- **Keep UTC, with a `--time-zone` flag.** Simple, and charts are the same on
  every machine. But the default stays wrong for the common case, and agents
  and scripts would need to remember the flag. A flag can still come later, on
  top of this RFC.
- **Use each time's own offset.** No zone data needed: Nushell's local times
  would show as local, and `Z` times as UTC. But most APIs write `Z`, so most
  data would stay in UTC, and with two offsets across a change, there's no
  single midnight to put ticks on.
- **Read offset times as local wall-clock times.** The least code: everything
  becomes "as written". But spans across a fall-back change break, as above.

## Costs

- The same command draws a different chart in a different zone, including
  files written with `--out`. The label says which zone.
- Data from elsewhere, such as a server's log in UTC, is shown in the reader's
  zone. Readers who want the data's zone can set `TZ`.
- At a fall-back change, the hour that repeats appears twice on the axis, with
  repeated labels.
- chrono-tz's zone data adds about 1.2 MB to the binary, which is about 5.6 MB
  in a release build today, and about 4 seconds to a clean release build.
  Its rules only update with a new release of it.

## Outcome

Not decided yet.
