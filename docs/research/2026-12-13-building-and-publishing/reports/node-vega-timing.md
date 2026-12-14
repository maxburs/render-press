# Report: Vega-Lite in Node, timed against vl-convert

From an agent run on 2026-12-13 on an Apple Silicon Mac, in the Nix dev shell.
The code is in [spikes/node-vega/](../spikes/node-vega/README.md).

**Question:** can a Node program that runs vega and vega-lite, then turns the
SVG into a PNG with @resvg/resvg-js, replace vl-convert?

**Answer:** yes, but only if it loads one font file instead of all the system
fonts. Loading every system font makes it slower than vl-convert.

**Versions:** Node 24.22.3, pnpm 12.29.0, vega 6.4.2, vega-lite 6.5.0,
@resvg/resvg-js 2.6.2 (native package `@resvg/resvg-js-darwin-arm64`), and
vl-convert 1.9.0 for comparison.

## Wall time

Measured with hyperfine, 5 runs after a warm-up, on
`tests/fixtures/synthetic/daily-users.csv` (355 rows) and on a synthetic
100,000-row line.

| Command | Min | Median | Peak memory |
|---|---|---|---|
| Node, all system fonts | 1.016 s | 1.024 s | 282 MiB |
| **Node, Arial only** | **0.212 s** | **0.213 s** | 95 MiB |
| vl-convert vl2png --scale 2 | 0.397 s | 0.400 s | 80 MiB |
| vl-convert vl2svg | 0.359 s | 0.365 s | 74 MiB |
| 100k rows, Node, all system fonts | 1.822 s | 1.836 s | 483 MiB |
| 100k rows, Node, Arial only | 0.605 s | 0.607 s | 323 MiB |
| 100k rows, vl-convert | 0.969 s | 0.971 s | 312 MiB |

The very first run, with nothing cached, took 1.98 s.

## Where the time goes

Measured inside the script, in milliseconds:

| Step | daily-users.csv | 100k rows |
|---|---|---|
| Node start until the script runs | ~16 | ~16 |
| Import vega | ~72 | ~72 |
| Import vega-lite | ~9 | ~9 |
| Import resvg | ~3 | ~3 |
| Compile the Vega-Lite spec | ~11 | ~11 |
| Draw the SVG with vega | ~30 | ~245 |
| resvg: load fonts and parse the SVG, all system fonts | **~820** | ~1,240 |
| resvg: load fonts and parse the SVG, Arial only | ~9 | ~23 |
| resvg: draw the PNG | ~21 | ~165 |

Loading only Arial (`fontFiles: [Arial.ttf]`, `loadSystemFonts: false`) is
the whole difference. A real tool should load a small fixed set of fonts, or
ship its own, rather than scan the system's.

## The PNG

At 1946×690 it looks right:

- Both axes have ticks, labels and titles. The y axis runs from 0 to 16,000
  with thousands separators, and the x axis shows dates from Sep 06 to Nov 22.
- Gridlines are present, the four lines have distinct colors, and the
  "platform" legend has swatches.
- Text is in a Helvetica- or Arial-style font with no missing glyphs, and the
  Arial-only output looks the same.
- The 100k-row chart also draws correctly.

## Size

`node_modules` is 27 MB: vega-lite 7.2 MB, vega 3.6 MB, and resvg's native
binary 3.4 MB.
