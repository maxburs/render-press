# Backlog

What we've decided to build, roughly in the order we plan to merge it, and
the [tests we've decided to write](#tests-to-write) and
[research we've decided to run](#research-to-run). Each row of the first
table is one pull request. Its RFC says what's in it; this page says when it
comes.

There are two tracks, types and charts, with at most one pull request open in
each. The next one in a track is its first row, which can start once
everything it waits for has merged. A row marked "Both" takes up both tracks.

When a pull request opens, link it from its row. When it merges, delete its
row, and its name from the other rows' "Waits for".

| Pull request | Track | Waits for | RFC |
|---|---|---|---|
| **Timelines that hide data:** when rows would share a lane and a time, use a number column for the lanes if it separates those rows. If any are still dropped, warn with a count and suggest `--by`. Also keep a state shorter than a pixel from being painted over ([#17](https://github.com/maxburs/render-press/pull/17)) | Charts | | None: see the two [bugs](./bugs.md#can-mislead) |
| **`--explain` for agents:** report what was chosen, why, and every warning and error as JSON, also with `--out`, so an agent can get the file and the reasons in one run. Its shape changes | Charts | | [`--explain` and `--describe`](./rfc/2026-12-30-explain-and-describe/README.md#delivery), 1 of 2. Fixes a [bug](./bugs.md#rare-or-minor) |
| **Words from the glossary:** make `kind`, `series` and `bar` mean one thing each in the help, errors, docs and code, and rename the types `Table` and `TypedTable` to `DataFrame` and `TypedDataFrame` | Both | | None: see the [glossary](./glossary.md) |
| **More colors from the terminal's palette:** a chart that needs more than six keeps the theme's own colors and adds new ones that suit them, instead of switching entirely to Tableau 10. If two of the theme's are too alike, a new color replaces the second. A color with too little contrast keeps its hue, so green no longer turns gray on some themes. The few themes that can't supply enough colors still use Tableau | Charts | | None: decided in the [research](./research/2026-12-27-more-colors-from-the-palette/README.md#summary). Fixes a [bug](./bugs.md#rare-or-minor) |
| **Shades for states that mean the same:** in bar and column charts, give states such as `skipped` and `cancelled`, or `failed` and `timeout`, different shades of their color, so their bars can be told apart | Charts | | [Bars and pies](./rfc/2026-12-21-bar-and-pie-charts/README.md#outcome), as changed on 2026-12-28, and the [research on shades](./research/2026-12-27-more-colors-from-the-palette/README.md#shades-of-one-states-color) |
| **Stacked bars,** with `--kind` | Charts | Words from the glossary, shades for states | [Bars and pies](./rfc/2026-12-21-bar-and-pie-charts/README.md#delivery), 2 of 3 |
| **Smaller cells:** keep each cell in a small type of our own instead of serde_json's, and read JSON straight into columns, so that large tables take less time and memory. Long JSON integers used as names keep all their digits | Both | Words from the glossary, the [input reader test](#tests-to-write) | [Exact numbers](./rfc/2027-01-01-value-formats/README.md#pull-request-1-smaller-cells), 1 of 3 |
| **Exact numbers:** keep each value as an exact decimal, hidden in its column so that typed input can later keep types such as `i64`, and count times in nanoseconds. Totals become exact, and saved plans keep every digit | Both | Smaller cells | [Exact numbers](./rfc/2027-01-01-value-formats/README.md#pull-request-2-exact-numbers), 2 of 3 |
| **Axes far from 0:** count such an axis from an origin near its values, so that times nanoseconds apart and integers past 2⁵³ are drawn apart, and label times less than 1 ms apart | Both | Exact numbers | [Exact numbers](./rfc/2027-01-01-value-formats/README.md#pull-request-3-axes-far-from-0), 3 of 3. With the row above, fixes a [bug](./bugs.md#rare-or-minor) |
| **Quantities and units:** describe each quantity, such as durations or file sizes, and its units in one place, so that adding one, such as temperature, doesn't mean editing 13 files. Changes nothing users see | Both | Words from the glossary, axes far from 0 | [Quantities and units](./rfc/2026-12-28-quantities/README.md#pull-request-1-the-refactor), 1 of 3 |
| **Temperatures,** from names such as `temp_c` and `tempF`, or with `--type`, with °C and °F on one axis. Also read a `(%)` at the end of a name as a percent | Types | Quantities and units | [Quantities and units](./rfc/2026-12-28-quantities/README.md#pull-request-2-temperatures), 2 of 3 |
| **Units from a unit column,** such as Home Assistant's `unit_of_measurement`, so that a humidity in % and a power in W get separate panels. Also read units `render` can't convert, such as `hPa`, in brackets at the end of a name | Types | Temperatures | [Quantities and units](./rfc/2026-12-28-quantities/README.md#pull-request-3-units-from-a-unit-column), 3 of 3 |
| **`--describe`:** say in plain sentences what a chart shows, for people who can't see it, and put that text in SVG and Markdown files for screen readers | Charts | `--explain` for agents | [`--explain` and `--describe`](./rfc/2026-12-30-explain-and-describe/README.md#delivery), 2 of 2, and the [research on its sentences](./research/2027-01-01-describing-charts/README.md#summary) |
| **SVG files that follow light and dark mode:** an `.svg` holds both sets of colors, and the program that opens it picks one to match the page or the computer. Programs that can't pick draw the light set, as now. The dark set gets a dark background, because some programs use it on a white page. `--theme dark` stays transparent. Adds `--theme auto`, the new default: the terminal's colors inline, both sets in an `.svg`, and light in a `.png`, including the one beside an `.md`. In Nushell, `to svg --theme auto` undoes the `--theme` a chart was made with | Charts | | None |
| **Charts as web pages:** `--out chart.html` writes a page where pointing at a point or bar shows its row of the table, and `--tooltip` picks the columns. The page follows the reader's light or dark mode unless `--theme light` or `--theme dark` is given. `\| save chart.html` does the same in Nushell. Adds esbuild to the build | Charts | SVG files that follow light and dark mode | [Charts as web pages](./rfc/2026-12-28-html-charts/README.md#delivery), 1 of 2 |
| **`--open`:** open a chart's page in the browser | Charts | Charts as web pages | [Charts as web pages](./rfc/2026-12-28-html-charts/README.md#delivery), 2 of 2 |
| **Area charts,** unstacked | Charts | | [Areas and scatters](./rfc/2026-12-22-area-and-scatter-charts/README.md#delivery), 2 of 4 |
| **Stacked areas** | Charts | Stacked bars, area charts | [Areas and scatters](./rfc/2026-12-22-area-and-scatter-charts/README.md#delivery), 3 of 4 |
| **Scatter charts** | Charts | | [Areas and scatters](./rfc/2026-12-22-area-and-scatter-charts/README.md#delivery), 4 of 4 |
| **Pie charts** | Charts | | [Bars and pies](./rfc/2026-12-21-bar-and-pie-charts/README.md#delivery), 3 of 3 |
| **Less common formats:** only those we have a real example of | Types | | [Data types](./rfc/2026-12-21-data-types/README.md#delivery), 5 of 5 |

## Why this order

- **The timeline fixes come first,** because they're small and the bugs hide
  data without saying so.
- **The new `--explain` comes next,** so that agents checking the later charts
  see every warning.
- **The glossary's words come before stacked bars,** which add `--kind`, so the
  help never uses "kind" for two things.
- **More colors come before shades for states,** which could reuse the way new
  colors are worked out.
- **Shades for states come before stacked bars,** where two bars of the same
  color would touch and look like one.
- **Stacked bars come before stacked areas,** so `--kind` is added once.
- **`--describe` comes before web pages,** so that they carry the description
  from the start.
- **SVG files follow light and dark mode before web pages do,** because a page's
  chart needs the same two sets of colors.
- **Web pages come before area, scatter and pie charts,** so that each new chart
  records what its page needs from the start.
- **Exact numbers, quantities and less common formats come late,**
  because no new chart needs them.
- **Quantities and units come after the rows that change the same code,** such
  as the glossary's words and exact numbers, so that it's rewritten only once.
- **Scatter charts could move up.** They need nothing from bars or areas.

## Tests to write

[random_tables.rs](../tests/random_tables.rs) checks how charts of random tables
look, but not whether their values were read correctly. The first row adds a
check of every chart's rows. Each of the others tests one part of the program
with random values, as [size.rs](../src/plan/types/size.rs) does with
`proptest`. They change nothing users see, so they don't take up a track. When
one merges, delete its row. The most useful come first.

| Test | Waits for | What must be true |
|---|---|---|
| **Every row** | Timelines that hide data | Each chart draws every row or counts it in a warning. Count what was drawn, not what was planned, so that it fails if a chart's bars go missing. Have development builds check it on every chart, like the rules in [rules.rs](../src/draw/rules.rs) |
| **Dates and times** | | A time written in any format we read comes back the same, as precisely as that format can write it |
| **Input reader** | | Any file gives a table or an error, never a crash. A table reads the same from CSV and JSON, apart from differences CSV can't write, such as null and empty text |
| **Exact numbers** | | A decimal of up to 38 digits comes back with every digit unchanged. Goes in the exact numbers pull request |
| **Bar chart categories** | | The bars add up to the table's total, unless a warning says something was left out |
| **Axis ticks** | | Ticks are in order and inside the axis, and evenly spaced on a number axis without a log scale |
| **Time zones** | | A day's tick is at its first moment, even when the clocks change |

## Research to run

Research we've decided to run. As in the
[research on units in data](./research/2026-12-28-units-in-data/README.md),
many agents can each take one area of real data, and one more agent brings
their findings together. Write each up in a new folder in
[research](./research/), then delete its row, and its name from the pull
requests' "Waits for".

| Research | Informs |
|---|---|
| **Numbers that mean missing:** which numbers stand for a missing value, such as `-999`, `9999` and `1e30`, and in which fields, as well as the words the [data types RFC](./rfc/2026-12-21-data-types/README.md) already reads as missing values | A new RFC, if several areas use them |
| **How picking holds up:** run `render` on real tables from many areas, and note where it picks a different x, measure, lines or categories than a person would | The [picking columns RFC](./rfc/2026-12-22-picking-columns/README.md) and the charts' rules, through [bugs](./bugs.md) and [ideas](./ideas.md) |
| **How reading types holds up:** run `render` on real tables from many areas, and note which columns it reads as the wrong type, or leaves as text when they're durations, sizes, percents or times | The [data types RFC](./rfc/2026-12-21-data-types/README.md), through [bugs](./bugs.md) and [ideas](./ideas.md) |
