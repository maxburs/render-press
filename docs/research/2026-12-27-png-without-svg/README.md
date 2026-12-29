# Research: drawing PNGs without SVG

`render` writes each chart as SVG text, and resvg parses that to draw the
PNG. Would it be faster or smaller if it gave resvg the parsed form directly,
or didn't use SVG at all? The [scene RFC](../../rfc/2026-12-20-scene/README.md#alternatives)
left this open, with estimates. This measures a working prototype, built on
2026-12-27 on commit 1b3d281 with resvg 0.51.0, tiny-skia 0.12.0 and harfrust
0.16.2.

**Decided on 2026-12-27:** not built. PNGs still go through SVG. Link-time
optimization, measured here too, was turned on.

## Summary

- **resvg can't be given anything but SVG.** It draws a `usvg::Tree`, whose
  fields are private, and usvg only makes one by parsing SVG or XML. That's
  [on purpose](https://github.com/linebender/resvg/issues/710).
- **Painting with tiny-skia works, and looks the same.** It's the rasterizer
  inside resvg. The prototype uses it to fill the scene's shapes and the
  outlines of letters. harfrust shapes the text, and read-fonts, which it
  re-exports, reads the outlines. Every PNG snapshot stays byte-identical.
- **It makes `render` 19% smaller,** 5.00 MB stripped instead of 6.18 MB,
  about twice the saving the RFC estimated, with 70 crates instead of 92.
  With link-time optimization, now on, it would save 0.9 MB, or 18%.
- **It saves 1–2 ms a chart** of 16–28 ms. At 100,000 rows, any saving was
  lost in the noise.
- **Link-time optimization saves about as much space,** with two lines in
  `Cargo.toml`, and most of the two savings add up: 4.19 MB with both.
- **Two small changes to the SVG save more than the prototype does:** 2.6 ms
  on a timeline and 3.0 ms on a flame chart. Both have
  [since been built](#faster-svg).
- **[vello_cpu](#vello_cpu) is faster still:** inline, 3–4 ms faster than the
  prototype and 4–7 ms faster than main, and nearly as small as the prototype.
  But its pictures aren't identical, and compress less well. It's the one to try
  again if live charts need speed.

## Size

| | main | Prototype | main, LTO | Prototype, LTO |
|---|---|---|---|---|
| As built | 7.67 MB | 6.25 MB | 5.83 MB | 4.83 MB |
| Stripped | 6.18 MB | 5.00 MB | 5.08 MB | 4.19 MB |

"LTO" is link-time optimization, `lto = "fat"`, with `codegen-units = 1`. A
release build of main from scratch took 74 s with it and 33 s without, with
other work running.

In the prototype, resvg, usvg, skrifa, kurbo, and the XML, CSS and SVG
parsers go. tiny-skia, harfrust, read-fonts and unicode-bidi stay.

## Speed

The whole program, from start to a written PNG, in ms:

| Median | Inline: main | Inline: prototype | File: main | File: prototype |
|---|---|---|---|---|
| Line chart, 355 rows | 16.0 | 15.1 | 28.1 | 26.9 |
| Timeline, 1,363 rows | 20.7 | 19.4 | 26.8 | 25.0 |
| Flame chart, 36 rows | 16.7 | 14.4 | 24.2 | 22.3 |
| Line chart, 100,000 rows | 123.9 | 125.6 | 137.6 | 137.0 |

Each is 240 runs with hyperfine, in rounds of 40 that alternated between the
two, without LTO. Other builds were running, with a load average of 7–34. At
100,000 rows that hides the 3 ms or so that the steps below say the prototype
saves. For the smaller charts, the steps roughly agree with these totals: they
save 0.6, 1.5 and 2.0 ms.

"Inline" is the `Fast` compression used in a terminal, but written to a file,
so it leaves out asking the terminal for its colors and sending it the image.
The charts are the fixtures in `tests/fixtures/synthetic/`, at 800 pixels
wide, and the 100,000 rows are four random walks.

The steps inside, as the median of 200 runs in one process, in ms:

| | Write SVG | Parse it | Draw: main | Draw: prototype | Compress: inline | Compress: file |
|---|---|---|---|---|---|---|
| Line chart | 0.06 | 0.63 | 4.0 | 4.2 | 3.9 | 15.5 |
| Timeline | 0.13 | 1.62 | 5.4 | 5.6 | 2.1 | 8.1 |
| Flame chart | 0.02 | 0.82 | 6.4 | 5.2 | 2.4 | 10.0 |
| 100,000 rows | 1.25 | 1.31 | 31.9 | 31.4 | not recorded | not recorded |

The prototype has no SVG to write or parse. Its drawing includes shaping the
text, which on main is part of parsing. Flame charts draw faster because
resvg draws each faded rectangle on a layer of its own, which
[main could avoid too](#faster-svg).

A line chart of 100,000 spiky rows, where every pixel column goes from low to
high, took about 246 ms to draw either way.

## Faster SVG

Both have since been built. `crispEdges` is only in the SVG that PNGs are drawn
from: in a saved SVG shrunk to two-thirds, it made 76 of the CI runs' bars
vanish in Chrome and Firefox, on a screen with one pixel per CSS pixel.

**Don't smooth the edges of rectangles.** The scene snaps them to whole device
pixels, so smoothing changes nothing. Skipping it left the timeline's and the
flame chart's pictures byte-identical. For the timeline, inline, in ms:

| | Draw | Start to PNG, median of 150 |
|---|---|---|
| main | 5.4 | 20.6 |
| main, with `shape-rendering="crispEdges"` on each `<rect>` | 2.9 | 18.0 |
| Prototype | 5.6 | 18.6 |
| Prototype, with tiny-skia's `fill_rect` and no anti-aliasing | 2.2 | 15.3 |

Flame charts drew at most 0.2 ms faster, and the prototype's line charts no
faster. `crispEdges` wasn't tried on line charts.

**Fade rectangles with `fill-opacity`, not `opacity`.** resvg then needs no
layer for each. On main with LTO, the flame chart went from 23.9 to 20.9 ms
from start to a PNG file, the median of 120 runs, and the timeline stayed at
25.8 ms. Seven of the PNG snapshots changed, by at most 2 in 255, most
likely because resvg rounds a fill's opacity to 8 bits. The prototype doesn't round it, and
uses tiny-skia's high-precision blending, so its snapshots stay the same.

## vello_cpu

[vello_cpu](https://github.com/linebender/vello) 0.5.0 is a newer renderer from
Linebender, which also maintains resvg. It was tried in place of tiny-skia in
the prototype. These are the times from start to PNG, in ms, with every build
using link-time optimization. "SVG changes" is main with both changes above.

| Median of 600 | main | SVG changes | Prototype | vello_cpu |
|---|---|---|---|---|
| Line chart, inline | 14.2 | 14.1 | 13.5 | 10.6 |
| Timeline, inline | 18.6 | 16.2 | 16.7 | 12.4 |
| Flame chart, inline | 15.1 | 12.2 | 12.7 | 8.5 |
| Line chart, file | 25.5 | 25.8 | 25.2 | 25.2 |
| Timeline, file | 24.9 | 22.8 | 22.8 | 19.0 |
| Flame chart, file | 22.4 | 20.0 | 20.5 | 18.1 |
| Size, stripped | 5.08 MB | 5.08 MB | 4.19 MB | 4.32 MB |

- **1–2% of the pixels differ** from resvg's.
- **PNG files are 50–60% bigger,** and inline ones about 7% bigger.

The patch, [spikes/vello.patch](./spikes/vello.patch), applies to 45383f6.

## Are the pixels the same?

A test in the prototype also compares its pixels with resvg's drawing of the
same scene's SVG, for cases the snapshots don't have:

- **Text is identical,** in three sizes and at every anchor: kerning,
  Cyrillic, right-to-left and mixed text, combining marks, characters the
  font lacks, control characters, and extra spaces and line breaks.
- **Faded rectangles** differ by at most 1 in 255.
- **Dots centered off the pixel grid** can differ by up to 16 in 255, one step
  of smoothing, on one to three pixels at their edge. That's probably from
  how resvg works out a circle's curves.

To match, the prototype rounds coordinates to two decimals, as the SVG does.
Nothing else needs that.

## What it would cost

- **About 155 more lines** of code, not counting tests and comments.
- **As many direct dependencies:** tiny-skia replaces resvg. harfrust, already
  used to measure text, brings read-fonts for the outlines.
- **A second painter to keep matching the first,** since `--out chart.svg`
  still needs the SVG writer. The comparison test guards that, with resvg
  kept as a dev-dependency.

For the RFC's later plans, vello_cpu would take this painter's place, and
could use the same letter outlines. Live charts would save the same 1–2 ms a
frame. PDF through krilla isn't affected.

## The prototype

[spikes/paint.patch](./spikes/paint.patch) applies to 1b3d281 with
`git apply`, and passes all of that commit's checks.
