# Research brief: a `render linechart` prototype

This is the request for step 3 of the [plan](../../../README.md#plan). The
findings are in [README.md](./README.md).

Build a time-boxed prototype of `render linechart`, answer the questions below
with evidence, and write up the findings. Time-box it to about a day, and stop
early if the code passes about 400 lines, if it needs a daemon, plugin, second
renderer or Rust, or if a question gets a clear answer early. Negative answers
are fine.

## Scope

A Nushell module, used as `use .../render *`, and `nu-render`, a Nushell
script that bash can call, covering:

1. `render linechart` with no options: picks x, y and series with the
   [RFC's heuristics](../../rfc/2026-12-13-render-architecture/README.md#proposed-heuristics),
   builds a Vega-Lite spec with the rows inlined, renders a PNG with the
   vl-convert command-line tool at 2x, and shows it inline with the kitty
   protocol, sized to the terminal's width, at most 100 columns.
2. Overrides: `--x`, `--y` (a list) and `--by`.
3. `--explain`: returns the chosen roles and skipped columns as a record,
   without drawing.
4. `--out path.png`, and `--out path.md`, which writes the Markdown with a
   relative link to a PNG beside it; both print one summary line.
5. Chart values: `render` returns a record with a marker field, `use render *`
   installs a display hook that draws it at the prompt and chains to any
   previous hook, and the module exports `to png` so `$chart | save x.png`
   works. If that turns out badly, try drawing and returning nothing, and
   compare.
6. No terminal (stdout or stdin isn't one, as when an agent captures output):
   never emit image escapes and never query the terminal. With `--out`, write
   the file and print the summary; without it, print one line saying to use
   `--out` or `--explain`. Don't probe the terminal: pick kitty from
   `TERM_PROGRAM` (iTerm.app, vscode).
7. `nu-render linechart [--out ...] [--explain] < file.csv` (and JSON) from
   bash, sharing the module's code.

Left out: timelines, other chart types, downsampling, sixel, theming beyond one
dark and one light option, and configuration.

## Questions

1. **Column choice on real data:** for each fixture that suits a line chart,
   what does `render linechart` pick with no options, is it what the fixture's
   README says a person would want, and does one override fix it when it's
   wrong?
2. **Chart values or return nothing:** does the hook work in practice (prompt,
   `let`, `save x.png`, scripts, loops, `use render *` twice, a user's existing
   hook)? What breaks? Recommend one.
3. **Agent path:** run `nu-render` the way an agent would, from bash with the
   output captured. Is the output free of escape sequences and terminal
   queries? Are errors helpful? Can you get from CSV to a PNG and linked
   Markdown using only `--help` and error messages?
4. **Rendering:** check the inline output in VS Code's terminal engine and a
   real iTerm2 window, and look at the PNGs. What's wrong with labels, the time
   axis, the legend, sizing or the theme?
5. **Speed:** how long from command to finished output, for a typical fixture
   and for 100k rows, and where does the time go?
6. **Size and shape:** how many lines did it take, and where did it get
   complicated? Would the RFC's chart-plan seam between column choice,
   rendering and terminal output have helped or hurt?

Also: recommendations for the vision and the RFC, and the development aids the
prototype shows we need.
