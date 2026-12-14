# Research: charts in Nushell

How to build a Nushell command like Kusto's `render` that draws charts as
images inline in the terminal, with the options and their tradeoffs, as of
2026-12-13. The questions are in [research-prompt.md](./research-prompt.md).
Detailed reports, with sources, are in [research/](./research/):
[terminal graphics](./research/terminal-graphics.md),
[prior art](./research/prior-art.md),
[Nushell integration](./research/nushell-integration.md) and
[charting libraries](./research/chart-libraries.md).

## Summary

- **Inline charts work in both of your terminals.** The kitty graphics protocol
  draws real images in iTerm2 3.7.10 or later, and in VS Code 1.150 once
  `terminal.integrated.enableImages` is turned on; it's off by default. iTerm2's
  own image protocol (OSC 1337) and sixel also work.
- **Prefer the kitty protocol.** In iTerm2 its images are sharp and get clipped
  at the edge when the window narrows, while OSC 1337 images break into strips.
  Kitty image ids also let a chart be replaced in place, which makes live
  updates cleaner.
- **VS Code blurs every protocol for now.** Its terminal draws images at
  standard resolution and scales them up on a Retina screen. Open xterm.js pull
  requests aim to fix this. Until then, larger text in the chart helps.
- **Interaction inline means a full-screen mode.** An inline image is just a
  picture: hover and zoom would need the command to take over the terminal and
  redraw. A web page drawn from the same chart description is the cheaper
  route.
- **Nothing picks the columns for you yet.** `nu_plugin_charton` draws good line
  charts from Nushell tables, but you name the x and y columns, and it can't
  draw timelines. Choosing columns automatically, as Kusto does, is the gap
  this project fills.
- **Vega-Lite drew the best charts in our tests.** We compared five libraries
  on the same line chart, timeline and icicle. Vega-Lite gave the best result
  for each: the line chart and timeline needed little beyond the data and column
  names, while the icicle needed its layout computed first. It costs about
  0.4 s per chart from a new process (60–110 ms if its engine stays running),
  and a 70 MB binary.
- **Nushell streams data** lazily, row by row, so a live chart or dashboard can
  be a Nushell script. Render time and the terminal limit how often it can
  redraw.
- **Rendering can be checked automatically,** in a headless copy of VS Code's
  terminal and in real iTerm2 windows. See [Testing rendering](#testing-rendering).

## Recommendation

1. **Build the first version as a Nushell module.** `render linechart` picks
   columns from the table's types and names, builds a Vega-Lite spec as a
   Nushell record with the rows inlined, runs the vl-convert command-line tool,
   and prints the PNG with the kitty protocol. No project build is needed, only
   the 70 MB vl-convert binary, so the column rules, the part most likely to
   change, are quick to tune on real data. Expect about 0.4 s per chart for
   thousands of rows.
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
   second or two, as the probe script does; later the Rust program can. Use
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
- **Speed at work scale.** For 100k+ rows, expect about a second per chart even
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
- **Rust on this Mac:** rustup's default toolchain is the Intel build, which
  needs a linker workaround ([cc-arm64.sh](../spikes/bakeoff/scripts/cc-arm64.sh)).
  Install the native arm64 toolchain before writing Rust.

## Prior art

### Kusto's `render`

- **It's a hint, not a renderer.** `T | render timechart with (...)` attaches a
  "Visualization" annotation to the result. Each client (the ADX web UI,
  Kusto.Explorer, Log Analytics) draws the chart and fills in whatever wasn't
  specified.
- **Default column choice is by position and type.** The x column is the first
  column that works for the chart type (for `timechart`, the first datetime).
  Every other numeric column becomes a y series, and the remaining columns
  split the data into series. When the guess is wrong, the docs say to
  `project-away` the extra columns.
- **Properties worth copying:** `xcolumn`, `ycolumns`, `series`, `title`,
  `xtitle`, `ytitle`, `kind` (stacked and so on), `ysplit` (`panels` gives one
  chart per y column), `accumulate`, `legend`, `xaxis`/`yaxis` (`log`), and
  `ymin`/`ymax`.
- **Known pain points:**
  - Integer group keys, such as HTTP status codes, are taken as measures
    ([Kusto-Query-Language#55](https://github.com/microsoft/Kusto-Query-Language/issues/55)).
  - `summarize by bin()` omits empty buckets, which shifts the chart.
  - x order comes from the query's sort.
- **The ADX web UI's inference isn't published.** The closest readable
  equivalent is [kusto-loco](https://github.com/NeilMacMullen/kusto-loco), an
  open reimplementation of `render`. It tries column patterns in order: for
  example `tno` (datetime x, numeric y, string series) before `nno`.

### Automatic chart choice

Chart recommenders agree on a short list of rules. The most readable are
Observable Plot's `Plot.auto`, Microsoft's Flint (used by Data Formulator) and
Lux. In the table, T is a datetime column, N numeric, C a string with few
distinct values and S a string with many:

| Columns | Chart |
|---|---|
| T + N… | Line; x = T, each N is a series |
| T + C + N | One line per C value, if C has at most about 10–20 values |
| T + S + N | One line (combine the S values), or the top 10 S values plus "other"; don't make every S value a series |
| N + N | Line if one column is sorted (monotonic), otherwise scatter |
| C + N | Sorted horizontal bars, capped at about 10 |
| N alone | Histogram, or a line against row number |

Every recommender skips ID-like columns. Flint treats names such as `id`,
`*_id` and `*_index` as identifiers. Splunk caps series at 10 and groups the
rest into `OTHER`.

Home Assistant's own history page splits the same way we'd want: entities with
a unit of measurement get a line chart, and everything else gets a timeline.
Grafana's state timeline shows the same thing for any data source.

### Nushell plugins and tools

| Project | What it does | Relevance |
|---|---|---|
| [nu_plugin_charton](https://crates.io/crates/nu_plugin_charton) 0.9.2 | Grammar-of-graphics charts drawn inline (kitty, iTerm2, sixel); you name the x and y columns | Closest existing tool. It drew a good line chart from typed values, but has no bars with a start and an end. |
| [nu_plugin_plotters](https://github.com/cptpiepmatz/nu-jupyter-kernel) 0.2.6+0.117.0 | `series`, `chart`, `draw` commands on top of plotters; draws in the terminal | Shows a plugin drawing inline |
| [fdncred/nu_plugin_render](https://github.com/fdncred/nu_plugin_render) 0.1.0 | Draws *tables* as images with kitty or sixel; falls back to `table` | Good terminal-probing code to learn from. Its command is also named `render`. |
| nu_plugin_nuplot | Opens charts in a browser | The browser route |
| nu_plugin_plot | ASCII/braille plots | Text only |
| `nu_plugin_chart` (2020–2022) | Bar and line charts in a full-screen TUI | Dropped in the 0.60 rewrite. Maintainers have said charts belong in plugins, not core ([nushell#5361](https://github.com/nushell/nushell/issues/5361)). |

Other tools worth knowing:

- [incplot](https://github.com/InCom-0/incplot) is the closest zero-option CLI,
  but it has no dates.
- [malevich](https://github.com/shergin/malevich) is a Rust CLI that draws pixel
  plots with kitty, iTerm2 or sixel.
- YouPlot and gnuplot work, but need column positions or a time format spelled
  out.

## Terminal graphics

### The protocols

| | Kitty graphics | iTerm2 OSC 1337 | Sixel |
|---|---|---|---|
| Image data | PNG or raw RGBA, base64 in 4 KB chunks | Any image format macOS decodes, one base64 blob | Palette-based pixels as ASCII (256 colors by default in xterm.js) |
| Sizing | Fit to a box of `c` columns × `r` rows | `width`/`height` in cells, pixels or percent | Pixel size only |
| Replace in place | Yes, by image id | No | No |
| Cursor control | `C=1` leaves the cursor where it was | Cursor position only | Cursor position only |
| Detection | `a=q` query, answered `OK` | `TERM_PROGRAM` or iTerm2's capability report | DA1 attribute `4` |
| Other terminals | kitty, Ghostty, WezTerm (partial), Konsole (partial), zellij | WezTerm, Warp | Windows Terminal, WezTerm, Konsole, foot, zellij |

DA1 is the device-attributes query, which every terminal answers; its reply
lists features, and `4` means sixel. VS Code's kitty support is partial: PNG
and raw pixels, direct chunked transmission, cell sizing, `C=1`, z-order and
delete by id work, but Unicode placeholders, animation and file transfer don't.
iTerm2 supports everything except animation; 3.7.10 adds placeholders and fixes
many bugs.

A chart sent as PNG is small: about 68 KB of base64 for a 1600×800 three-line
chart, compared with 6.8 MB as raw RGBA.

### What we tested in your terminals

- [spikes/terminal-image-probe.py](../spikes/terminal-image-probe.py) queries
  the terminal, then draws a small 480×240 test chart with each protocol.
- [spikes/show-inline.nu](../spikes/show-inline.nu) draws a real 1200×600
  chart from the library comparison, sized to a number of terminal columns.
- The tools in [Testing rendering](#testing-rendering) repeated these checks
  automatically, and added window resizing.

| | iTerm2 3.7.10 | VS Code 1.150 (xterm.js 6.1.0-beta) |
|---|---|---|
| Kitty graphics | Sharp. When the window narrows, the image is clipped at the right edge. | Displays only with `terminal.integrated.enableImages` on. Blurry. |
| iTerm2 OSC 1337 | Sharp. When the window narrows, the image is cut into strips and rewrapped like text. | Displays only with images on. Blurry. |
| Sixel | Displays (tested with the 480×240 chart only) | Displays only with images on (480×240 chart only) |
| With images off | – | Nothing displays, and no stray text appears |
| Detection replies | Kitty `OK`; DA1 lists sixel | With images on: kitty `OK`, and DA1 lists sixel. With images off: no kitty reply, and DA1 doesn't list sixel. |
| Cell size reported | 8×16 (points, not pixels) | 7×14 |
| Background | `rgb:29/29/29` (dark) | `rgb:1f/1f/1f` (dark) |

- **Use iTerm2 3.7.10 or later.** 3.7.9 drew the small test chart with all
  three protocols, but text flowed under the kitty image when the window was
  resized. It didn't show the 1200×600 chart with kitty at all, and a reply
  leaked into the prompt as `Gi=0;OK`. 3.7.10 (Dec 11, 2026) drew the same
  output with no reply text, both with `q=2` on the first chunk only, as in
  3.7.9, and on every chunk. We didn't isolate the cause, and we didn't test
  zooming.
- **Why VS Code blurs.** The xterm.js image add-on sizes its image canvas in CSS
  pixels (`dimensions.css.canvas` in `ImageRenderer.ts`), and the browser then
  scales it up 2× for a Retina screen. Its README says "Hi-res display support
  is currently limited (image gets blurred)". Open xterm.js pull requests
  [#6145](https://github.com/xtermjs/xterm.js/pull/6145) (last updated
  Dec 4, 2026) and [#5775](https://github.com/xtermjs/xterm.js/pull/5775)
  would render images at device resolution.
- **Width.** Without a width, the test chart came out at different widths per
  protocol. Sending a width in columns (kitty `c=`, OSC 1337 `width=`) made
  them match.
- **The prompt** landed below every image in both terminals. Nushell's line
  editor, Reedline, has an open bug where the prompt lands beside an image
  drawn by another program
  ([reedline#1282](https://github.com/nushell/reedline/issues/1282)), but it
  was reproduced in WezTerm only.

### Fitting the image to the terminal

- **Lay out for the space, render for the screen.** Pick a width in columns,
  for example the smaller of the terminal width and 100. Lay the chart out for
  that many points (columns × cell width) so its labels fit, then render it at
  the screen's scale (2 on a Retina Mac) so it's sharp. Send the width as kitty
  `c=` or OSC 1337 `width=`. Sixel has no cell sizing, so render it at the
  exact pixel size. iTerm2 reports cell size in points, and its scale with
  `OSC 1337;ReportCellSize`. If a terminal doesn't report sizes, draw at a
  default size rather than not at all.
- **Match the theme.** Both terminals answer an OSC 11 background-color query.
  Drawing on that color, or choosing a dark or light chart theme from it,
  follows the OS setting whenever the terminal does. The macOS appearance
  setting is the fallback. Vega-Lite's built-in dark theme draws on `#333`,
  slightly lighter than either terminal's background.
- **Query safely.** Send all queries at once, ending with DA1, and parse the
  replies rather than just waiting for the `c` that ends DA1.
  `term query $queries --terminator "c"` returned in 64 ms in iTerm2, but it
  has no timeout: if no reply comes, it waits until you press Ctrl-C. Keys
  typed while it reads can be lost.
- **Suppress replies on every chunk.** Put `q=2` on every kitty chunk; the spec
  allows it ("Subsequent chunks must have only the m and optionally q keys").
  With replies suppressed a failed transfer is silent, so choose the protocol
  from detection or a setting, not from whether drawing seemed to work.

### Interaction

Interaction is possible with kitty, but only as a full-screen mode. The command
would take over the terminal's alternate screen, turn on pixel-precise mouse
reporting (mode 1016, supported by iTerm2 and VS Code's xterm.js), and redraw a
new PNG for every hover or zoom. Images drawn on the alternate screen vanish
when it exits, so we'd redraw a final static copy afterwards. Nushell's own
`input listen` reports the mouse only to the nearest cell, so this needs our own
code.

### Live updates

- **Kitty** can swap an image in place: draw the next frame under a new id at
  the same spot, then delete the old id. The spec says replacing a placement
  doesn't flicker; we haven't tested either.
- **OSC 1337 and sixel** have no ids, so we'd move the cursor back and redraw.
- **Both terminals** support synchronized output (mode 2026), which hides
  partial redraws.
- **In VS Code,** text written over an image erases that part of it
  ([xterm.js#6132](https://github.com/xtermjs/xterm.js/issues/6132)), so a
  dashboard should keep text and images apart.
- **iTerm2 3.7.8** fixed a memory leak triggered by programs that keep redrawing
  an inline image, so others already use it this way.

### Inline versus a window or browser

| | Inline image | Own window or browser tab |
|---|---|---|
| Where the chart appears | In scrollback, next to the command that made it | Somewhere else; needs window management |
| Hover, zoom, pan | Only by taking over the screen and redrawing PNGs | Built in (browser charting libraries) or straightforward (native) |
| Resizing | Fixed-size image. In iTerm2, kitty images clip and OSC 1337 images break into strips. | Re-lays out |
| Support | Depends on the terminal and its settings | Same everywhere |
| Over SSH | Works with direct transmission | Needs port forwarding or a local viewer |
| Live updates | Redraw the whole image | Incremental |

Inline is the right default for quick looks. A browser view is the cheap way to
get interaction later, especially if the chart is described as a spec that a
browser library can also draw (see [Charting libraries](#charting-libraries)).

## Nushell integration

### Plugin or module

All three options can draw with Vega-Lite; they differ in where the
column-picking and terminal code live.

| | Rust plugin | Nushell module + Rust program | Nushell module only |
|---|---|---|---|
| Nushell upgrades | Must be rebuilt for each minor release (every 5–7 weeks). An outdated plugin fails the first time you run it, and source changes are sometimes needed (0.117 removed APIs). | Keeps working | Keeps working |
| Column types | Native values: datetime with offset, duration, filesize | NUON keeps every type for whole tables (210 ms for 200k rows). JSON turns durations and sizes into plain integers (440 ms); MessagePack converts datetimes to UTC (48 ms). | Native for picking columns, but the data still goes to vl-convert as JSON (`to json`: 440 ms for 200k rows) |
| Terminal access | Allowed in local-socket mode (the Rust default); reading replies needs `enter_foreground` | The program owns the terminal like any external command | `print` writes images; `term query` reads replies but has no timeout |
| Vega-Lite render time | Can keep the engine running between charts (60–110 ms per chart in our in-process test); plugins stop after 10 s idle unless told otherwise | About 0.4 s per chart, unless the program stays running as a server | About 0.4 s per chart (the vl-convert command-line tool) |
| Streaming input | Reads rows as they arrive | One record per line (`to nuon --raw` on each row); not with whole-table NUON | Native |
| Help, typed flags, completions | Yes | Yes, from the module's `def` | Yes |
| Build step | `cargo build`, then `plugin add` | `cargo install` | None, beyond installing vl-convert |

Rust is the natural language for a long-lived core: it has the only official
plugin SDK, vl-convert is a Rust crate that can run inside our process, it
installs as a single binary, and the `nuon` crate reads NUON into Nushell's own
value types. A module alone is the quickest start, because the vl-convert tool
does the drawing. Python would also be quick to try, but current matplotlib
needs Python 3.11+ (the system Python is 3.9), and its startup is estimated at
0.3–0.8 s.

### What `render` should return

It matters mostly for saving charts and building dashboards. Three options:

```nu
# 1. Sink: draw, return nothing. Ask for data explicitly.
open runs.json | render linechart
open runs.json | render linechart --format png | save chart.png

# 2. Pass-through: draw, then return the input unchanged.
open runs.json | render linechart --tap | where status == failed

# 3. Hint, like Kusto: tag the data with chart metadata, and have a
#    display_output hook draw any value tagged that way.
open runs.json | render linechart   # the hook draws it at the prompt
```

- **Sink** is the simplest and needs no setup. At the end of a pipeline,
  anything else would print the table under the chart and scroll it away.
- **Pass-through** is handy for exploring, as an opt-in flag.
- **Hint** is closest to Kusto, and the hook approach was tested with fake PNG
  bytes. But Nushell drops metadata in many places (`let`, every `from`
  command), and it needs a hook in your config.

So: sink by default, as in the [Recommendation](#recommendation). A
`display_output` hook that shows any `image/png` value inline is a nice later
addition; it would also make `open chart.png` display.

### Streaming and live updates

Nushell streams lists lazily, and both a plugin and an external program can
handle rows as they arrive (tested: rows reached a plugin about 300 ms apart, as
they were generated). A chart is different: it needs a complete batch of rows
to lay out, so a live chart redraws from a buffer. For example, a full-screen
CPU chart that redraws about once a second (render time plus up to a second
waiting for a key) until you press q:

```nu
mut points = []
loop {
  let cpu = (sys cpu --long | get cpu_usage | math avg)
  $points = ($points | append {time: (date now), cpu: $cpu} | last 60)
  print -n $"(ansi clear_entire_screen)(ansi cursor_home)"
  $points | render linechart
  let key = (input listen --types [key] --timeout 1sec)
  if ($key | get code? | default "") == "q" { break }
}
```

This clears the screen for each frame; an inline version would replace a kitty
image by id instead. The loop parses in Nushell 0.117, but hasn't been run with
a real `render`.

### Data sources

- Polars dataframes can't be passed to another plugin. Convert them with
  `polars into-nu` first, which the module can do automatically; datetimes come
  back in UTC.
- Home Assistant history, from the REST API or the recorder database, arrives
  as state changes (`entity_id`, `state`, `last_changed`), not intervals.
  `render timeline` should derive the intervals itself.
- Azure DevOps pipeline timelines arrive as nested records (`id`, `parentId`,
  `name`, `type`, `startTime`, `finishTime`, `result`): stages, jobs and tasks.
  That's the input `render flamechart` needs.

## Charting libraries

The [library survey](./research/chart-libraries.md) narrowed the field to five
libraries. We drew the same three datasets with each: pipeline success rates
over 60 days, a week of device states, and a CI pipeline's time by stage, job
and step (drawn as an icicle). We also drew the line chart with
`nu_plugin_charton`. Details, timings and the code are in
[spikes/bakeoff/RESULTS.md](../spikes/bakeoff/RESULTS.md).

| | Line chart | Timeline | Icicle |
|---|---|---|---|
| Vega-Lite | ![Vega-Lite line chart](../spikes/bakeoff/out/vl-convert/line.png) | ![Vega-Lite timeline](../spikes/bakeoff/out/vl-convert/timeline.png) | ![Vega-Lite icicle](../spikes/bakeoff/out/vl-convert/flame.png) |
| charts-rs | ![charts-rs line chart](../spikes/bakeoff/out/charts-rs/line.png) | ![charts-rs Gantt chart](../spikes/bakeoff/out/charts-rs/timeline.png) | ![charts-rs sunburst](../spikes/bakeoff/out/charts-rs/flame_sunburst.png) |
| Others | ![nu_plugin_charton line chart](../spikes/bakeoff/out/nu_plugin_charton/line.png) nu_plugin_charton | ![charton timeline](../spikes/bakeoff/out/charton/timeline.png) charton, numeric axis | ![inferno icicle](../spikes/bakeoff/out/inferno/icicle.png) inferno |

| Library | Verdict | Time per chart | 50k points | Size |
|---|---|---|---|---|
| Vega-Lite (vl-convert 1.9.0) | Best for all three. Timeline date labels mix formats ("December", "Wed 02"). The icicle needed its layout computed first. | About 0.4 s per process; 60–110 ms with the engine running | 0.75 s; 0.45 s running | 70 MB |
| charts-rs 2.6.1 | Good-looking, but needs tweaks: ticks without the year, a y axis that runs to 1.2, labels on the Gantt bars. No flamegraph. | 25–30 ms | 1.2 s | 5.6 MB |
| plotters 0.3.7 | Tested on the line chart only; needed about 45 lines of styling. No release since 2024. | 30 ms | 0.13 s | 1.1 MB |
| inferno + resvg | Flamegraphs only, with a title and search button baked into the image | 40 ms | – | 4.1 MB |
| charton 0.9.3 (command-line tool) | Didn't read dates from JSON, even its own sample; the timeline worked only on a numeric axis | – | – | 7 MB |
| nu_plugin_charton 0.9.2 | Good line chart from typed values; thin lines. No bars with a start and an end. | 16 ms (110 ms first call) | 0.26 s | 13 MB |

Times are from process start to PNG at 1200×600, except where the engine or
plugin was already running. The Rust renderers ran as Intel builds under
Rosetta, so native builds would be somewhat faster; vl-convert ran natively.
The in-process Vega-Lite times come from vl-convert's Python package, which
contains the same renderer.

More on Vega-Lite:

- **It's a description, not a drawing.** A chart is a JSON spec: data,
  encodings (`x`, `y`, `color`) and marks. That's easy to build from a Nushell
  record, and to compare in tests.
- **One spec, many outputs.** vl-convert also writes SVG, PDF, and HTML pages
  that use vega-embed. Specs combine side by side or in grids.
- **Speed.** Most of the 0.4 s is starting vl-convert's embedded JavaScript
  engine. With the engine running, charts took about 65 ms (line), 100 ms
  (timeline) and 110 ms (icicle).
- **Not tried yet:** Vega-Lite's window transform (`lead`) could turn state
  changes into intervals inside the spec.

Not tested: ECharts through the `charming` crate, which needs Rust 1.98.1 (this
Mac has 1.95.0) and embeds the same kind of JavaScript engine; and matplotlib,
which needs Python 3.11+.

## Proposed heuristics

These rules combine the recommenders above with what Home Assistant history and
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

## Testing rendering

These checks run without anyone watching. Three were built during this
research; the others are for when there's a `render` command to test.

Built:

1. **Escape sequences.** Check the bytes we write: chunk sizes and keys, and
   that the base64 decodes back to the PNG.
2. **VS Code's terminal, headless.**
   [spikes/term-harness/](../spikes/term-harness/) runs the exact xterm.js and
   image add-on versions in VS Code 1.150, in headless Chrome at Retina
   density. Its [capture.py](../spikes/term-harness/capture.py) feeds it
   terminal output, saves a screenshot, and reports the cursor position and
   anything the terminal sent back. It reproduced VS Code's blur, its silence
   with images off, and its replies to the detection queries byte for byte.
   Text uses xterm.js's DOM renderer, because headless Chrome draws no WebGL
   text; the image layer is the same.
3. **Real iTerm2.** [spikes/iterm-capture.py](../spikes/iterm-capture.py) opens
   an iTerm2 window running your Nushell setup, types commands, screenshots just
   that window (optionally again after resizing it), then closes it. It reads
   the window's text too, so a test can check that no reply leaked into the
   next prompt. It needs macOS Screen Recording permission for the app that
   runs it, and briefly opens a window on screen.

To build:

4. **Column choice.** Fixture tables with known answers: a lone sorted measure,
   a unique ID next to a service column, nulls and repeated times, a timeline
   with a known end, and a run with two parallel jobs whose tasks overlap.
   Compare the chosen columns and rows, and the spec, with approved copies.
5. **Chart content.** Render each spec with the pinned vl-convert and check the
   SVG has the expected lines or bars, because a broken spec can still produce a
   valid, empty image. Check that `--format png` returns only PNG bytes.
6. **Terminal replies.** Run detection against a fake terminal that answers
   late, partly, or not at all, and check that it gives up cleanly.

Screenshots can be compared with approved ones, allowing small differences for
font and terminal updates, or reviewed by an agent for new kinds of chart. Not
covered: VS Code itself (its settings, GPU renderer and zoom), which needs a
check by hand after VS Code updates; and zooming in iTerm2, which would need
Accessibility permission to send keystrokes.

Setup:

```sh
spikes/term-harness/fetch-vendor.sh
python3 -m venv spikes/.venv
spikes/.venv/bin/pip install playwright vl-convert-python==1.9.0
```

The harness uses the installed Google Chrome, so Playwright doesn't download a
browser.
