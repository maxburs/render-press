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
- **Charts compose.** A chart drawn at the prompt can also be kept or saved.
- **Safe without a terminal.** When output is captured, `render` never prints
  image data and never waits for the terminal. It writes a file and prints one
  line saying what it drew.

## MVP1: line charts and timelines

```nu
use render *

# Draw inline at the prompt
open runs.json | render linechart

# Correct the column choice
open runs.json | render linechart --x start-time --y [duration] --by service

# See which columns were picked, without drawing
open runs.json | render linechart --explain

# Home Assistant downtime, from raw state history
open ha-history.json | where entity_id =~ router | render timeline

# Keep a chart, show it again, save it as an image
let chart = open runs.json | render linechart
$chart
$chart | save ./reliability.png

# For a Markdown report: writes reliability.md, and reliability.png beside it
open runs.json | render linechart --out ./reliability.md
```

From bash, for agents and scripts (needs Nushell installed):

```sh
nu-render linechart --out ./users.png < daily-users.csv
# prints: wrote ./users.png (linechart: x=date, y=active_users, 90 rows)
```

Notes on the choices:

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

**Chart values, or draw and return nothing?** The examples above return a
chart, which a display hook installed by `use render *` draws at the prompt.
That's what makes `let` and `save` work. The costs: it needs `use render *`
rather than `use render`, and charts inside a list or a loop need an explicit
`render show`. The simpler alternative, in the
[RFC](./rfc/2026-12-13-render-architecture/README.md), draws and returns
nothing unless asked for a file. The prototype should settle this.
