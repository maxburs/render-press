# Research: charts as web pages, with details on hover

Research for the [HTML charts RFC](../../rfc/2026-12-28-html-charts/README.md).
The [renderer research](../2026-12-19-renderers/README.md#spike-4-a-browser-page)
recommended a page served by `render`, showing our own SVG, for interaction,
but never built hovering on it. This does, to find out how a page should
behave, how large a table it can take, and what it costs. It writes a plain
file, which turned out to be enough for one chart.

The prototype is [spikes/html-page.patch](spikes/html-page.patch), built on
2026-12-28 on commit 52f75e3. `render linechart`, `timeline` and `flamechart`
write a page with `--out chart.html`.

After the first pages were tried, the prototype gained a new
[look for the bar under the pointer](#the-bar-under-the-pointer), a script in
TypeScript, and [`| save chart.html`](#nushell). The numbers under
[Speed and size](#speed-and-size) are from before that.

## Summary

- **It works in Chrome, Firefox and WebKit,** Safari's engine, **and it's
  small.** A page holds the chart's SVG, each mark's position and heading, the
  table's rows, and about 250 lines of script and CSS, with no libraries. It
  took about 600 lines in all, and added 33 KB to `render`. Building in the
  font, which the prototype reads from a file, would make that about 60 KB.
- **Hovering keeps up with the screen,** at 60 frames a second, up to 10,000
  rows in all three, and to 100,000 rows in Chrome and WebKit. Firefox drops to
  30 at 30,000 rows, and about 10 at 100,000, where a page is 23–25 MB. With
  the [look chosen since](#the-bar-under-the-pointer), Chrome's slowest 5% of
  frames took 33 ms at 100,000 rows, twice as long as a frame should.
- **In a crowded timeline, the pointer can't reach every bar,** since bars
  narrower than a pixel cover each other. On a 1,200-pixel chart it never
  reached 29% of the states in a real Home Assistant table, or 12% of two months
  of synthetic CI runs. At 800 pixels, the width of saved charts today, it was
  32% and 22%. Arrow keys reach them all. Zoom would probably help more, but
  wasn't tried.
- **The page should carry its font.** A Latin subset of Inter adds 36 KB to a
  page. Without it, text is drawn in the system's font, whose widths aren't
  the ones we laid the chart out for.
- **A page can be a plain file.** It works from disk, offline, with no server
  to keep running.
- **Resizing a chart on the page could use our own layout code,** compiled to
  WebAssembly. One build drew the same SVG as `render`, and would add 2.9 MB to
  a page, before trying gzip. A smaller one, gzipped, would add about 1 MB, but
  drew two of four charts differently. We don't know why yet.

![A line chart's page, with the details of the point nearest the pointer](images/line-chart.png)

![A timeline's page: seven bars share the pixel under the pointer](images/timeline.png)

## How it behaves

Pointing at the chart shows a box with the mark's series or state, its value or
duration, and then the table's row. Times with an offset are in the zone the
axis uses.

![A flame chart's page, with the details of one step](images/flame-chart.png)

- **Lines:** the nearest point within 60 pixels.
- **Bars:** the bar under the pointer, or the one on top if several are. If
  none is, the nearest within 4 pixels to the side, since many bars are a pixel
  wide.
- **A click** keeps the box open, so its text can be selected. Escape or
  another click closes it.
- **← and →** move to the next bar in the same row of bars, or the next point
  on the line. If bars share a pixel, the box says how many.
- **`--tooltip branch,result`** shows only those columns, and an unknown name
  fails.
- **A table with 40 columns and a 4,800-character message** fills the window's
  height. A click then lets the box scroll.

Most of this was tried in all three browsers, with no errors in the page; the
wide table was tried only in Chrome. A tap works as a click in Chrome set up as
a phone. A real phone and a screen reader are untested.

Values such as `</script><script>…` and `<img onerror=…>`, in a cell, a state
and the title, were shown as text. The page made no requests; its
Content-Security-Policy forbids them.

Six things are wrong in the prototype, and need care when it's built:

- **A merged bar can show the wrong row.** When a table of state changes says
  `failed` and then `ready` at the same time, the bar is `ready`, but the box
  shows the `failed` row, the first of those merged.
- **Large IDs change.** JavaScript reads the JSON number 9007199254740993 as
  9007199254740992, so cells need to be sent as text. (JSON numbers of 2⁶⁴ or
  more are already rounded when `render` reads the table.)
- **Nushell's durations and file sizes lose their units.** `6min` shows as
  360000000000, since the module passes nanoseconds and bytes, with the type
  beside them.
- **Times can mislead around a clock change.** In the hour that repeats, 08:30
  and 09:30 UTC both show as 01:30, with no offset. When a start has no offset
  but its end has one, a start of 02:15 in the hour that's skipped shows as
  02:15, though the chart draws it at 03:15.
- **Arrow keys can jump between panels.** They follow a line by its color,
  which a series keeps in every panel.
- **`--tooltip` doesn't keep everything else out of the file.** Headings hold
  series and state names even where the chart doesn't show them, as with
  `--legend none`, and the chart's warnings can name rows it left out.

## The bar under the pointer

The first pages drew a black border around the bar, which looked harsh on
green and red. What others do, from their source:

| | Hovering | Selected or pressed |
|---|---|---|
| [ECharts](https://github.com/apache/echarts), [Highcharts](https://github.com/highcharts/highcharts) | Lighter fill | Not checked |
| [Chart.js](https://github.com/chartjs/Chart.js) | Darker, more saturated fill | Not checked |
| [Perfetto](https://github.com/google/perfetto) | Darker, more saturated fill | An outline |
| [Firefox Profiler](https://github.com/firefox-devtools/profiler) | Another fill | The same fill |
| [Chrome DevTools](https://github.com/ChromeDevTools/devtools-frontend)'s flame chart | A tint | A 2-pixel outline |
| Buttons in [Bootstrap](https://github.com/twbs/bootstrap) | A fill 15% darker, or lighter if the text is dark | A fill 20% darker, or lighter |
| Buttons in [Material 3](https://m3.material.io/foundations/interaction/states/state-layers) | An 8% layer of the text's color over the fill | A stronger layer |

All of them change the fill on hover. Perfetto and Chrome DevTools outline the
selected bar. The prototype now does both:

![Before, hovering and clicked, on wide, narrow and one-pixel bars, in light and dark](images/hover.png)

- **Hovering darkens the fill.** Blending with `color-burn` darkens the color
  but leaves white as it is, so a white label stays white. A plain dark layer
  turned it gray. Labels on light colors are nearly black, and stay so. A pure
  color such as `#ff0000` wouldn't change, but `render` has none.
- **A bar that's been clicked, or reached with the arrow keys, also gets a
  2-pixel ring,** halfway between its own color and the text's.
- **A bar narrower than 6 pixels gets a 1-pixel ring when hovering too,** since
  a darker one-pixel bar is hard to see.

It looked the same in Chrome, Firefox and WebKit, and worked with the eight
colors tried, in light and dark. On the 100,000-row page, blending made
Chrome's slowest 5% of frames take 33 ms instead of 17. The median stayed at 17,
and WebKit was no slower. Firefox wasn't compared.

## Speed and size

1,200-pixel charts with the font, in headless Chrome 158, Firefox 162 and
WebKit 27.2 on an M-series Mac, in a 1280×720 window at 2x. Load is from
opening the file to the second frame, and frames are the time between frames
over 200 pointer moves. Both are the median of three runs. At 60 frames a
second, a frame is 17 ms. Except in Firefox from 30,000 rows, the slowest 5% of
frames took at most 20 ms.

| | Marks | Page | Load: Chrome, Firefox, WebKit | Frame: Chrome, Firefox, WebKit |
|---|---|---|---|---|
| Line chart, 355 rows | 710 | 111 KB | 51, 136, 83 ms | 17, 17, 17 ms |
| CI runs, 1,363 rows | 1,363 | 352 KB | 50, 141, 92 | 17, 17, 17 |
| Flame chart, 36 rows, 3 with no start | 33 | 59 KB | 33, 136, 85 | 17, 17, 17 |
| Timeline, 10,000 rows | 10,000 | 2.3 MB | 82, 198, 175 | 17, 17, 17 |
| Line chart, 10,000 rows | 20,000 | 2.5 MB | 113, 222, 257 | 17, 17, 17 |
| Timeline, 30,000 rows | 30,000 | 6.9 MB | 193, 361, 394 | 17, 33, 17 |
| Timeline, 100,000 rows | 100,000 | 23.0 MB | 529, 898, 1,230 | 17, 86, 17 |
| Line chart, 100,000 rows | 200,000 | 24.7 MB | 1,078, 1,415, 1,979 | 17, 117, 17 |

- **No index is needed.** The script checks every mark on each move. At
  100,000 marks that took under 1 ms in Chrome.
- **`will-change: transform` on the SVG matters.** Without it, WebKit's slowest
  5% of frames took 43–59 ms at 100,000 rows. Firefox was no better with it:
  it seems to redraw the whole SVG each time the box moves.
- **Of the 100,000-row timeline's 23.0 MB,** 10.1 MB is the rows, 7.4 MB the
  SVG and 5.4 MB the marks' positions and headings. With `--tooltip run_id` the
  page is 13.7 MB. Gzipped, as a web server would send it, it's 2.8 MB.
- **Writing a page is quicker than a PNG.** From start to finish, the CI runs
  took 13.7 ms as a page and 26.2 ms as a PNG on main, and the 100,000-row
  timeline 626 ms and 709 ms (means of 200 and 30 runs).
- **PNGs got slower,** by 3% and 5% on those two, since the prototype records
  the marks even when it isn't writing a page. The PNG of the CI runs was
  byte-identical to main's.
- **`render` grew by 33 KB,** from 5.35 to 5.38 MB stripped. The prototype
  reads the font from a file; built in, it would add another 27 KB.

## Bars the pointer can't reach

Each row of bars was scanned across the chart in half-pixel steps, which is as
finely as a pointer moves on a Retina screen. The table counts the bars that
came up at least once.

| | Bars | 800 pixels | 1,200 pixels |
|---|---|---|---|
| CI runs over two months | 1,363 | 1,067 (78%) | 1,197 (88%) |
| Home Assistant states | 253 | 171 (68%) | 180 (71%) |
| Synthetic runs | 10,000 | 9,539 (95%) | 9,940 (99%) |
| Synthetic runs | 100,000 | 18,849 (19%) | 27,039 (27%) |

The line chart has two panels, so each of its 355 rows has two points. The
pointer couldn't reach 88 of the 710 points, but it reached every row through
at least one.

Arrow keys reached every bar in the CI runs, the Home Assistant states and the
10,000 synthetic runs, at both widths where both were measured. Pointing at
where a bar starts and pressing a key at most 3 times was enough.

## The font

| | Page grows by | Text |
|---|---|---|
| None | 0 | The system's sans-serif; on macOS, mostly 7% narrower than Inter, but from 12% narrower to 2% wider |
| Inter, Latin letters and common symbols, WOFF2 | 36 KB | As laid out |
| Inter, every letter it has, WOFF2 | 172 KB | As laid out |
| Inter, as embedded in `render`, TTF | 549 KB | As laid out |

Sizes are after base64, which adds a third. The Latin file is 27 KB, made with
fonttools' `pyftsubset`. Letters it lacks, such as Cyrillic, fall back to the
system's font, as Chinese does with any of them. The system's text looked fine
on macOS. A wider font, as some Linux systems use, could make labels overlap.

## Window sizes

- **1,200 pixels, shrinking to fit,** makes text two-thirds its size in an
  800-pixel window.
- **In Chrome set up as a 390-pixel phone,** the labels were too small to
  read. With a minimum width of 800 pixels, it zooms out to show the whole
  chart, and pinching should zoom in.

### Resizing the chart

Shrinking the picture shrinks its text. To keep the text's size, or to let
someone make the chart wider or taller, its ticks, names and labels have to be
chosen again for the new size. Only WebAssembly was tried:

| Way | What can adapt | Cost |
|---|---|---|
| CSS alone | Text can keep its size, and long labels can be cut short | It can't choose ticks or make room for names, so they'd collide or leave gaps. A second way to lay out each chart |
| Drawing several widths ahead of time | The width, in steps | Another SVG and set of positions in the page for each. No heights or text sizes |
| Layout rewritten in TypeScript | Everything | Ticks, labels and every chart written twice, to be kept the same. In Rust that's about 5,000 lines, tests included |
| Our Rust layout, as WebAssembly | Everything | In each page, 1–3 MB for the module, and the plan. In `render`, the module too |
| `render` serving the page | Everything | Only works while `render` runs, so not in a page you send someone |

A small WebAssembly module that takes a plan and a size and returns the SVG
([wasm/](spikes/html-page.patch) in the patch) needed no change to `render`'s
code:

- **It draws the same SVG as `render`,** at four widths from 600 to 1,777
  pixels, for the CI runs, the line chart, the flame chart and a 100,000-row
  timeline. That build is 2.2 MB, of which the font is 0.4 MB.
- **With only the font's Latin letters it's 1.7 MB,** or 0.7 MB gzipped, which
  is 1.0 MB as text in the page, for the browser to unzip. But that build drew
  the flame chart and the 100,000-row timeline differently. We don't know why
  yet.
- **Laying out and writing the SVG took 5 ms** for the CI runs, and under 1 ms
  for the line and flame charts, in Node 24. The 100,000-row timeline took
  250 ms. The browser then has to show it, which wasn't timed.
- **A real page would need more,** which wasn't tried: the plan, to redraw from
  (5.6 MB for the 100,000-row timeline), and each mark's new position, for
  hovering.
- **The page's Content-Security-Policy** would have to allow WebAssembly, with
  `'wasm-unsafe-eval'`.
- **It might be made smaller** by letting the browser measure text, which would
  leave out the font and the library that shapes it. That wasn't tried.
- **Building it needs LLVM's linker, `lld`,** which isn't in the dev shell.

The module takes a height too, but only widths were tried. A text size could be
had by drawing smaller and scaling up. Zooming in time also needs the chart laid
out again, for a new range.

## Opening the page

`--open` would write the page and open the browser. It isn't in the prototype;
only the crates were tried:

| | `render` grows by | New crates on macOS | Opens |
|---|---|---|---|
| [open](https://github.com/Byron/open-rs) 5.4.5 | 51 KB | 3 | The system's app for `.html` files. Nushell's `start` uses it |
| [webbrowser](https://github.com/amodm/webbrowser-rs) 1.2.9 | 232 KB | about 35 | Always a browser, and follows `$BROWSER` on Linux |
| [opener](https://github.com/Seeker14491/opener) 0.9.0 | not measured | not counted | As `open`. Cargo uses it |

Sizes are stripped. Most of webbrowser's is Unicode tables for reading URLs.

- **Go's `cover -html`** also writes a temporary file, opens it and leaves it
  there ([html.go](https://github.com/golang/go/blob/master/src/cmd/cover/html.go)).
- **Ubuntu's Firefox can't read `/tmp`,** since it's a sandboxed snap package,
  which [broke Go's command](https://github.com/golang/go/issues/68343) there.
- **Over SSH** there's no browser to open. VS Code's terminal sets `$BROWSER` to
  a helper that opens links on your computer, but whether it can show a file
  on the remote machine wasn't tested. Since version 1.147, VS Code's own
  browser [can preview a remote HTML file](https://code.visualstudio.com/updates/v1_147),
  with a preview setting on, from the Explorer's menu.

## Nushell

- `render linechart --out chart.html` works with no change to the module.
- **`render linechart | save chart.html` needs two changes.** Without them,
  Nushell's own `to html` writes the chart's record, with its plan, as an HTML
  table.
  - *The module defines its own `to html`,* which `save` then uses. It passes
    anything that isn't a chart to Nushell's own command. The output was
    identical, both without flags and with `--partial`, `--raw`, `--dark`,
    `--theme`, `--html-color` and `--list`.
  - *The chart's record keeps the table,* as the JSON that the module already
    makes for `render`, and the flags. `to html` runs `render` again with them.
    The page is the same, byte for byte, as `--out`'s.
- **The copy of the table takes memory.** For 100,000 CI runs it's 19 MB of
  text. Saving that chart as an SVG took no longer: 178 ms with it, 180 ms
  without.
  Making the chart and then saving the page took 1.36 s, and `--out` 1.02 s
  (medians of 7 runs).
- **A chart written with `to json` or `to nuon` then has every row in it.** For
  those runs, `to json` gives 28 MB, of which the plan is 5.6 MB.

## Building the script

The script is TypeScript, which browsers can't run. The prototype's `build.rs`
turns it into JavaScript with [esbuild](https://esbuild.github.io), a single
program that Nix has, so building `render` doesn't need Node. It also shrinks
the script, from 6.6 to 3.0 KB, and would join several files into one. It
doesn't check types; `pnpm check` does. Both `cargo build` in the dev shell and
`nix build` worked. Without esbuild, the build stops and says to use the dev
shell.

## What others do

- **Which mark:** the nearest.
  [Observable Plot](https://observablehq.com/plot/interactions/pointer) looks
  within 40 pixels, and [Plotly](https://plotly.com/python/hover-text-and-formatting/)
  defaults to the closest point. Showing every series at one x is an option in
  Plotly and [Grafana](https://grafana.com/docs/grafana/latest/panels-visualizations/visualizations/time-series/).
- **Which columns:** mostly those the chart uses, with an option for more.
  Plotly Express takes a list, `hover_data`. Vega-Lite's
  [`tooltip`](https://vega.github.io/vega-lite/docs/tooltip.html) can be a
  field, everything in the chart's encoding, or the whole row.
- **Keeping it open:** Observable Plot also keeps it open on a click, so its
  text can be selected.
- **SVG's own `<title>`** gives a tooltip with no script. It can't find the
  nearest point or be moved through with keys, and its text can't be selected.
  It wasn't tried.

## Not built

- Bar and column charts, which merged as this began. Each bar is one row, like
  a timeline's.
- `--open`, a warning for `--tooltip` without a page, the file's size in the
  line `render` prints, and thousands separators in headings.
- Recording marks only when writing a page, which should bring PNGs back to
  main's speed.
- Zoom, resizing, live updates, and hiding a series from the legend.
