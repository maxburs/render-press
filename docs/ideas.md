# Ideas

Features we might build and the problems we know about. None of it is a
plan: some ideas are speculative, and many may never be built. What `render`
does today is in `render --help` and the [README](../README.md); what v0.1
set out to build is in its [RFC](./rfc/2026-12-13-first-release/README.md).
Add ideas freely, and remove them once they're built or no longer wanted.

## Known problems

- The automatic `--by` can pick a column of numbers with a few words in it,
  such as a sensor's `state` with `unavailable`, splitting the chart into
  many lines. It warns, but shouldn't pick that column at all.
- A timeline that reaches the year 9999, such as a placeholder end date, gets
  about 80 overlapping year ticks.
- A SIGTERM while `render` asks the terminal for its colors leaves the
  terminal in raw mode. Ctrl-C is fine: it arrives as a key, and is handled.
- In iTerm2 on AC power, a chart's colors look a little different from the
  same palette colors in text: iTerm2 converts images from sRGB to the
  display's colors, but draws text and backgrounds with the values it reports.
  On a MacBook's P3 screen, Max's red `#be5c5d` showed as `#b16160` in a chart.
  On battery they matched, probably because iTerm2 turns its GPU renderer off
  there unless set otherwise.
- On macOS, lines typed during a loop of inline charts are echoed again and
  again: four lines typed during a loop of 20 charts were echoed 10 to 14 times
  in all, instead of 4. A `render` that finds keys waiting still switches the
  terminal to raw mode and back, and switching back makes macOS echo the
  waiting keys again. Checking for waiting keys before switching would avoid
  most of it: before raw mode, macOS counts only finished lines as waiting.

## Chart types

- Bar charts: sorted categories, top 10 plus "other".
- Icicles or flamegraphs: where time went in total, across many runs.
- Scatter plots, histograms and heatmaps.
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

## Development aids

- A kept timing check, from Enter to picture, for typical and 100k-row tables.
  The research measured it once.

## Research to try

- **Bevy or wgpu:** can a GPU renderer draw readable charts fast without a
  window, and share a scene with an interactive window?
- **Typst:** fast, crisp PNG, SVG and PDF charts without a JavaScript engine?
- **DuckDB:** reduce millions of rows, or turn state changes into intervals,
  before the data reaches Nushell?
- **A running browser view:** keep one page open and push each new chart or
  update to it?
- **Terminal text labels over image marks:** sharper labels where VS Code blurs
  images?
