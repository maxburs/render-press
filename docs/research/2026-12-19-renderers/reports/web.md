# Report: the web

What the web can do for `render`: browser chart libraries in a page that
stays open, written once as an HTML file, or in a webview window; web
libraries run without a browser in a small JavaScript engine; and HTML and
CSS drawn without a browser, by Blitz. Done on 2026-12-19 by a research
agent, with versions checked that day on npm, crates.io and GitHub. Earlier
research already measured Vega-Lite in Node (0.21 s a chart) and vl-convert
(73 MB, V8 hard to build with Nix); this report doesn't repeat that. Each
measurement below says how it was made. The experiments ran on the Apple
silicon Mac in the repo's dev shell (rustc 1.99.1, Node 24.22.3), with
release builds stripped with `strip`. Other agents were building at the same
time, so times are approximate. The code is outside the repo, as asked;
the bakeoff can rebuild it from the descriptions here.

## Summary

- **A browser page is the cheap way to get interaction and live charts.**
  `render` can serve one itself: a page and a Server-Sent Events stream
  with only the standard library added 36 KB to a hello-world program. In
  headless Chrome, ECharts redrew a 1,363-bar timeline in 7.7 ms, Vega
  applied a two-row update in 2.4 ms, and uPlot redrew 400,000 points in
  4.5 ms. Text in a page is always sharp, unlike images in VS Code.
- **ECharts 6.1 fits best as the interactive view.** It has tooltips, wheel
  zoom, pan and brushing built in, several grids in one chart for
  dashboards, and Gantt bars through a custom series of about 10 lines.
  Vega-Lite 6.5 is a close second and maps more directly from our plans,
  but gets the date labels wrong. uPlot is the fastest and smallest
  (22 KB gzipped) for live line charts, but has no timeline. Observable Plot
  has no zoom, brushing or incremental updates; Chart.js and Plotly fit
  worse.
- **None of the big libraries takes a time zone name.** ECharts, Vega and
  Plot draw in the browser's local time or UTC only; a browser ignores
  `render`'s `TZ`. Only uPlot (`tzDate`) and Chart.js (with the Luxon
  adapter) take an IANA zone. Otherwise the page must shift timestamps.
- **Web libraries run without a browser in QuickJS, but slowly.** Through
  rquickjs 0.15, ECharts' server-side rendering and Vega's headless SVG
  renderer both worked unchanged, after two small polyfills. QuickJS adds
  1.1 MB. But a 1,363-bar timeline took 245 ms in ECharts and 140–270 ms in
  Vega, against 26 ms to a PNG today, and 20–30 ms for the same libraries
  in Node. Boa 0.22 was ten times slower again, and 10 MB bigger.
- **A webview window costs little on macOS and a lot on Linux.** wry and
  tao added 0.8 MB on macOS, using the system's WebKit. On Linux, wry needs
  WebKitGTK 4.1, whose Nix closure is 874 MB, and linking it would stop
  `render` from starting without it. A browser tab needs neither.
- **Blitz laid out and drew a 2×2 dashboard of SVG charts with CSS grid,
  without a browser,** reflowing to one column when narrow, in about 40 ms
  before PNG encoding. But it added 16.5 MB, is in beta, and its CSS
  engine needs Python to build.
- **Recommendation:** keep PNG and SVG our own drawing, and add a browser
  page, `render --open`, as the interactive and live view. The bakeoff
  should compare two pages served by `render`: one that shows our own SVG,
  and one that draws the plan with ECharts.

## The libraries

Sizes are of each package's minified browser bundle, gzipped with
`gzip -9`, measured from the npm tarballs. Versions and dates are from the
npm registry, and activity from GitHub.

| Library | Version (date) | Minified / gzipped | License |
|---|---|---|---|
| Vega + Vega-Lite + vega-embed | 6.4.3 (2026-12-16) + 6.5.0 (2026-10-08) + 7.5.0 (2026-12-09) | 846 / 284 KB | BSD-3-Clause |
| ECharts, everything | 6.1.0 (2026-05-19) | 1,122 / 368 KB | Apache-2.0 (zrender BSD-3-Clause) |
| ECharts, only what we'd use | 6.1.0 | 617 / 211 KB with tooltip, zoom, legend and both renderers; 540 / 185 KB for server-side SVG only | |
| Observable Plot (with the d3 it uses) | 0.6.19 (2026-11-05) | 387 / 131 KB | ISC |
| uPlot | 1.6.32 (2025-03-14; commits through 2026-12-19) | 51 / 22 KB | MIT |
| Chart.js + zoom plugin + date adapter + hammer.js | 4.6.3 (2026-12-06) + 3.0.2 + 3.0.0 + 2.0.10 | 316 / 102 KB | MIT |
| Plotly.js, everything / basic | 4.3.1 (2026-11-27) | 4,821 / 1,481 KB; 1,194 / 400 KB | MIT |

The "only what we'd use" ECharts bundles were built with esbuild 0.28.2 from
`echarts/core` with the line and custom series, grid, legend, tooltip,
dataZoom and title components.

| | Bars with a start and an end | Time zone | Hover, zoom, pan, brush | Live updates | Dashboards | Without a browser |
|---|---|---|---|---|---|---|
| **Vega-Lite** | `bar` with `x` and `x2`, directly | local or UTC only | tooltips; zoom and pan by binding an interval selection to the scales; brushing | `view.change(name, changeset)`; 2.4 ms measured | `hconcat`, `vconcat`, `facet`, `repeat` | headless `view.toSVG()`, in Node or QuickJS |
| **ECharts** | `custom` series, about 10 lines (an [official Gantt example](https://echarts.apache.org/examples/en/editor.html?c=custom-gantt-flight)) | local, or `useUTC` | tooltip, `dataZoom` (wheel, drag, slider), `brush`, toolbox | `setOption` with new data; 7.7 ms measured. `appendData` only for some series types | several `grid`s in one option; 6.0 added a `matrix` layout | `renderToSVGString()` with `ssr: true`, in Node or QuickJS |
| **Observable Plot** | `barX` with `x1` and `x2` | local or UTC only | hover tips and crosshair only; zoom and brushing are "planned" ([docs](https://github.com/observablehq/plot/blob/main/docs/features/interactions.md)) | none: draw a new plot each time | `fx`/`fy` facets | needs a DOM, such as jsdom |
| **uPlot** | not built in; a [timeline demo](https://github.com/leeoniya/uPlot/blob/master/demos/timeline-discrete.html) draws it with a plugin | **any IANA zone**, through `uPlot.tzDate` | cursor, drag to zoom, synced cursors across charts | `setData`; 4.5 ms for 4 × 100,000 points measured | one chart per element; HTML lays them out | canvas only |
| **Chart.js** | floating bars, `[start, end]` | any zone through the [Luxon adapter](https://github.com/chartjs/chartjs-adapter-luxon)'s `zone` | tooltips; zoom and pan through chartjs-plugin-zoom | `chart.update()` | one chart per canvas | needs a canvas library |
| **Plotly.js** | `bar` with `base`, horizontal | none: dates are naive | hover, zoom, pan, range slider built in | `Plotly.extendTraces`, `Plotly.react` | subplots | needs a browser (Kaleido or Chrome) |

- **ECharts is the most complete interactive view.** Everything we'd want
  is built in, it draws with canvas, so thousands of bars cost little, and
  it has a large community (68,000 stars, commits this week). ECharts 6
  has axis breaks, a `matrix` coordinate system for table-like layouts,
  and registered custom series, all in 6.1.0's type definitions.
- **Vega-Lite matches our plans best.** A timeline is a bar with `x` and
  `x2`, and a dashboard is a `concat`. Its changesets made the fastest
  updates. But in our test it again mixed date formats on one axis ("Sat
  03", "Oct 11", "Mon 19"), as the earlier research found, and drew 1,363
  short runs as hairlines, with no minimum bar width.
- **uPlot is the one for live line charts.** It is a twentieth of full
  ECharts' size, the fastest by far, and the only library with time zones
  built in. It is mostly one person's work, and the last npm release was in
  March 2025, though commits continue.
- **Plot, Chart.js and Plotly don't add anything** the first two lack. Plot
  can't zoom or update in place. Chart.js needs three plugins for what
  ECharts has. Plotly is 1.5 MB gzipped and has no time zones.

### Time zones

`render` draws times in the zone `TZ` names, else the system's, and labels
the axis with it (PDT/PST). A browser page knows only the operating
system's zone, not `TZ`, and Vega, ECharts and Plot can draw only in that
zone or in UTC; we checked their bundles for any other time zone option and
found none. So a page drawing with them must shift each timestamp by its
zone's offset at that instant, and draw in UTC. That's a few lines with
`Intl.DateTimeFormat`, but ticks across a daylight saving change then show
wall-clock time, not elapsed time. uPlot's `tzDate` does it properly.

## Delivery

### (a) `--out chart.html`

One file with the library inlined is as big as the library: about 0.6 MB
for a reduced ECharts, 0.85 MB for Vega-Lite, 50 KB for uPlot, plus the
data (the timeline's plan is 86 KB). Loading the library from a CDN makes
the file tiny but needs the network when opened. Inter would add 0.4 MB if
the page should use our font; otherwise the browser's own font is fine.

`render` would have to carry the library either way. It already has `flate2`
and `base64`, so it could embed the gzipped bundle: about 210 KB for ECharts,
22 KB for uPlot.

### (b) `--open`: a page served by `render`

A page in the user's browser, served by `render` on `127.0.0.1`, with
updates pushed over Server-Sent Events. Measured as release builds,
stripped, against a 392 KB hello-world program:

| Server | Adds | Crates | Notes |
|---|---|---|---|
| Standard library only | **36 KB** | 0 | A page and an SSE stream in 30 lines; one thread per connection |
| tiny_http 0.12.0 | 343 KB | 6 | Last release 2022-10-06, last commit 2024-08-14 |
| axum 0.8.9 + tokio 1.54 | 757 KB | 45 | Single-threaded runtime; SSE built in |
| tungstenite 0.30.0 (WebSocket) | 242 KB | 31 | Only needed for messages from the page; SSE plus `fetch` covers that |

All three servers streamed events to `curl`. SSE is enough: the page needs
updates pushed to it, and can send requests such as a new zoom range with
`fetch`. `render` needs no async runtime for this.

- **It works anywhere there's a browser,** including over SSH with port
  forwarding. VS Code forwards ports it sees printed in the terminal, and
  can show the page in a tab, though we didn't test that here.
- **It's a second place the chart appears,** outside the terminal's
  scrollback; inline images stay the default.

### (c) A webview window: wry or Tauri

wry 0.58.2 (2026-11-26) with tao 0.38.0 (2026-11-24), opening a window with
HTML, added **824 KB** on macOS (94 crates), because it uses the system's
WKWebView. We built it but didn't run it, to keep windows off the screen.

On Linux wry needs WebKitGTK 4.1 and GTK
([README](https://github.com/tauri-apps/wry#linux)). In the nixpkgs the repo
pins, `webkitgtk` 2.54.3 (ABI 4.1) is 180 MB, and its closure is **874 MB**
over 180 store paths (from `nix path-info -S` against cache.nixos.org).
Because it's linked dynamically, `render` itself would fail to start where
WebKitGTK isn't installed, so a webview would have to be a separate program
or an optional build. Tauri 2.13.1 (2026-12-12; 3.0 is in alpha) adds an
app framework on top of the same webviews, which `render` doesn't need.

A window has no advantage over a browser tab for us that would justify
that, except that it closes with the program.

### (d) Web libraries without a browser, in a small JavaScript engine

We ran ECharts' server-side SVG rendering and Vega's headless SVG renderer
in [rquickjs](https://crates.io/crates/rquickjs) 0.15.0 (2026-11-27, MIT),
which bundles quickjs-ng 0.18.0 (2026-11-01), and ECharts in
[boa_engine](https://crates.io/crates/boa_engine) 0.22.0 (2026-08-28),
drawing our plans at 800×400 CSS pixels.

- **Both libraries ran unchanged.** ECharts needed a stub `setTimeout`, and
  Vega-Lite needed `structuredClone`, which QuickJS lacks; a JSON copy did.
  Vega's SVG from QuickJS was byte for byte the same as from Node. QuickJS
  has no `Intl`, but its `Date` uses the `TZ` variable.
- **Text measurement can be ours.** ECharts' `setPlatformAPI({measureText})`
  took a Rust function measuring Inter with ab_glyph, so labels are laid out
  with the font resvg draws. Vega has a similar hook in `textMetrics`.
- **resvg draws the result:** 30–43 ms to parse, draw at 2x and encode,
  with resvg 0.51.0 and Inter, as `render` does.

| | Node 24 (V8) | QuickJS | Boa |
|---|---|---|---|
| Load ECharts (1.1 MB) | 40 ms | 72 ms; **12 ms** from precompiled bytecode | 2,300–2,900 ms |
| ECharts line chart, 355 rows in 2 grids | 7–10 ms | **21–24 ms** | 320–570 ms |
| ECharts timeline, 1,363 bars | 26–36 ms | **243–273 ms** (199 ms of it in `setOption`) | 1,430–2,570 ms |
| Load Vega and Vega-Lite | 28 ms | 95 ms | – |
| Vega timeline, 1,363 bars | 17–21 ms | 143–274 ms | – |
| Added to the program | – | **1.1 MB**, plus 0.5–1.1 MB of JavaScript | 10.2 MB, plus the JavaScript |

So a PNG through QuickJS and ECharts would take about 65 ms for the line
chart and 300 ms for the timeline from start, against 28 ms and 26 ms today.
QuickJS interprets, so it was 3–10 times slower than V8 here; that's too
slow to redraw a large timeline several times a second. Precompiled
bytecode (1.1 MB with debug information stripped) cuts loading from 72 ms
to 12 ms, but not drawing.

What it would buy is one chart description for both the PNG and the
browser, which is the case vl-convert made, at 2–11 times the time of our
own drawing instead of a 73 MB program. Earlier research found charming
0.7.0 needed Rust 1.98.1; the dev shell now has 1.99.1, but charming still
runs ECharts in V8 through deno_core, not QuickJS.

Boa is out: ten times slower than QuickJS and ten times bigger.

### (e) HTML and CSS drawn without a browser: Blitz

[Blitz](https://github.com/DioxusLabs/blitz) lays out HTML and CSS with
Servo's Stylo, taffy and parley, and paints through anyrender with vello
(GPU) or vello_cpu. Its README calls it beta. 0.3.0-beta.8 came out on
2026-12-17, and the last stable release, 0.2.x, in October 2025; commits
land daily. It has a screenshot example that paints a page to a PNG, and
draws inline SVG through usvg.

We built a 2×2 dashboard: CSS grid with
`repeat(auto-fit, minmax(420px, 1fr))`, each card an HTML title and an
inline SVG chart from the QuickJS experiment, with Inter registered as the
only font, painted at 2x with anyrender_vello_cpu 0.20.0 (blitz-dom,
blitz-html and blitz-paint 0.3.0-beta.8, with default features off).

- **It worked.** At 1,000 CSS pixels wide it drew two columns; at 600, one,
  with no change to the HTML. Text and SVG were sharp and in Inter.
- **Some CSS is missing:** `text-overflow: ellipsis` cut the long title
  without the "…".
- **Speed:** warm, 13 ms to parse, 16 ms for style and layout and 8–9 ms to
  paint 2000×1164 pixels, then 34–90 ms to encode the PNG with the png
  crate's defaults.
- **Size:** 16.9 MB stripped, 287 crates: about 16.5 MB more than hello
  world, three times `render` today.
- **Building:** Stylo's build script runs Python 3 (it looks for `PYTHON3`
  or `python3`), so the dev shell and `nix build` would need Python, though
  we'd write none. macOS's `/usr/bin/python3` stub didn't work inside the
  dev shell; nixpkgs' Python 3.14 did. Stylo is MPL-2.0.

Blitz answers Max's question about CSS's grid and flexbox: layout of a
dashboard, titles and warnings could be HTML and CSS, with each chart an
SVG. But it's a 16.5 MB, beta answer, and it lays out boxes, not chart
internals such as tick labels. Found along the way, not tested:
[takumi](https://github.com/kane50613/takumi) 2.23.2 (2026-12-12, MIT or
Apache-2.0) renders HTML and CSS to PNG, SVG or PDF with a port of Blink's
block, flex, grid and table layout and HarfRust, without Stylo; and the
`servo` crate itself is on crates.io (0.9.0, 2026-12-10), with a full
JavaScript engine.

## Fit with `render`

- **A plan is enough to drive a browser chart.** A timeline plan already
  has lanes, rows of spans with a start, an end and a key, and keys with a
  meaning (good, bad). Mapping it to an ECharts option or a Vega-Lite spec
  took about 30 lines of JavaScript each, written for this report. A line
  plan's panels become ECharts grids or a Vega-Lite `vconcat`, and its
  segments' gaps become `null`s. The page can fetch the plan as JSON and
  map it itself, so `src/` would gain only the server.
- **Plans have no colors, so the page must repeat our theme:** the colors
  for each meaning, light and dark. That's a second copy of
  `src/draw/theme.rs` in TypeScript.
- **A browser chart would look different from our PNG:** other ticks and
  date labels, another font unless we serve Inter, its own legend and bar
  widths. That's acceptable for a view you explore, but means two
  renderers to keep in step, and a choice of which one tests check.
- **Or the page can show our own SVG.** `render` draws a timeline's SVG in
  6–9 ms, about 124 KB (5 KB gzipped). A page could swap in a new SVG on
  each event, ask `render` for a new domain on zoom, and show hover details
  from `<title>` elements or a small table of bar positions. That keeps one
  look and one renderer, with a few dozen lines of JavaScript and 36 KB of
  server, but zoom, pan and hover become our code, and each zoom step is a
  round trip. This is what ECharts' own server-side rendering with its
  3.6 KB "lightweight client runtime" does
  ([handbook](https://echarts.apache.org/handbook/en/how-to/cross-platform/server/)).
- **Sharp text comes free in a page,** either way, which inline images in
  VS Code can't have.
- **Choosing by flag fits:** `--open` and `--out x.html` are new outputs
  beside PNG and SVG, behind the same `Chart` trait, and could be a build
  feature.

## Verdict

| Option | For | Against | Verdict |
|---|---|---|---|
| Browser page with ECharts, from the plan | hover, zoom, pan and brush built in; 7.7 ms updates; grids for dashboards; Apache-2.0, very active | 210 KB gzipped to embed; a second renderer that looks different; theme repeated in TypeScript; no time zone names | **Spike** |
| Browser page showing our own SVG | one look and one renderer; 36 KB; 6–9 ms per frame; sharp text | zoom, pan and hover are our code; zooming is a round trip | **Spike**, against ECharts |
| Browser page with Vega-Lite | closest to the plan; 2.4 ms updates; concat and facet | mixed date labels; hairline bars; 284 KB gzipped | Fallback for ECharts |
| Browser page with uPlot | 22 KB; fastest; time zones | no timeline or flame chart without our own plugin | Later, for live line charts |
| Observable Plot, Chart.js, Plotly.js | – | no zoom or in-place updates (Plot); plugins needed (Chart.js); 1.5 MB, no time zones (Plotly) | No |
| `--out chart.html` | a file to share; same code as `--open` | as big as the library | Comes with the page |
| Webview (wry, Tauri) | a window; 0.8 MB on macOS | WebKitGTK on Linux: 874 MB closure, and `render` won't start without it | No |
| ECharts or Vega in QuickJS for PNG | one chart description for PNG and page; 1.1 MB engine; our text measurement | 2–11 times slower than today; ties PNGs to the library's layout | No, unless one description matters more than speed |
| Boa | pure Rust | 10 times slower than QuickJS, 10 MB | No |
| Blitz | real CSS grid and flexbox, SVG and text, to PNG; 40 ms | 16.5 MB; beta; Python to build; MPL-2.0 Stylo | No for now; watch, with takumi, as a layout engine |

## For the bakeoff

One spike, `render --open`, with two pages served the same way, so the
comparison is only about drawing:

1. **ECharts from the plan.** `render` serves the plan JSON and a page that
   maps it to an ECharts option in TypeScript, with a reduced ECharts
   bundle embedded gzipped.
2. **Our own SVG.** The same server sends `Chart::draw`'s SVG on each
   update, and asks for a redraw on resize or zoom.

Each must test:

- **The three bakeoff charts:** the timeline from
  `tests/fixtures/synthetic/ci-runs.json`; the 2×2 dashboard, as CSS grid,
  at two window widths; and a chart updating 5–10 times a second over SSE,
  measuring the time per frame in the page and in `render`, and bytes per
  frame.
- **Interaction:** hover details, wheel zoom and drag to pan on the
  timeline, and for ECharts, brushing a time range.
- **Time zones:** with `TZ=America/Los_Angeles` and the system in another
  zone, axis labels must match today's PNG, across a daylight saving
  change.
- **Size and build:** what the server, the page and the embedded library
  add to the stripped program, and that `nix build` still works on macOS
  and Linux.
- **Looks:** headless Chrome screenshots at 2x of each page next to
  today's PNG, and a note of every difference in ticks, labels and colors.
- **`--out chart.html`** from the same page, and its size.

Webviews, JavaScript engines and Blitz shouldn't go to the spikes from this
family.

## How the claims were checked

- **Measured here:** every size, time and screenshot above, with the
  versions given, and Rust's default release profile. The programs were
  20–70 lines each. Sizes added are against a stripped hello-world program
  built the same way. Browser times are
  from headless Google Chrome driven by the repo's playwright-core 1.66, at
  a device scale factor of 2, averaged over 30 updates; uPlot's time ends
  at its `draw` hook, since it draws after `setData` returns. The browser
  timeline used ECharts' canvas renderer and Vega's canvas renderer through
  vega-embed.
- **Read in the source or package:** QuickJS's version in rquickjs-sys;
  Stylo's need for Python in its `build.rs`; ECharts' `useUTC`,
  `setPlatformAPI`, `appendData` and 6.0 features in its type definitions;
  the absence of time zone options in the Vega, Vega-Lite, ECharts and
  Plot bundles; uPlot's `tzDate`.
- **Taken from documentation, not tested:** Vega-Lite's scale binding for
  zoom; ECharts' `dataZoom`, `brush` and its server-side rendering client;
  Chart.js's Luxon `zone` option; Plotly's features; VS Code forwarding
  ports printed in the terminal; takumi's and servo's descriptions.
- **Not checked:** wry on Linux (built and sized on macOS only), Blitz's
  build on Linux, and how any page looks in VS Code's own browser tab.
