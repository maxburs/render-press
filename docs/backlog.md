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
| **Timelines that hide data:** when rows would share a lane and a time, use a number column for the lanes if it separates those rows. If any are still dropped, warn with a count and suggest `--by`. Also keep a state shorter than a pixel from being painted over | Charts | Main formats | None: see the two [bugs](./bugs.md#can-mislead) |
| **Words from the glossary:** make `kind`, `series` and `bar` mean one thing each in the help, errors, docs and code, and rename the types `Table` and `TypedTable` to `DataFrame` and `TypedDataFrame` | Both | Bar and column charts, main formats | None: see the [glossary](./glossary.md) |
| **Times with no date:** draw `10:30` on an axis with no date, with `--type at=datetime` or in a column named like a time, and handle columns where only some values have a date | Types | Main formats | [Data types](./rfc/2026-12-21-data-types/README.md#outcome), as changed on 2026-12-27. Fixes a [bug](./bugs.md#can-mislead) |
| **Shades for states that mean the same:** in bar and column charts, give states such as `skipped` and `cancelled`, or `failed` and `timeout`, different shades of their color, so their bars can be told apart | Charts | Bar and column charts | [Bars and pies](./rfc/2026-12-21-bar-and-pie-charts/README.md#outcome), as changed on 2026-12-28 |
| **Stacked bars,** with `--kind` | Charts | Bar and column charts, main formats, words from the glossary, shades for states | [Bars and pies](./rfc/2026-12-21-bar-and-pie-charts/README.md#delivery), 2 of 3 |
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
- **The timeline fixes come right after main formats,** because they're small
  and the bugs hide data without saying so. They wait only because main formats
  changes the timeline's planning code too.
- **The glossary's words come before stacked bars,** which add `--kind`, so the
  help never uses "kind" for two things.
- **Shades for states come before stacked bars,** where two bars of the same
  color would touch and look like one.
- **Stacked bars come before stacked areas,** so `--kind` is added once.
- **Offsets and less common formats come late,** because no new chart needs
  them.
- **Scatter charts could move up.** They need nothing from bars or areas.
