# RFC: Charts as web pages, with details on hover

**Status:** proposed

`render` draws pictures. You can see that a build took unusually long, but not
which build it was. This RFC adds an interactive page: the same chart, where
pointing at a point or a bar shows its row of the table. It's a single HTML
file that opens in any browser and can be sent to someone.

It follows [research](../../research/2026-12-28-html-charts/README.md) with a
prototype of line, timeline and flame charts, tried in Chrome, Firefox and
WebKit, Safari's engine. Bar and column charts and `--open` haven't been
prototyped.

![A timeline's page, showing the row behind the bar under the pointer](../../research/2026-12-28-html-charts/images/timeline.png)

Accepting this RFC means:

1. **`--out chart.html` writes any chart as a page** that needs no network, no
   server and no libraries.
2. **Pointing at a point or a bar shows its whole row.** `--tooltip
   branch,result` shows only those columns, and leaves the rest out of the
   file, except for [what the chart itself uses](#choosing-columns).
3. **Arrow keys step through the points or bars.** In a crowded timeline many
   bars are hidden under others: at 1,200 pixels, the pointer reached 71% of
   the bars for a real Home Assistant table, and 88% for our CI runs fixture.
   Arrow keys reach the rest. A click keeps the details open, to select text.
4. **The page's chart is drawn like `--out chart.svg`, but 1,200 pixels wide**
   instead of 800, so it can have more ticks and categories. It's light unless
   you pass `--theme dark`, as other saved files are.
5. **`--open` opens the page in the browser,** in a second pull request.
6. **In Nushell, the module replaces `to html`,** so that saving a chart as
   `.html` the wrong way says what to do instead.

PNGs, SVGs and inline charts stay the same.

## Why

- **The next question after seeing a chart is usually "what's that one?"**
  Today that means going back to the table and filtering by time and name.
- **Crowded charts hide rows.** A picture can't show a bar that's under
  another. On a page, you can step to it.
- **A page can be shared.** It can be a CI artifact or sit in a shared folder,
  and whoever opens it needs neither `render` nor the table.
- **It's the base for more.** Zoom, live charts and dashboards all need a page
  that knows which row each point or bar came from.

## Proposal

### The page

`render timeline --out runs.html runs.json` writes one file holding the chart's
SVG, where each point or bar is and its heading, the rows behind them, a font,
and about 250 lines of our own script and CSS.

- **No libraries.** The script only finds what's under the pointer and fills in
  a box. The chart is our own SVG, so it looks like the PNG.
- **No network.** A Content-Security-Policy in the page forbids requests.
- **Data can't run.** A cell holding `<script>` is shown as text, never read as
  HTML.
- **The font is Inter's Latin letters and common symbols,** 27 KB, or 36 KB as
  text in the page. Labels are placed by Inter's widths, and another font's can
  differ by 12%. Other alphabets use the system's font.
- **The chart shrinks with the window** down to 800 pixels. In a smaller window
  the page scrolls sideways, and a phone zooms out.

A page of 1,363 CI runs is 352 KB, and one of 100,000 rows is 23–25 MB. The
big one opens in 0.5–2 seconds, and is smooth in Chrome and WebKit. Firefox
drops to 30 frames a second at 30,000 rows and about 10 at 100,000. There's no
limit on rows, but `render` says how big the file is:

```
wrote runs.html (timeline: start=started_at, end=finished_at, by=pipeline, color=result, 1363 rows, all 8 columns, 352 KB)
```

### The details

| Chart | What's shown | Heading |
|---|---|---|
| Line | The nearest point within 60 pixels | Series and value: `mobile · 9,159` |
| Timeline, flame chart, column | The bar under the pointer, or the top one if several are. If none is, the nearest within 4 pixels to the side | Its state, name or series, and its duration or value: `succeeded · 6 min 18 s` |
| Bar | The same, but within 4 pixels above or below | Series and value |

Those are pixels on the screen, even when the chart has shrunk. If lines share a
point, the details are for the one on top.

Under the heading is the row:

- **Most cells are shown as written,** so an ID keeps its digits. JSON numbers
  of 2⁶⁴ or more are the exception: `render` rounds them as it reads the table.
- **Durations and file sizes from Nushell** show with their units, as in
  headings: `6 min`, not a count of nanoseconds.
- **Times the chart draws are shown as it read them,** in the axis's zone. Other
  times with an offset are in that zone too, and those without one are as
  written. In the hour that repeats when the clocks go back, times show their
  offset.
- **When a timeline draws several rows as one bar,** because the state didn't
  change, the details show the first of them and say how many there are. The
  others aren't in the file. Of rows at the same time only the last counts, as
  in the chart.
- **A bar with no row of its own,** such as a flame chart's made-up parent or a
  stack's "others", has only its heading.
- **Rows the chart left out aren't in the file.** Its warnings are on the page,
  as on a PNG. Points that a long line skips, since they wouldn't show, still
  have details.
- **A box too tall for the window** scrolls once it's kept open.

To move and to keep it open:

- **← and →** go to the previous or next point on the same line, or bar in the
  same row of a timeline or flame chart. In a bar or column chart, they go
  through the bars in the order they're drawn. With nothing shown, they start at
  the first.
- **If several bars share a pixel,** the details say so: "3 bars here; ← and →
  show the others".
- **A click or tap** keeps the details open. A click on another point or bar
  moves them there. Escape, or a click on empty space, closes them.

### Choosing columns

- **The default is the whole row,** in the table's order. The question is
  usually about something the chart doesn't show, such as the run's ID or
  branch. Most tools
  [show only the columns the chart uses](../../research/2026-12-28-html-charts/README.md#what-others-do)
  unless asked. In a notebook, asking is easy; `render` is for charts from one
  short command.
- **`--tooltip run_id,branch`** picks the row's columns and their order. The
  name is Vega-Lite's. A column that isn't in the table is an error. Without a
  page it does nothing, so it warns.
- **Sharing a page shares every column of the rows drawn,** including any the
  chart doesn't show. `--help` says so, and the `wrote` line counts the columns.
- **With `--tooltip`, the file still holds what the chart uses:** its series,
  states, times and values, even with `--legend none`. Its warnings can also
  name rows it left out, as in "left out 3 spans with no started_at: Docs,
  build, publish". `--help` says this too.

### Opening it

`render timeline --open runs.json` writes the page to a temporary file and
opens it, instead of drawing inline.

- **With `--out runs.html`,** it writes and opens that file. With `--out` for
  another format, or `--explain`, it's an error.
- **The temporary file is one only you can read** from the moment it's created.
  `render` prints where it is and leaves it there, as Go's `cover -html` does,
  since the browser may need it again.
- **If `$BROWSER` is set,** `render` runs that with the file as its argument,
  not through a shell. Otherwise it uses the
  [open](https://github.com/Byron/open-rs) crate, as Nushell's `start` does,
  for 51 KB. It opens the computer's app for HTML files, which is usually the
  browser but could be an editor.
  [webbrowser](https://github.com/amodm/webbrowser-rs) always finds a browser,
  but adds 232 KB. We'd switch if people hit this.
- **Over SSH with no `$BROWSER`,** or if the browser doesn't start, it only
  writes the file and says where.
- **To settle before that pull request merges:** Ubuntu's Firefox
  [can't read `/tmp`](https://github.com/golang/go/issues/68343), nor
  [hidden folders](https://snapcraft.io/docs/reference/interfaces/home-interface/)
  in your home folder, such as `~/.cache`. There, the file needs another place
  that only you can read, and `render` may have to delete old ones itself. If
  there's no good place, `--open` will need `--out` there.

### In Nushell

- **The module gains `--tooltip` and `--open`.** `--out runs.html` works
  already.
- **`render timeline | save runs.html` can't work,** because a chart record
  holds the plan but not the table's rows. Today it silently saves Nushell's
  own HTML table of that record. The module's `to html` fails for charts,
  saying to use `--out`, and passes anything else to Nushell's, with its flags.
  Tested against Nushell's own, its output was identical.
- **`render draw` doesn't write pages.** A saved plan has no rows either, so the
  details would be only headings.

### How it's built

- **Drawing records marks.** As a chart draws a point or a bar into the scene,
  it also records its box, color, heading, line or row of bars, and table rows.
  The PNG and SVG writers ignore them. They're recorded only when writing a
  page: always recording them made a 100,000-row PNG 5% slower.
- **`src/page/` writes the page** from the scene and the table.
  `docs/architecture.md` gains its box.
- **The script is JavaScript, with types in comments,** an exception to
  [AGENTS.md](../../../AGENTS.md#languages)'s rule of TypeScript, which would
  need Node to build `render`. `tsconfig.json` includes it, so `pnpm check`
  checks its types.
- **The font file is committed** beside the full one, with the command that
  made it. It changes only when Inter does.
- **A new chart records one mark for each thing it draws.** Area and scatter
  charts have points, as lines do. Pie slices will need a shape other than a
  box.

### Checking it

- **Rust tests:** each chart's marks point at the right rows, including merged
  ones; `--tooltip` keeps a column the chart doesn't use out of the file; IDs
  above 2⁵³ keep their digits; times are right around a clock change; and cells
  holding `</script>`, `<!--` or U+2028 stay text.
- **Nushell tests:** durations and file sizes show their units. `to html` fails
  for a chart, and otherwise matches Nushell's own output with each flag.
- **Browser tests:** a few, using the `playwright-core` and installed Chrome
  that the terminal harness uses. They point, click and press keys, on a chart
  with two panels, on a bar chart, and in a shrunken window. They join
  `tools/check.nu`, which skips them with a message if Chrome isn't installed,
  except in CI.
- **By hand, before `--open` merges:** a VS Code remote window, plain SSH, and
  Ubuntu.

### Delivery

1. **`--out chart.html` and `--tooltip`,** for all five charts, with the
   module, `--help`, the README and the skill. The
   [prototype](../../research/2026-12-28-html-charts/spikes/html-page.patch) is
   a starting point, with
   [six mistakes to avoid](../../research/2026-12-28-html-charts/README.md#how-it-behaves).
2. **`--open`.**

## Alternatives

- **A chart library,** such as ECharts, Plotly or Vega-Lite: zoom and tooltips
  come built in. But the page wouldn't look like the PNG, each chart would be
  built twice, and ECharts
  [drew bars wrongly](../../research/2026-12-19-renderers/README.md#spike-4-a-browser-page)
  when they crossed the hour the clocks go back.
- **A window of our own.** An
  [earlier prototype](../../research/2026-12-19-renderers/spikes/3-window.md)
  added about 0.5 MB, eight times what a page does. It can't work over SSH or
  be sent to someone, and we'd write text selection ourselves.
- **A page served by `render`,** as the renderer research recommended. Live
  charts will need it. For one chart, a file does the same without a process
  to keep running, and can be shared.
- **SVG's own `<title>` tooltips:** no script, but they can't find the nearest
  point or reach a covered bar.
- **Only the chart's columns by default:** smaller files that share less, but
  the details would mostly repeat what the chart shows.

## Costs

- **`render` grows by about 60 KB,** and by another 51 KB with `--open`.
- **More code:** the prototype is about 600 lines, 250 of them script and CSS
  that Rust's tests can't check. Bar and column charts, `--open` and tests add
  to that.
- **Every new chart has to record its marks,** or its page has no details.
- **Another output to keep working.** Only Chrome is tested automatically.
- **The module's `to html` has to keep up** with changes to Nushell's.

## Room for later

None of this is built now:

- **Zoom,** first. Arrow keys reach covered bars, but zooming shows them.
- **Every series at one x,** as Plotly and Grafana offer. It would also show
  lines hidden under others.
- **Live charts and dashboards,** from a server that sends new SVG.
- **Following the system's dark mode,** with both themes' colors in the page.
- **Faster hovering in Firefox** on huge charts, by showing the chart as a
  picture behind the box.
