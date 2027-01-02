# RFC: Charts as web pages, with details on hover

**Status:** accepted, 2026-12-28. See [Outcome](#outcome).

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
   instead of 800, so it can have more ticks and categories.
5. **The page follows the reader's light or dark mode,** unless you pass
   `--theme light` or `--theme dark`. Other saved files are still light unless
   you pass `--theme dark`.
6. **`--open` opens the page in the browser,** in a second pull request.
7. **In Nushell, `render timeline | save runs.html` writes the page too.** For
   that, the module replaces Nushell's `to html`, and a chart keeps a copy of
   its table. So a chart written with `to json` or `to nuon` holds every row
   and column, not only what it draws.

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
- **It follows the reader's light or dark mode,** as set in their browser or
  system, and switches if that changes while the page is open. The page around
  the chart, the details and the rings around bars change too. Apart from the
  light theme's white background, both themes draw the same shapes, so the page
  holds the chart once, with a light and a dark value for each color. Tried in
  Chrome with a chart of each kind, each mode looked exactly like the chart
  drawn with that `--theme`. In a test page with only the chart of 100,000 rows,
  without the rows or the script, the file grew by 3% and opened in 0.51 seconds
  instead of 0.47. `--theme light` or `--theme dark` keeps the page in one mode,
  for example to match a report it goes in.
- **The chart shrinks with the window** down to 800 pixels. In a smaller window
  the page scrolls sideways, and a phone zooms out.

A page of 1,363 CI runs is 352 KB, and one of 100,000 rows is 23–25 MB. The big
one opens in 0.5–2 seconds, and is smooth in WebKit and mostly in Chrome, where
1 frame in 20 takes twice as long as it should. Firefox drops to 30 frames a
second at 30,000 rows and about 10 at 100,000. There's no limit on rows, but
`render` says how big the file is:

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

### The bar under the pointer

![Before, hovering and clicked, on wide, narrow and one-pixel bars, in light and dark](../../research/2026-12-28-html-charts/images/hover.png)

- **Hovering darkens the bar,** as it does a button. Its label stays as easy to
  read, and it needs no border.
- **A bar kept open by a click or reached with the arrow keys also gets a
  2-pixel ring,** in a shade of its own color, so you can find it again after
  moving the pointer. Until it's closed, pointing at other bars does nothing.
- **Bars narrower than 6 pixels get a 1-pixel ring when hovering too,** since a
  darker one-pixel bar is hard to see.
- **A line's points** get a ring in the text's color.

The [tools and buttons we looked at](../../research/2026-12-28-html-charts/README.md#the-bar-under-the-pointer)
all change the fill on hover, and Perfetto and Chrome DevTools outline the
selected bar.

### Choosing columns

- **The default is the whole row,** in the table's order. The question is
  usually about something the chart doesn't show, such as the run's ID or
  branch. Most tools
  [show only the columns the chart uses](../../research/2026-12-28-html-charts/README.md#what-others-do)
  unless asked. In a notebook, asking is easy; `render` is for charts from one
  short command.
- **`--tooltip run_id,branch`** picks the row's columns and their order. The
  name is Vega-Lite's. A column that isn't in the table is an error. Without a
  page it does nothing, so the program warns. The module warns only when `--out`
  names another format, since otherwise the chart may be saved as a page later.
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
  another format, `--explain` or `--describe`, it's an error.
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
- **`render timeline | save runs.html` writes the same page as `--out`.** Today
  it silently saves Nushell's own HTML table of the chart's record. The page
  needs the table's rows, so the module adds them to the record, with the flags.
  Its `to html` then runs `render` again.
- **The module's `to html` passes anything that isn't a chart to Nushell's,**
  with its flags. Tested against Nushell's own, its output was identical.
- **A chart keeps a copy of its table as text,** 19 MB for 100,000 CI runs.
  Saving it as an SVG took no longer.
- **Writing a chart with `to json` or `to nuon` writes every row and column,**
  even with `--tooltip`. Today it writes only the plan, which has the values the
  chart draws. The module's help says so.
- **`render draw` doesn't write pages.** A plan on its own has no rows, so the
  details would be only headings. A chart saved by an older module has none
  either, so `to html` fails for it and says to make the chart again.

### How it's built

- **Drawing records marks.** As a chart draws a point or a bar into the scene,
  it also records its box, color, heading, line or row of bars, and table rows.
  The PNG and SVG writers ignore them. They're recorded only when writing a
  page: always recording them made a 100,000-row PNG 5% slower.
- **`src/page/` writes the page** from the scene and the table.
  `docs/architecture.md` gains its box.
- **The script is TypeScript, built with [esbuild](https://esbuild.github.io)**
  by `build.rs`. esbuild is a single program, so building `render` doesn't need
  Node. The dev shell and `nix build` get it from Nix, and a build without it
  stops with a message that says so. It makes the script smaller but doesn't
  check types; `pnpm check` does. Publishing to crates.io later would mean
  including the built script in the package.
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
- **Random tables:** a chart's light and dark versions differ only in their
  colors and background.
- **Nushell tests:** durations and file sizes show their units. `| save` writes
  the same page as `--out`. For anything else, `to html` matches Nushell's own
  output with each flag.
- **Browser tests:** a few, using the `playwright-core` and installed Chrome
  that the terminal harness uses. They point, click and press keys, on a chart
  with two panels, on a bar chart, and in a shrunken window. They also open a
  page in light and dark mode, with and without `--theme`, and change the mode
  while it's open. They join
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
- **Building `render` needs esbuild.** Every way we document to install it uses
  Nix, which brings it.

## Room for later

None of this is built now:

- **Resizing and zoom,** first. Shrinking the page's picture shrinks its text,
  and a chart can't be made taller. Text should keep a readable size, and the
  page should have a full-size button and a handle for the chart's height.
  Zooming would show the bars that others cover. Each needs the chart laid out
  again on the page. Of the
  [ways we compared](../../research/2026-12-28-html-charts/README.md#resizing-the-chart),
  compiling our own layout code to WebAssembly looks best. One build drew the
  same SVG as `render`, but would add 2.9 MB to a page. A smaller one, about
  1 MB, didn't quite match. So it needs its own RFC.
- **Every series at one x,** as Plotly and Grafana offer. It would also show
  lines hidden under others.
- **Live charts and dashboards,** from a server that sends new SVG.
- **SVG files that follow light and dark mode,** as the page does. Programs
  other than browsers may show the wrong colors.
- **Faster hovering in Firefox** on huge charts, by showing the chart as a
  picture behind the box.

## Outcome

Accepted on 2026-12-28, after trying the prototype's pages, with three changes
that are now part of the text above:

- **Hovering darkens the bar,** and a clicked one gets a ring in a shade of its
  own color. The first pages drew a black border, which looked harsh on green
  and red.
- **`| save runs.html` writes the page.** The first draft said it couldn't.
- **The script is TypeScript,** built by `cargo build`. The first draft used
  JavaScript, to avoid a tool that building `render` would need.

For now the chart is laid out once, 1,200 pixels wide, and only shrinks.
Resizing and zoom need [an RFC of their own](#room-for-later).

On 2026-12-30 it was decided that the page also
[carries a description](../2026-12-30-explain-and-describe/README.md#in-saved-files)
of the chart, for screen readers and in a collapsed "Description" under it. The
description can give values that the chart cuts off, as with `--y-max`.

On 2027-01-01 it was decided that the page follows the reader's light or dark
mode unless you pass `--theme`. Until then, the plan was for a light page unless
you passed `--theme dark`.
