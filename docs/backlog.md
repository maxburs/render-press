# Backlog

What we've decided to build, roughly in the order we plan to merge it. Each
row is one pull request. Its RFC says what's in it; this page says when it
comes.

There are two tracks, types and charts, with at most one pull request open in
each. The next one in a track is its first row, which can start once
everything it waits for has merged. A row marked "Both" takes up both tracks.

When a pull request opens, link it from its row. When it merges, delete its
row, and its name from the other rows' "Waits for".

| Pull request | Track | Waits for | RFC |
|---|---|---|---|
| **Bar and column charts,** with series side by side ([#10](https://github.com/maxburs/render-press/pull/10)) | Charts | | [Bars and pies](./rfc/2026-12-21-bar-and-pie-charts/README.md#delivery), 1 of 3 |
| **Main formats:** text such as `1.5s`, `12 MB`, `45%` and `1,234` ([#11](https://github.com/maxburs/render-press/pull/11)) | Types | | [Data types](./rfc/2026-12-21-data-types/README.md#delivery), 3 of 5 |
| **Timelines that drop rows:** when rows would share a lane and a time, use a number column for the lanes if it separates those rows. If any are still dropped, warn with a count and suggest `--by` | Charts | Main formats | None: see the [bug](./bugs.md#can-mislead) |
| **Words from the glossary:** make `kind`, `series` and `bar` mean one thing each in the help, errors, docs and code, and rename the types `Table` and `TypedTable` to `DataFrame` and `TypedDataFrame` | Both | Bar and column charts, main formats | None: see the [glossary](./glossary.md) |
| **Times with no date:** make `--type at=datetime` read `10:30` the same way on any day, and handle columns where only some values have a date | Types | Main formats | Changes a rule in [data types](./rfc/2026-12-21-data-types/README.md#saying-what-a-column-holds), so the new rule has to be accepted first. The problem is in [bugs](./bugs.md#can-mislead) |
| **Stacked bars,** with `--kind` | Charts | Bar and column charts, main formats, words from the glossary | [Bars and pies](./rfc/2026-12-21-bar-and-pie-charts/README.md#delivery), 2 of 3 |
| **Offsets and ticks:** starts and ends given as time since the run began, such as `start_ms`, in timelines and flame charts, and ticks below a second | Types | Main formats | [Data types](./rfc/2026-12-21-data-types/README.md#delivery), 4 of 5 |
| **Area charts,** unstacked | Charts | | [Areas and scatters](./rfc/2026-12-22-area-and-scatter-charts/README.md#delivery), 2 of 4 |
| **Stacked areas** | Charts | Stacked bars, area charts | [Areas and scatters](./rfc/2026-12-22-area-and-scatter-charts/README.md#delivery), 3 of 4 |
| **Scatter charts** | Charts | | [Areas and scatters](./rfc/2026-12-22-area-and-scatter-charts/README.md#delivery), 4 of 4 |
| **Pie charts** | Charts | Bar and column charts, main formats | [Bars and pies](./rfc/2026-12-21-bar-and-pie-charts/README.md#delivery), 3 of 3 |
| **Less common formats:** only those we have a real example of | Types | Offsets and ticks | [Data types](./rfc/2026-12-21-data-types/README.md#delivery), 5 of 5 |

## Why this order

- **Main formats come alongside bar charts.** Now that picking is shared, a new
  format changes type detection and no chart. Percents are the exception:
  they don't add up, so they can't be stacked or make a pie, and main formats
  come before both.
- **The timeline fix comes right after main formats,** because it's small and
  the bug hides data without saying so. It waits only because both change the
  timeline's planning code.
- **The glossary's words come before stacked bars,** which add `--kind`, so the
  help never uses "kind" for two things.
- **Stacked bars come before stacked areas,** so `--kind` is added once.
- **Offsets and less common formats come late,** because no new chart needs
  them.
- **Scatter charts could move up.** They need nothing from bars or areas.
