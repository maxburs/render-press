# Chart libraries again, at current versions

On 2026-12-19 a research agent rechecked the Rust chart libraries from the
[earlier survey](../../2026-12-13-charts-in-nushell/reports/chart-libraries.md)
and looked for newer ones. `render` already draws its own axes, ticks,
legends and layout, and uses plotters only to write SVG. So it asked two
questions. Would any library now do enough of that, as well as we do, to be
worth handing it over? And does plotters still earn its place as an SVG
writer? Versions, dates, downloads and licenses come from the crates.io API,
and maintainers and activity from GitHub's API, both read on 2026-12-19.
Small programs measured the size and speed of charts-rs, kuva, charton,
charming and plotters, drew a 50,000-point line chart with the first four,
and drew our timeline plan with charts-rs, kuva and charton. They ran outside
the repo and weren't kept. Their versions are listed under
[Experiments](#experiments). egui_plot and gnuplot get only a short note:
another report covers GUIs, and gnuplot is an outside program.

## Summary

- **No library is worth handing our drawing to.** Only charts-rs can draw our
  timeline: lanes of bars on a time axis. But it takes a fixed UTC offset, not
  a time zone, and the ci-runs fixture crosses the change from PDT to PST on
  2026-11-01. It also writes every point into the SVG, so 50,000 points took
  about 20 times as long to turn into a PNG as `render`'s own SVG. kuva gives
  each bar its own row, and charton drew no bars at all. Every library here
  writes time labels in UTC or at a fixed offset.
- **charts-rs is fast now, but churning.** It made 50,000 points into an SVG
  in about 6 ms. The earlier survey's 1.2 s was resvg drawing all the points.
  It released six times in four weeks (2.4.1 on 2026-11-24 to 2.8.0 on
  2026-12-20 UTC), raised its MSRV to 1.92, and is growing into Mermaid, D2
  and PlantUML diagrams. One person made 585 of its 589 commits.
- **charming now builds here, and is still out.** Its static images run
  ECharts in V8, through `deno_core` 0.412 and `v8` 150.4. A program that
  uses it is 47.2 MB stripped (63.5 MB not stripped), against about 0.5 MB
  without it. Starting the engine took 0.65–1.9 s on a loaded machine. Its
  charts look good, and its HTML output needs no V8; that belongs with the web
  options.
- **plotly.rs still needs a browser** for images: `plotly_static` 0.1.0 drives
  Chrome or Firefox through WebDriver. It has made no release since 0.14.1 on
  2026-02-15.
- **plotters is unchanged:** still 0.3.7, from 2024-09-08, with nothing merged
  since 2026-03-17 and 193 open issues and pull requests. As our SVG writer it
  adds 35 KB stripped and no time we could measure. But it no longer earns its
  place: it takes only whole-number coordinates, writes font sizes 1.24 times
  smaller than asked, and can't write dashes, clip paths, classes, ids or
  `<title>`. Replace it when the canvas next changes, and don't build on it.
- **What libraries add is size, not speed.** Measured against a 0.46 MB
  stripped program that writes the same SVG with `write!`, charts-rs added
  1.04 MB, kuva 1.90 MB, charton 0.90 MB, plotters 35 KB and charming 46.7 MB.
- **Newer libraries from 2025–2026 are young, with one maintainer each.**
  The one to watch is hephaestus 0.6.1 from Posit, written by ggplot2's
  author. It has layout compositions, scales shared across panels, hover
  picking in a window, and SVG and PDF output. But its PNGs need a GPU
  (vello on wgpu), and it's pre-1.0.
- **For the bakeoff:** no chart library as `render`'s renderer. At most,
  charts-rs as a reference point in the dashboard spike, to see what a
  library's grid layout gives against our hand arithmetic.

## What changed since 2026-12-13

| Library | Then | Now | What changed |
|---|---|---|---|
| charts-rs | 2.6.1 (2026-12-09) | 2.8.0 (2026-12-20 UTC) | 2.7.0: icicle and flame graph layouts (from totals, not spans in time), hover tooltips, CSS animation. 2.8.0: PDF through krilla, `primitives()` on axes, grids and legends, MSRV 1.88 → 1.92 |
| charton | 0.9.3 (2026-12-12) | 0.10.0 (2026-12-19) | Speed work on large drawings; no new marks |
| kuva | 0.6.0 (2026-10-15) | 0.6.0 | No commit to main since 2026-10-19 |
| plotters | 0.3.7 (2024-09-08) | 0.3.7 | Pull requests still arrive (#754 on 2026-12-17); none merged since 2026-03-17 |
| charming | 0.7.0 (2026-12-10) | 0.7.0 | Unchanged, but the dev shell's Rust 1.99.1 now builds it, so it was measured |
| plotly.rs | 0.14.1 (2026-02-15) | 0.14.1 | Much unreleased on main (plotly.js 3.7.0, `Icicle`, `Waterfall`) |
| poloto | 19.2.0 (2026-11-25) | 19.2.0 | Unchanged |
| egui_plot | 0.39.0 (2026-12-01) | 0.39.0 | Unchanged |

## Experiments

Programs built in release mode with the dev shell's Rust 1.99.1 on the Apple
silicon Mac, using serde_json 1.0.157, plotters 0.3.7 (`svg_backend`,
`all_series`, `all_elements`, as `render` uses it), charts-rs 2.8.0, kuva
0.6.0 and charton 0.10.0 with no features, time 0.3.55, charming 0.7.0 with
`ssr`, and resvg 0.51.0 to make PNGs.

- **The data:** a line chart of 3 series and 50,001 points at one-minute
  steps, and the timeline plan that `render timeline --plan` makes from
  `tests/fixtures/synthetic/ci-runs.json`: 1,363 runs in 4 lanes, coloured by
  result.
- **A baseline:** one program draws grid lines, labels, the three lines,
  legend dots and the 1,363 bars with `write!`. A second draws exactly the
  same shapes through plotters' `SVGBackend`, the way `src/kit/svg` does.
- **Each library** drew the line chart and the timeline as SVG. resvg then
  drew each SVG at 2×, as `render` does.
- **A shared machine:** other agents were building at the same time, with load
  averages of 100–300 on this Mac. So times are inflated and noisy, often
  several times today's 28 ms baseline. Compare the rows with each other; the
  ratios held from run to run.

### Size added

Release builds, then stripped, against the `write!` program.

| Program | Release | Stripped | Added, stripped | Crates (normal) |
|---|---|---|---|---|
| `write!` (baseline) | 0.59 MB | 0.46 MB | – | 6 |
| plotters 0.3.7, SVG only | 0.63 MB | 0.49 MB | **+35 KB** | 10 |
| charts-rs 2.8.0, SVG only | 1.79 MB | 1.50 MB | **+1.04 MB** | 16 |
| kuva 0.6.0, SVG only | 2.81 MB | 2.36 MB | **+1.90 MB** | 11 |
| charton 0.10.0, SVG only | 1.76 MB | 1.35 MB | **+0.90 MB** | 26 |
| charming 0.7.0, `ssr` | 63.5 MB | 47.2 MB | **+46.7 MB** | 166 |

charts-rs embeds Roboto (168 KB), which `render` would carry alongside Inter.
Its PNG feature would add resvg 0.50 next to our 0.51. V8's static library,
downloaded at build time, is 147 MB unpacked (38.6 MB compressed for
aarch64-apple-darwin, per the
[rusty_v8 releases](https://github.com/denoland/rusty_v8/releases)).

### Speed

Medians of 11 runs, timed inside each program. resvg's time is a warm third
render, in two rounds back to back.

| | 50k-point line to SVG | SVG size | That SVG to PNG | Timeline (1,363 bars) |
|---|---|---|---|---|
| `render` 29090be (thins points per pixel column) | 36–79 ms whole run | 81 KB | 0.20–0.22 s | draws it (today's baseline) |
| `write!` / plotters, the same shapes | 3.9 / 5.5 ms | 0.53 / 0.54 MB | 0.20 s each, in the same round | – |
| charts-rs 2.8.0 | 6.4 ms | 2.0 MB | **3.8–4.2 s** (0.67 s at lower load) | 1.8 ms; lanes work |
| kuva 0.6.0 | 4.6 ms | 0.95 MB | 0.33–0.36 s | 1.9 ms; one row per bar |
| charton 0.10.0 | 11.3 ms | 0.89 MB | 0.35–0.52 s | 0.9 ms; no bars drawn |
| charming 0.7.0 (ECharts in V8) | engine 0.65–1.9 s, then 1.8–3.6 s first, 1.4–2.8 s warm | 155 KB | 0.33–0.34 s | not tried |

Over 30 whole-process runs (hyperfine), the `write!` and plotters programs
were within noise of each other: means of 11.3 ± 5.9 ms and 10.3 ± 1.8 ms.
`render linechart --out` on the same 50,001 rows as CSV took 132–339 ms to
PNG under the same load.

**Why charts-rs is slow to PNG:** its line is one path of 16,667 points per
series, in relative steps rounded to 0.1 px (`l.1.1v-.2h0…`), which resvg
strokes point by point. `render` keeps at most four points per pixel column
(`thin` in `src/kit/svg/mod.rs`), so its PNG time hardly grows with the data.
Thinning the points before handing them to a library would fix most of this
for any of them.

### What they drew

- **charts-rs:** the timeline as 4 lanes, coloured by result, with a legend
  and weekly ticks (`10-05`). A run still going has no end in the data, and
  no length in the plan, so it became a large red milestone diamond.
  Overlapping runs share their lane's row,
  where `render` gives them rows of their own. The line chart was correct.
- **kuva:** the line chart drew, but `DateTimeAxis::auto` wrote overlapping
  full dates at 800 px. The Gantt gave each of the 1,363 bars a row of its
  own, an unreadable stack of labels. That's by design: tasks never share a
  row ([source](https://github.com/Psy-Fer/kuva/blob/main/src/plot/gantt.rs)).
- **charton:** a clean line chart with ISO dates in UTC. The timeline, as
  floating bars (`y`, `y2`) on a time axis turned sideways with
  `coord_flip`, drew the lanes and legend but no bars, and gave no error.
  charton has `y2` but no `x2`.
- **charming:** a good-looking line chart. ECharts labels days with the
  day of the month alone (`3`, `5`, `7`).

## The options

### charts-rs

[crates.io](https://crates.io/crates/charts-rs) ·
[repo](https://github.com/vicanso/charts-rs) ·
[changelog](https://github.com/vicanso/charts-rs/blob/main/CHANGELOG.md)

- **Version:** 2.8.0, published 2026-12-20 UTC (the evening of 2026-12-19
  here). Apache-2.0. MSRV 1.92.
- **Maintainers and use:** vicanso made 585 of 589 commits. 465 stars, 22,456
  downloads in the last 90 days.
- **Outputs:** SVG with no features; PNG, JPEG, WebP and AVIF through resvg
  0.50 and `image`; PDF through krilla. 32 chart types, and 8 diagram
  languages behind features.
- **Timeline:** `GanttChart` puts tasks with the same `row` on one row and
  colours them by `category`, as the experiment showed. It has no groups of
  rows, so the overlapping runs in a lane would need a row each, named
  something like "build 2".
- **Flame chart:** 2.7.0's icicle and flame layouts size bars from totals,
  like a flame graph. They can't place spans at their start times, which our
  flame chart does.
- **Grids:** `MultiChart` stacks charts with `align_plots`, or lays them out
  in a grid with `columns`, `col_span`, `row_span` and gaps
  ([guide](https://github.com/vicanso/charts-rs/blob/main/docs/guide.md#grid-layout)).
  Cell widths follow the total width; heights are set per chart, in pixels.
- **Interaction:** hover tooltips in pure CSS with `<title>`, and CSS
  entrance animations. Both work only where a browser shows the SVG.
- **Streaming:** none built in; you draw a whole new SVG each frame.
- **Styling:** colours, fonts (Inter can be added), a strftime pattern for
  time labels, label overflow (thin, rotate or "…"), and legend position.
  Time labels shift by `x_axis_time_offset`, a fixed number of minutes, so a
  chart that crosses a change to or from daylight saving time is off by an
  hour on one side.
- **What it would replace:** most of `src/draw/axes.rs`, `bars.rs`, the
  legends and the three `draw.rs` files, perhaps 1,400 of our 1,840 lines,
  for an adapter of a few hundred lines (an estimate). We'd still need our
  own code, or workarounds, for zone-aware ticks, groups of rows, the flame
  chart, the warnings and fitting labels into bars.

| For | Against | Verdict |
|---|---|---|
| The only Rust library that draws our timeline's lanes; fast to SVG (6 ms at 50k points); grids of charts; PDF; pure Rust, builds with Nix like our code; +1.04 MB | Fixed UTC offset, not a zone; writes every point, so 50k points take seconds to rasterize; one maintainer with six releases in four weeks and a fast-growing scope; no groups of rows; its flame graph isn't our flame chart | Don't hand it our drawing. At most a reference point in the dashboard spike |

### kuva

[crates.io](https://crates.io/crates/kuva) ·
[repo](https://github.com/Psy-Fer/kuva) ·
[docs](https://psy-fer.github.io/kuva)

- **Version:** 0.6.0, 2026-10-15, MIT, MSRV 1.87 (1.92 for PDF). 909 stars,
  84,819 downloads in 90 days. Psy-Fer made 638 commits; the next three
  contributors 22–24 each. The README says Claude "heavily assisted" its
  development.
- **Outputs:** SVG by default; PNG through fontdue, and PDF through krilla,
  as features. A `--terminal` mode draws with braille characters, not images.
- **Timeline:** `GanttPlot` gives every task its own row; groups only add
  header rows. That can't show 1,363 runs in 4 lanes.
- **Times:** `DateTimeAxis` formats with chrono in UTC
  ([docs](https://github.com/Psy-Fer/kuva/blob/main/docs/src/reference/datetime.md));
  its automatic ticks overlapped at 800 px in the experiment.
- **Grids:** `Figure` makes grids with spanning cells, shared axes and one
  legend ([docs](https://github.com/Psy-Fer/kuva/blob/main/docs/src/reference/figure.md)).
- **Interaction:** SVG with JavaScript inside: hover, search, and legend
  toggles, fully wired for 5 plot types
  ([docs](https://github.com/Psy-Fer/kuva/blob/main/docs/src/reference/interactive.md)).
- **Speed and size:** 4.6 ms for 50k points to SVG; +1.90 MB.

| For | Against | Verdict |
|---|---|---|
| 64 plot types, good grids, interactive SVG, fast to SVG | No shared rows in its Gantt; UTC only; crowded default time ticks; +1.90 MB; quiet since October | No |

### charton

[crates.io](https://crates.io/crates/charton) ·
[repo](https://github.com/wangjiawen2013/charton) ·
[changelog](https://github.com/wangjiawen2013/charton/blob/main/CHANGELOG.md)

- **Version:** 0.10.0, 2026-12-19, Apache-2.0. wangjiawen2013 made 1,170
  commits; nobody else more than 4. 461 stars, 13,826 downloads in 90 days.
  A release about every two weeks.
- **Outputs:** SVG; PNG through tiny-skia, PDF through krilla, and a window
  through wgpu, as features. A `terminal` feature shows charts inline.
- **Timeline:** floating bars take `y2` only. Bars from `start` to `end` on a
  time axis, turned sideways, drew nothing (see above). The bakeoff's
  "no bars with a start and an end" still holds.
- **Times:** stored as integer nanoseconds and labelled in UTC
  (`to_offset(UtcOffset::UTC)` in `src/scale/temporal.rs`). Its ticks were
  the best of the libraries tried.
- **Grids:** facets (`wrap` and `grid`) and composition of whole charts.
- **Interaction and streaming:** an egui or wgpu window at 60 frames a
  second (`render_to_surface`), and WebAssembly. No interaction in the terminal.
- **Speed and size:** 11.3 ms for 50k points to SVG; +0.90 MB; 20 more crates
  than the baseline, including schemars and time.

| For | Against | Verdict |
|---|---|---|
| A grammar like Vega-Lite's; good line charts and time ticks; GPU windows for live charts | No bars with a start and an end; UTC only; one maintainer; 0.x with fast releases | No |

### charming (ECharts)

[crates.io](https://crates.io/crates/charming) ·
[repo](https://github.com/yuankunzhang/charming) ·
[Cargo.toml](https://github.com/yuankunzhang/charming/blob/main/charming/Cargo.toml)

- **Version:** 0.7.0, 2026-12-10, MIT or Apache-2.0, MSRV 1.98.1. ECharts
  6.1.0 inside. 2,617 stars, 464,084 downloads in 90 days, and several active
  maintainers (168, 159, 27, 25 and 24 commits).
- **The engine:** `ssr` runs ECharts in V8 through `deno_core` 0.412.0,
  `deno_v8` 0.4.0 and `v8` 150.4.0 (checked with `cargo tree`). `deno_v8`
  has a `quickjs` feature, but charming uses the default, V8. The V8 library
  comes prebuilt from GitHub at build time; a Nix build would need it fetched
  first and passed in `RUSTY_V8_ARCHIVE`. It built in 1 min 25 s here.
- **Size and speed:** 47.2 MB stripped. Starting V8 and ECharts took
  0.65–1.9 s; the first 50k-point chart then took 1.8–3.6 s and the next
  1.4–2.8 s, on a loaded machine. At 6,000 points a warm chart took 0.27 s.
- **Timeline and flame chart:** through ECharts' custom series, written as
  JavaScript in a `JsFunction`. Not tried here.
- **HTML:** `HtmlRenderer` writes a page that loads ECharts in the browser,
  with zoom, hover and `setOption` updates, and needs no V8. That's what's
  interesting here, and it belongs with the web options. We could just as
  well write ECharts' option JSON ourselves from a plan.

| For | Against | Verdict |
|---|---|---|
| ECharts' charts, grids and interaction; healthy maintenance; HTML with no engine | +46.7 MB and about a second to start for images; V8 downloaded at build time; text measured with a table of widths, not the font (earlier report) | No for images. ECharts in a browser belongs to the web family |

### plotly.rs

[crates.io](https://crates.io/crates/plotly) ·
[repo](https://github.com/plotly/plotly.rs) ·
[plotly_static](https://github.com/plotly/plotly.rs/tree/main/plotly_static)

- **Version:** 0.14.1, 2026-02-15, MIT. 1,463 stars. Main has much that's
  unreleased, including plotly.js 3.7.0.
- **Images:** `plotly_static` 0.1.0 (2025-08-16) drives Chrome, Chromium or
  Firefox through WebDriver (chromedriver or geckodriver, fetched with
  `webdriver_download`). `plotly_kaleido` 0.13.6 is marked legacy in the
  README.
- **HTML:** interactive pages, from a CDN or with plotly.js embedded.

| For | Against | Verdict |
|---|---|---|
| Plotly's interactive pages | A browser and a WebDriver for every image; no release in 10 months | No |

### poloto

[crates.io](https://crates.io/crates/poloto) ·
[repo](https://github.com/tiby312/poloto-project)

19.2.0 (2026-11-25), MIT, one dependency (`tagu`). The release came after a
three-year gap; its last commits are each titled "n", and tiby312 made 1,467
of 1,468 commits. SVG only, styled with CSS; unix times through
`poloto-chrono`. No bars with a start and an end, and no grids. **No.**

### egui_plot (briefly)

0.39.0 (2026-12-01), MIT or Apache-2.0, MSRV 1.95, 1.38 million downloads in
90 days. An interactive plot inside an egui window; 0.38.0 draws dense lines
as bands. Nothing in its changelog adds date ticks. The GUI report covers it.

### Newer libraries, 2025–2026

From crates.io's visualization category and the `chart`, `charts`, `plot`
and `plotting` keywords:

| Crate | Version (date) | License | Notes |
|---|---|---|---|
| [hephaestus](https://github.com/posit-dev/hephaestus) | 0.6.1 (2026-12-11) | MIT | From Posit; thomasp85 (ggplot2's author) made all 207 commits. Scene and plot APIs, compositions like patchwork, scales shared by name across panels (`update_scale` moves them all), hover picking in a window, SVG with real `<text>`, PDF. PNGs need a GPU: vello on wgpu, or vello_hybrid; a CPU backend (Blend2D) is only planned. Pre-1.0. 29 stars |
| [ruviz](https://github.com/Ameyanagi/ruviz) | 0.16.0 (2026-12-15) | MIT or Apache-2.0 | PNG, SVG, PDF, subplots, animation. One author (750 of 751 commits). 76 stars |
| [ggplot-rs](https://github.com/sipemu/ggplot-rs) | 0.76.0 (2026-12-15) | MIT or Apache-2.0 | ggplot2's grammar, drawing on plotters or its own SVG. 13 stars; three releases in a week |
| [dataviz](https://github.com/dataviz-rs/dataviz) | 1.0.0 (2026-11-20) | MIT | Says 120+ chart types, including Gantt and live windows. 38 stars; not checked |
| rizzma, chartlet, figgy-renderer, kartis, malevich | 2026 | various | Small (under 10,000 downloads in 90 days). ironlab is AGPL-3.0, so it's out |
| merman, naiad | 2026 | not checked | Mermaid in Rust, with Gantt charts for project plans, not data |

None was checked for zone-aware time ticks or for bars in shared lanes,
apart from hephaestus's features as its README describes them. hephaestus is
worth watching for layout and interaction, but it's closer to "our own
drawing on a better base" and to the GPU options than to a chart library we
could hand our charts to.

### External programs (briefly)

gnuplot 6.0.6 on Homebrew has `kittycairo` and `kittygd` terminals, but
pulls in cairo, pango, Qt and Lua, and would be a second thing to install.
**No.**

## Would a library draw as well as we do?

What `render` draws today, against the best library for each part:

| What we draw | Our code | Best library | Gap |
|---|---|---|---|
| Ticks on calendar boundaries in a named zone, labelled PDT/PST, through skipped and repeated hours | `src/draw/axes.rs`, `src/kit/zone.rs` | charts-rs: a fixed offset | Every library is in UTC or at a fixed offset. Moving timestamps to local clock time before handing them over would mostly work, but would stretch or shrink bars that cross a change by an hour |
| Lanes of bars, with overlapping runs on rows of their own, grouped under the lane's name | `src/draw/bars.rs` | charts-rs: one row per lane | No groups of rows |
| A flame chart: spans at their times, each on the row below its parent | `src/charts/flamechart/draw.rs` | none | Flame graphs from totals only |
| Panels sharing one x axis | `src/charts/linechart/draw.rs` | charts-rs `MultiChart` with `align_plots`, kuva `Figure`, charton facets | Close |
| Palettes from the terminal's colours, adjusted for contrast | `src/draw/theme.rs` | any, given the colours | We'd still compute them |
| Warnings under the chart, wrapped and cut with "…" | `src/draw/warnings.rs` | none | We'd draw them ourselves |
| 50,000 points quickly to PNG | `thin` in `src/kit/svg` | none thins | Thin before handing points over |
| Grids and dashboards | none yet | charts-rs, kuva, charton | Libraries are ahead, but at fixed pixel sizes |

So a library would take over the easy parts (axes for numbers, legends, a
grid of charts) and leave us the hard ones, the parts that make `render`'s
charts right for its data. It would also add about 1 MB, a maintainer we
don't control, and a second look we'd have to style to match. The plan is
enough to drive one, though: mapping the timeline plan to charts-rs, kuva or
charton took about 30 lines each.

## plotters as our SVG writer

| For | Against | Verdict |
|---|---|---|
| +35 KB stripped and 4 crates; no time we could measure; escapes text correctly; widely used (80.5 million downloads in 90 days) | Whole-number coordinates, so `src/kit/svg` draws at 2× and rewrites the header; font sizes written 1.24 times smaller, so we ask for 1.24 times more; no dashes (we cut them ourselves), clip paths, classes, ids or `<title>`, which hover in SVG and CSS themes would need; no release since 2024-09-08, nothing merged since 2026-03-17, and its maintainer called it "more or less abandoned" ([#702](https://github.com/plotters-rs/plotters/issues/702), 2025-08-18), with a volunteer reviewing pull requests since January 2026 | It no longer earns its place. It's cheap to keep until the canvas next changes, but don't build new drawing on it. The SVG-writing report decides what replaces it |

Writing the same shapes with `write!` took about 30 lines in the experiment,
and kept the same output to within about 2% of the bytes.

## Verdict

| Option | Draws our three charts? | Size added | Speed at 50k points (load-inflated) | Maintenance | Verdict |
|---|---|---|---|---|---|
| Our own drawing (today) | yes | – | 81 KB SVG; 0.2 s to PNG | ours | keep |
| plotters 0.3.7, as SVG writer | n/a | +35 KB | same as `write!` | abandoned, by its maintainer's word | replace when the canvas changes |
| charts-rs 2.8.0 | line, timeline (no row groups); no flame chart | +1.04 MB | 6 ms SVG; 3.8–4.2 s PNG | one maintainer, very fast churn | no; maybe a reference spike |
| kuva 0.6.0 | line only | +1.90 MB | 5 ms SVG; 0.35 s PNG | one main maintainer, quiet since October | no |
| charton 0.10.0 | line only | +0.90 MB | 11 ms SVG; 0.4 s PNG | one maintainer, fast releases | no |
| charming 0.7.0 (`ssr`) | with custom JavaScript | +46.7 MB | about 1 s to start, then seconds | healthy | no for images; HTML goes to the web family |
| plotly.rs 0.14.1 | in a browser | a browser | browser start | no release since February | no |
| poloto 19.2.0 | line only | not measured (1 dependency) | not measured | dormant | no |
| hephaestus 0.6.1 | not tried | not measured; GPU for PNG | not measured | one author at Posit, pre-1.0 | watch |

## For the bakeoff

**No chart library should go to the spikes as `render`'s renderer.** If Max
wants a reference point for question 3 (layout), one spike is cheap:

1. **charts-rs 2.8.0, pinned with `=`, as a reference for layout.** Drive
   it from the plans, as the brief says. It must show:
   - **the timeline** from `ci-runs.json` with ticks either side of
     2026-11-01, to see what a fixed offset does to the labels, and with
     overlapping runs on rows of their own;
   - **the 2×2 dashboard** at two terminal widths, using `MultiChart`
     with `columns`, compared with our own arithmetic for the same grid: does
     a library's grid save code, or only move the sums somewhere else?
   - **the live chart** at several frames a second, with the points thinned
     before handing them over, and the time per frame to PNG;
   - **our theme:** the terminal's palette and Inter, and how close it gets
     to today's look in `tools/term-harness`;
   - **the size added** (+1.04 MB measured here) and whether 2.9 breaks the
     spike's code.

charming, kuva, charton, plotly.rs and poloto shouldn't go to the spikes.
ECharts and Plotly in a browser belong in the web family's spike, which
needs neither V8 nor a Rust crate: the plan can be written as their JSON.

## What was verified, and how

- **Checked at the source:** every version, date, license, MSRV and download
  count (crates.io API); stars, commits by contributor, latest commits and
  open issues (GitHub API); plotters' issue #702 and its pull requests;
  charming's dependencies (its `Cargo.toml`, crates.io's dependency lists and
  `cargo tree`); V8's archive sizes (the rusty_v8 releases); gnuplot's
  version and dependencies (Homebrew's API).
- **Measured:** sizes, SVG times, PNG times, and what each library drew, by
  the experiments above, under heavy load from other builds. Absolute times
  are several times what an idle machine would give.
- **Read in source:** charts-rs's `GanttTask.row` and `x_axis_time_offset`;
  kuva's row per task and chrono in UTC; charton's `y2` and its UTC labels;
  plotters-svg's escaping and missing features; `deno_v8`'s `quickjs`
  feature.
- **From docs only:** charts-rs's tooltips, animation and grid; kuva's
  `Figure` and interactive SVG; charton's facets and GPU windows;
  hephaestus's features; plotly_static's needs.
- **Not checked:** charming's custom series for a timeline or flame chart;
  whether ECharts in V8 labels times in the system's zone; ruviz, ggplot-rs,
  dataviz and the other new crates beyond their READMEs and crates.io;
  poloto's size and speed; times on an idle machine; a `nix build` of
  charming.
