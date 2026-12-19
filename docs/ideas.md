# Ideas

Features we might build, one line each, tagged **MVP1** if they're in the
[vision](./vision.md) and **later** otherwise, with research to try at the end.
Later ideas are rough: none is a commitment. Add ideas freely.

## Chart types

- **MVP1** Line charts, with several series, steps for on/off data, and gaps
  where data is missing.
- **MVP1** Timelines: one lane per device or stage, from intervals or from
  state changes such as Home Assistant history.
- **MVP1** Flame charts: one run's nested steps over time, with parallel jobs
  kept apart.
- **later** Bar charts: sorted categories, top 10 plus "other".
- **later** Icicles or flamegraphs: where time went in total, across many runs.
- **later** Scatter plots, histograms and heatmaps.
- **later** Bare `render`, which picks the chart type as well as the columns.
- **later** Several charts in one image. Needs a layout system; Vega-Lite can
  place charts side by side or in a grid, but only for its own renderer.
- **later** A flag to raise the caps on lines, timeline lanes and flame chart
  rows.
- **later** Wide columns of the same quantity share a panel, such as one count
  per device, even when their ranges are more than 10 times apart.

## Inputs

- **MVP1** Nushell tables with datetime, number, duration, file size and
  string columns.
- **MVP1** Type detection: a text column becomes dates or numbers when every
  non-empty value reads as one; `--no-detect-types` turns it off.
- **MVP1** Polars dataframes, converted automatically.
- **MVP1** CSV or JSON on stdin, for `render` from bash.
- **later** Downsampling to the output's resolution for 100k+ row charts, such
  as keeping each pixel column's highest and lowest values so spikes survive.
- **later** Reading Parquet or SQLite directly, reducing data before it reaches
  Nushell.

## Outputs

- **MVP1** Inline images with the kitty protocol, which iTerm2, VS Code and
  kitty show.
- **later** Sixel, for Windows Terminal and other terminals without kitty's
  protocol.
- **MVP1** Charts are values, drawn when they reach the terminal; `render show`
  draws them inside a loop.
- **MVP1** `save chart.png` and `save chart.svg`, through `to png` and `to svg`.
- **MVP1** `--out report.md`: a Markdown file with the image beside it.
- **MVP1** A one-line summary instead of an image when there's no terminal.
- **MVP1** Charts that match the terminal's background; saved files in a light
  theme by default.
- **MVP1** Inline charts as wide as the terminal; `--height` sets the height
  in terminal rows, or in a file 16 pixels a row (32 in a PNG).
- **MVP1** Colors from the terminal's own palette, foreground and background,
  read by querying it (OSC 4, 10 and 11), and a hint when VS Code's images are
  off; accepted in
  [Asking the terminal for its colors](./rfc/2026-12-19-terminal-queries/README.md).
- **later** More line colors derived from the terminal's palette, instead of
  falling back to Tableau 10 when a chart needs more than six.
- **later** VS Code only: open the chart in an editor tab, where it's sharp,
  until xterm.js draws inline images at the screen's resolution instead of
  scaling them up on Retina screens.
- **later** `save chart.jpg` and `save chart.pdf`, through `to jpg` and
  `to pdf`.
- **later** `save chart.md` with a text renderer: a `to md` that writes charts
  as Mermaid or ASCII, and passes anything else to Nushell's own `to md`.
  Mermaid `xychart-beta` charts render inline in GitHub pull requests.
- **later** `--out chart.html`: an interactive page with hover and zoom.
- **later** A text-only fallback for terminals without images.

## Interaction

- **MVP1** `--explain`: the chosen columns and what was left out, without
  drawing.
- **MVP1** Errors that list the table's columns and types, so the next try
  works.
- **MVP1** Warnings when a text column is mostly dates or numbers, and errors
  that suggest a cleanup, such as `update state { try { into float } }`.
- **later** `--open`: show the chart in a browser.
- **later** Full-screen mode with mouse hover and zoom in the terminal.

## Live updates and dashboards

- **later** Redraw in place with kitty image ids, for live charts in a loop.
- **later** A dashboard written as a Nushell script.

## Rendering

- **MVP1** Column choice produces a chart plan that doesn't depend on the
  renderer, so a second library can be added without touching it.
- **MVP1** One renderer: plotters, drawing SVG, with resvg making PNGs.
- **later** Choose the renderer with a flag, to compare libraries or use the
  best one for a chart type.
- **later** A renderer kept running between charts, for speed and live
  updates.

## Distribution

- **MVP1** `render`, a Rust program that bash, agents and Nushell call, with
  no other dependencies.
- **MVP1** A Nushell module, `render`, embedded in the program and set up with
  `render init nu`.
- **later** Published as render-press, installing `render`, with install
  instructions for others.
- **later** A Homebrew package that loads the module from Nushell's vendor
  autoload folder in Homebrew's `share/nushell`, so the prompt needs no setup.
  Your own modules and scripts would still need the module on `$NU_LIB_DIRS`.
  Nix profiles aren't searched unless `XDG_DATA_DIRS` includes them.
- **MVP1** An agent skill, [skills/render-press](../skills/render-press/SKILL.md):
  render, look at the image, adjust.

## Development aids

- **MVP1** Real, anonymized tables as fixtures, with the expected column
  choices.
- **MVP1** A check that captured output never contains image data or terminal
  queries.
- **MVP1** Timing from Enter to picture, for typical and 100k-row tables.
- **MVP1** CI on macOS and Linux.
- **later** A fresh-install test.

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
