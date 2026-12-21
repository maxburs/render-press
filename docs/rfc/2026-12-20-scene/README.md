# RFC: Drawing charts as a scene of shapes

**Status:** accepted, 2026-12-20. See [Outcome](#outcome).

Each chart's `draw` calls a canvas in `src/kit/svg/` that writes SVG through
plotters, and resvg turns that SVG into the PNG, as the
[v0.1 RFC](../2026-12-13-first-release/README.md#2-plotters-draws-an-svg-resvg-makes-the-png)
decided. The [renderer research](../../research/2026-12-19-renderers/README.md)
compared that with drawing pixels directly, GPU and UI toolkits, Typst, web
pages, the terminal itself and chart libraries, and recommended keeping our
own drawing on a better base. This RFC adopts its first three steps, to build
the next charts and chart options on.

Accepting this RFC means:

1. **Charts record a scene, and our own code writes it as SVG.** Each
   chart's drawing records its shapes and text into a `Scene`, in CSS
   pixels, instead of writing SVG through plotters, which is removed. resvg
   still turns the SVG into the PNG.
2. **Inline PNGs are compressed fast.** Charts drawn in the terminal use
   the PNG encoder's `Fast` setting; files keep today's `Balanced`.
3. **Each chart lays itself out before painting.** A layout step works out
   the plot areas, scales, ticks and every text's box and width, and
   painting turns that layout into the scene. Every text gets a width it
   must fit, so none is cut off at the edge of a PNG.

Plans, flags, the Nushell module and how charts look stay the same, apart
from the texts that are cut off today.

## Why

- **plotters is in the way.** `render` uses none of its chart features, only
  its SVG output, and works around that: it takes whole-number coordinates,
  so the canvas draws at twice the size, and it writes font sizes 1.24 times
  smaller than asked. Its maintainer wrote in August 2025 that the project
  "has been more or less abandoned"
  ([plotters#702](https://github.com/plotters-rs/plotters/issues/702)).
- **Inline charts are slower than they need to be.** Of a line chart's
  28 ms from start to PNG, about 15 ms is the PNG encoder, against 4 ms of
  drawing the pixels.
- **Later features need the drawing in a form they can read.** The research's
  prototypes of a window, a browser page and terminal text over an image each
  needed the plot's rectangle, its scales and the boxes of its labels, which
  today exist only inside each chart's drawing function.
- **Texts can still be cut off.** The research found four drawn without a
  width to fit: a legend entry wider than the image, a line chart's panel
  titles, the x axis's title and the legend's title. A line chart's y tick
  labels have no limit either: they're written out in full, so a value of
  `1e60` on a 300-pixel chart, 61 digits with separators, pushes the plot's
  left edge past the image.

## Proposal

### The scene

The canvas keeps its seven calls (rectangle, faded rectangle, line, path,
dashed path, dot and text) but records each as a shape in a `Scene` instead
of writing it. `src/kit/svg/` becomes `src/kit/scene/`, with the scene, its
SVG writer, the font, and the PNG through resvg. The `Chart` trait's `draw`
returns a `Scene` instead of an SVG string; `Plan::svg` and `Plan::png`
work as today.

- **SVG:** about 120 lines of ours write the scene, in CSS pixels rather
  than plotters' doubled ones. In the research's first prototype, 0.05–0.08%
  of the PNG's pixels differed from today's, at ImageMagick's 10% fuzz.
- **PNG:** resvg draws the scene's SVG at twice its size, as today. Ends of
  rectangles and lines are snapped to whole device pixels, as plotters did;
  without it, resvg took 6 ms longer on a timeline.
- **Long lines** are thinned to the pixel columns they cross before they
  enter the scene, as the canvas thins them today before writing them, so a
  100,000-row table doesn't put 100,000 points in the scene.
- **Size:** in the prototype, `render` was 18 KB smaller without plotters.

The scene holds no plotters types and nothing specific to SVG, so other
painters can draw it later.

### Fast PNGs inline

Inline charts encode their PNG with `png::Compression::Fast`: those from
`render` in a terminal, and from `render draw --to terminal`, which the
Nushell module's display hook and `render show` use. `--out` and `render
draw --to png`, which the module's `to png` uses, keep `Balanced`, since a
file is kept and shared. Encoding with the png crate directly, instead of
tiny-skia's `encode_png`, also saves the copy it makes first, 0.7–1.1 ms.

In the research, the line chart went from 27.8 ms to 16.9 ms from start to
PNG, the timeline from 26.3 to 21.0 ms, and the flame chart from 24.3 to
17.2 ms. Fast PNGs are 2.3–2.7 times bigger: the timeline's grew from
27.5 KB to 75 KB.

### The layout step

Each chart's drawing becomes two steps:

1. **Layout,** from the plan, the warnings and the style: the image's size,
   each plot area, the scales, the ticks and their labels, the legend's
   entries, the titles and the warnings, each text with its box and the
   widest it may be, shortened with "…" to fit.
2. **Painting,** which turns the layout into the scene and decides nothing
   about where things go.

The types for plot areas, scales and text boxes are shared in `src/draw/`,
and the two `place_legend` functions, in `src/draw/bars.rs` and the line
chart's drawing, become one. The texts drawn without a width today get one.
The y axis's labels get at most a share of the width; numbers too long for
it switch to scientific notation, such as `1e60`, and are shortened with
"…" if they still don't fit.

The layout is by hand, as today's code is, not with a layout engine. Only
about 130 of the ~1,840 lines of drawing code place boxes; the rest is
chart rules, such as which ticks fit and when a label fits inside its bar,
that no engine knows. With taffy, one chart's layout took 184 lines against
59 by hand, and it wouldn't have prevented any of the cut-offs we've had
([layout report](../../research/2026-12-19-renderers/reports/layout.md)).

Text fits because it's measured in the embedded Inter, which resvg draws
with. An SVG file opened elsewhere, such as in a browser, names only
`sans-serif`, so its text may come out wider or narrower; see
[Room for later](#room-for-later).

### Checking it

The research's panel asked for checks before an RFC. Those that apply to
these steps are part of building them:

- **Linux:** CI's tests and `nix build` on Ubuntu.
- **Large tables:** a 100,000-row table to PNG, timed against today's.
- **Nothing cut off:** each chart, at widths from 240 to 1,600 CSS pixels,
  with long legend entries, panel titles, axis titles and huge y values,
  keeps every text inside the PNG.
- **The same look:** today's PNGs compared with the new ones, at the
  research's 10% fuzz, and screenshots in iTerm2 and VS Code's terminal
  engine.

The 7 SVG snapshot tests change, since the SVG's text changes. The tests
that read the SVG to check each line, span and legend entry is drawn keep
checking the same things; two of them find lines by `stroke-width="3"`,
which becomes `1.5` in CSS pixels.

The panel's other checks wait for the features they test: a live chart of
100,000 rows and longer live runs, with live charts; a 2×2 dashboard with
its plot areas lined up, with dashboards; and the browser page over SSH,
with `--open`. The layout step should leave dashboards room to line plot
areas up, but doesn't build them.

### Delivery

One branch and pull request, in three commits, each passing
`tools/check.nu`: the scene and our SVG writer, with plotters removed; fast
PNGs inline; then the layout step. Each commit's Rust changes get a GPT
review before they're committed, as [AGENTS.md](../../../AGENTS.md) asks.
The research's first prototype is kept as
[spikes/1-scene.patch](../../research/2026-12-19-renderers/spikes/1-scene.patch),
applied to 29090be, and can be a starting point.

## Room for later

None of this is built now. Each builds on the scene and the layout:

- **Live charts:** redrawing in place with kitty image ids. The prototype
  drew 10 frames a second in iTerm2 and VS Code's terminal engine, about
  9 ms a frame at 100 columns.
- **Dashboards:** several charts in one image, laid out by hand in a grid.
  Try taffy if they need spans, nesting or layouts users write.
- **Interaction:** `--open`, a page served by `render` showing our SVG,
  with hover and zoom drawn from the layout's scales.
- **SVG that looks the same anywhere,** for web pages: Inter embedded in
  the SVG, or just the letters it uses, so other viewers draw the text that
  was measured.
- **Another painter of the scene,** such as vello_cpu if live frames need
  it, or tiny-skia directly, skipping SVG on the way to PNG; see
  [Alternatives](#alternatives).
- **PDF,** through krilla behind a build feature, for 2.7–3.0 MB.
- **Crisp text in VS Code:** labels written as terminal text over an image
  of the marks, placed from the layout.

## Alternatives

- **Keep plotters.** No work now, but its workarounds stay, and an
  abandoned library sits under every chart.
- **Skip SVG on the way to PNG,** painting the scene with tiny-skia
  directly. An estimated 0.5–0.7 MB smaller and about 1 ms faster a chart,
  the SVG parse it saves, with the same pixels. But we'd draw each glyph's
  outline ourselves, and the SVG snapshots would no longer cover the PNG.
  The scene leaves it open.
- **vello_cpu now,** in place of resvg: it drew our charts' pixels 3–4
  times faster, for about the same size, but has had five breaking releases
  since July 2026, and today's single charts don't need the speed.
- **A layout engine (taffy)** for single charts: see the layout step above.
- **Typst, a UI toolkit, a web page or a chart library** to draw the
  charts: Typst adds 19–35 MB and UI toolkits 5–58 MB, and ECharts and the
  chart libraries tried get time zones or bars with a start and an end
  wrong. The [research's comparison](../../research/2026-12-19-renderers/README.md#comparison)
  says why.

## Costs

- SVG files written with `--out` differ in their text, though not in how
  they look.
- Inline images are 2.3–2.7 times bigger, so each chart sends the terminal
  more bytes: 100–254 KB of base64 instead of 37–112 KB.
- PNGs still go through SVG; see skipping it under
  [Alternatives](#alternatives).
- The layout step adds types between the plan and the scene, which each
  new chart must fill in.

## Outcome

Max accepted this on 2026-12-20, after reading the research, choosing these
three steps, and folding the research's checks into building them. He isn't
yet sure that going through SVG on the way to PNG will make sense everywhere
in the long term, but adopted it because "it does open a lot of doors for
us (sharp charts in emails, web)", and asked that it be used for the next
wave of charts and chart options. The scene keeps painting without SVG
open, under [Room for later](#room-for-later).

### What was built differently

- **Only the ends of rectangles and lines are snapped.** Paths' points keep
  their fractions, where plotters rounded them to device pixels, so thinning
  keeps a run of up to four points in one device-pixel column whole, which
  keeps a step's corner. The 100,000-row line chart's PNG grew from 57 KB to
  88 KB.
- **The canvas leaves out shapes and path points that aren't finite,** which
  SVG can't write. A scale over numbers too far apart for a 64-bit float
  gives them; see [ideas](../../ideas.md).
- **Text escaping replaces control characters with `�`,** as XML can't hold
  them, and text is measured after that replacement. Before, a label with
  one made `render` panic, as resvg couldn't read the SVG.
- **The SVG writer writes numbers straight into the output,** rounded to two
  decimals, with ties away from zero. Writing each through a `String` made
  the 100,000-row timeline's PNG 9% slower than plotters; writing them
  straight in makes it 5% faster.
- **The compression is `kit::scene::Compression`,** `Fast` or `Balanced`,
  so the code that picks it doesn't use the png crate.
- **The x axis is shared too.** `XAxis`, in `src/draw/axes.rs`, places the
  ticks and the title under the plots for line charts, timelines and flame
  charts. An x title too wide to center under the plots moves off center
  before it's shortened.
- **The y axis's labels get at most 30% of the width,** as bar charts' group
  labels already did. If one is too wide, the whole axis switches to
  scientific notation. The x axis still writes numbers in full, and leaves
  out the ticks whose labels don't fit; see [ideas](../../ideas.md).
