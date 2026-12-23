# Ideas

Features we might build and the problems we know about. None of it is a
plan: some ideas are speculative, and many may never be built. What we've
decided to build is in the [backlog](./backlog.md). What `render` does today
is in `render --help` and the [README](../README.md); what v0.1 set out to
build is in its [RFC](./rfc/2026-12-13-first-release/README.md). Add ideas
freely, and remove them once they move to the backlog, are built or are no
longer wanted.

## Known problems

- The automatic `--by` can pick a column of numbers with a few words in it,
  such as a sensor's `state` with `unavailable`, splitting the chart into
  many lines. It warns, but shouldn't pick that column at all.
- A timeline that reaches the year 9999, such as a placeholder end date, gets
  about 80 overlapping year ticks.
- The x axis writes numbers out in full, where the y axis switches to
  scientific notation, so for huge numbers such as 1e60 it leaves out the
  ticks whose labels don't fit, which on a narrow chart is all of them.
- Numbers too far apart for a 64-bit float, such as −1e308 and 1e308 in one
  column, overflow their axis's scale: a line chart draws the line, but no
  ticks on that axis.
- A line chart with series tells measures that share a panel apart by their
  dashes, but has only 4, so a fifth measure looks like the first, and lone
  points, drawn as dots, have no dash at all. A number `--y-max` or `--y-log`
  puts every number in one panel, which makes this more likely.
- A tiny duration such as `--y-min 1e-323ns` becomes 0 in a panel in seconds,
  as a float can't hold it once converted.
- An option's value that starts with a dash, as in `--title '-5%'`, fails with
  a tip that doesn't work. `--title='-5%'` works.
- A SIGTERM while `render` asks the terminal for its colors leaves the
  terminal in raw mode. Ctrl-C is fine: it arrives as a key, and is handled.
- In iTerm2 on AC power, a chart's colors look a little different from the
  same palette colors in text: iTerm2 converts images from sRGB to the
  display's colors, but draws text and backgrounds with the values it reports.
  On a MacBook's P3 screen, a red, `#be5c5d`, showed as `#b16160` in a chart.
  On battery they matched, probably because iTerm2 turns its GPU renderer off
  there unless set otherwise.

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
- Put wide columns of the same quantity on one panel, such as one count per
  device, even when their ranges are more than 10 times apart.

## Inputs

- Downsampling to the output's resolution for 100k+ row charts, such as
  keeping each pixel column's highest and lowest values so spikes survive.
- Reading Parquet or SQLite directly, reducing data before it reaches Nushell.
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

## Outputs

- Sixel, for Windows Terminal and other terminals without kitty's protocol.
- More line colors derived from the terminal's palette, instead of falling
  back to Tableau 10 when a chart needs more than six.
- VS Code only: open the chart in an editor tab, where it's sharp, until
  xterm.js draws inline images at the screen's resolution instead of scaling
  them up on Retina screens.
- `save chart.jpg` and `save chart.pdf`, through `to jpg` and `to pdf`.
- `save chart.md` with a text renderer: a `to md` that writes charts as
  Mermaid or ASCII, and passes anything else to Nushell's own `to md`. Mermaid
  `xychart-beta` charts render inline in GitHub pull requests.
- `--out chart.html`: an interactive page with hover and zoom.
- A text-only fallback for terminals without images.

## Interaction

- `--open`: show the chart in a browser.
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
- A smaller program, with link-time optimization and one codegen unit in the
  release profile: typically 10–20% less code, not measured here, for slower
  release builds. `render` is 7.0 MB, 3.8 MB of it code. Stripping the
  symbol table would save 1.4 MB, and aborting on panic most of the 0.6 MB
  of unwinding tables, but both lose the function names in a panic's
  backtrace, and aborting skips the cleanup that takes the terminal out of
  raw mode.

## Development aids

- A kept timing check, from Enter to picture, for typical and 100k-row tables.
  The research measured it once.

## Research to try

- **DuckDB:** reduce millions of rows, or turn state changes into intervals,
  before the data reaches Nushell?

Bevy or wgpu, Typst, a running browser view, and terminal text labels over
image marks were tried in the [renderer research](./research/2026-12-19-renderers/README.md).
