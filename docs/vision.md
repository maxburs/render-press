# Vision

Example commands to work towards for MVP1, at the prompt in iTerm2 and VS
Code, in scripts, and from coding agents, which usually run commands from bash
with their output captured. Everything after MVP1 is a rough idea in
[ideas.md](./ideas.md); how we'll build it is decided in the
[RFCs](./README.md#rfcs). Update this as we learn.

## Principles

- **No options needed.** `render` picks columns from their types and names;
  options only correct its choices.
- **Feels like Nushell.** Follow Nushell's conventions over matching Kusto
  exactly, and borrow good ideas from other tools.
- **Strings are text.** `render` uses the types Nushell gives it and doesn't
  clean data: a string is a label, never a date or a number. Convert columns
  first: `into datetime date`, or `update state { try { into float } }` for
  numbers mixed with words like `unavailable`.
- **Charts compose.** A chart drawn at the prompt can also be kept or saved.
- **Safe without a terminal.** When output is captured, `render` never prints
  image data and never waits for the terminal. It writes a file and prints one
  line saying what it drew.

## MVP1: line charts and timelines

```nu
use render *

# Dates in JSON and CSV are text: convert them first
let runs = open runs.json | into datetime start-time

# Draw inline at the prompt
$runs | render linechart

# Correct the column choice
$runs | render linechart --x start-time --y [duration] --by service

# See which columns were picked, without drawing
$runs | render linechart --explain

# Home Assistant downtime, from raw state history
open ha-history.json | flatten | into datetime last_changed
| where entity_id =~ router | render timeline

# Keep a chart, show it again, save it as an image
let chart = $runs | render linechart
$chart
$chart | save ./reliability.png

# For a Markdown report: writes reliability.md, and reliability.png beside it
$runs | render linechart --out ./reliability.md
```

From bash, for agents and scripts (needs Nushell installed):

```sh
# Draws inline when the output is a terminal
nu-render linechart < daily-users.csv

# With the output captured, as agents run it
nu-render linechart --out ./users.png < daily-users.csv
# prints: wrote ./users.png (linechart: x=date, y=active_users, by=platform, 355 rows)
```

Notes on the choices:

- **`render` returns a chart, and a display hook draws it at the terminal.** A
  command can't see what follows it in a pipeline, so `use render *` installs
  a `display_output` hook, which Nushell runs on whatever reaches the end of a
  pipeline at the prompt, and on a script's last value. It draws charts, or
  prints one line when the output is captured. A chart piped to `save` or kept
  with `let` stays a value. `--explain` returns the chosen columns instead, and
  `--out` writes files and returns nothing. The costs: it needs `use render *`
  rather than `use render`, and charts in a loop or a list need an explicit
  `render show`. The
  [prototype](./research/2026-12-13-linechart-prototype/README.md#chart-values-or-return-nothing)
  compared this with drawing and returning nothing.
- **`nu-render` checks its output, not its input.** Without `--out` or
  `--explain`, it draws when stdout is a terminal, even with data piped in.
  Otherwise it prints a hint to use `--out` or `--explain`, and exits with 1.
  `--out` writes the file and prints one line saying what it drew.
- **`nu-render` reads ISO 8601 dates as dates.** It parses the CSV or JSON
  itself, and from bash there's no step before it to convert them, so it reads
  date columns the way `from csv` reads numbers.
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

## Open question

**Should `render` read ISO 8601 strings as dates too?** Keeping strings as
text means nearly every CSV or JSON pipeline in Nushell needs `into datetime`,
and the same file works with `nu-render` but not with `open | render`. ISO
dates, such as `2026-01-05` and `2026-01-05T08:00:00Z`, can't be mistaken for
anything else, unlike numbers mixed with placeholder words, and the
[RFC's heuristics](./rfc/2026-12-13-render-architecture/README.md#proposed-heuristics)
treat them as dates.
