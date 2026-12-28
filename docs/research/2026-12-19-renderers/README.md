# Research: what `render` draws with

What `render` should draw its charts with, before more is built on today's
renderer: options that make SVG and options that don't, for static images,
live charts, interaction, dashboards and charts that adapt to their space,
and crisp text in VS Code. Done on 2026-12-19 and 20, with versions checked
at their sources then. The questions are in [the brief](./prompt.md).

The evidence:

- **[reports/](./reports/):** seven surveys, one per family of options,
  each with its own small experiments:
  [our own drawing](./reports/own-drawing.md),
  [GPU and GUI](./reports/gpu-gui.md),
  [typesetting](./reports/typesetting.md), [the web](./reports/web.md),
  [the terminal](./reports/terminal.md),
  [chart libraries](./reports/chart-libraries.md) and
  [layout](./reports/layout.md).
- **[spikes/](./spikes/README.md):** five prototypes built on today's code.
  Four draw a timeline, a 2×2 dashboard at two widths and a live chart; the
  fifth, crisp text, draws single charts.
- **[reports/panel.md](./reports/panel.md):** Claude, GPT and Gemini
  reviewed the evidence separately, before this recommendation was written.

Newer: [Drawing PNGs without SVG](../2026-12-27-png-without-svg/README.md)
measures painting the scene with tiny-skia directly.

Timings in this README were taken one at a time on an Apple silicon Mac,
with release builds. Sizes are of stripped programs.

## Summary

- **Keep drawing the charts ourselves.** No chart library, typesetter or
  UI toolkit does what our ~1,840 lines of axes, ticks, legends and bars do
  without a big cost: Typst adds 19–35 MB and UI toolkits 5–58 MB, and chart
  libraries get time zones or bars with a start and an end wrong.
- **Replace plotters with a scene of shapes and our own SVG writer, and keep
  resvg.** In spike 1, charts record shapes into a `Scene`, about 120 lines
  write it as SVG, and resvg makes the PNG. Only 0.05–0.08% of pixels
  differ from today's, the program is 18 KB smaller, and the tests that
  check every line and span is drawn still pass. plotters' maintainer
  calls it "more or less abandoned".
- **Encode inline PNGs fast.** Most of today's 27 ms from start to PNG is
  the PNG encoder, not drawing. Fast encoding brings a line chart to 17 ms,
  for files 2–3 times bigger. That speed-up doesn't depend on replacing
  plotters.
- **Live charts already work in both terminals.** Replacing a kitty image
  by id drew 10 frames a second in place in VS Code's terminal engine and
  in iTerm2. A frame takes 9 ms at 100 columns. iTerm2's memory rose from
  285 MB to 413 MB over the first 300 frames, then stayed around 400 MB.
- **Work out a chart's layout before painting it, in our own code.** Three
  spikes needed the same thing from the drawing: the plot's rectangle, its
  scales and the boxes of its labels. A layout engine such as taffy isn't
  worth it inside a chart, and wouldn't have prevented the cut-offs we've
  had. Dashboards can be built on the scene now.
- **For interaction, add a browser page later, showing our own SVG.** It
  looks the same as the inline chart, and a live update takes under 1 ms in
  `render` and 2 ms to show. ECharts gives hover and zoom for free, but
  looks different and gets daylight saving changes wrong. A window adds a
  similar 0.5 MB, takes 32 ms a frame at full width, and doesn't work over
  SSH.
- **Crisp text in VS Code is possible, but not as the default.** Writing
  labels as terminal text over an image of the marks is sharp in VS Code's
  engine and in iTerm2, but fits fewer labels: a line chart's 12 date ticks
  became 3. The xterm.js changes that would stop VS Code blurring images
  haven't merged.
- **vello_cpu can come later, behind the scene.** It halves live frames,
  and in place of resvg it would leave the program about the same size,
  but it has had five breaking releases since July.

## Recommendation

1. **Now: spike 1.** Charts record a `Scene` of shapes. Our own writer
   writes the SVG; resvg draws the PNG. Remove plotters. Encode PNGs fast
   for the terminal and for live charts, and keep Balanced encoding for
   files. This keeps the plans and the chart code; only `src/kit/svg/` and
   each chart's `draw` signature change, about 400 lines in 9 files. It's
   the base for everything else below.
2. **Next: a layout step between the plan and the scene,** by hand. It
   works out the plot rectangles, scales, ticks, and every label with its
   box and the width it may take, shortening the four texts that can be
   clipped today. Painting then turns the layout into shapes. Hover, crisp
   text and aligned dashboards all read the layout.
3. **Live charts and dashboards** on the scene and the layout: kitty image
   ids for live charts, and dashboards laid out by hand in a grid, as spike 1
   did. Try taffy only if dashboards grow spans, nesting or layouts users
   write.
4. **Later, for interaction: `--open`,** a page served by `render` showing
   our SVG, with hover and zoom drawn from the layout's scales. Add ECharts
   only if we need its brushing and zoom, or zoom in a saved HTML file.
5. **Later, if measured frames call for it: vello_cpu** as a second painter
   of the same scene, for example for live dashboards at full width.
6. **Not now:** a window, crisp terminal text by default, Typst, UI toolkits,
   chart libraries, JavaScript engines, Blitz and webviews. The
   [comparison](#comparison) says why, and
   [What would change this](#what-would-change-this) when to look again.

The RFC should come after the checks in [Before the RFC](#before-the-rfc),
which the panel asked for.

### Would we still choose plotters and resvg?

resvg, yes: it's maintained (0.51.0 on 2026-12-07), already draws our
charts, and only vello_cpu rasterizes faster. plotters, no. `render` uses
none of its chart features, only its SVG output. For that we have to work
around it: whole-number coordinates (so the canvas draws at twice the size),
font sizes written 1.24 times smaller than asked, and no dashes, clip paths,
classes or titles. Its maintainer wrote in August 2025
([plotters#702](https://github.com/plotters-rs/plotters/issues/702)): "Yes,
this project has been more or less abandoned." Spike 1 replaced it in
about 400 changed lines, mostly in `src/kit/svg/`.

### Should layout be decided separately from drawing?

Yes. Today each chart works out positions and paints in one function. A
layout step first, then painting, would let one layout feed SVG, pixels,
terminal text and hover, whichever renderer draws. It doesn't need an
engine ([layout report](./reports/layout.md)):

- **About 130 of the ~1,840 drawing lines place boxes;** the rest is chart
  logic no box engine knows, such as fitting ticks and labels inside bars.
- **The cut-offs Max saw weren't layout-engine problems.** They came from
  the last tick label hanging past the plot, a cap on flame chart rows, and
  text measured without its kerning. The texts that can still be clipped
  are the four drawn without a width to fit: a legend entry wider than the
  image, a line chart's panel titles, the x axis title and the legend's
  title.
- **taffy 0.17.0 added 317–385 KB,** and one chart's layout took 184
  lines with it against 59 by hand. A 2×2 dashboard took about 30 lines
  either way.

The spikes found the same need from the other side: the window's hover
needed the plot rectangle and scales, the browser page needed `Plan::web`
for the colors, dashes, legend, titles and warnings the drawing code decides,
crisp text needed the chart to measure text in cells, and the dashboard drew
each row twice to match heights, and couldn't line up plot areas.

## Comparison

How each option meets [what the brief wants from a renderer](./prompt.md#what-we-want-from-a-renderer).
"+ MB" is what it adds to today's 5.63 MB program.

| Option | Static images | Live charts | Layouts | Interaction | Crisp text in VS Code | Size | Fits the architecture | Verdict |
|---|---|---|---|---|---|---|---|---|
| Today: plotters' SVG, resvg | PNG, SVG | Not measured in a loop; same rasterizer as spike 1 | Hand-written per chart | No | No | – | `draw` returns SVG | Replace plotters |
| **Spike 1: scene, our SVG, resvg** | PNG, SVG; PDF later with krilla (+2.7–4.6 MB) | 9 ms a frame at 100 columns | Dashboards by hand on the scene | Through a browser page | Through terminal text | −0.02 MB | Plans unchanged; `draw` returns a scene | **Now** |
| + vello_cpu painter | Same | 4 ms a frame | Same | Same | No better | +1.09 MB, or about the same in place of resvg | Second painter of the scene | Later |
| Browser page, our SVG | Same as spike 1 | Under 1 ms in `render`, 2 ms to show | CSS grid reflows | Ours to build, from the layout | Yes, in the browser | Under +0.37 MB; not measured alone | Serves the scene as SVG | Later, for interaction |
| Browser page, ECharts | Not in the terminal | 0.6 ms in `render`, 5 ms to show | ECharts grids | Hover, zoom, pan built in | Yes, in the browser | +0.37 MB | Needs `Plan::web` and our tick rules again in TypeScript | Only if needed |
| Window, winit and softbuffer | Same as spike 1 | 13 ms a frame; 32 ms full width | Reflows on resize | Ours to build; none over SSH | Yes, in the window | +0.49 MB | Shows the scene's pixels | Not now |
| Terminal text over image marks | Inline only; files still need image text | Possible | Cells, not pixels | Full-screen mode later | Yes | +0.05 MB | Needs a cell layout | Not by default |
| Typst | PNG, SVG, PDF | 16 ms a redraw in-process | Grid, adapts to size | No | No | +19 to +35 MB | Generated Typst from plans | No |
| egui_plot, iced, Bevy, GPUI | Headless PNG through egui only | Yes | Toolkit layout | egui_plot: built in | In the window | +5 to +58 MB; GPUI didn't build | A second drawing of each plan | No |
| Chart libraries (charts-rs, kuva, charton…) | PNG, SVG | 1.6–20 times slower to PNG at 50k points | Some grids | No | No | +0.9 to +1.9 MB; charming +46.7 MB | Would replace our chart code | No |
| ECharts or Vega in QuickJS | SVG | 245 ms a timeline | Library layouts | No | No | +1.1 MB | Plans to library specs | No |
| Blitz (HTML and CSS without a browser) | PNG | Under 40 ms | CSS grid | Not tried | No | +16.5 MB; beta | HTML from plans | No |
| Webview (wry, Tauri) | – | Yes | CSS | Yes | Yes | +0.8 MB on macOS; on Linux, WebKitGTK, an 874 MB Nix closure | Like the browser page | No |

Sources: the [reports](./reports/) for the rows without spikes, and the
spike measurements below for the rest. The browser page with only our SVG
wasn't measured on its own: the spike served both pages, and 203 KB of its
0.37 MB is ECharts and the page. Of the chart libraries, charts-rs shifts
times by a fixed offset rather than a time zone and has one maintainer, kuva
and charton label times in UTC, and charton's bars on a time axis drew
nothing.

Licenses: every crate in the spikes and the recommendation is MIT or
Apache-2.0 (resvg, png, vello_cpu, harfrust, unicode-bidi, winit,
softbuffer, objc2, taffy and krilla), and so is ECharts. The exceptions
found were Slint (GPLv3, or a royalty-free license that requires showing you
use it), cetz-plot (LGPL-3.0) and the citation styles Typst bundles (CC
BY-SA 3.0).

## What the spikes showed

### Spike 1: a scene of shapes, our SVG, resvg

From start to the file, median of 21 runs:

| Program | Line chart | Timeline (1,363 rows) | Flame chart |
|---|---|---|---|
| Today, PNG | 27.8 ms | 26.3 ms | 24.3 ms |
| Today, SVG | 5.9 ms | 9.0 ms | 5.5 ms |
| Spike 1, PNG, Balanced encoding | 28.7 ms | 27.5 ms | 24.9 ms |
| Spike 1, PNG, Fast encoding | 16.9 ms | 21.0 ms | 17.2 ms |
| Spike 1, SVG | 6.1 ms | 10.1 ms | 5.6 ms |
| Spike 2 (vello_cpu), PNG, Balanced | 27.3 ms | 19.5 ms | 19.5 ms |
| Spike 2 (vello_cpu), PNG, Fast | 12.2 ms | 12.9 ms | 10.0 ms |

- **The new writer isn't faster on its own;** Fast encoding is what saves
  the time. A timeline's PNG grew from 27.5 KB to 75 KB with it.
- **Pixels:** 0.05% (timeline), 0.08% (line chart) and 0.07% (flame
  chart) of pixels differ from today's, at ImageMagick's 10% fuzz. Without
  snapping rectangle and line ends to device pixels, as plotters did, resvg
  took 6 ms longer on the timeline.
- **Tests:** the 7 SVG snapshot tests fail, since the SVG text changed;
  every other test passes, including those that read the SVG to check each
  line, span and legend entry is drawn.
- **Dashboards:** the four plans fit two columns at 200 terminal columns and
  one at 100. Each chart picks fewer ticks for a narrower cell by itself.
  Plot areas in a row don't line up yet.

![The 2×2 dashboard inline in iTerm2, from spike 1](./images/iterm-dashboard.png)

### Live charts

A line chart replanned and redrawn every frame, 200 frames back to back,
before the terminal:

| | Plan | Raster | Encode (Fast) | Whole frame | PNG |
|---|---|---|---|---|---|
| resvg, 100 columns (1600×640 pixels) | 0.3 ms | 3.6 ms | 4.6 ms | 8.7 ms | 144 KB |
| vello_cpu, 100 columns | 0.3 ms | 0.9 ms | 3.0 ms | 4.3 ms | 155 KB |
| resvg, 200 columns (3200×640) | 0.3 ms | 5.7 ms | 8.9 ms | 15.1 ms | 245 KB |
| vello_cpu, 200 columns | 0.3 ms | 1.5 ms | 5.7 ms | 7.7 ms | 269 KB |

- **In the terminals:** 10 frames a second, each shown in place by
  alternating two kitty image ids inside synchronized output, with one image
  left at the end. Writing a frame took 2.2 ms in VS Code's engine and 5.7
  ms in iTerm2 3.7.10.
- **iTerm2's memory** went from 285 MB to 413 MB over the first 300
  frames, then stayed at about 400 MB through 600 more at 20 frames a
  second, and settled back to 398 MB.
- **Only redrawing was tested,** with made-up data. `render` still reads
  its whole input before drawing, so streaming input is a separate change.

![A live chart in iTerm2, after 300 frames](./images/iterm-live.png)

### Spike 2: vello_cpu

[Notes](./spikes/2-vello.md). The same scene drawn by vello_cpu 0.5.0,
with text shaped by harfrust as resvg does: only 10–26 pixels in a million
differ from resvg's. Its antialiasing has more levels, so PNGs are bigger:
41 KB against 27.5 KB for the timeline, or 7–10% bigger with Fast encoding.
It adds 1.09 MB beside resvg. A probe with vello_cpu, harfrust, bidi and PNG
alone came to 3.18 MB, against 3.11 MB for resvg, so it could replace resvg
at about the same size. We'd then lay out text ourselves, which resvg does
for us today. Drawing text at 1× with hinting made it blurrier in VS Code,
not sharper.

### Spike 3: a window

[Notes](./spikes/3-window.md). winit 0.30.13 and softbuffer 0.4.8 show the
scene's pixels, sharp at 2×, and the dashboard reflows from two columns to
one as the window narrows. The first frame takes 220–234 ms, mostly opening
the window. A live frame takes 12.8 ms at 800×500 and 32 ms at full width,
where half of it is handing the pixels to the window. A hover readout worked
once the scene carried its plot rectangle and scales. No Dock icon, and it
closes cleanly. Not tried on Linux, where it needs the X11 or Wayland
libraries at run time, or over SSH, where there's no window at all.

### Spike 4: a browser page

[Notes](./spikes/4-browser.md). A server written with the standard library
serves two pages, both in a CSS grid that drops from two columns to one at
800 pixels.

- **Our SVG:** looks the same as the PNG, with Inter served by `render`,
  and is redrawn at the box's width on resize. A live update takes 0.8 ms
  in `render` and 1.9 ms from sending to drawn, about 9 KB of text.
- **ECharts 6.1.0:** tooltips, wheel zoom, panning and a slider work. It
  takes 34 ms to draw the timeline. Its ticks differ from ours, labels are
  cut off with "…", and since browsers ignore `TZ`, times are shifted by
  the zone's offset, which gets spans across the fall-back hour wrong.

![ECharts' tooltip on the timeline](./images/browser-echarts-tooltip.png)

### Spike 5: crisp text

[Notes](./spikes/5-crisp.md). Labels written as terminal text first, then
the bars as a kitty image placed under them with `z=-1`. In VS Code's
engine and in iTerm2, the text is as sharp as the prompt and lines up with
the bars. The bars themselves stay as soft as before.

| VS Code's engine, image only | VS Code's engine, text over the image |
|---|---|
| ![Flame chart labels drawn in the image](./images/vscode-image-flame.png) | ![Flame chart labels as terminal text](./images/vscode-crisp-flame.png) |

The costs: terminal text is wider than Inter, and VS Code's cells are 7.22
pixels wide, not the 8 `render` assumes, so fewer labels fit; rows of bars
are whole cells; resizing the terminal scatters the text from the image;
and files still need labels in the image. It adds 50 KB.

![Text over image marks in iTerm2](./images/iterm-crisp-flame.png)

## Answers to the brief's questions

1. **How well does each family meet the goals?** See the
   [comparison](#comparison). Only our own drawing keeps the chart code,
   the look and the size.
2. **One renderer or two?** One drawing, painted several ways: the scene
   becomes SVG, PNG and, later, a browser page or a window. A plan alone
   isn't enough to drive a second renderer; a layout is.
3. **Layout separately from drawing?** Yes, by hand; see
   [above](#should-layout-be-decided-separately-from-drawing).
4. **Frames a second?** 115 at 100 columns with resvg, before the
   terminal, and 230 with vello_cpu. Both terminals showed 10 a second; 20
   a second in iTerm2 too.
5. **Sharp text in VS Code?** Only as terminal text over the image, or in
   a browser page or window. Images stay blurred until xterm.js draws them
   at the screen's resolution:
   [xtermjs/xterm.js#6145](https://github.com/xtermjs/xterm.js/pull/6145)
   is a draft, and [#5775](https://github.com/xtermjs/xterm.js/pull/5775)
   has been idle since September.
6. **plotters and resvg again?** resvg yes, plotters no; see
   [above](#would-we-still-choose-plotters-and-resvg).

## What would change this

- **Dashboards with spans, nesting or layouts users write:** try taffy for
  them.
- **Live frames that miss their time,** such as full-width dashboards over
  30 ms: add vello_cpu as a second painter.
- **Zoom in a saved HTML file,** or brushing a time range: add ECharts to
  the browser page, with its own time zone handling.
- **`render` growing into an app,** with tabs, filters or a query box,
  rather than a chart command: look again at egui or GPUI for a window.
- **xterm.js drawing images at the screen's resolution,** and VS Code
  shipping it: crisp terminal text stops being needed.

## Before the RFC

The panel's checks for what's recommended now, merged
([reports/panel.md](./reports/panel.md)). Its checks for vello_cpu and the
window can wait until they're wanted.

1. **Linux:** `nix build` and the tests for spike 1, on Linux.
2. **Large tables:** 100,000 rows to PNG and in a live chart, with points
   thinned before the scene.
3. **A layout step,** prototyped on the 2×2 dashboard: one pass for
   heights, plot areas lined up, and every text inside the image.
4. **Remote use:** a browser page over `ssh -L` and in a VS Code remote
   session, with hover drawn from the layout's scales.
5. **Longer live runs:** several minutes in iTerm2 and in VS Code itself,
   whose WebGL renderer the harness doesn't use.

## Not checked

Linux builds of any spike, VS Code itself (the harness runs its xterm.js
with the DOM renderer), kitty and other terminals, SSH, and Windows.
