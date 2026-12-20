# Typesetting: Typst as a library

Could `render` draw its charts by typesetting them: embedding the Typst
compiler as a Rust library, with a chart package such as lilaq or cetz-plot,
or with our own marks in a Typst template? This report checks Typst and its
chart packages at their current versions, and notes other layout engines
usable as a library. Written on 2026-12-19 and 20. Versions and dates come
from the crates.io API, GitHub releases and the Typst Universe index that
day. A small Rust program embedded Typst and drew the CI timeline and line
charts; it was built outside the repo and not kept.

## Summary

- **Typst itself is fast; lilaq and cetz-plot aren't.** Typst compiles a line
  of text to PNG in 5 ms. With the marks placed by a plain Typst template, the
  1,363-bar timeline took 28 ms from start to PNG, against 30 ms for `render`
  today. Through lilaq it took 245 ms, and a 50,000-point line took 1.5 s.
  cetz-plot took 0.35 s CPU for just 1,000 points.
- **It's big:** linking Typst, its PNG and SVG output and lilaq into `render`
  took the program from 5.6 MB to 40.2 MB stripped. PDF output adds 2.7 MB.
  Fat LTO with `opt-level = "s"` gets the experiment down to 22.9 MB. Typst's
  library has no cargo features to leave out bibliographies, plugins or syntax
  highlighting.
- **Layout is its real strength.** `grid`, `measure` and `layout(size => …)`
  made a 2×2 dashboard switch to one column at a narrower width. They also let
  a legend and a long warning wrap like any paragraph, and sized the label
  column from the widest lane name, with no arithmetic of ours.
- **Live frames work while the process stays open.** Typst's memoization
  (comemo) keeps lilaq loaded between frames. A changed frame took 16 ms with a
  plain template and 98 ms with lilaq. Passing the data through `sys.inputs`
  instead of a file throws that cache away: 252 ms per frame with lilaq.
- **lilaq would replace about half of our drawing code:** axes, number ticks,
  legends, titles, and fitting the plot area to its labels. It has no time
  zones, since Typst's datetimes have none, no lanes, no flame chart, and no
  minimum bar width. Bars shorter than a pixel vanished until a hairline stroke
  was added.
- **No interaction, and no sharper text in VS Code.** Typst makes static PDF,
  SVG and PNG. Its text is shaped with rustybuzz and rasterized without
  hinting, like resvg's, and its SVG draws text as outlines, not `<text>`.
- **It builds with Nix as is.** `render` with Typst linked in built with the
  repo's flake on macOS, once the Typst packages were vendored in the source
  tree. All Typst crates are Apache-2.0; cetz and cetz-plot are LGPL-3.0.

## Versions and maintenance

| Project | Version (date) | License | Notes |
|---|---|---|---|
| typst, typst-library, typst-layout, typst-render, typst-svg, typst-pdf, typst-html, typst-kit | 0.15.1 (2026-07-17) | Apache-2.0 | Minimum Rust 1.92. Releases: 0.13 (Feb 2025), 0.14 (Oct 2025), 0.15 (Jun 2026). Commits on main to 2026-12-11; 58k stars, 1,397 open issues. Each minor release changes the Rust API: 0.15 replaced `FileId::new(package, vpath)` with `RootedPath` and `VirtualRoot`. |
| [typst-as-lib](https://github.com/Relacibo/typst-as-lib) | 0.18.0 (2026-11-17) | MIT | A wrapper with a builder, static file resolvers and `sys.inputs` from Rust values. Package downloads are behind an optional feature. 131 stars. |
| [typst-bake](https://github.com/elgar328/typst-bake) | 0.3.1 (2026-11-12) | MIT OR Apache-2.0 | Embeds templates, fonts and packages, compressed with zstd. It fetches packages at build time, which a Nix build can't do. 22 stars. |
| [lilaq](https://github.com/lilaq-project/lilaq) | 0.7.0 (GitHub, 2026-12-17) | MIT | Typst Universe still has 0.6.0 (2026-03-14); the [0.7.0 pull request](https://github.com/typst/packages/pulls?q=lilaq%3A0.7.0) was open on 2026-12-19. One author wrote 402 commits; the next contributor has 3. 896 stars, 21 open issues. Each minor release has breaking changes; 0.7.0 changed default colors and legend order. |
| lilaq's dependencies | elembic 1.1.1, tiptoe 0.4.0, zero 0.7.1, komet 0.3.0 | MIT, or MIT OR Apache-2.0 | komet holds a 215 KB WebAssembly plugin, loaded only by violin and contour plots. |
| [cetz](https://github.com/cetz-package/cetz) | 0.5.3 (2026-10-19) | LGPL-3.0-or-later | One main author (652 commits). 1.9k stars, 79 open issues. |
| [cetz-plot](https://github.com/cetz-package/cetz-plot) | 0.1.4 (2026-05-25) | LGPL-3.0-or-later | Imports cetz 0.5.2 and oxifmt 1.0.0. No release or commit since May. 62 open issues. No datetime support in its source. |

nixpkgs has typst 0.15.1. The
[earlier chart-library survey](../../2026-12-13-charts-in-nushell/reports/chart-libraries.md)
listed Typst with lilaq as "exploratory". What's new since: lilaq 0.7.0, two
days old, and the measurements below.

## Embedding Typst

- **The `World` trait is small.** Seven methods: the standard library, the font
  book, the main file, `source` and `file` for reading files by ID, `font` by
  index, and `today`. The experiment's implementation was about 90 lines. It
  never touches the file system or the network: fonts, packages and data all
  come from memory.
- **Fonts: Inter only works, with one catch.** Embedding
  `assets/fonts/Inter-Regular.ttf` and nothing else, with no system font
  scan, worked for text. But math needs a font with a `MATH` table. lilaq
  formats tick numbers through the zero package in math mode, and cetz-plot
  puts tick labels in `$…$`, so both failed with "no font could be found".
  The fixes: `#zero.set-num(math: false)` for lilaq, and `x-format` and
  `y-format` functions for cetz-plot. Shipping a math font would be the other
  way.
- **Packages can be bundled offline.** A package is a folder of `.typ` files
  with a `typst.toml`, addressed as `@preview/name:version`. A 40-line build
  script embedded lilaq and its dependencies with `include_bytes!`, and the
  `World` answers their file IDs from memory. That's 833 KB of source without
  komet, or 1.06 MB with it; lilaq's doc comments are much of it. For Nix,
  the files must be vendored in the repo, since the build has no network.
- **Data goes in best as a file.** The template reads `json("/data.json")`,
  a file the `World` serves from memory and swaps for each frame. Putting the
  data in `sys.inputs` changes the standard library itself, which discards
  everything comemo cached, including the loaded lilaq. typst-as-lib's
  `compile_with_input` works that way.
- **Typst content can't easily be built from Rust.** Elements such as
  `RectElem` are public, but `typst::compile` starts from a source file, so
  content made in Rust would still enter through `sys.inputs`. Their API
  changes with each release. Generating Typst source, or a fixed template
  plus JSON, is the practical route. Not tried.

## The experiment

A Rust program embedded typst, typst-layout, typst-render and typst-svg 0.15.1,
optionally typst-pdf, plus lilaq 0.7.0 from its GitHub tag, its dependencies
and cetz-plot 0.1.4 from packages.typst.org, and Inter. It read the plan that
`render timeline tests/fixtures/synthetic/ci-runs.json --plan` printed at
29090be. It turned the plan into bars per color key and y positions per lane
row, plus weekly ticks labeled in Rust. The line charts used a seeded random
walk. Pages were 800 pt wide, rendered at 2 pixels per point, so 1,600 px, as
`render` does today. It was built in release with the dev shell's rustc 1.99.1
on Apple silicon.

Other agents' builds kept the load average between 30 and 270 on this
10-core Mac. Times marked "wall" were measured with hyperfine 10 runs (5 for
line charts) when the load was 30 to 45. The rest are the process's CPU time,
which the load inflates far less: `render` today measured 20 ms CPU and 30 ms
wall for the same timeline.

### Timeline, 1,363 bars

| Variant | Start to PNG | Frame with changed data, same process |
|---|---|---|
| `render` today: plotters, resvg | 30 ms wall (25 ms best) | – |
| Plain Typst template | 28 ms wall; 25–29 ms CPU | 16 ms wall; 18–22 ms CPU |
| lilaq | 245 ms wall; 274 ms CPU | 98 ms wall; 124 ms CPU |
| lilaq, data in `sys.inputs` | 272 ms CPU | 252 ms CPU |
| Floor: one line of text, no package | 5 ms CPU | 1 ms CPU |
| Importing lilaq, drawing nothing | 96 ms CPU | 1 ms CPU |

- **The plain template** is about 50 lines of Typst. It draws a wrapping legend, lane
  labels in a column as wide as the widest name (`measure`), bars as `place`d
  `rect`s at least 1 pt wide, grid lines, tick labels, and a warning that
  wraps. It looked like today's chart.
- **lilaq's version** used `hbar` with `base` set to each bar's start, one call
  per color key for the legend, lane names as manual y ticks, and our tick
  labels. It needed a 0.5 pt stroke for runs shorter than a pixel to show at
  all. The stroke tripled the time to rasterize, from about 9 to 26 ms.
- **Where the time goes:** Typst's own work is small. lilaq costs about 90 ms
  to load in each new process, because Typst can't cache evaluated packages
  across processes, then about 150 ms to evaluate the diagram. Rasterizing took
  3–4 ms and PNG encoding 5–10 ms for the plain template; today's resvg step
  takes 17–22 ms.
- **PDF** took 3 ms (23–32 KB). SVG took 1–2 ms, but came out 225 KB with the
  plain template and 387 KB with lilaq, against 124 KB today, because Typst
  writes each glyph as an outline instead of `<text>`.

### Line chart, one series

| Points | lilaq, cold | lilaq, frame | Plain Typst, cold | Plain Typst, frame | cetz-plot |
|---|---|---|---|---|---|
| 1,000 | 294 ms CPU | 95 ms CPU | 19 ms CPU | 13 ms CPU | 355 ms cold, 226 ms frame, CPU |
| 5,000 | 334 ms wall | 155 ms wall | 38 ms wall | 26 ms wall | 38 s wall at load 200; not repeated |
| 50,000 | 1,452 ms wall | 1,609 ms CPU | 185 ms wall | 186 ms CPU | – |

The plain template drew one `curve` through all the points. The
[earlier bakeoff](../../2026-12-13-charts-in-nushell/spikes/bakeoff/RESULTS.md)
had plotters drawing 50,000 points in 127 ms through its bitmap backend.
Downsampling to about two points per pixel column in Rust would keep lilaq
near its 1,000-point time.

### Dashboard

Four lilaq line charts of 500 points each in a `grid` inside
`layout(size => …)`, with two columns when the width is over 500 pt and one
below. The same template gave two columns at 800 pt and one at 420 pt. Each
plot area shrank to fit its own tick labels. It took 317 ms wall inside the
process to PNG, and 147 ms for a frame with changed data.

### Size

| Build | Size | Stripped |
|---|---|---|
| `render` at 29090be | 7.0 MB | 5.6 MB |
| `render` with typst, typst-render, typst-svg and lilaq linked in | 51.1 MB | 40.2 MB (+34.6 MB) |
| The experiment alone: Typst, PNG, SVG, lilaq, Inter | 45.6 MB | 35.8 MB |
| The same with typst-pdf | 48.9 MB | 38.5 MB (+2.7 MB) |
| The experiment with fat LTO, one codegen unit, `opt-level = "s"`, `panic = "abort"` | – | 22.9 MB |

- **Crates:** `render`'s lockfile went from 136 packages to 351.
- **Where it goes:** cargo-bloat 0.12.1 put 17.9 MiB in code. typst_library is
  4.5 MiB of that. Bibliographies (hayagriva, citationberg) take 2 MiB.
  WebAssembly plugins (wasmi, wasmparser) take 1.1 MiB, and reading PDF images
  (hayro) about 1.3 MiB. Another 10.6 MB is constant data: the embedded packages
  and Inter (1.5 MB), Unicode segmentation data, CSL citation styles, syntax definitions for code blocks,
  and hyphenation patterns. typst-library declares no cargo features, so none
  of it can be left out.
- **Duplicates:** typst-render 0.15.1 depends on resvg 0.47 and tiny-skia 0.12,
  while `render` uses resvg 0.51. Both copies stay unless Typst replaces resvg
  entirely.
- **With LTO, `render` would probably be about 25 MB:** the 22.9 MB is the experiment
  alone; `render`'s own code would add a few MB.
- **The small profile cost speed:** compiling was about the same, but
  rasterizing and PNG encoding were 2–3 times slower, so the plain timeline
  took 35 ms CPU to PNG instead of 25 ms.

### Building with Nix

A copy of the repo at 29090be, with Typst linked in, the packages under
`assets/`, and the build script moved under `src/`, built with
`nix build path:…#render` using the repo's flake and pinned nixpkgs on
aarch64-darwin. It took 3.5 minutes, and the result drew the timeline. The
only C code is psm, through stacker, which Typst uses to grow its stack; its
build script needs the C compiler that nixpkgs' stdenv provides. Linux wasn't
tried; nixpkgs packages typst 0.15.1 for Linux too.

## The options

### Typst with lilaq

lilaq 0.7.0 is a Matplotlib-like plotting package. It has `plot`, `scatter`,
`bar` and `hbar` (with a `base` per bar, so bars can start anywhere), `rect`,
`place`, `fill-between`, `stem`, `boxplot`, `violin`, `contour`, `colormesh`
and `quiver`. It has legends, with columns new in 0.7, themes, color cycles,
twin axes, and number and datetime tick locators. A `diagram` whose width is
a ratio fits its axes, labels and title inside that width.

- **What it would replace:** axes, number ticks and labels, the legend, the
  title, grid lines, the left margin from the widest label, and the right
  edge pulled in for the last tick label: about half of the ~1,840 lines.
- **What we'd still write:** lanes and their rows, the minimum bar width, tick
  labels in the local time zone from `kit/zone`, the flame chart (lilaq has
  no stacked-frame plot or labels fitted inside bars), our palettes and
  dark theme, and warnings. Plus a template per chart and the Rust that
  turns a plan into its data.
- **Time zones:** Typst's `datetime` has no time zone or offset, so neither
  do lilaq's date ticks. The experiment passed tick positions and labels
  from Rust, which also keeps today's handling of skipped days and "PDT/PST".

| For | Against | Verdict |
|---|---|---|
| Good axes and legends without our code; label-fitting layout; PDF, SVG and PNG from one document; MIT; active | 245 ms for the timeline and 1.5 s for 50,000 points, against 30 ms; about 90 ms of that just loading it, in every process; 100–150 ms frames; no time zones, lanes, flame chart or minimum bar width; one author, breaking changes each release; +35 MB | Too slow for `render`'s start-to-picture goal, and it does less than half the work. A variant in the plain-Typst spike at most. |

### Typst with cetz-plot

cetz is a TikZ-like canvas written in Typst; cetz-plot adds plots and charts
on it.

| For | Against | Verdict |
|---|---|---|
| Flexible canvas; bar, line, box and pie charts | 0.35 s CPU for 1,000 points, 38 s wall for 5,000 under load; no datetime axis; LGPL-3.0, whose terms for code embedded in a binary need care; cetz-plot quiet since May | No. |

### Plain Typst: Typst for text, layout and output, our marks

The template places our marks with `place`, `rect`, `line` and `curve`, and
leaves the rest to Typst: shaping and measuring text, wrapping, `grid` and
`stack` with `auto` and `1fr` tracks, `measure`, `layout`, and writing PNG,
SVG and PDF.

- **What it would replace:** `src/kit/svg/` (the canvas, the font and the PNG
  step, ~320 lines), measuring text with ab_glyph, and the hand arithmetic for
  margins, the legend's wrapping, and warnings. It would also replace plotters
  and resvg.
- **What we'd still write:** axes, ticks, legend entries and marks, now as
  Typst templates instead of Rust: a rewrite of `src/draw/` and the charts'
  `draw.rs`, not a port. Typst has no "…" truncation either; it would take a
  `measure` loop.
- **The architecture:** `Chart::draw` would return a Typst document, or its
  PNG and SVG, instead of an SVG string. That's the `draw_typst.rs` the
  [source layout RFC](../../../rfc/2026-12-19-source-layout/README.md#room-for-later)
  left room for. A template can read `render <chart> --plan` output directly,
  so templates could be written and previewed with the Typst CLI alone.
- **Live charts:** 16–26 ms per frame for the timeline and a 5,000-point line,
  so 40–60 frames a second, if the process stays open and calls
  `comemo::evict` each frame.

| For | Against | Verdict |
|---|---|---|
| As fast as today (28 vs 30 ms); real layout for dashboards, legends and warnings; PDF in 3 ms; one engine for PNG, SVG and PDF; large, funded, active project; Apache-2.0 | +30–35 MB, the biggest cost of anything here; we still write axes, ticks and marks, in a second language; Typst's Rust API breaks each minor release; text no sharper; no interaction | The one Typst option worth a spike, if Max will accept a program of about 25–40 MB. |

### Other layout engines usable as a library

| Engine | Version (date) | What it is | Verdict |
|---|---|---|---|
| [takumi](https://github.com/kane50613/takumi) | 2.23.2 (2026-12-12) | Lays out HTML, CSS or node trees (block, inline, flexbox, grid, table, ported from Chromium's Blink), shapes text with HarfRust and Skrifa, and writes PNG, WebP, SVG or PDF. MIT OR Apache-2.0, 3.3k stars, active. | Not measured. A lighter "layout and text, our marks" engine than Typst, and worth comparing with taffy and parley in the own-drawing family. |
| [Blitz](https://github.com/dioxuslabs/blitz) | 0.3.0-beta.8 (2026-12-17); 0.2.x stable | An HTML and CSS engine (Stylo, Taffy, Parley) painted with vello or vello_cpu. | Not measured. Belongs with the web family, as a browser-free page. |
| [Tectonic](https://github.com/tectonic-typesetting/tectonic) | 0.17.0 (2026-07-27) | TeX as a library; pgfplots would draw charts. | No: TeX and pgfplots are slower and larger still. |

## Against what we want from a renderer

| Goal | Plain Typst | Typst with lilaq |
|---|---|---|
| 1. Static images | PNG, SVG, PDF | PNG, SVG, PDF |
| 2. Streaming | 16–26 ms frames | 98–155 ms frames |
| 3. Layouts | Yes: `grid`, `measure`, `layout` | Yes, and it fits each plot to its labels |
| 4. Interaction | None | None |
| 5. Crisp text | No change | No change |
| 6. Size | +30–35 MB stripped; 22.9 MB with LTO | The same |
| 7. Practical | As fast as today; builds with Nix; Apache-2.0; API breaks yearly; a rewrite of the drawing code | 8–40 times slower; one-author package |
| 8. Architecture | A template per chart reading the plan | The same |

## Verdict

| Option | For | Against | Verdict |
|---|---|---|---|
| Plain Typst | Today's speed with real layout; PNG, SVG and PDF from one document | +30–35 MB; axes and marks still ours, in Typst | Spike it, if the size is acceptable |
| Typst with lilaq | Axes and legends done for us | 8–40× slower; no time zones, lanes or flame chart; +35 MB | Only as a variant inside the plain-Typst spike |
| Typst with cetz-plot | – | Seconds per chart; LGPL | No |
| typst-as-lib, typst-bake | Less setup code | Data through `sys.inputs` defeats caching; typst-bake downloads packages at build time | No: our own `World` is about 90 lines |
| takumi | Flexbox and grid layout, text and output in one crate | Not measured; no charts | Look at it with the own-drawing family |

## For the bakeoff

Send **plain Typst** to the spikes, and only if Max accepts a program of
about 25–40 MB; if not, drop this family. Its spike should:

- **Draw the three bakeoff charts** from `--plan` output with a template per
  chart: the timeline with lanes, our local-time ticks from Rust, a minimum
  bar width, the legend and warnings; the 2×2 dashboard at two terminal
  widths through `layout`; and a live chart that redraws in place with kitty
  image ids.
- **Count the template lines** against the Rust they'd replace, including
  the dark theme and the flame chart's labels fitted inside bars.
- **Measure** start to PNG on all the fixtures, including a 100,000-row line
  chart with downsampling in Rust; frame time and memory over a few hundred
  frames with `comemo::evict`; and size with the release profile and with
  LTO.
- **Build** with `nix build` on Linux as well as macOS, and check it inline
  with `tools/term-harness` and `tools/iterm-capture.nu --one-by-one`.
- **Try lilaq for the line chart only,** with downsampled data, to see whether
  its axes are worth about 250 ms at start.

## What was checked, and how

- **Measured here:** every time, size and crate count above; that Inter alone
  breaks lilaq's and cetz-plot's tick labels; the cost of `sys.inputs`; the
  Nix build on aarch64-darwin. The versions used are those in the tables.
- **Read in the source:** the `World` trait, `RenderOptions` and the file ID
  API in typst 0.15.1; that Typst's `datetime` has no time zone; that
  typst-library has no features and pulls in hayagriva's CSL styles, which are
  CC BY-SA 3.0 and need attribution if shipped; typst-render's use of resvg
  0.47 and pixglyph; lilaq's `hbar` and tick code; cetz-plot's lack of
  datetime.
- **Taken from docs or READMEs, not tried:** typst-as-lib's and typst-bake's
  features; takumi's and Blitz's capabilities; that `layout` reports an
  infinite height on a page with `height: auto`.
- **Not checked:** a Linux build; how the images look in VS Code's terminal
  and iTerm2; whether LGPL-3.0 permits embedding cetz in an MIT binary; Typst
  content built from Rust.
