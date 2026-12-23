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
| **Chart options:** titles, y ranges, log scales and hiding the legend. Open as [#4](https://github.com/maxburs/render-press/pull/4). | Charts | | [Chart options](./rfc/2026-12-20-chart-options/README.md#delivery) |
| **Picking columns** in one module | Both | Chart options | [Picking columns](./rfc/2026-12-22-picking-columns/README.md#delivery) |
| **`--type`:** say how to read a column | Types | Picking columns | [Data types](./rfc/2026-12-21-data-types/README.md#delivery), 1 of 5 |
| **Shared line chart code:** its planning and layout, moved to where area and scatter charts can use them; nothing drawn changes | Charts | Picking columns | [Areas and scatters](./rfc/2026-12-22-area-and-scatter-charts/README.md#delivery), 1 of 4 |
| **Malformed data and names:** warnings for values that don't fit their column, and units from names such as `took_ms` | Types | `--type`, shared line chart code | [Data types](./rfc/2026-12-21-data-types/README.md#delivery), 2 of 5 |
| **Bar and column charts,** with series side by side | Charts | Malformed data and names | [Bars and pies](./rfc/2026-12-21-bar-and-pie-charts/README.md#delivery), 1 of 3 |
| **Main formats:** text such as `1.5s`, `12 MB`, `45%` and `1,234` | Types | Malformed data and names | [Data types](./rfc/2026-12-21-data-types/README.md#delivery), 3 of 5 |
| **Stacked bars,** with `--kind` | Charts | Bar and column charts, main formats | [Bars and pies](./rfc/2026-12-21-bar-and-pie-charts/README.md#delivery), 2 of 3 |
| **Offsets and ticks:** starts and ends given as time since the run began, such as `start_ms`, in timelines and flame charts, and ticks below a second | Types | Main formats | [Data types](./rfc/2026-12-21-data-types/README.md#delivery), 4 of 5 |
| **Area charts,** unstacked | Charts | Malformed data and names | [Areas and scatters](./rfc/2026-12-22-area-and-scatter-charts/README.md#delivery), 2 of 4 |
| **Stacked areas** | Charts | Stacked bars, area charts | [Areas and scatters](./rfc/2026-12-22-area-and-scatter-charts/README.md#delivery), 3 of 4 |
| **Scatter charts** | Charts | Malformed data and names | [Areas and scatters](./rfc/2026-12-22-area-and-scatter-charts/README.md#delivery), 4 of 4 |
| **Pie charts** | Charts | Bar and column charts, main formats | [Bars and pies](./rfc/2026-12-21-bar-and-pie-charts/README.md#delivery), 3 of 3 |
| **Less common formats:** only those we have a real example of | Types | Offsets and ticks | [Data types](./rfc/2026-12-21-data-types/README.md#delivery), 5 of 5 |

## Why this order

- **`--type`, malformed data and names come before the new charts.** They
  decide which columns a chart picks, what it does with bad values and what
  units its axes show, so a chart built first would be changed and tested
  again.
- **Malformed data and names wait for the shared line chart code,** because
  they change the code it moves.
- **Main formats come alongside bar charts.** Once picking is shared, a new
  format changes type detection and no chart. Percents are the exception:
  they don't add up, so they can't be stacked or make a pie, and main formats
  come before both.
- **Stacked bars come before stacked areas,** so `--kind` is added once.
- **Offsets and less common formats come late,** because no new chart needs
  them.
- **Scatter charts could move up.** They need nothing from bars or areas.
