# Charting libraries for a Nushell `render` command: survey as of 2026-12-13

> [!NOTE]
> Source report for [research.md](../research.md), produced by a research agent on 2026-12-13 and kept unedited. Claims it could not check are marked unverified.

I did not run any benchmarks or install anything. Latency figures are vendor-reported or my estimates, and each is labelled.

## Summary

- **Prior art exists.** Several tools already do what Max describes. `charton` (CLI, Rust library and Nushell plugin) already draws inline via kitty, iTerm2 or sixel, as `open x.csv | to json | charton line - -x date -y value --inline kitty`. `nu_plugin_plotters` draws plotters charts in the terminal. `nu_plugin_render` (by Nushell core member fdncred) draws tables, not charts, as kitty/sixel images. See the Prior art section below.
- **A fast, built-in-PNG pure-Rust path exists today.** `charts-rs` 2.6.1 covers line charts with time scales and multiple series, plus gantt and timeline charts. It emits SVG and PNG with no browser (resvg, built-in). It reports 1–2.5 ms per PNG on an M4 Pro (self-reported). I did not find a built-in flamegraph or icicle in it.
- **Flamegraphs:** `inferno` is the one proven flamegraph generator. It has `Direction::Inverted` (icicle) and `flame_chart` (time-ordered) options. It emits SVG, which `resvg` can rasterize (unverified together).
- **Declarative specs mean embedding a JS engine.** Vega-Lite (`vl-convert`) and ECharts (`charming`) both need embedded V8 to produce PNG or SVG. That is a tens-of-MB binary and a heavier build. In exchange you get one spec that also renders in a browser. No Rust-native Vega-Lite or ECharts renderer exists. Vega-Lite and ECharts can both do Gantt and flamegraph-like charts only as custom or composed charts.
- **Toolchain flag.** The local `rustc` is 1.95.0. `charming` 0.7.0 requires Rust 1.98.1. `resvg` 0.51 requires 1.89, `charts-rs` 1.88, and `egui_plot` 0.39 requires 1.95. Updating Rust is needed for `charming` 0.7.0.

## Local environment (observed)

- macOS 27.2.1 on arm64.
- Nushell 0.117.0.
- rustc 1.95.0 (2026-04-14).
- System Python 3.9.6, with no matplotlib or plotly installed.
- No node, deno or gnuplot installed.
- Homebrew offers gnuplot 6.0.6, typst 0.15.1, deno 2.9.9 and resvg 0.51.0.

## 1. Rust libraries

### plotters
- **Version and maintenance:** 0.3.7, released 2024-09-08. The maintainer said on 2025-08-18 that "this project has been more or less abandoned" (plotters-rs/plotters issue #702). There was a revival push in early 2026, and the repo has 191 open issues. Master has dependency bumps that are not released (`plotters-rs/plotters:plotters/Cargo.toml:41-45`).
- **Backends and charts:**
  - Bitmap (PNG), SVG, WASM canvas, and Piston/GTK via separate repos (`plotters-rs/plotters:README.md:17-23`).
  - Series types are line, area, point, surface, histogram, candlestick, boxplot and errorbar.
  - Time axes exist: `RangedDate` and `Monthly`/`Yearly` coordinates (`plotters-rs/plotters:plotters/src/coord/ranged1d/types/datetime.rs:201-224,298-300`).
- **Fonts on macOS:**
  - The default `ttf` feature uses font-kit, which uses CoreText on macOS (`plotters-rs/plotters:plotters/Cargo.toml:108`; `servo/font-kit:README.md:44-47`).
  - The optional `ab_glyph` feature is pure Rust but loads no system fonts, so you must call `register_font` (`plotters-rs/plotters:README.md:539-545`).
  - macOS font-loading bug (issue #538, closed): one malformed Arial file in `~/Library/Fonts` broke font loading via font-kit.
- **Default look:** classic white-background plots with manual styling. This is my assessment, not a sourced claim.
- **Flamegraph and timeline:** not built in. They are possible by drawing rectangles by hand with the element API (my inference).
- **Windows:** font-kit supports DirectWrite.
- **Used by:** `nu_plugin_plotters`.

### charming (Apache ECharts wrapper)
- **Version:** 0.7.0, released 2026-12-10. It bundles ECharts 6.1.0 (`yuankunzhang/charming:README.md:48`). The asset `charming/src/asset/echarts-6.1.0.min.js` is 1.12 MB.
- **How it renders without a browser:**
  - The `ssr` feature embeds `deno_core` (V8) and runs ECharts' SVG-string SSR inside it (`yuankunzhang/charming:README.md:99`; `charming/Cargo.toml:52-53`).
  - `ssr-raster` adds `resvg` (with its `text` feature) and `image` for PNG and other formats.
  - `ImageRenderer::new` builds the V8 runtime and executes the 1.1 MB ECharts script once. `render()` then reuses that runtime, so repeated renders are warm (`charming/src/renderer/image_renderer.rs:54-100,128-148`).
  - It loads system fonts into `fontdb` (lines 83-85).
- **Text measurement caveat (verified):** with no canvas (SSR), zrender uses a hard-coded text-width map instead of measuring real glyphs (`ecomfe/zrender:src/core/platform.ts:23-57`). Label layout can therefore differ slightly from the rasterized font.
- **MSRV:** `rust-version = "1.98.1"` (`charming/Cargo.toml:13`).
- **Chart types:** line (`AxisType::Time` gallery example `gallery/src/line/time_axis.rs`), custom series, treemap, sunburst and more.
- **Flamegraph:** the official ECharts example `flame-graph.ts` uses a `custom` series with `renderItem`. Charming has `series/custom.rs`, so a flamegraph is possible by writing JS source into a `JsFunction` (my inference, untested).
- **Gantt:** the ECharts `custom-gantt-flight.js` example is a custom series.
- **Windows:** charming's CI runs on Ubuntu only. Windows support is unverified.
- **Maintenance:** very active. A deno_core bump PR is raised roughly every month or two.

### plotly.rs
- **Versions:** 0.14.1, released 2026-02-15. Unreleased changes bundle plotly.js 3.7.0 and add `Icicle`, `Waterfall` and other traces (`plotly/plotly.rs:CHANGELOG.md:7-30`).
- **Static export needs a browser:** the recommended `plotly_static` (0.1.0, 2025-08-16) drives Chrome/Chromium or Firefox through WebDriver. It needs chromedriver or geckodriver; `webdriver_download` can fetch the driver automatically (`plotly/plotly.rs:README.md:100-129`). Kaleido is marked legacy.
- **HTML:** interactive HTML via CDN by default, or embedded with `plotly_embed_js` (`plotly/plotly.rs:README.md:83,256`).
- **Fit:** good for the browser path, poor for fast inline terminal images (browser startup per exporter; `StaticExporter` can be reused).

### vl-convert (Vega / Vega-Lite)
- **Versions:**
  - Stable `vl-convert-rs` is 1.9.0 (crates.io 2025-12-27, GitHub release 2026-01-20). It bundles Vega-Lite 6.4.1 and Vega 6.2.0.
  - 2.0.0-rc7 was published 2026-09-14 and no stable 2.0 exists yet. Per the 2.0.0-rc7 release notes, rc7 includes breaking changes.
- **What it embeds:** the official Vega and Vega-Lite JS libraries in embedded Deno/V8, with no browser or Node needed. PNG uses Vega's canvas renderer through VlConvert's own Canvas 2D implementation (`vega/vl-convert:README.md:116-124`).
- **Outputs:**
  - SVG, PNG, JPEG, PDF, HTML, an evaluated scenegraph, and compiled Vega JSON.
  - `vl2sg` (scenegraph) could be an escape hatch for drawing natively.
- **Long-running server:** `vl-convert serve --port 3000` (`README.md:96`) and a configurable worker pool with `warm_up()` (PR #242) avoid per-call V8 startup.
- **Binary size:** the macOS arm64 release zip is 44 MB (GitHub release assets). A `win-64` asset also exists.
- **Dependencies:** deno_runtime, deno_core, resvg 0.45, usvg, tiny-skia 0.11 and svg2pdf.
- **Latency:** I found no published numbers. My estimate is a first call of roughly 0.3–1 s and warm calls of tens to ~150 ms (unverified).
- **Maintenance:** active, but 1.x to 2.0 has been in release-candidate since February 2026. BSD-3 license.

### egui_plot
- **Version and use:** 0.39.0, released 2026-12-01, MSRV 1.95. It is an immediate-mode interactive plot widget (`emilk/egui_plot:README.md`).
- **Maintainer's ecosystem note:** egui_plot says it is the only Rust plotting library with interaction purely in Rust (`emilk/egui_plot:ECOSYSTEM.md:5-9`). That note labels `charts-rs` a "JS wrapper", which is wrong; `charts-rs` is pure Rust.
- **Time axes:** date tick labels and timelines appear in the unimplemented "welcome contributions" list (`emilk/egui_plot:WELCOME_CONTRIBUTIONS.md:64,213`), so there is no built-in time axis (inferred).
- **Fit:** the interactive-window future direction, not a PNG generator. It would need egui offscreen rendering; `egui_kittest` is used for testing (unverified for production use).

### poloto
- **Version:** 19.2.0, released 2026-11-25, after a gap since 19.1.2 on 2023-07-09. `poloto-chrono` 0.5.0 handles Unix timestamps.
- **Output:** SVG only, styled by CSS (`tiby312/poloto-project:README.md`). Tiny: 1 dependency (`tagu`).
- **Fit:** a neat SVG line plotter, but no PNG and no timeline or flamegraph. Single maintainer.

### charts-rs (top pure-Rust candidate for lines and timelines)
- **Version:** 2.6.1, released 2026-12-09. MSRV 1.88. Apache-2.0.
- **Contributors:** 568 commits by one author (vicanso) and 3 by another.
- **Chart types (README:164-170, 193):**
  - 31 chart types, including line, bar, heatmap, candlestick, treemap, sunburst, gantt and timeline.
  - Axes support categories, values, time and log scales.
  - `MultiChart` stacks several charts on one canvas.
  - Gantt: tasks with progress and milestones, on a time or numeric axis (`docs/guide.md:590-615`).
  - It also renders Mermaid, DOT, D2 and other diagram languages.
- **Time axes:** `x_axis_type: "time"` takes unix seconds or date strings (`docs/json.md:96`).
- **Outputs:** SVG, PNG, JPEG, WebP, AVIF. PNG goes via an optional `resvg` dependency. You can add fonts (`add_font_files`).
- **Input:** a typed API or ECharts-like JSON.
- **Latency (self-reported, M4 Pro, 600×400):** line chart of 2 series × 100 points is 33.8 µs for SVG and 2.5 ms for PNG (`vicanso/charts-rs:README.md:219-240`). These are the author's numbers.
- **Flamegraph:** none found in the chart list.
- **Fit:** closest to a "JSON spec in, PNG out in milliseconds" prototype, but with a single-maintainer bus factor.

### kuva
- **Version:** 0.6.0, released 2026-10-15, 907 stars, created 2026-02-28. MSRV 1.87 (PDF output needs 1.92).
- **Features:**
  - 64 plot types, including Gantt, treemap, sunburst and waterfall.
  - `DateTimeAxis` with `strftime` formats takes Unix timestamps as `f64`.
  - Output is SVG by default; PNG (pure-Rust `fontdue`) and PDF are opt-in.
  - `--terminal` mode draws with braille characters and ANSI colour only, with no kitty, iTerm2 or sixel images.
- **Flamegraph:** not listed in the docs.
- **Latency:** the author reports roughly 0.26 ms (SVG, 1k-point line) on AMD64 Linux.
- **Disclosure:** the README discloses that the code was "heavily assisted" by Claude (`Psy-Fer/kuva:README.md:137-141`).

### charton
- **Version and activity:** 0.9.3, released 2026-12-12; 460 stars; created 2025-12-19. Apache-2.0. Very active, with a release roughly every two weeks.
- **What it is:** a layered, declarative, Altair-like Rust plotting engine. It accepts Polars DataFrames and has its own `Dataset`. SVG is the default; opt-in features are `png`, `pdf`, `wgpu`, `arrow` and `terminal`.
- **Time axes:** a "Temporal Engine" keeps timestamps in integer nanoseconds and picks adaptive date ticks (`docs/src/engine/temporal.md`).
- **Marks:**
  - point, line (one per colour group, gaps for missing values), path, polygon, bar, area, tick and rect.
  - Floating bars via `Y2`, used for candlestick and waterfall.
  - Faceting and a composition layer for several views on one page.
- **No flamegraph or Gantt mark documented.** Whether `rect` or `Y2` bars can do a Gantt/state-timeline is unverified.
- **Shell integration (README:84-90; CLI README:424-478, 480-496):**
  - The `charton` CLI and `nu_plugin_charton` plugin.
  - `--inline [text|kitty|iterm2|sixel|halfblock]`.
  - Prebuilt macOS Apple Silicon and Windows x64 binaries.
- **Fonts:** it bundles Inter; the SVG and WGPU backends delegate font selection to an external renderer.

### Other newer crates
- **ggplot-rs** 0.75.0: grammar of graphics on plotters or its own SVG backend. 13 stars.
- **dataviz** 1.0.0: "120+ chart types", live window, HTML, GIF, terminal, and a Gantt chart. 37 stars; the claims are unverified.
- **fulgur-chart** 0.13.2: Chart.js JSON to SVG/PNG. 3 stars.
- **Mermaid renderers** (`merman`, `mermaid-rs-renderer`, `mermaid-svg`): pure Rust, with date-based Gantt. They suit pipeline diagrams more than device-downtime data.

### inferno (flamegraphs)
- **Version:** 0.12.8, released 2026-07-18. License is CDDL-1.0, not MIT. Pure Rust, small dependency list.
- **Capabilities:**
  - Library functions `from_lines`, `from_reader` and `from_readers` take collapsed stacks like `a;b;c 12` and write SVG.
  - `Direction::Inverted` gives an icicle layout.
  - `flame_chart: bool` produces a time-ordered chart without merging stacks.
  - Options for `font_type`, `font_size`, `min_width`, palette and `title` (`jonhoo/inferno:src/flamegraph/mod.rs:97-260,338-348`).
  - It ships collapsers for macOS: `inferno-collapse-xctrace`, `inferno-collapse-sample` and `inferno-collapse-dtrace` (`Cargo.toml:60-100`).
- **Not verified:** that inferno's SVG rasterizes cleanly in resvg. The default font is Verdana, but nothing confirms the font resolves; the JS/CSS interactivity in the SVG will be ignored.

### resvg / tiny-skia (rasterizer)
- **Versions:** resvg 0.51.0 (2026-12-07), MSRV 1.89. tiny-skia 0.12.0 (2026-02-02), with a commit on 2026-12-13.
- **0.51.0 breaking changes:**
  - Filters now use `filtra`.
  - Fonts load through a `FontResolver` trait instead of `fontdb` fields on `Options`.
  - `Tree::from_data` takes a new `Resolvers` argument (`linebender/resvg:CHANGELOG.md`, 0.51.0 entry).
  - The API has changed in three consecutive monthly releases, so pin the version.
  - charming uses resvg 0.46, charts-rs 0.50 and vl-convert 0.45.
- **Fonts on macOS:** `fontdb` loads `/Library/Fonts`, `/System/Library/Fonts`, `/Network/Library/Fonts` and `~/Library/Fonts` (`RazrFalcon/fontdb:src/lib.rs:426-451`). resvg has no native text rendering (`linebender/resvg:README.md:77`), so pick explicit font families or bundle a font.
- **Size:** the resvg CLI is under 5 MB (README:44). Text support adds about 400 KiB (`crates/resvg/Cargo.toml:43`). tiny-skia adds about 200 KiB (`tiny-skia README:42`).
- **Speed:** tiny-skia is 100–300% slower than Skia on ARM (README:46), but charts-rs measures about 1–2.5 ms per chart.
- **Output format:** a `Pixmap` holds premultiplied RGBA (`linebender/tiny-skia:src/pixmap.rs:26`). Kitty `f=32` expects non-premultiplied RGBA, so demultiply or encode PNG.
- **Platforms:** works on Windows and macOS, no system libraries.

## 2. Declarative specs: Vega-Lite vs ECharts option JSON

| | Vega-Lite | ECharts |
|---|---|---|
| Latest | Vega-Lite 6.5.0 (2026-10-08), Vega 6.4.2 (2026-12-10) | ECharts 6.1.0 (2026-05-19) |
| Time axis | `type: temporal`, built in | `type: 'time'` axis |
| Line, multi-series | colour/`detail` encodings, layers | multiple series |
| Gantt / state timeline | official Gantt example: `bar` with `x`, `x2`, and `y` as the task | `custom-gantt-flight` example (custom series) |
| Flamegraph / icicle | no built-in. Possible as `rect` marks (`x`, `x2`, `y`, `y2`) once you compute the layout in Nushell. Vega has sunburst and treemap examples only | official `flame-graph.ts` custom-series example (~250 lines) |
| Several charts / dashboard | `hconcat`, `vconcat`, `facet`, `repeat` | multiple `grid` and axes in one option |
| PNG without a browser | `vl-convert` (V8) | `charming` `ssr-raster` (V8 + resvg) |
| HTML / browser | vega-embed; `vl-convert` can emit HTML | `HtmlRenderer` |
| Live update in browser | Vega view streaming API | `setOption` |

- **Spec from table heuristics (my assessment).** The heuristic is simple: a temporal column becomes x, numeric columns become y, and a string column becomes colour.
  - It maps naturally to Vega-Lite's field-type encoding model.
  - ECharts needs more explicit series assembly.
  - A custom Rust chart model is simplest for flamegraph and timeline, because both reduce to rectangles with computed positions.
- **Same spec for PNG and HTML.** This works for both, but only via V8 for the PNG half.
- **Per-chart latency** has no published figures (see vl-convert above).
- **Live updates.** In the terminal, "live" means re-rendering and re-sending a frame to the same kitty image id; I did not verify this.
  - It is feasible for the pure-Rust paths at millisecond cost.
  - Through V8 it is feasible only with a warm persistent runtime (`ImageRenderer` or `vl-convert serve`).
  - It is impractical with per-frame browser launches.
  - In the browser, both spec systems support incremental updates natively.

## 3. Non-Rust options

| Option | Version (date) | Facts | Tradeoffs |
|---|---|---|---|
| matplotlib | 3.11.2 (2026-09-11) | requires Python ≥ 3.11; system Python here is 3.9.6 | Startup and import time are my estimate of 0.3–0.8 s (unverified); first run builds a font cache. The classic look needs styling, and it can do timelines via `broken_barh` (from memory). |
| Plotly + Kaleido | plotly 7.2.0 (2026-11-24); kaleido 1.5.2 (2026-11-18) | Kaleido 1.x requires Chrome and no longer bundles it (`plotly/Kaleido:README.md:21-46`). Each `write_image` launches a Chrome instance unless you reuse one via `start_sync_server()` (README:127-149). | Good look and interactivity, heavy startup |
| gnuplot | 6.0.6 (Homebrew) | has `kittygd`, `kittycairo` and sixel terminals (gnuplot 6.0 docs) | Fast C binary (no benchmark run). Strong time-axis support (from memory). Dated default look. |
| Observable Plot | 0.6.19 (2026-11-05) | SSR via the `document` option plus a DOM implementation (`observablehq/plot:docs/getting-started.md:128`); linkedom 0.18.15 or jsdom 31.3.0 | needs Node or Deno; SVG only, rasterize with resvg; no flamegraph |
| D3 | 7.9.2 | needs a DOM too | full control, so also hand-built flame and Gantt; more code |
| Typst + lilaq | typst 0.15.1 (Homebrew) | lilaq has datetime support (docs) | Rust-embeddable compiler (kuva links `typst` for math) but exploratory for this use. |

## 4. Flamegraph / icicle / timeline support by candidate

| Candidate | Flamegraph / icicle | Timeline / Gantt |
|---|---|---|
| inferno | built in (`Direction::Inverted`, `flame_chart`) | no |
| charts-rs | not found | built in `gantt` and `timeline` |
| kuva | not found; has treemap and sunburst | built in `GanttPlot` |
| charton | not documented | floating bars (`Y2`) may work (unverified) |
| plotters | custom rectangles | custom rectangles |
| charming (ECharts) | custom series, official example | custom series, official example |
| vl-convert (Vega-Lite) | custom `rect` marks | Gantt via `x`/`x2` |
| plotly.rs | `Icicle` trace only in unreleased main | not checked |
| egui_plot | not feasible out of the box | no built-in timeline |
| poloto | not feasible | not feasible |

## 5. Comparison table

Latency labels: **V** = vendor-reported, **E** = my estimate (unverified).

| Library | Language | Line / time series | Flamegraph-like | Timeline | PNG | SVG | HTML / interactive | Est. render latency | Deps / binary size | Maintenance (last release) |
|---|---|---|---|---|---|---|---|---|---|---|
| plotters 0.3.7 | Rust | yes (chrono axes) | custom | custom | yes | yes | WASM canvas | E: ~10–50 ms | light (font-kit on macOS) | stagnant (2024-09-08) |
| charming 0.7.0 | Rust + embedded JS | yes | custom (official example) | custom (official example) | yes (V8 + resvg) | yes | yes (HTML) | E: first ~0.1–0.5 s, warm ~10–50 ms | V8 (tens of MB) | active (2026-12-10) |
| plotly.rs 0.14.1 | Rust + browser | yes | `Icicle` unreleased | no | via Chrome WebDriver | via Chrome | yes | E: ~1 s+ startup; reuse exporter | needs Chrome + driver | active (2026-02-15) |
| vl-convert 1.9.0 / 2.0.0-rc7 | Rust + embedded JS | yes | custom `rect` | yes (Gantt) | yes | yes | yes (HTML) | E: first ~0.3–1 s, warm tens of ms | 44 MB CLI (zip) | active; 2.0 still RC (2026-09-14) |
| egui_plot 0.39.0 | Rust | yes (no time axis) | no | no | no (window) | no | window | n/a | egui stack | active (2026-12-01) |
| poloto 19.2.0 | Rust | yes (with `poloto-chrono`) | no | no | no | yes | CSS-styled SVG | E: <1 ms | 1 dep | revived (2026-11-25) |
| charts-rs 2.6.1 | Rust | yes (time scale, multi-series) | not found | gantt + timeline | yes (resvg) | yes | tooltips in SVG | V: 1–2.5 ms PNG | resvg optional | very active, 1 main author (2026-12-09) |
| kuva 0.6.0 | Rust | yes (`DateTimeAxis`) | no | gantt | yes (opt-in) | yes | SVG interactivity | V: ~0.3 ms SVG | light | active, young (2026-10-15) |
| charton 0.9.3 | Rust | yes (best time model) | no | unverified | yes (opt-in) | yes | wasm, egui | E: ms (CPU) | light | very active, young (2026-12-12) |
| inferno 0.12.8 | Rust | no | yes (SVG) | `flame_chart` | via resvg | yes | JS in SVG (browser) | E: tens of ms | light | active (2026-07-18) |
| resvg 0.51.0 | Rust | n/a | n/a | n/a | yes | n/a | n/a | V: 1–2.5 ms charts | <5 MB CLI | very active (2026-12-07) |
| matplotlib 3.11.2 | Python | yes | custom | custom | yes | yes | window | E: 0.3–0.8 s cold | Python ≥ 3.11 | active (2026-09-11) |
| Plotly + Kaleido 1.5.2 | Python + Chrome | yes | icicle trace | px.timeline | yes | yes | yes | E: ~1 s+; warm Chrome faster | needs Chrome | active (2026-11-18) |
| gnuplot 6.0.6 | C | yes (strong time) | no | custom | yes | yes | no | E: ms-tens of ms | Homebrew | stable |
| Observable Plot 0.6.19 | JS | yes | custom | `barX` | via resvg | yes | yes | E: ~0.15–0.3 s | Node/Deno + DOM | active (2026-11-05) |

## Candidates

### (a) Fast first prototype
1. **charts-rs for line, multi-series, time-axis, gantt and timeline.** It has PNG built in and ms-class latency (V), and both a typed API and a JSON form. Flamegraphs are not covered.
2. **inferno → resvg for the flamegraph.** Verify the font and CSS rendering early; it is the one unverified link.
3. **charton**, as a baseline to compare against and for its time-axis quality, or just shell out to its CLI for a first demo. Check whether its bars cover Gantt.

### (b) Long-term extensible path
1. **A small Rust chart model (series, axes, time scale, rectangles) that emits SVG, with `resvg` rasterizing to RGBA for the terminal.** Add a second emitter that writes a Vega-Lite or ECharts JSON spec for HTML, dashboards and reports.
   - **Why:** line, flame and timeline charts all reduce to polylines, rects and text, so you control the look and layout.
   - **Why:** it keeps the terminal path in pure Rust and ms-fast, and works on Windows (resvg and fontdb run on Windows; unverified end to end).
   - **Why:** the HTML/browser and live-update futures come from the Vega/ECharts side.
2. **Vega-Lite as the spec, rendered by `vl-convert`**, if you accept V8 weight. It gives the widest coverage of dashboards, HTML and reports from one spec, with a 44 MB binary and the 2.0 release-candidate churn.
3. **ECharts via `charming`**, where rich interactive HTML and the official flamegraph and Gantt examples matter most. Caveats: it requires Rust 1.98.1 (local is 1.95.0) and uses approximate text measurement in SSR.

`plotters` is not among the top picks: its release has been stagnant since 2024, though its API is fine for custom rect drawing.

## Prior art for Nushell

- **`charton`** has CLI and plugin integration, inline kitty/iTerm2/sixel, and a Nushell docs section. `nu_plugin_charton` 0.9.2 was published 2026-11-29.
- **`nu_plugin_plotters` 0.2.6+0.117.0** was published 2026-11-27 in `cptpiepmatz/nu-jupyter-kernel` (81 stars). It has `series`, `chart` and `draw` commands, and draws to SVG or in-terminal via iTerm, kitty or sixel (`crates/nu_plugin_plotters/README.md`). It builds on `plotters` 0.3.7.
- **`nu_plugin_render` 0.1.0** was published 2026-11-14 by fdncred. It draws tables as images via kitty or sixel, with PNG output, using `swash`, `fontdb`, `icy_sixel` and `png`. It is not a chart tool, but it shows the kitty/sixel output path inside a Nushell plugin.
- **Dead or old:** `nu_plugin_plot` (2023) and `nu_plugin_chart` (2022).

## Gaps and unverified

- No benchmark was run. All "E:" latency figures and "V" numbers are unverified. I found no published latency for vl-convert, charming or Kaleido.
- Not verified: inferno SVG through resvg (font and CSS), charton Gantt via floating bars, whether charts-rs exposes custom rects for flamegraphs, kuva or charts-rs on Windows, and charming on Windows.
- Not verified: egui_plot offscreen PNG rendering (I only saw `egui_kittest` in its dev-dependencies).
- Not verified: Vega-Lite or ECharts flamegraph from the Rust side (no end-to-end test), and the binary size of any Rust-with-V8 build (the Deno 78.7 MB and V8 ~40 MB static figures come from denoland/v8x).
- Gnuplot's and matplotlib's time-axis strengths, and gnuplot render latency, are from memory.
- "Look" and "default quality" ratings are subjective; I did not render or view any chart.

## Sources

Crates and registries
- https://crates.io/crates/plotters, https://crates.io/crates/charming, https://crates.io/crates/plotly, https://crates.io/crates/plotly_static, https://crates.io/crates/vl-convert-rs, https://crates.io/crates/egui_plot, https://crates.io/crates/poloto, https://crates.io/crates/charts-rs, https://crates.io/crates/kuva, https://crates.io/crates/charton, https://crates.io/crates/inferno, https://crates.io/crates/resvg, https://crates.io/crates/tiny-skia
- https://crates.io/crates/nu_plugin_render, https://crates.io/crates/nu_plugin_plotters, https://crates.io/crates/nu_plugin_charton
- https://pypi.org/project/matplotlib/, https://pypi.org/project/kaleido/, https://pypi.org/project/plotly/
- https://www.npmjs.com/package/@observablehq/plot, https://www.npmjs.com/package/vega-lite

Repos and docs
- https://github.com/plotters-rs/plotters (issue #702, #538; `plotters/Cargo.toml`)
- https://github.com/yuankunzhang/charming (README, `charming/Cargo.toml`, `charming/src/renderer/image_renderer.rs`)
- https://github.com/ecomfe/zrender/blob/master/src/core/platform.ts
- https://github.com/plotly/plotly.rs and https://github.com/plotly/Kaleido
- https://github.com/vega/vl-convert (README, PR #242, release assets)
- https://github.com/emilk/egui_plot (`ECOSYSTEM.md`, `WELCOME_CONTRIBUTIONS.md`)
- https://github.com/tiby312/poloto-project
- https://github.com/vicanso/charts-rs (README, `docs/guide.md`, `docs/json.md`)
- https://github.com/Psy-Fer/kuva (README, `docs/src/benchmarks.md`)
- https://github.com/wangjiawen2013/charton (README, `charton-cli/README.md`, `docs/src/grammar/marks.md`)
- https://github.com/jonhoo/inferno (`src/flamegraph/mod.rs`, `Cargo.toml`)
- https://github.com/linebender/resvg (README, CHANGELOG), https://github.com/linebender/tiny-skia, https://github.com/RazrFalcon/fontdb, https://github.com/servo/font-kit
- https://github.com/fdncred/nu_plugin_render, https://github.com/cptpiepmatz/nu-jupyter-kernel
- https://github.com/apache/echarts-examples (gh-pages: `public/examples/ts/flame-graph.ts`, `custom-gantt-flight.js`)
- https://echarts.apache.org/handbook/en/how-to/cross-platform/server/
- https://vega.github.io/vega-lite-v4/examples/bar_gantt.html (Gantt example)
- https://www.gnuplot.info/docs_6.0/loc496.html (`kittygd`/`kittycairo` terminals)
- https://lilaq.org/docs/tutorials/datetime
- https://github.com/denoland/v8x (Deno/V8 size figures)
