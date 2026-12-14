# RFC: render architecture

**Status:** proposed, 2026-12-13. To be revised after the prototype (step 6 of
the [plan](../../../README.md#plan)). Since this was written, the
[vision](../../vision.md) has added agents as users. After the
[prototype](../../research/2026-12-13-linechart-prototype/README.md), it has
`render` return chart values instead of the "return nothing" default in step 6
below, and extends the "ISO strings are datetimes" heuristic to numbers, with
`--no-detect-types` to turn it off. A newer proposal,
[RFC: render-press v0.1](../2026-12-13-first-release/README.md), would replace
this architecture and keep its column rules.

How to build `render`, a Nushell command like Kusto's `render` that draws
charts inline in the terminal and picks columns by itself. The evidence is in
[Research: charts in Nushell](../../research/2026-12-13-charts-in-nushell/README.md);
links to specific findings appear below.

Accepting this RFC means building the first version as described in
[Recommendation](#recommendation), with the column rules in
[Proposed heuristics](#proposed-heuristics) as the starting point.


## Recommendation

1. **Build the first version as a Nushell module.** `render linechart` picks
   columns from the table's types and names, builds a Vega-Lite spec as a
   Nushell record with the rows inlined, runs the vl-convert command-line tool,
   and prints the PNG with the kitty protocol. No project build is needed, only
   the 70 MB vl-convert binary, which the Nix dev shell pins, so the column
   rules, the part most likely to change, are quick to tune on real data.
   Expect about 0.4 s per chart for thousands of rows.
2. **Pick columns from typed values, then normalize.** Choose the columns while
   values are still Nushell datetimes, durations and file sizes. Then convert
   them (durations to numbers in one unit, datetimes to one time zone) and
   inline the rows in the spec. A spec that pointed at a data file instead drew
   an empty chart with no error.
3. **Add `render timeline` next, then `render flamechart`.** Timelines cover
   state changes (Home Assistant history) and intervals with a start and an
   end; flame charts cover one run's nested steps over time, such as a
   pipeline's stages, jobs and tasks. Vega-Lite draws both as bars with a start
   and an end (`x` and `x2`), after `render` assigns each flame-chart span a
   row (see [`render flamechart`](#render-flamechart)). We haven't drawn a
   flame chart yet; test it with two parallel jobs whose tasks also overlap. An
   icicle, which totals time across many runs, can come later.
4. **Ask the terminal, with a timeout, or use a setting.** Only when both input
   and output are the terminal (`is-terminal`), and never for `--format`,
   redirected output or background jobs, send the kitty, size, color and DA1
   queries in one burst. Nushell's `term query` has no timeout, and a terminal
   might not answer, so read the replies with a helper that gives up after a
   second or two, as the
   [probe script](../../research/2026-12-13-charts-in-nushell/spikes/terminal-image-probe.py)
   does; later the Rust program can. Use
   kitty if it answers; otherwise OSC 1337 if `TERM_PROGRAM` names a terminal
   that supports it (iTerm2, WezTerm), since it keeps full color; otherwise
   sixel if DA1 lists it. A setting can force a protocol and skip the query. If
   nothing works, print one line saying how to turn images on (for VS Code, the
   `terminal.integrated.enableImages` setting) or to use `--format png`.
5. **Downsample dense line charts.** Split the x range into as many buckets as
   the chart is wide in pixels (say 1,600), and keep each bucket's minimum and
   maximum in time order, plus nulls and the end points: at most 3,200 points
   per line, with spikes intact. Leave timelines, flame charts and interactive
   exports alone. In a test with 100k rows, downsampling took 0.3 s in Nushell
   and drawing the result 0.6 s: about 0.9 s for those two steps.
6. **Return nothing by default.** `--format png|svg|html|vl` returns the chart
   as data instead, and `--explain` returns the chosen columns.
7. **Measure before moving to Rust.** If the time from Enter to picture is too
   slow, keep the Vega-Lite engine running between charts (a plugin, or a
   helper process) for 60–110 ms charts; that reuses the same specs. If the
   70 MB binary is the problem, a lighter renderer would reuse the column
   choices and normalized data, but not the specs.

### Alternatives

| Option | For | Against |
|---|---|---|
| `nu_plugin_charton`, behind a module that picks the columns | 16 ms per chart once loaded; good line charts from typed values; draws inline itself | Can't draw timelines or flame charts; must be rebuilt for each Nushell minor release |
| charts-rs (Rust) | 25–30 ms for small charts; 5.6 MB | 1.2 s at 50k points; no icicle, and its Gantt chart wasn't tried as a flame chart; defaults need tweaks; one main maintainer |
| Our own drawing with resvg (Rust) | The most control and speed | The most work: axes, ticks and legends by hand |

### Effect on later goals

- **Live updates:** work by redrawing the whole chart. Keeping the engine
  running makes each redraw faster, and kitty image ids make replacing the
  picture cleaner. At 60–110 ms per chart, about one redraw a second looks
  realistic; we haven't measured redraw rate or flicker.
- **Interaction in a browser:** vl-convert writes HTML pages that draw the chart
  with vega-embed. Tooltips and zoom appear only if the spec asks for them.
- **Dashboards and reports:** Vega-Lite lays out several charts side by side or
  in a grid (`hconcat`, `vconcat`, `facet`), and saves PNG, SVG, PDF or HTML.
  Markdown reports can link the PNG or SVG files.
- **General-purpose plotting:** Vega-Lite covers most statistical charts.
  Hierarchical layouts such as icicles need Vega (its `stratify` and
  `partition` transforms, untested) or a layout we compute.
- **Windows:** vl-convert has a Windows build. According to the research
  reports, Windows Terminal draws sixel only, and kitty replies may not get
  through its ConPTY layer; none of this was tested. Probing through
  `/dev/tty` is Unix-only, so keep terminal input and output behind one small
  interface.

### Risks and open questions

- **Plausible but wrong charts.** Test the column rules on real Home Assistant
  and pipeline data first; `--explain` shows what was picked.
- **Speed with big tables.** For 100k+ rows, expect about a second per chart even
  with downsampling. A long-running engine, or the Rust route, may be needed if
  that's too slow.
- **vl-convert's size and churn:** 70 MB, and its 2.0 release, with breaking
  changes, is still a release candidate.
- **VS Code:** images are off by default, and blurry until VS Code ships a fix
  from xterm.js.
- **Other terminals:** tmux needs passthrough turned on; a Reedline bug
  misplaces the prompt after images in WezTerm.
- **Name clash:** `render` collides with `fdncred/nu_plugin_render` if both are
  installed.
- **Rust on this Mac:** rustup's default toolchain here is the Intel build, which
  needs a linker workaround
  ([cc-arm64.sh](../../research/2026-12-13-charts-in-nushell/spikes/bakeoff/scripts/cc-arm64.sh)).
  The Nix dev shell's Rust is native arm64 and builds without it.

## Proposed heuristics

These rules combine the
[chart recommenders](../../research/2026-12-13-charts-in-nushell/README.md#automatic-chart-choice)
with what Home Assistant history and
pipeline data need. Explicit options always win, and each column gets at most
one role. Three rules apply to every chart:

- **Identifiers aren't measures.** Columns named like IDs (`id`, `uuid`,
  `*_id`, `*Id`) are never plotted as values. They can still be series or
  lanes if their values repeat, as Home Assistant's `entity_id` does, and flame
  charts use them to build the tree.
- **Unique labels aren't series.** A string column with a different value in
  every row is ignored when picking series; it can still name flame-chart
  spans.
- **ISO strings are datetimes.** A string column whose non-null values all
  parse as ISO 8601 is treated as a datetime.

Explain any non-obvious choice in one line on stderr, for example
`render: x=time, y=latency, series=service (ignored: run_id)`.

### `render linechart`

1. **Normalize.** Convert dataframes with `polars into-nu`. A bare list of
   numbers becomes y against row number.
2. **x:** the first datetime column, preferring names like `time`, `timestamp`,
   `date` or `*_at`. Preferring datetimes is deliberate; Kusto takes the first
   column that fits. Next, a numeric or duration column that's already sorted
   in the input, if another measure is left for y. Otherwise, row number. Never
   guess epoch units from an integer's size.
3. **y:** the remaining numeric, duration and file-size columns. A bool is a
   measure only if nothing else is, and then it's drawn as steps. With no
   measure, fail with a message listing the columns and their types.
4. **Series:** the remaining string columns that repeat, combined. Draw at most
   about 10 lines (series × measures). If there would be more, list the ones
   left out on stderr. Pick the 10 by total only when the measure adds up
   (counts, durations, sizes); otherwise keep the input order.
5. **Axes:** durations share an axis with durations, and sizes with sizes.
   Plain numbers share one only if their ranges are similar; this keeps lines
   readable, but can't tell, say, a percentage from a temperature. Others get
   stacked panels with a shared x, like Kusto's `ysplit=panels`. Format ticks in
   each measure's unit.
6. **Honesty:** sort by x within each series. A null breaks the line. If the x
   values are evenly spaced, as in binned data, a missing bucket breaks it too.
   If they're irregular, as with sensors that report only on change, draw steps
   instead of straight lines between points. Duplicate x values in a series are
   drawn as points, not averaged.

### `render timeline`

1. **Intervals:** an optional lane column (a string, such as `entity_id` or
   `stage`), a start datetime, and an end datetime or a duration. An optional
   second string column colors the bars.
2. **State changes:** a datetime, a lane and a state. Each state lasts until the
   lane's next change. The last one runs to the end of the data and is drawn
   open-ended; it isn't stretched to "now" unless the data is live. This is how
   Home Assistant history arrives.
3. **Colors:** fixed meanings for common states (`on`/`ok`/`success` green,
   `off` grey, `unavailable`/`error`/`failed` red, `unknown` muted).
4. **Lanes:** one per lane value, sorted by name; overlapping spans in a lane
   get sub-lanes.

### `render flamechart`

1. **Input:** spans with a start and an end (or a duration), a name, and either
   an id with a parent id (`id` and `parent_id` or `parentId`) or a path (a
   list, or a string split on `/` or `;`).
2. **Layout:** put the root on the top row and each child on the row below its
   parent. When sibling spans overlap in time, such as parallel jobs, give the
   later one and everything under it their own band of rows below the earlier
   one, so their children can't collide either.
3. **Labels and colors:** label spans wide enough to fit their name; color by a
   status column such as `result` if there is one, otherwise by name.

A later icicle, totaling time across runs, takes a path and a weight. A path
row's weight is its own time, as in folded stacks. In `id`/`parent_id` tables a
parent's weight usually includes its children's, so subtract theirs first.

## Testing plan

The [tools](../../../tools/README.md) built during the research check escape
sequences, VS Code's terminal and real iTerm2 windows. Once `render` exists,
add:

1. **Column choice.** Fixture tables with known answers: a lone sorted measure,
   a unique ID next to a service column, nulls and repeated times, a timeline
   with a known end, and a run with two parallel jobs whose tasks overlap.
   Compare the chosen columns and rows, and the spec, with approved copies.
2. **Chart content.** Render each spec with the pinned vl-convert and check the
   SVG has the expected lines or bars, because a broken spec can still produce a
   valid, empty image. Check that `--format png` returns only PNG bytes.
3. **Terminal replies.** Run detection against a fake terminal that answers
   late, partly, or not at all, and check that it gives up cleanly.

Screenshots can be compared with approved ones, allowing small differences for
font and terminal updates, or reviewed by an agent for new kinds of chart.
