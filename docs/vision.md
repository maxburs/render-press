# Vision

> **Frozen (2026-12-19):** v0.1 built this, with some changes, so this is no
> longer updated. What `render` does now is in `render --help` and the
> [README](../README.md); ideas for later are in [ideas.md](./ideas.md).

Example commands to work towards for MVP1, at the prompt in iTerm2 and VS
Code, in scripts, and from coding agents, which usually run commands from bash
with their output captured. Everything after MVP1 is a rough idea in
[ideas.md](./ideas.md); how we'll build it is decided in the
[RFCs](./README.md#rfcs).

## Principles

- **No options needed.** `render` picks columns from their types and names;
  options only correct its choices.
- **Feels like Nushell.** Follow Nushell's conventions over matching Kusto
  exactly, and borrow good ideas from other tools.
- **Detects types, doesn't clean data.** JSON and CSV have no date type, so a
  text column becomes dates or numbers when every non-empty value in it reads
  as one. Anything messier stays text. When a column is mostly numbers or
  dates with a few words like `unavailable`, `render` warns: clean it first,
  for example with `update state { try { into float } }`.
- **Charts compose.** A chart drawn at the prompt can also be kept or saved.
- **Safe without a terminal.** When output is captured, `render` never prints
  image data and never waits for the terminal. It writes a file and prints one
  line saying what it drew.

## MVP1: line charts, timelines and flame charts

```nu
# Draw inline at the prompt
open runs.json | render linechart

# Correct the column choice
open runs.json | render linechart --x start-time --y [duration] --by service

# See which columns were picked and converted, without drawing
open runs.json | render linechart --explain

# Home Assistant downtime, from raw state history
open ha-history.json | flatten | where entity_id =~ router | render timeline

# Where one pipeline run spent its time: stages, jobs and tasks
open run-steps.json | render flamechart

# Keep a chart, show it again, save it as an image
let chart = open runs.json | render linechart
$chart
$chart | save ./reliability.png

# For a Markdown report: writes reliability.md, and reliability.png beside it
open runs.json | render linechart --out ./reliability.md
```

From bash, for agents and scripts:

```sh
# Draws inline when the output is a terminal
render linechart < daily-users.csv

# With the output captured, as agents run it
render linechart --out ./users.png < daily-users.csv
# prints: wrote ./users.png (linechart: x=date, y=active_users, by=platform, 355 rows)
```

Notes on the choices:

- **`render` returns a chart, and a display hook draws it at the terminal.** A
  command can't see what follows it in a pipeline, so the module installs a
  `display_output` hook when it loads, which Nushell runs on whatever reaches
  the end of a pipeline at the prompt, and on a script's last value. It draws
  charts, or prints one line when the output is captured. A chart piped to
  `save` or kept with `let` stays a value. `--explain` returns the chosen
  columns instead, and `--out` writes files and returns nothing. The costs:
  the module must be loaded with `use render *` rather than `use render`, as
  the setup's autoload file does, and charts in a loop or a list need
  an explicit `render show`. The
  [prototype](./research/2026-12-13-linechart-prototype/README.md#chart-values-or-return-nothing)
  compared this with drawing and returning nothing.
- **The command is `render` in bash too.** The project is render-press, a name
  that doesn't tie it to Nushell, since bash users and agents call it too.
  Render.com's CLI is also called `render`; on a machine with both, the first
  on the PATH wins. In Nushell, the module's commands take precedence over the
  `render` program, which `^render` still runs.
- **`render` in bash checks its output, not its input.** Without `--out` or
  `--explain`, it draws when stdout is a terminal, even with data piped in.
  Otherwise it prints a hint to use `--out` or `--explain`, and exits with 1.
  `--out` writes the file and prints one line saying what it drew.
- **Types are detected by default, in Nushell and bash alike.** A
  column converts only when every non-empty value does, read as Nushell's
  `detect type` reads one value, and `--explain` lists the columns converted.
  `--no-detect-types` turns this off; it's a "no" switch because a Nushell
  switch can't default to on, and it isn't `--no-infer`, which could be read as
  turning off column choice. Polars dataframes are already typed, so they're
  left alone. The default can't depend on the file type: `open` records the
  file in the pipeline's metadata, but `let` drops it, so the same data would
  draw differently after `let`.
- **`--x`, `--y` and `--by`** are the names Vega-Lite, Polars and ggplot use
  for the axes, and `--by` matches Nushell's `group-by` and Splunk's
  `timechart … by`. Flags get help and completions, and `--y [a b]` is a real
  list.
- **`save chart.png` works** because `render` defines `to png`, which `save`
  calls for `.png` files. Nushell has no `to png` of its own.
- **`--out report.md`, not `| save report.md`, for now.** `save` would call
  Nushell's own `to md`, which writes the chart as a table, and couldn't write
  the image the Markdown links to anyway. A text renderer could make
  `save chart.md` work later (see [ideas](./ideas.md#outputs)).
