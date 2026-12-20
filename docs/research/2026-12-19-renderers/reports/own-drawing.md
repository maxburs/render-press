# Our own drawing on a better base

What should sit under `render`'s own drawing code instead of plotters' SVG
backend, and how should PNG, PDF and maybe a window come out of it? This
report covers writing SVG ourselves, drawing pixels with tiny-skia or
vello_cpu, one drawing API for several targets (anyrender and similar),
femtovg, skia-safe, PDF, and the text crates under them. Checked on
2026-12-19 against crates.io, docs.rs, GitHub and each crate's source, with
small experiments on an Apple M1 Max using the repo's dev shell (rustc
1.99.1) and the release build of `render` at commit 29090be. Layout engines
are another report's subject; here we only note how each option measures
text.

## Summary

- **Most of the time to PNG is compressing it, not drawing it.** Of the
  ~20 ms that PNG adds to a line chart, rasterizing takes 3.8 ms and the
  PNG encoder 14.9 ms. png's `Compression::Fast` encodes the same image in
  2.8 ms (1.3 ms for the timeline instead of 7.8 ms), for a file 2.3–2.7
  times bigger (75–191 KB). That's a few lines in `kit/svg/png()`, and helps
  whichever renderer we keep.
- **vello_cpu 0.5 rasterizes our charts 3–4 times faster than resvg or
  tiny-skia:** 1.2 ms against 3.8–5.1 ms at 1600 px wide, with the same
  picture (mean difference under 0.1 of 255). Text works through harfrust
  shaping and its glyph runs. It adds 1.0–1.2 MB to the program, and has
  had five breaking releases since July 2026.
- **Drawing directly with tiny-skia gains nothing over resvg** except the
  SVG parse (0.5–1.5 ms): resvg is tiny-skia, and our test drew identical
  pixels in the same time.
- **Writing SVG ourselves costs nothing in size.** xmlwriter is already
  compiled in through usvg, and plotters' SVG backend adds only 18 KB. Our
  own writer would take fractional coordinates and exact font sizes, so the
  2× drawing and the font-size correction in `kit/svg` would go.
- **Our canvas is small enough that every option keeps all ~1,840 lines of
  drawing code.** The draw code touches plotters only through `RGBColor` and
  the 7-method canvas. What changes is the canvas (272 lines) and the
  `Chart::draw` signature, which returns an SVG string today.
- **One display list, several writers, fits best.** If the draw code
  records our 6–7 shapes into a small serializable `Scene`, one writer turns
  it into SVG, another into pixels (resvg via SVG today, vello_cpu later),
  and later ones into PDF or a window. anyrender 0.16 offers this across
  vello, vello_cpu, vello_gpu, Skia and tiny-skia, but has no SVG or PDF
  writer and breaks its API about monthly.
- **PDF costs 2.7–4.6 MB.** krilla-svg 0.8.1 still uses usvg 0.47, so it
  duplicates resvg (+4.6 MB). krilla's unreleased main branch has moved to
  usvg 0.51 and still adds 3.0 MB, mostly font subsetting and image codecs.
  svg2pdf is unmaintained. PDF belongs behind a build feature.
- **skia-safe and femtovg don't fit.** Skia was smaller than expected
  (2.2 MB for raster, PNG and text on macOS; 3.2 MB with PDF), but it
  downloads prebuilt C++ at build time for some feature sets only, which
  Nix's sandbox forbids, so a Nix build compiles Skia from source. femtovg
  has no CPU renderer, so it can't make a PNG without a GPU context.

## Where today's time goes

`render` at 29090be, with hyperfine (30 runs, 3 warm-up), from start to file:

| Chart | SVG | PNG | PNG step |
|---|---|---|---|
| Line chart, `daily-users.csv` (PNG 1600×958) | 6.7 ms | 27.1 ms | 20.4 ms |
| Timeline, `ci-runs.json`, 1,363 rows (PNG 1600×638) | 8.6 ms | 25.2 ms | 16.6 ms |

A 300-line Rust program timed each step of the PNG step on those two SVGs,
written by `render`, with the same crates as `render` (resvg 0.51.0,
tiny-skia 0.12.0, png 0.18.1) plus vello_cpu 0.5.0, harfrust 0.16.2,
flate2 1.1.11 (miniz_oxide 0.9.1) and fdeflate 0.3.7. Each figure is the
fastest of 60 runs; medians were within 10%. Other agents were building on
the same machine, so earlier runs under heavy load were discarded.

| Step | Line chart | Timeline |
|---|---|---|
| usvg parse (text shaping and outlines in it) | 0.45 ms (0.35) | 1.47 ms (0.30) |
| resvg rasterizes at 2× | 3.78 ms | 5.07 ms |
| tiny-skia draws the same shapes directly | 3.83 ms, identical pixels | 5.05 ms, identical pixels |
| vello_cpu draws the same shapes, one thread | 1.17 ms | 1.20 ms |
| harfrust shapes every label (30 and 19 labels) | 0.10 ms | 0.07 ms |
| … plus vello_cpu glyph runs and render, text only | 0.47 ms | 0.40 ms |
| PNG as today (`encode_png`: copy, demultiply, `Balanced`) | 14.94 ms, 84 KB | 7.77 ms, 27 KB |

So the PNG encoder is 73% of the line chart's PNG step and 47% of the
timeline's; rasterizing is 19% and 31%.

**Encoders,** same pixels (base64 size, which is what kitty sends, in
brackets):

| Encoding | Line chart, 1600×958 | Timeline, 1600×638 |
|---|---|---|
| PNG `Balanced` (png's default; today) | 13.8 ms, 84 KB (112 KB) | 7.1 ms, 27 KB (37 KB) |
| PNG `High` | 30.8 ms, 84 KB | 13.0 ms, 27 KB |
| PNG `Fast` | 2.8 ms, 191 KB (254 KB) | 1.3 ms, 75 KB (100 KB) |
| PNG `Fast`, RGB (no alpha) | 2.2 ms, 176 KB | 1.0 ms, 68 KB |
| PNG `Fastest` | 1.2 ms, 413 KB | 0.6 ms, 147 KB |
| PNG `NoCompression` | 0.6 ms, 6.1 MB | 0.4 ms, 4.1 MB |
| raw RGBA, zlib level 1 (kitty `f=32,o=z`) | 2.1 ms, 142 KB (190 KB) | 1.7 ms, 125 KB (166 KB) |
| raw RGBA, zlib level 6 | 12.4 ms, 74 KB | 8.6 ms, 46 KB |
| raw RGBA, fdeflate | 3.1 ms, 2.6 MB | 2.3 ms, 1.8 MB |
| raw RGBA, uncompressed | –, 6.1 MB (8.2 MB) | –, 4.1 MB (5.4 MB) |

- **`Fast` is the setting for live frames and probably for inline images
  too.** png's docs say it uses "a specialized DEFLATE implementation tuned
  for PNG" ([docs](https://docs.rs/png/0.18.1/png/enum.Compression.html)).
  `High` takes twice as long as `Balanced` for no gain. Files written with
  `--out` can keep `Balanced`.
- **Raw pixels with zlib aren't worth it.** They're no faster or smaller
  than PNG `Fast`. xterm.js's kitty handler does inflate `o=z` with the
  browser's `DecompressionStream`
  ([source](https://github.com/xtermjs/xterm.js/blob/master/addons/addon-image/src/kitty/KittyGraphicsHandler.ts));
  we didn't check iTerm2.
- **Charts on the light theme are opaque,** so dropping alpha is lossless
  there: 15–20% less time and 3–10% fewer bytes. (Corrected in review: the
  dark and terminal themes leave the background transparent, so inline
  charts need alpha.) tiny-skia's `encode_png` also copies and
  demultiplies the whole image first (0.7–1.1 ms), which an encoder of our
  own can skip.
- **Frames a second.** Today's PNG step per frame is 14–19 ms. With `Fast`
  it's 7–8 ms (SVG parse, resvg, encode), and with vello_cpu about 2.5–4.5
  ms (shapes, text, encode), not counting planning and writing the SVG.
  Either is well past "several times a second"; the terminal is likely the
  limit.

**Program size.** Small programs that use each crate the way `render`
would, release build as `render` uses (no LTO), measured after `strip`:

| Program | Size | Added to resvg alone |
|---|---|---|
| Standard library only | 0.39 MB | |
| resvg 0.51: SVG to PNG with an embedded font, as `render` does | 3.11 MB | – |
| … + xmlwriter 0.1.0 writing SVG | 3.11 MB | +0.00 MB |
| … + plotters 0.3.7 SVG backend, as `render` uses it | 3.13 MB | +0.02 MB |
| … + parley 0.14, no system fonts | 3.71 MB | +0.59 MB |
| … + vello_cpu 0.5, `std`, `text`, `u8_pipeline` | 4.15 MB | +1.04 MB |
| … + vello_cpu 0.5, default features (adds PNG) | 4.27 MB | +1.16 MB |
| … + krilla 0.8.2 drawing directly, `simple-text` only | 5.78 MB | +2.66 MB |
| … + krilla and krilla-svg from git main (usvg 0.51) | 6.13 MB | +3.02 MB |
| … + krilla 0.8.2 and krilla-svg 0.8.1 (usvg 0.47) | 7.67 MB | +4.56 MB |
| tiny-skia 0.12 alone: shapes and PNG | 0.73 MB | (0.34 MB over std) |
| vello_cpu 0.5 alone: shapes, glyphs and PNG | 1.75 MB | (1.35 MB over std) |
| skia-safe 0.159 alone: shapes, text and PNG, macOS | 2.21 MB | (1.81 MB over std) |
| … + Skia's PDF backend | 3.18 MB | (2.79 MB over std) |

`render` itself is 7.0 MB, or 5.6 MB stripped. resvg is already more than
half of it, and brings tiny-skia, kurbo, harfrust, skrifa and xmlwriter with
it.

## Writing SVG ourselves

Today's canvas (`src/kit/svg/mod.rs`) wraps plotters' `SVGBackend`, which
just writes `<rect>`, `<line>`, `<polyline>`, `<circle>` and `<text>`.

- **What plotters costs us.** It takes whole numbers for coordinates and
  stroke widths, so the canvas draws at twice the size and sets the viewBox
  back. It writes font sizes 1.24 times smaller than asked: asked for 24 it
  wrote `font-size="19.35483870967742"`, which `plotters_size()` works
  around. It centers text with `dy="0.5ex"`, puts `opacity` on every element
  where `fill-opacity` would do, and its only other use in our code is
  `RGBColor`, a three-byte struct. plotters 0.3.7 (2024-09-08) is still the
  latest release.
- **What it gives us:** escaping, and 18 KB of code. Nothing else we use.
- **The candidates.** Plain `write!` into a `String`;
  [xmlwriter](https://crates.io/crates/xmlwriter) 0.1.0 (2019-08-12, MIT),
  which usvg 0.51 already depends on (`cargo tree -i xmlwriter`), so it's
  free; or the [svg](https://crates.io/crates/svg) crate 0.18.0
  (2024-09-27), which builds a document tree first, which we don't need.
  A writer for our seven shapes is about 100–150 lines either way, replacing
  the plotters calls, `plotters_size()`, and probably `dashes()`, since SVG
  has `stroke-dasharray`.
- **What our own writer would add:** coordinates in CSS pixels with
  decimals, so the SVG is the chart's real size; exact font sizes; text
  placed from the font's own metrics rather than `0.5ex`; `<g transform>` or
  nested `<svg>` to put several charts in one image; and `<title>` elements,
  which give hover tooltips for free when the SVG is opened in a browser.
- **PNG still comes from resvg,** which is very active: 0.50 (2026-11-11)
  and 0.51 (2026-12-07) moved it to harfrust 0.16, skrifa 0.50, a
  `FontResolver` trait and filtra for filters
  ([changelog](https://github.com/linebender/resvg/blob/main/CHANGELOG.md)).
  The SVG round trip costs 0.5–1.5 ms of parsing per frame.

## Drawing pixels with tiny-skia

[tiny-skia](https://github.com/linebender/tiny-skia) 0.12.0 (2026-02-02,
BSD-3-Clause) is already compiled in, as resvg's rasterizer.

- **Speed:** no better than resvg. Drawing the 153 and 1,437 shapes of our
  two charts straight into a tiny-skia `Pixmap` took 3.83 and 5.05 ms,
  against resvg's 3.78 and 5.07 ms, with identical pixels. resvg adds almost
  nothing on top.
- **Text** is the work: tiny-skia draws paths, not glyphs. We'd shape with
  harfrust (which the measuring pull request adopts anyway), get each glyph's
  outline from skrifa, turn it into a tiny-skia path, and fill it. That's
  what usvg does, in perhaps 60–80 lines of ours. Both crates are already in
  the program, but used directly they move fast: skrifa went from 0.40 to
  0.50 and harfrust from 0.5 to 0.16 during 2026. Through resvg, that churn
  is resvg's problem.
- **Maintenance:** quiet. One release in 2026 and a handful of commits
  since (latest 2026-12-13). Linebender's CPU work now goes into vello_cpu.
  It will be maintained as long as resvg uses it.
- **Verdict:** only worth it if we drop SVG as the step in between, and then
  vello_cpu is faster for the same work.

## vello_cpu (and vello_gpu)

[vello_cpu](https://crates.io/crates/vello_cpu) 0.5.0 (2026-12-07,
Apache-2.0 OR MIT, MSRV 1.89) is Linebender's CPU renderer, using "sparse
strips" and SIMD. [glifo](https://crates.io/crates/glifo) 0.6.0 does its
glyphs.

- **Versions:** 0.1.0 2026-07-29, 0.2.0 08-07, 0.3.0 10-02, 0.4.0 11-11,
  0.5.0 12-07: a breaking release about every month. The vello README calls
  it "the most mature choice" of its three renderers, and vello_gpu
  (formerly vello_hybrid, renamed in August 2026) the one meant to become
  "the primary renderer for production GPU use cases"
  ([README](https://github.com/linebender/vello)). Its docs list the
  limits: complex filters panic, the `Resources` lifecycle is awkward, and
  glyph caching is experimental
  ([docs](https://docs.rs/vello_cpu/0.5.0/vello_cpu/)).
- **Who uses it:** egui's `epaint` 0.38.1 depends on vello_cpu 0.4 outright,
  as do Servo's canvas and the hayro PDF renderer: 51 crates in all on
  crates.io, and 16.6 million downloads in 90 days.
- **Speed (measured):** 1.17 ms for the line chart and 1.20 ms for the
  timeline, single-threaded, against 3.8 and 5.1 ms for resvg; three to four
  times faster. Pixels differ from resvg's only at anti-aliased edges (mean
  0.09 of 255, at most 61). We couldn't time its multithreaded mode fairly
  on a loaded machine.
- **API:** a context you set state on, then `fill_path`, `stroke_path`,
  `fill_rect` with kurbo shapes and peniko colors, then `render` into a
  `Pixmap` of premultiplied RGBA. It reuses its buffers between frames.
  Our seven canvas methods map one-to-one, and kurbo's `Stroke` has dashes.
- **Text:** `glyph_run(font).font_size(s).hint(b).fill_glyphs(glyphs)` takes
  positioned glyph ids; shaping is ours. We shaped with harfrust 0.16 and
  drew every label of both charts in under 0.5 ms (picture checked). The
  same harfrust measures text, so measuring and drawing agree. glifo can
  hint glyphs with skrifa's autohinter, which might help text drawn at 1×.
- **Size:** +1.04 MB on top of resvg (+1.16 MB with its own PNG support),
  21 more crates, no duplicates of what resvg brings: it shares kurbo,
  skrifa 0.50, png and fearless_simd.
- **A window later:** vello_gpu 0.5.0 has the same shape of API on wgpu or
  WebGL2, and anyrender's softbuffer and pixels window renderers can show
  vello_cpu's pixels in a window without a GPU. Neither was tried here; the
  GPU report covers windows.
- **Build:** pure Rust, no system libraries; built in the dev shell on
  macOS. Not tried on Linux or with `nix build`.

## One drawing API for several targets

- **[anyrender](https://github.com/DioxusLabs/anyrender) 0.16.0**
  (2026-12-08, MIT OR Apache-2.0, 128 stars), from the Blitz project: a
  `PaintScene` trait (`fill`, `stroke`, `draw_glyphs`, layers, images, box
  shadows) over kurbo and peniko, with backends for vello, vello_cpu,
  vello_gpu, Skia and, since November, tiny-skia, plus window renderers.
  `anyrender_svg` reads SVG into a scene; nothing writes one. A third-party
  crate, pdfrum-anyrender 0.6.0 (2026-10, about 4,000 downloads), writes PDF.
  Releases 0.12 to 0.16 came between July and December 2026, each breaking.
  For our seven shapes, a trait of our own does the same job without the
  churn; anyrender becomes interesting if we add a window and want to switch
  between vello_cpu and vello_gpu.
- **[imaging](https://github.com/forest-rs/imaging) 0.0.3** (2026-12-14) is
  a newer take on the same idea, with recording, replay and backends for
  vello_cpu, tiny-skia, vello and vello_gpu. Too new to build on.
- **Our own display list.** The draw code could record a `Scene`: a list of
  our shapes in CSS pixels, with colors and text runs, serializable like the
  plans. Then:
  - an SVG writer makes files and snapshots (the snapshots in `tests/` are
    SVG text today);
  - resvg (via that SVG) or vello_cpu makes PNG;
  - krilla could make PDF, and a window or a browser page could draw the
    same list.

  `Chart::draw` would return a `Scene` instead of a `String`; plans don't
  change, and the renderer can be chosen by flag or build feature, as the
  source layout RFC left room for. Text measuring stays in one place
  (harfrust), which every backend except Skia and femtovg shares.
- **Could one drawing code make SVG, PNG and a GPU window?** Yes, either
  through our own scene with two or three small writers, or through Skia,
  which does all three plus PDF itself (below). No Rust-only library does
  SVG output and GPU drawing from one API today.

## femtovg

[femtovg](https://github.com/femtovg/femtovg) 0.29.1 (2026-12-05, MIT OR
Apache-2.0) is a NanoVG-style canvas.

- **No CPU renderer.** Its renderers are OpenGL (glow), wgpu, and a `Void`
  one for testing ([docs](https://docs.rs/femtovg/0.29.1/femtovg/renderer/index.html)).
  `Canvas::screenshot()` reads pixels back, but only once there's an OpenGL
  context or a wgpu device. A headless PNG would need one, or a software GL
  or Vulkan driver on a Linux machine without a GPU.
- **Its own text stack:** rustybuzz and ttf-parser by default, or swash,
  beside our harfrust and skrifa.
- **Verdict:** no. It's a window renderer, and vello_gpu fills that role
  with the same vocabulary as vello_cpu.

## skia-safe

[skia-safe](https://github.com/rust-skia/rust-skia) 0.159.0 (2026-12-13,
MIT; Skia itself is BSD-3-Clause) binds Google's C++ Skia.

- **The most complete single canvas:** raster to PNG, PDF (default
  feature), SVG output (`svg` feature), and GPU through Ganesh or Graphite
  on Metal, OpenGL or Vulkan.
- **Smaller than feared (measured):** 2.21 MB stripped for a raster surface,
  a rectangle, a line, text in an embedded Inter, and PNG; 3.18 MB with a PDF
  page too. On macOS it draws text through CoreText and CoreGraphics; Linux
  uses FreeType and fontconfig, and we didn't measure it.
- **The build:** skia-bindings downloads a prebuilt Skia from GitHub at
  build time, but only for the feature sets in
  [skia-binaries](https://github.com/rust-skia/skia-binaries/releases/tag/0.159.0)
  (152 archives; 3–25 MB each for macOS and Linux). With default features off, the download was
  a 404 and it fell back to building Skia from source, which needs Python,
  gn and ninja; it failed for want of Python. The default features found the
  3.2 MB `jpegd-jpege-pdf` archive and built.
- **Nix:** the sandbox has no network, so the download can't happen there.
  nixpkgs' neovide builds Skia from source, with `SKIA_SOURCE_DIR`, gn,
  ninja, python3 and a hand-kept list of Skia's third-party sources
  ([package.nix](https://github.com/NixOS/nixpkgs/blob/master/pkgs/by-name/ne/neovide/package.nix)).
  We'd have to do the same.
- **Text:** Skia shapes with its own code (HarfBuzz and ICU in the
  `textlayout` feature, whose archives are 14–16 MB), so measurement with
  harfrust might not match what it draws.
- **Verdict:** no. The build is the problem, not the size.

## PDF

- **[svg2pdf](https://github.com/typst/svg2pdf) 0.13.0** (2025-03-04) is
  unmaintained: "Use krilla with krilla-svg instead" (README, since
  2026-07-10). It's on usvg 0.45.
- **[krilla](https://github.com/LaurenzV/krilla) 0.8.2 and krilla-svg
  0.8.1** (2026-06-04, MIT OR Apache-2.0) are active (commits to
  2026-12-18). krilla-svg draws a usvg tree into a PDF page, with text kept
  as selectable text; it turned our line chart into a 14 KB PDF that looked
  right. But the released krilla-svg uses usvg 0.47, so it compiles a second
  usvg and resvg (+4.56 MB), and krilla 0.8.2 a second skrifa (0.42).
  krilla's main branch is on usvg 0.51, skrifa 0.50 and harfrust 0.16, but
  depends on unreleased git versions of pdf-writer, subsetter and
  xmp-writer, so it can't be released yet. Built from main, it still added
  3.02 MB: font subsetting (subsetter, write-fonts), image decoders that
  krilla-svg turns on, and krilla itself.
- **krilla directly:** it also has its own drawing API (paths, fills,
  strokes, glyphs, text), so a scene could be written to PDF without SVG;
  +2.66 MB with only `simple-text`.
- **Skia's PDF backend** added about 1 MB, but comes with Skia.
- **Verdict:** PDF is worth an optional build feature once krilla releases
  on usvg 0.51, not part of the default program.

## Text

| Crate | What it does | For | Against | Verdict |
|---|---|---|---|---|
| [harfrust](https://crates.io/crates/harfrust) 0.16.2 (2026-11-27) | Shaping | Already compiled through usvg; shaped every label of a chart in 0.07–0.10 ms; the measuring pull request moves to it | Shaping only: no line breaking or fallback | Yes, for measuring and for a pixel backend's text |
| [skrifa](https://crates.io/crates/skrifa) 0.50.0 (2026-11-10) | Outlines, metrics, hinting | Already compiled; used by usvg and glifo | Low level; its API was reworked this year | Use through usvg or glifo, not directly |
| glifo 0.6.0 (2026-12-07) | Glyph runs for vello_cpu and vello_gpu | Caches outlines, optional hinting, takes harfrust's glyphs | Created May 2026; caching marked experimental | Comes with vello_cpu |
| [parley](https://crates.io/crates/parley) 0.14.0 (2026-12-02) | Layout: bidi, line breaking, styles | Built without its `system` feature it uses only the fonts you register: Inter, registered from bytes, laid out a wrapped warning in our test | +0.59 MB and 44 crates (ICU segmentation data); MSRV 1.96; a breaking release most months | Only if layout needs real line breaking; see the layout report |
| [cosmic-text](https://crates.io/crates/cosmic-text) 0.19.0 (2026-04-22) | Layout and rasterizing | Complete | Built on harfrust 0.5, skrifa 0.40 and fontdb 0.23: a second copy of everything we have | No |
| [swash](https://crates.io/crates/swash) 0.2.11 (2026-12-14) | Rasterizing glyphs | Accepts skrifa up to 0.50 | glifo and usvg already do this | No need |

How each option measures text: our writer, tiny-skia and vello_cpu all use
harfrust on the embedded Inter, the same shaper resvg draws with, so
measurement and drawing agree. Skia measures with its own shaper and
femtovg with rustybuzz.

## Crisp text in VS Code

None of these bases can stop VS Code blurring images: xterm.js's image
add-on sizes its canvas in CSS pixels, and the browser scales it up. A pixel
backend does let us draw at exactly 1× with hinted glyphs (glifo's
`hint(true)`), which might look sharper after the upscale than a 2× image
shrunk and then enlarged. That's cheap to test in the bakeoff. Text drawn by
the terminal over the image is another report's subject.

## Verdict

| Option | For | Against | Verdict |
|---|---|---|---|
| Our own SVG writer, resvg for PNG | Free in size; fractional coordinates and exact font sizes, so the 2× drawing and `plotters_size()` go; nested charts and `<title>` tooltips; keeps today's snapshots meaningful | The SVG round trip costs 0.5–1.5 ms of parsing a frame; resvg's 3.8–5.1 ms rasterizing stays | Yes: replace plotters, keep resvg |
| PNG `Compression::Fast` for inline and live images | Cuts the PNG step from 14–19 ms to 7–8 ms with resvg, less with a faster renderer; every kitty terminal reads PNG | Images 2.3–2.7 times bigger (75–191 KB) | Yes; keep `Balanced` for `--out` files |
| tiny-skia directly | Already compiled; same pixels as resvg; skips the SVG parse | No faster at rasterizing; glyph outlines are our code; quiet upstream | No |
| vello_cpu 0.5 | 3–4 times faster rasterizing; text through harfrust and glifo; used by egui, Servo and hayro; same family as vello_gpu for a window | +1.0–1.2 MB; a breaking release every month or so; some parts experimental | To the bakeoff |
| Our own display list (`Scene`) | One draw code for SVG, PNG, PDF and a window; serializable like plans; renderer chosen by flag or feature | A change to `Chart::draw` and the tests' snapshots; we maintain the writers | To the bakeoff, with vello_cpu |
| anyrender 0.16 | Switches between vello, vello_cpu, vello_gpu, Skia and tiny-skia; window renderers | No SVG or PDF writer; five breaking releases in five months | Not now; revisit for a window |
| femtovg 0.29 | Canvas API over OpenGL and wgpu | No CPU renderer, so no PNG without a GPU context; its own text stack | No |
| skia-safe 0.159 | One canvas for PNG, PDF, SVG and GPU; 2.2 MB measured (3.2 MB with PDF) | Prebuilt C++ downloaded at build time for some feature sets only; Nix must build Skia from source; its own text measuring | No |
| krilla (+ krilla-svg) for PDF | Maintained; selectable text; converts our SVG | +2.7–3.0 MB even sharing usvg; the released krilla-svg duplicates resvg (+4.6 MB) | Later, as an optional feature |
| svg2pdf 0.13 | – | Unmaintained; usvg 0.45 | No |

Would we still choose plotters and resvg today? resvg, yes: it's well
maintained and is the reason the program can draw PNG at all. plotters, no:
we use it only as an SVG writer, and work around it. Replacing it is cheap
but not urgent, since it saves only 18 KB.

## For the bakeoff

Two spikes from this family, both patches against 29090be kept in
`spikes/`:

1. **SVG writer and fast PNG.** Replace plotters under the same canvas with
   our own writer (`write!` or xmlwriter) in CSS pixels; keep resvg; encode
   inline and live images with `Compression::Fast`, RGB when the theme is
   opaque, and `--out` files with `Balanced`. It must test:
   - time from start to PNG for the two fixtures (from the step timings we
     expect about 15 ms for the line chart and 19 ms for the timeline,
     against today's 27 and 25 ms), and per frame for the live chart, with
     bytes per frame;
   - the 2×2 dashboard as one SVG of nested charts at two widths;
   - how every snapshot changes, and the pixel difference from today's PNG;
   - how it looks in `tools/term-harness` and iTerm2, especially text
     placed from font metrics instead of `0.5ex`.
2. **A display list drawn by vello_cpu.** The draw code records a small
   serializable `Scene` (rect, line, polyline, dashed line, dot, text run);
   spike 1's writer turns it into SVG, and vello_cpu 0.5 turns it into
   pixels, with harfrust shaping and glifo glyphs. It must test:
   - time per frame for the live chart at 1600×650, drawing and encoding
     (we expect about 1.2 ms to draw, 0.5 ms of text and 1.3–2.8 ms to
     encode);
   - that its text lines up with the SVG version: anchors, baselines and
     kerning, all from harfrust and the same Inter;
   - the size it adds (we expect 1.0–1.2 MB) and `nix build` on macOS and
     Linux;
   - text at 1× with hinting against 2× in VS Code's terminal;
   - optionally, the same scene in a softbuffer window, to see how far it
     goes toward a live window without a GPU.

   Pin vello_cpu and glifo, and note how much the next release breaks.

Not to the bakeoff: tiny-skia directly (no faster than resvg), anyrender,
femtovg, skia-safe, and PDF.

## What we checked, and how

- **Measured here:** every time and size in the tables; that vello_cpu,
  tiny-skia and resvg draw the same picture (pixel comparison, and images
  viewed); that harfrust and glifo draw our labels; that parley lays out
  text with only a registered Inter; that krilla-svg's PDF of the line chart
  looks right (rendered with macOS Quick Look); plotters' font-size and
  whole-number output; skia-safe's prebuilt download and its 404 for a
  feature set without a prebuilt.
- **Read at the source:** versions, dates, licenses, dependencies and
  reverse dependencies (crates.io API); the svg2pdf notice and krilla's
  main-branch dependencies (GitHub); vello's and vello_cpu's statements on
  maturity (README, docs.rs); femtovg's renderers (docs.rs); anyrender's
  backends and release table (README); nixpkgs' neovide package; xterm.js's
  kitty `o=z` support (source on master).
- **Not checked:** whether VS Code 1.150's xterm.js already has the zlib
  support on master, and whether iTerm2 reads `o=z`; vello_cpu's
  multithreaded speed; vello_cpu, Skia and krilla on Linux or under
  `nix build`; Skia's size on Linux; femtovg's size; how a 1× hinted image
  looks in VS Code.
