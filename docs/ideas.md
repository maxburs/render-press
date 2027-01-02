# Ideas

Features we might build. None of it is a plan: some ideas are speculative, and
many may never be built. What we've decided to build is in the
[backlog](./backlog.md), and what doesn't work as it should is in
[bugs](./bugs.md). What `render` does today is in `render --help` and the
[README](../README.md); what v0.1 set out to build is in its
[RFC](./rfc/2026-12-13-first-release/README.md). Add ideas freely, and remove
them once they move to the backlog, are built or are no longer wanted.

## Chart types

- Bar charts sorted largest first, with a bar for the rest. The
  [bar chart RFC](rfc/2026-12-21-bar-and-pie-charts/README.md) keeps the
  table's order and leaves sorting to the query.
- Icicles or flamegraphs: where time went in total, across many runs.
- Histograms and heatmaps.
- Bare `render`, which picks the chart type as well as the columns.
- Several charts in one image. Needs a layout system; Vega-Lite can place
  charts side by side or in a grid, but only for its own renderer.
- A flag to raise the caps on lines, timeline lanes and flame chart rows.
- A way to ask for a single line, or a single timeline lane, when a column is
  picked to split them. Today the only way is to add a column with the same
  value in every row and give it to `--by`. In Nushell, with a column named
  `all`: `insert all x | render timeline --by all`.
- Put wide columns of the same quantity on one panel, such as one count per
  device, even when their ranges are more than 10 times apart.
- Label the columns of a sequence, such as `shard-0`, `shard-1`, with only
  their numbers, and put the text they share in the axis title. More labels
  would fit, but they'd no longer match the names in the table.
- An axis that fits temperatures to their data, as Grafana's does, rather
  than taking in zero, as the
  [quantities RFC](rfc/2026-12-28-quantities/README.md) has them do. It
  shows a change of a degree better, but needs a smallest span, such as
  5 °C, so that a steady reading doesn't look like noise.

## Inputs

- Downsampling to the output's resolution for 100k+ row charts, such as
  keeping each pixel column's highest and lowest values so spikes survive.
- Reading Parquet or SQLite directly, reducing data before it reaches Nushell.
  Their columns could keep their own types, which the
  [exact numbers RFC](rfc/2027-01-01-value-formats/README.md#how-a-column-stores-them)
  leaves room for.
- Drawing numbers past about 10³⁰⁸, or closer to 0 than about 10⁻³²³, which a
  64-bit float can't hold. They'd need an axis with a power of ten as its unit,
  such as `×10⁴⁰⁰`. They're rare, though 128-bit floats, some databases'
  decimals and text such as `1e400` can reach them, so we may never need this.
- Combining a column of dates with one of times of day, as in
  `date,start,end` or `date,time,temp`, so that each time gets its date. Today
  a timeline draws the days over each other, and a line chart draws `temp` by
  `date`, with a line for each time of day if they repeat. Of 98 public CSVs
  that draw a timeline from times of day in `start` and `end`, 30 had several
  dates in another column.
- Clocks with a comma, as subtitles write them (`00:00:00,440`), and clocks with
  decimals but no hours (`00:01.2`). Of 38 public CSVs of recordings, 1 has the
  first kind and 3 have the second, and a timeline of any of the 4 fails.
- Flags for the readings that `--type`, in the
  [data types RFC](rfc/2026-12-21-data-types/README.md#saying-what-a-column-holds),
  can't settle, so that a script reads and warns the same way whichever rows
  it draws:
  - whether a comma is a decimal point, as DuckDB's `decimal_separator` and
    pandas' `decimal` say. `1,234` is 1234 alone, but 1.234 beside `1,5`, so
    this belongs in the change that reads decimal commas, if that's built;
  - which words mean a missing value, as DuckDB's `nullstr` and pandas'
    `na_values` say. A sensor's `unavailable` is a gap with a warning, but
    only on the days it drops out, and a word `render` doesn't know, such as
    `offline`, keeps its column from being picked.
- More quantities, after the temperatures in the
  [quantities RFC](rfc/2026-12-28-quantities/README.md), each with a real
  example: power and energy, such as Home Assistant's W and kWh; mass;
  speed; pressure; length; rates, such as bytes a second; and money, with
  each currency on an axis of its own, as Grafana draws them.
- Ratios from 0 to 1 as percents: `--type x=ratio`, and names that end in
  `_ratio`, as Prometheus writes them, or `_pct`, whose values may run from
  0 to 1 or from 0 to 100.

## Outputs

- Sixel, for Windows Terminal and other terminals without kitty's protocol.
- VS Code only: open the chart in an editor tab, where it's sharp, until
  xterm.js draws inline images at the screen's resolution instead of scaling
  them up on Retina screens.
- `save chart.jpg` and `save chart.pdf`, through `to jpg` and `to pdf`.
- `save chart.md` with a text renderer: a `to md` that writes charts as
  Mermaid or ASCII, and passes anything else to Nushell's own `to md`. Mermaid
  `xychart-beta` charts render inline in GitHub pull requests.
- Offer a chart's data beside its description, such as a table in `chart.md` or a
  link on its page. Someone who is sent the file can't look up a single value
  from the description alone. See the
  [research](./research/2027-01-01-describing-charts/README.md#what-the-draft-leaves-out).
- A text-only fallback for terminals without images.
- Example charts in `--help`, to show what each chart looks like. Probably only
  in terminals that show images: piped or captured output would stay plain
  text. In Nushell that's `^render linechart --help`; without the `^`, Nushell
  prints its own help.

## Interaction

- Resize and zoom a chart on its [page](./rfc/2026-12-28-html-charts/README.md):
  text that keeps its size, a full-size button, a handle for the height, and
  zooming in on a time. The ticks and labels have to be laid out again each
  time, which our own code could do on the page
  [as WebAssembly](./research/2026-12-28-html-charts/README.md#resizing-the-chart).
  Needs an RFC.
- Full-screen mode with mouse hover and zoom in the terminal.

## Live updates and dashboards

- Redraw in place with kitty image ids, for live charts in a loop.
- A dashboard written as a Nushell script.

## Rendering

- Choose the renderer with a flag, to compare libraries or use the best one
  for a chart type.
- A renderer kept running between charts, for speed and live updates.

## Distribution

- Publish as render-press, installing `render`, with install instructions
  for others.
- A Homebrew package that loads the module from Nushell's vendor autoload
  folder in Homebrew's `share/nushell`, so the prompt needs no setup. Your own
  modules and scripts would still need the module on `$NU_LIB_DIRS`. Nix
  profiles aren't searched unless `XDG_DATA_DIRS` includes them.
- A smaller program. `render` is 5.8 MB, 3.7 MB of it code. Stripping the
  symbol table would save 0.75 MB, but leaves a panic's backtrace empty.
  Aborting on panic would save at most the 0.4 MB of unwinding tables, but can
  cut the backtrace short, and skips the cleanup that takes the terminal out
  of raw mode.
  [Painting without resvg](./research/2026-12-27-png-without-svg/README.md)
  would save 1.0 MB, but was turned down.

## Development aids

- A kept timing check, from Enter to picture, for typical and 100k-row tables.
  The research measured it once.

## Research to try

- **DuckDB:** reduce millions of rows, or turn state changes into intervals,
  before the data reaches Nushell?

Bevy or wgpu, Typst, a running browser view, and terminal text labels over
image marks were tried in the [renderer research](./research/2026-12-19-renderers/README.md).
