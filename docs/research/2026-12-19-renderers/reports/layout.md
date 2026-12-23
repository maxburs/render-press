# Report: layout

Should `render` decide where things go separately from drawing them, and
would a layout engine such as taffy, with CSS's flexbox and grid, help? This
report answers Max's question "Do we have responsive layout right now?" by
reading today's drawing code at commit 29090be and drawing its fixtures at
several widths, surveys layout engines in Rust and how other chart systems
fit labels, and lays out one chart and a 2×2 dashboard both by hand and with
taffy 0.17.0 in a small program. Written on 2026-12-19; versions and dates
were checked on crates.io, npm, CRAN, PyPI and GitHub that day.

## Summary

- **Today's layout is partly responsive.** Tick counts, the legend's
  wrapping, the lane label column, warnings, row heights and line chart
  heights all adapt to the width, the height or the labels. Four texts don't:
  a legend entry wider than the image, a line chart's panel titles, the x
  axis title and the legend's title are never shortened, and get clipped at
  the image's edge. Drawing a fixture and three tables with long names at
  240 and 400 pixels showed all of these except the legend's title.
- **A layout engine wouldn't have prevented the cut-offs we know of.** The
  ones found in the history came from a tick label overhanging the plot, a
  cap on flame chart levels with rows that couldn't get thinner, and text
  measured without its kerning. Those are chart rules and text
  measurement, which stay ours with any engine. The clipping found today
  is texts drawn without a width to fit, and the fix is to give each one
  that width and shorten it, with or without an engine.
- **Most of the layout is specific to charts.** About 130 of the ~1,840
  drawing lines place boxes: legend wrapping, stacking, margins from label
  widths and the warnings' height. The rest of the layout, such as fitting
  ticks, the last tick label, row heights and labels inside bars, is chart
  logic no box engine knows about.
- **taffy works, but costs more than it saves for one chart.** taffy 0.17.0
  laid out the chart's boxes and a 2×2 dashboard that drops to one column
  when narrow, with no breakpoint in our code. It added 317–385 KB to a
  stripped program (about 6% of `render`), took 0.02–0.05 ms per chart, and
  the chart's layout took 184 formatted lines against 59 by hand.
- **Dashboards are where an engine starts to pay.** A fixed 2×2 is about
  30 lines either way. An engine is worth it once dashboards have spans,
  nesting, or layouts users write themselves; taffy's grid has no subgrid,
  so lining plot areas up across charts is still our job.
- **Layout should be a separate step from painting, whatever draws.** Today
  each chart computes positions and paints in one function. Computing a
  layout first (rectangles, scales, shortened labels) and painting it
  second would let the same layout feed SVG, pixels, terminal text over an
  image for crisp labels, and hover. That separation doesn't need an engine,
  and doesn't depend on which renderer is chosen, unless the renderer brings
  its own layout, as Typst and the web libraries do.
- **Recommendation:** keep hand layout for single charts, fix the four
  unbounded texts, and split layout from painting. Decide on taffy when
  dashboards are built, by trying it against hand layout in the bakeoff.

## 1. Today's layout

### Where it adapts and where it doesn't

The style a chart is drawn in is `Style` in `src/draw/mod.rs`: a theme, a
width in CSS pixels, and a `Height` that is `Auto` (the chart picks from its
width), `AtMost(h)` (inline, no taller than the terminal) or `Fill(h)`
(`--height`). Inline, `terminal::fit` in `src/kit/terminal/mod.rs` sets the
width to 8 pixels per terminal column and the height limit to 16 pixels per
row, less four rows for the prompt. Files are 800 pixels wide.

| Piece | Adapts to | How | Where |
|---|---|---|---|
| **Tick count** | width, label widths | as many ticks as fit with 12 px between labels | `axes::fit_ticks` |
| **Last tick label** | width, label width | right edge pulled in so it fits, in two passes, then labels past the edge dropped | `bars::draw`, `linechart::draw::draw` |
| **Legend** | width | entries wrap onto rows | `place_legend`, in both files |
| **Lane labels** | width, label widths | a column as wide as the widest label, at most 30% of the width; longer names lose their middle to `…` | `bars::draw`, `bars::shorten` |
| **Y axis margin** | label widths | as wide as the widest y tick label | `linechart::draw::draw` |
| **Y tick count** | height | one tick per 36 px of panel | `linechart::draw::draw` |
| **Row heights** | width, height | 16–28 px from 40% of the width; shrink to 8 px (5 px without labels) to fit `AtMost`; stop at 28 px for `Fill` | `bars::draw` |
| **Line chart height** | width, height, panels | 40% of the width, plus half that per extra panel; panels shrink to 40 px to fit | `linechart::draw::draw` |
| **Labels inside bars** | bar size | shown only when the bar is wide and tall enough | `bars::draw` |
| **Warnings** | width | wrapped between words, two lines each at most, then `…` | `Warnings::new`, `wrap`, `cut` |
| **Legend entries** | nothing | an entry wider than the image is clipped | `place_legend` |
| **Panel titles** | nothing | never shortened; clipped | `panel_title` |
| **X axis title** | nothing | centered under the plot, never shortened; clipped when narrow | `bars::draw`, `x_title` |
| **Legend title** | nothing | never shortened | `place_legend` |
| **Font sizes** | nothing | 12 px, 11 px in bars and warnings, at every size | constants |
| **Legend position** | nothing | always on top, even on a wide, short terminal | both files |
| **Charts per image** | nothing | one | `Chart::draw` |

The last six rows were checked by drawing plans with the hidden
`render draw --to png --width N`, from today's release build:

- **The timeline from `ci-runs.json` at 240 px:** the x axis title
  "started_at → finished_at (PDT/PST)" runs past the right edge.
- **A line chart with a 76-character column name at 400 px:** its legend
  entry is cut at the right edge; in separate panels, its panel title is.
- **A timeline with a 70-character state at 240 and 400 px:** the legend
  entry is cut, while the lane names are shortened in the middle, as
  designed.

So the answer to Max's question is: yes for ticks, rows, lane labels and
warnings, which adapt to the width, the height and the labels' lengths; no
for four texts that have no width to fit, for the legend's position, and
for anything beyond one chart.

### Box layout or chart layout

| Piece | Kind | Would an engine do it? |
|---|---|---|
| **Legend wrapping** | box | yes: flex-wrap |
| **Stacking** legend, panels, x axis, warnings | box | yes: a flex column |
| **Margins from label widths** (lane labels, y tick labels) | box, mostly | yes, as a grid column sized `auto` or `fit-content(30%)`; but the y labels depend on the panel's height, so their ticks must be chosen first |
| **Warnings area** | box | yes, as a text leaf whose height the measure function gives |
| **Grid of charts** | box | yes: grid, with `repeat(auto-fill, …)` |
| **Shortening text to its box** | text | no: the engine gives a width, we shorten |
| **Fitting the tick count** | chart | no |
| **Last tick label past the plot** | chart | no: the label hangs outside the plot's box |
| **Labels inside bars** | chart | no |
| **Rows that shrink to fit a height** | chart | partly: a flex child can shrink, but the 5, 8, 16 and 28 px rules and "stop short at full height" are ours |
| **Height from width** (40%) | chart | partly: CSS's `aspect-ratio` |
| **Fade past the data's end** | chart | no |

Counting the lines that place boxes, as against chart rules and painting:

- **`src/draw/bars.rs`:** about 55: the legend's height and placement
  (`place_legend`, 24), the margin from lane labels, and the chrome sum.
- **`src/charts/linechart/draw.rs`:** about 65: its own copy of
  `place_legend` (20), legend and title heights, stacking panels, and the
  margin from y labels.
- **`src/draw/warnings.rs`:** about 10, for its height and line positions;
  wrapping and cutting text (35) stay.

An engine could remove about 100 of these 130 lines; the experiment below
suggests it would add 150–250 lines of tree building and glue, so single
charts get longer, not shorter. Without an engine, sharing the two copies of
`place_legend` and giving every text a width to fit would remove about 20
lines and fix the clipping.

### The cut-offs in the history

The history is in feature commits, so the fixes are folded into them. The
session records and commit messages show these:

| Cut-off | Cause | Fixed by | Would an engine have prevented it? |
|---|---|---|---|
| **The last x tick label clipped at the right edge** (while building line charts, 2026-12-13) | a label centered on the last tick hangs past the plot | the two-pass right edge in `c6c2730` | no: ECharts and matplotlib solve it the same way, by shrinking the plot and laying out again |
| **Flame chart rows cut** (2026-12-14) | planning cut deep levels, and rows had a minimum height | `6bf8ebc`: up to 64 rows, and rows without labels as thin as 5 px | no: a cap in planning and a row-height rule |
| **Labels shortened, wrapped or left out when they'd have fit** | `font::width` used ab_glyph, which ignores Inter's GPOS kerning, so text measured wider than resvg draws it | `8da74bc`, on the branch `agents/measure-text-widths-with-harfrust`, not yet merged | no: an engine uses whatever measure function it's given |
| **Long warnings cut with `…`** | by design: two lines per warning (`MAX_LINES`) | — | no |
| **About 80 overlapping year ticks** to the year 9999 ([ideas.md, since fixed](https://github.com/maxburs/render-press/blob/b26d55b/docs/ideas.md#known-problems)) | the coarsest time tick is 100 years | open | no: a tick rule |
| **Legend entries, panel titles, axis titles clipped** (found here) | drawn with no width to fit | open | it would give each one a width, but shortening it is still ours |

I couldn't find a commit or session note about "bars getting cut off" other
than the flame chart's rows; that is probably the one Max remembers.

## 2. Layout engines in Rust

| Engine | What it is | For | Against | Verdict |
|---|---|---|---|---|
| **[taffy](https://github.com/DioxusLabs/taffy) 0.17.0** (2026-12-16, MIT) | CSS block, flexbox and grid, and now [grid lanes](https://github.com/DioxusLabs/taffy/releases/tag/v0.17.0) | Follows the CSS specs, so MDN documents it; measure functions for text; `fit-content`, `minmax`, `repeat(auto-fill)`, `flex-wrap`, even `flex-wrap: balance`; Serde support for its styles; used by Servo, Bevy, Blitz, Slint, Zed's GPUI and Floem ([README](https://github.com/DioxusLabs/taffy/blob/v0.17.0/README.md)); pure Rust, three small dependencies | No subgrid; still 0.x, so each minor version may break the API (eight releases since July, 0.12.2 to 0.17.0); styles are verbose in Rust; +317–385 KB stripped | **The one to try**, for dashboards |
| **[morphorm](https://github.com/vizia/morphorm) 0.10.0** (2026-12-01, MIT) | Vizia's one-pass layout: rows, columns, grid, overlay, stretch units | Simpler than CSS; one dependency | No wrapping, so no legend flow or auto-fill; made for Vizia; 335 stars | No |
| **[yoga](https://github.com/bschwind/yoga-rs) 0.5.0** (2025-01-16, MIT) | Rust bindings to Meta's Yoga, in C++ | Proven in React Native | Flexbox; grid in Yoga's C++ is partial at most (not checked); built with `bindgen` and `cc`, so the Nix build needs libclang; bindings last released in January 2025; in [taffy's benchmarks](https://github.com/DioxusLabs/taffy/blob/v0.17.0/README.md#benchmarks-vs-yoga) taffy is about as fast, and much faster on deep trees | No |
| **[Blitz](https://github.com/DioxusLabs/blitz)** (blitz-dom 0.2.4, 0.3.0-beta.8 on 2026-12-17) with [Stylo](https://github.com/servo/stylo) 0.26.0 | A modular HTML and CSS engine: Stylo for CSS, taffy for boxes, parley for text | Real CSS, with media queries; could draw an HTML dashboard to an image | Beta by its own README; Stylo is MPL-2.0 and large; brings HTML and CSS parsing to place a few boxes | No, unless `render` describes charts as HTML, which is the web family |
| **Typst's layout** ([typst](https://crates.io/crates/typst) 0.15.1, 2026-07-17) | `grid`, `stack`, `place`, and `layout(size => …)`, which gives the space available | Grids with `fr` tracks; responsive by asking for the size | Only through Typst markup; another report covers Typst as a renderer | Only if Typst draws |
| **[ratatui](https://github.com/ratatui/ratatui)'s `Layout`** (0.30.2) on [kasuari](https://github.com/ratatui/kasuari) 0.4.13 | A Cassowary constraint solver over terminal cells | Made for cells; fits a full-screen terminal mode | Rows and columns only, no wrapping or auto-fill | Only if full-screen mode uses ratatui |
| **[clay-layout](https://crates.io/crates/clay-layout) 0.4.0** (2025-06-03) | Bindings to Clay, a C layout library | Small and fast | C; 4,353 downloads in all | No |

**taffy in other renderers.** [egui_taffy](https://crates.io/crates/egui_taffy)
0.17.0 (2026-12-18) puts taffy inside egui, Bevy's UI is built on it, and
[iocraft](https://crates.io/crates/iocraft) 0.9.7 lays out terminal
programs with it. So a taffy layout carries across the GPU, GUI and
terminal families, and in Bevy, whose UI already uses it, the size it adds
is already paid.

**Text measurement.** An engine asks a measure function how big a leaf is
for a given width: min-content, max-content or a definite width. `render`
already has what it needs:

- **`font::width`** in `src/kit/svg/font.rs` measures one line; a measure
  function for labels returns that width, or less if the label may be
  shortened, and one for warnings counts wrapped lines, as `wrap` does.
- **[harfrust](https://github.com/harfbuzz/harfrust) 0.16.2** is already in
  the program through usvg, so measuring with it, as the branch above does,
  adds nothing and matches what resvg draws.
- **[parley](https://github.com/linebender/parley) 0.14.0** (2026-12-02)
  lays out paragraphs: line breaking, bidi and alignment. Blitz pairs it
  with taffy. It brings fontique, which finds system fonts, and `render`
  only needs one embedded font, so it's more than we need for labels.

**When text is measured matters.** With an engine, labels are measured
during layout, so the measure function must give the same widths the
renderer draws. That's true of any renderer we draw with ourselves; it's the
bug `8da74bc` fixes.

## 3. How chart systems fit labels and layouts

| System | Layout of one chart | Labels that don't fit | Several charts |
|---|---|---|---|
| **[Vega-Lite](https://vega.github.io/vega-lite/docs/size.html) 6.5.0** | `width`/`height` set the plot; `autosize: pad` (the default) grows the image to fit axes and legends; `fit` shrinks the plot to fit a size; `width: "container"` follows the page | [`labelOverlap`](https://vega.github.io/vega/docs/axes/) drops every other label, on by default for continuous axes; `labelFlush` aligns the end labels inward on continuous x axes; `labelLimit` caps a label's length in pixels; `labelAngle` rotates | `hconcat`, `vconcat`, `concat` with `columns`, `facet`; sizes add up from the unit charts, and `fit` and `"container"` work only for single or layered charts |
| **[Observable Plot](https://github.com/observablehq/plot/blob/main/docs/marks/axis.md) 0.6.19** | fixed margins: a left y axis takes 40 px, a bottom x axis 30 px | "axis margins are not automatically sized to make room for tick labels", for "consistent layout across plots": shorten them, wrap with `lineWidth`, `textOverflow: "ellipsis"`, or raise the margin; `tickSpacing` sets the space per tick | facets |
| **[ECharts](https://github.com/apache/echarts-doc/blob/master/en/option/component/grid.md) 6.1.0** | v6 lays out the axes first, then shrinks the plot if labels or names would overflow (`grid.outerBoundsMode`), replacing `containLabel` | `axisLabel.interval: "auto"` skips labels, `hideOverlap`, `rotate`, `alignMinLabel`/`alignMaxLabel`, and `overflow: "truncate"` with an `ellipsis` | several `grid`s placed by hand, and in v6 a matrix coordinate system |
| **[matplotlib](https://github.com/matplotlib/matplotlib/blob/main/galleries/users_explain/axes/constrainedlayout_guide.py) 3.11.2** | `layout="constrained"` makes room for tick labels, titles, legends and colorbars | `autofmt_xdate` rotates dates; ticks from locators | grids of axes, aligned; its [code](https://github.com/matplotlib/matplotlib/blob/main/lib/matplotlib/_constrained_layout.py) runs the layout twice, because tick labels change once axes move, and uses the kiwisolver constraint solver |
| **ggplot2 4.0.5 with [patchwork](https://github.com/thomasp85/patchwork/blob/main/vignettes/guides/layout.Rmd) 1.3.2** | margins from the plot's parts | `guide_axis(n.dodge, check.overlap)` | patchwork "does its utmost to align the plotting areas" across plots, collects shared legends and axes, and takes text designs like `"AAB"` |
| **[Plotly](https://github.com/plotly/plotly.js/blob/master/src/plots/cartesian/layout_attributes.js) 4.3.1** | fixed margins; `automargin` grows them for long tick labels, off by default | `tickangle: "auto"` tries 0°, 30°, then 90°; `ticklabelstep`; `ticklabeloverflow` hides labels past the plot or page | subplots with domains |

What they have in common:

- **Margins from labels:** Vega-Lite, ECharts, matplotlib, ggplot2 and
  Plotly's `automargin` measure labels and grow the margins, as `render`
  does. Observable Plot chose fixed margins, so charts line up.
- **Two passes:** matplotlib runs its layout twice and ECharts lays out then
  shrinks, as `render` does with the last tick label. None of them uses a
  box engine for the inside of a chart.
- **Labels that don't fit:** they rotate, skip, shorten with `…`, or hide.
  `render` fits fewer ticks instead, which suits time axes, and shortens
  names in the middle. It never rotates labels.
- **Several charts:** the hard part is lining up plot areas, which
  patchwork and matplotlib do and CSS grid can't without subgrid.

## 4. Dashboards and responsive charts

### A 2×2 dashboard in terminal cells

Inline, `render` draws 8 CSS pixels per column, so 200 columns are 1600
pixels and 100 are 800. Say a chart needs 75 columns (600 pixels) to read
well: two columns of charts from 151 terminal columns, one below that.

By hand, as in the experiment:

```rust
let cols = if width >= 2.0 * MIN_CHART + GAP { 2 } else { 1 };
let cell = (width - GAP * (cols - 1) as f32) / cols as f32;
for row in charts.chunks(cols) {
    // Each chart's height for `cell`, from its own layout; the row is
    // as tall as its tallest chart.
}
```

With taffy, the grid picks the columns itself:

```rust
Style {
    display: Display::Grid,
    size: Size { width: length(width), height: auto() },
    grid_template_columns: vec![repeat(
        RepetitionCount::AutoFill,
        vec![minmax(length(MIN_CHART), fr(1.0))],
    )],
    gap: Size { width: length(GAP), height: length(GAP) },
    ..Default::default()
}
```

In the experiment each chart was its own subtree of boxes. In `render`, each
chart would more simply be a leaf whose measure function returns the chart's
height for the width it's given, by calling the chart's own layout. Units can
be cells instead of pixels: taffy rounds to whole units by default, so each
chart lands on whole cells, which kitty's placement needs if each chart is
its own image.

The two are the same length for a fixed 2×2. taffy pays off when:

- a chart spans two columns, or a column holds a stack of small charts;
- the layout is written by users, for example in a Nushell dashboard
  script, where CSS's grid is a language we wouldn't have to invent;
- the renderer already contains taffy, as Bevy does, or egui with
  egui_taffy.

Hand layout stays simpler when the dashboard is a list of charts in one or
two columns. Either way, lining up plot areas across a row (so the x axes
sit at the same height and the y axes share a left edge) means a second
pass over each chart's margins, which taffy can't do for us without subgrid.

### What "responsive" means for one chart

Terminals are wide and short: 200 by 50 cells is 1600 by 736 pixels after
the spare rows. For a single chart, responsive could mean:

- **Fewer ticks** as the width shrinks: done.
- **Shorter labels:** done for lane names; to do for legend entries, panel
  titles and the axis title.
- **A legend beside the plot when wide**, so a long legend doesn't take
  rows from the chart, and above it when narrow.
- **Smaller panels**, then side-by-side panels when the terminal is wide
  and short, instead of stacking them all.
- **Dropping the axis title** when height is short, folding the zone into
  the last tick label.
- **No smaller fonts:** VS Code already blurs images, so text shouldn't
  shrink below 11 px.

These are choices of structure made from the size, like CSS media queries.
taffy has no media queries: its styles come from our code, so these stay
`if`s in our code with or without it. Flex-wrap can drop a legend onto its
own row when the plot needs the width, without an `if`, but turning a column
of entries into a row of them still takes one.

## 5. The experiment

A small Rust program laid out the boxes of a timeline-like chart (legend,
lane labels, plot, x axis, warnings) and a 2×2 dashboard of four, once by
hand and once with taffy, at 1600, 800 and 400 pixels. It used taffy 0.17.0,
rustc 1.99.1 from the repo's dev shell, and the default release profile, as
`render` does, on Apple silicon. Text was measured as 0.55 em per
character. It was built outside the repo and isn't kept.

| | By hand | taffy, default features | taffy, flexbox and grid only |
|---|---|---|---|
| **Program size** | 546,208 B | 1,007,248 B (+461 KB) | 930,592 B (+384 KB) |
| **Stripped** | 425,968 B | 810,624 B (+385 KB) | 743,568 B (+317 KB) |
| **One chart's layout** | 59 lines | 184 lines, plus 59 for the measure function and glue | same |
| **Dashboard layout** | 28 lines | 28 lines | same |
| **Time, one chart** (27 nodes) | — | 17–50 µs | — |
| **Time, dashboard** (100 nodes) | 3.4–5.8 µs | 82–339 µs to lay out again; 16–52 µs to build the tree | — |

Line counts are after `cargo fmt`. Times varied about four times between
runs, since other agents shared the machine.

What it showed:

- **The boxes match.** Both put the legend, labels, plot, axis and warnings
  in the same places, to within the 30% cap's definition (taffy's
  `fit-content(30%)` is 30% of the space inside the padding).
- **The dashboard reflows.** At 1600 pixels taffy gave two columns of 792
  pixels; at 800 pixels, one column of 800. The grid stretched the shorter
  chart in a row to the taller one's height, which lines up their bottoms.
- **One mistake to know:** `repeat(auto-fill)` needs a definite width on
  the grid itself. Without one, taffy made a single column 1202 pixels wide
  at both widths, wider than the 800 given. In a page, the page's width
  makes the grid's width definite; in taffy, the root needs one set.
- **Long legend entries get a width.** taffy gave the 70-character entry
  384 pixels at 400 wide, so it could be shortened to fit. The hand version
  needed one more `min` to do the same.
- **Text is measured little:** 104 measure calls for a 100-node dashboard,
  thanks to taffy's cache.
- **The API churns:** `AlignItems::Center` is now `AlignItems::CENTER` and
  `align_items` takes the value without `Option`, unlike older examples.
- **It's cheap at runtime.** Even 0.34 ms per dashboard is small next to
  6 ms to draw a line chart's SVG and 28 ms to its PNG, and leaves room for
  several frames a second.

The size is about 6% of today's 5.6 MB stripped program. I measured it in a
small program, so in `render` the share of the standard library already
linked may make it a little less.

## 6. Recommendation

- **Split layout from painting, now or with the renderer change.** Each
  chart's `draw` would first compute a layout (the plot's rectangle, the
  scales, the ticks, each text with its box and its shortened form) and
  then paint it. That costs little and pays back three ways:
  - **One layout, several painters:** SVG, tiny-skia or vello pixels, or a
    window can paint the same layout.
  - **Crisp text:** terminal text over an image's marks
    ([ideas.md](../../../ideas.md#research-to-try)) needs each label's place
    in cells, which a layout gives and painting hides.
  - **Interaction:** hover and zoom map the mouse back to data through the
    plot's rectangle and scales.

  This is independent of the renderer we pick, as long as we draw the chart
  ourselves. Renderers that do their own layout, such as Typst or
  Vega-Lite in a page, replace this step instead of using it.
- **Fix the clipping without an engine.** Give legend entries, panel titles,
  the axis title and the legend's title a width, and shorten them with
  `shorten` or `cut`. Share the two `place_legend` functions.
- **Don't use taffy inside single charts.** It wouldn't have prevented any
  of the cut-offs, it triples the layout code, and the parts that need care
  are chart rules it doesn't know.
- **Try taffy for dashboards, and decide then.** If dashboards stay one or
  two columns of charts, hand layout is enough. If they need spans, nesting,
  layouts users write, or run in a GUI that already contains taffy, taffy
  is the engine to use: it's maintained, pure Rust and MIT, it built in
  the dev shell with no system libraries, and it adds about 0.3–0.4 MB.

## For the bakeoff

The dashboard spike should test:

1. **Reflow:** the 2×2 at 200 and 100 columns (1600 and 800 pixels), and a
   short terminal of about 40 rows: two columns, then one, with each chart
   fitting its height.
2. **Nothing clipped:** a chart with a 70-character legend entry, a long
   panel title, long lane names and a two-line warning; check
   automatically that every text's box is inside the image, for example
   from usvg's bounding boxes.
3. **Aligned plots:** in each row, the plots' left edges and x axes line up
   even when the charts' y labels differ in width.
4. **Hand against taffy:** the same dashboard both ways, comparing lines of
   layout code, size added (stripped), and time per layout, as here.
5. **Cells:** a layout in terminal cells, with each chart on whole cells,
   so a live chart can be replaced by its kitty image id without redrawing
   the others.
6. **One layout, two painters:** the layout as data, painted by the image
   renderer and also used to place terminal text labels or hover, to check
   that layout really is separate from drawing.
7. **Measurement:** labels measured with the same shaping the renderer
   draws with (harfrust for resvg), so nothing is shortened too soon.

## What was checked, and how

- **Checked by running:** the responsive behavior and the clipping, by
  drawing plans with today's release build at 240, 400, 800 and 1600
  pixels; taffy's sizes, times and boxes, in the experiment above.
- **Checked in sources:** taffy's features, release notes and users (its
  README, Cargo features and the v0.17.0 release); morphorm's lack of
  wrapping (its README); Blitz's status and parts (its README); Vega-Lite's
  autosize limits and label defaults (its docs and v6 schema); Observable
  Plot's fixed margins (its docs); ECharts 6's outer bounds and label
  options (its option docs and upgrade guide); matplotlib's two passes and
  kiwisolver (its source); patchwork's alignment (its layout guide);
  Plotly's `automargin` default and tick angles (its source).
- **Versions and dates:** from the crates.io API, npm, CRAN, PyPI and
  GitHub releases on 2026-12-19.
- **Not checked:** whether Yoga's C++ now has grid (one secondary source
  says partly); the size Blitz, morphorm or parley would add; how taffy's
  size changes inside `render` rather than a small program; `nix build`
  with taffy added; and whether other users of taffy listed in its README
  still use it.
- **The history:** the cut-off fixes are folded into feature commits, so
  their causes come from commit messages and session records, not from
  separate fixes.
