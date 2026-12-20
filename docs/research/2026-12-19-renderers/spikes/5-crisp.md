> These are the notes the agent that built this spike wrote. `$SCRATCH` stands
> for the scratch folder it worked in, which wasn't kept: the code is in
> [5-crisp.patch](./5-crisp.patch), and the overview in [README.md](./README.md).

# Spike 5: crisp text, labels as terminal text and marks as an image

Built on 2026-12-20 on branch `spike/crisp`, on top of spike 1 (`spike/scene`,
e142fd8). The worktree is
`$SCRATCH/wt/crisp`.
Below, `WT` is that path and `NOTES` is this folder.

## What it does

`render spike crisp PLAN` draws a plan in the terminal with every text (legend,
lane labels, tick labels, axis title, warnings, labels inside bars) written as
real terminal text, and everything else (bars, lines, grid, swatches, shading)
as one kitty image under the text.

1. It asks the terminal for its colors and its cell size, in the same batch
   `render` already sends: `OSC 1337;ReportCellSize` (exact, with the scale)
   and `CSI 16 t` (whole pixels, no scale), before DA1, with the existing 1 s
   timeout. ReportCellSize wins. With only `16 t` it assumes a scale of 2.
   With neither it falls back to 8×16 CSS px, which is what `render` assumes
   today. `--cell 7.22x14@2` skips the question.
2. It draws the plan with `Style { cells: Some(Cells { width, height }), .. }`.
   With cells, the chart measures each text as its character count times the
   cell width and puts it on whole cells, so margins come from the widest
   label in cells. Nothing else in the chart changes.
3. It splits the scene: `Shape::Text` becomes text on a cell grid (snapped,
   with the error measured), everything else stays in the scene.
4. It writes, inside mode 2026: each row of text with truecolor SGR (the
   terminal's own foreground uses the default color), skipping empty cells
   with `CSI n C`, then `CSI rows A` back to the top-left cell, then the marks
   as one PNG with `a=T,f=100,q=2,C=1,z=-1,c=cols,r=rows`, then `CSI rows B`
   to the line below the chart. The PNG is exactly cols×cell width by
   rows×cell height, times the scale, so the terminal doesn't stretch it.
5. With `--images-off`, there's no image: each rectangle (bars, swatches,
   the fade of open bars) becomes left-block characters (`▏`…`█`), to an
   eighth of a cell across and a whole cell down, with the bar's color as
   the background of any text written over it. Lines aren't drawn.

## Where

| Commit | What |
|---|---|
| 37efd30 | Ask for the cell size (`terminal::ask_cells`, `Answers::cell`, `CellSize`, `text_width`); `Style::cells`; `src/draw/grid.rs`; bars (timeline and flame chart) and warnings laid out on cells |
| e1a6569 | `src/spike/crisp.rs`: the `render spike crisp` command, the text grid, the block fallback, the kitty placement; `Scene::pixels_at` |
| 49b0f1c | Line charts on cells, with y ticks on the middles of rows |
| 73c770a | `--bench N`: crisp against today's single image, same binary |
| e0b07e0 | rustfmt on the files I touched |

Lines changed (e142fd8..e0b07e0, before rustfmt's small changes):

| File | +/− | |
|---|---|---|
| `src/draw/grid.rs` | +56 | new: `Grid` (width, snap, snap_up, line, pick, centered) |
| `src/draw/bars.rs` | +64 −36 | timeline and flame chart |
| `src/charts/linechart/draw.rs` | +83 −39 | line chart |
| `src/draw/warnings.rs` | +28 −14 | |
| `src/draw/axes.rs` | +5 −6 | `fit_ticks` takes a width function |
| `src/draw/mod.rs` | +13 | `Style::cells`, `Cells` |
| `src/kit/terminal/query.rs`, `mod.rs` | +149 −14 | the cell-size query and replies, `text_width`, a test |
| `src/kit/svg/mod.rs` | +24 | `Scene::pixels_at` |
| `src/spike/crisp.rs` | +573 | the command |

Default `render` is unchanged: the SVGs of all four fixtures are
byte-identical to e142fd8's, the default terminal query is the same bytes,
and the 7 snapshot `.snap.new` files insta rewrote differed only in
`assertion_line`.

## How to run

Build in the dev shell:

```sh
cd $WT && nix develop -c cargo build --release
```

The plans in `NOTES/plans/` were made with `render <chart> <fixture> --plan`
(see the brief). Inline, in a terminal:

```sh
$WT/target/release/render spike crisp NOTES/plans/1-timeline.json
$WT/target/release/render spike crisp NOTES/plans/3-flame.json      # labels inside bars
$WT/target/release/render spike crisp NOTES/plans/2-users.json      # line chart, two panels
$WT/target/release/render spike crisp --images-off NOTES/plans/1-timeline.json
RENDER_CRISP_STATS=1 $WT/target/release/render spike crisp NOTES/plans/1-timeline.json
```

`--cols N` sets the width; `--theme dark|light` and `--cell WxH@S` skip the
query (both, and output can go to a file for `capture.ts`).
`RENDER_CRISP_STATS=1` prints the cell size and where it came from, the worst
snap error, and times and bytes.

**For iTerm2** (where `z=-1` and the cell size are unverified), in a window
of 100 or more columns, run these one at a time, after a `clear`:

```sh
W=$SCRATCH
for p in 1-timeline 3-flame 2-users; do RENDER_CRISP_STATS=1 $W/wt/crisp/target/release/render spike crisp $W/spike-notes/crisp/plans/$p.json; done
```

Look for: the stats line saying `(ReportCellSize)` and the scale (2 on a
Retina screen); lane labels on their bars; tick labels under their ticks;
the flame chart's white labels on the bars, not holes; then resize the
window narrower and wider and see whether text and image come apart.

**VS Code harness** (from the main checkout, which has node_modules):

```sh
cd $REPO   # the repo
nix develop -c node tools/term-harness/src/live.ts --theme dark-modern --cols 100 --rows 40 --shot NOTES/shots/crisp-timeline-dark-100.png -- env TERM_PROGRAM=vscode $WT/target/release/render spike crisp NOTES/plans/1-timeline.json
nix develop -c node tools/term-harness/src/live.ts --theme dark-modern --cols 100 --rows 40 --shot NOTES/shots/image-timeline-dark-100.png -- env TERM_PROGRAM=vscode $WT/target/release/render timeline $WT/tests/fixtures/synthetic/ci-runs.json
nix develop -c node tools/term-harness/src/live.ts --images-off --theme dark-modern --cols 100 --rows 40 --shot NOTES/shots/text-timeline-dark-100.png -- env TERM_PROGRAM=vscode $WT/target/release/render spike crisp --images-off NOTES/plans/1-timeline.json
```

**Resize** in xterm.js: `NOTES/resize.ts` (scratch) feeds a file of raw
output to the harness page, screenshots, calls `term.resize`, screenshots,
and resizes back. `NOTES/kitty.ts` wraps a PNG in the kitty escape, as
`render` does inline, for the image-only comparison.

```sh
$WT/target/release/render spike crisp --cell 7.22x14@2 --theme dark --cols 100 NOTES/plans/1-timeline.json > crisp.bin
nix develop -c node NOTES/resize.ts dark-modern 100 70 NOTES/shots/resize-crisp crisp.bin
```

**Timing,** for a quiet machine (no terminal needed):

```sh
for p in 1-timeline 3-flame 2-users 4-ci-daily; do for c in 100 200; do echo "$p $c"; $WT/target/release/render spike crisp --cell 7.22x14@2 --theme dark --cols $c --bench 30 NOTES/plans/$p.json; done; done
```

**Size:** `cp target/release/render x && strip x && ls -l x`, at e142fd8 and
at e0b07e0.

## Versions

rustc 1.99.1 and Node 24.22.3 from the dev shell; xterm.js 6.1.0-beta.337 and
@xterm/addon-image 0.10.0-beta.335 in `tools/term-harness`, through
playwright-core 1.66 and the installed Chrome. No new crates: the cell-width
table in `text_width` stands in for unicode-width.

## Results

### It works in VS Code's engine

Text first, then the image with `z=-1`, gave sharp terminal text over the
marks in every case: timeline, flame chart and line chart, dark and light,
100 and 160 columns. xterm.js answered `ReportCellSize=14.000;7.220;2.000`
and `CSI 16 t` with `6;14;7`.

- **Alignment:** exact. Every left- and right-anchored text landed on a
  whole cell (worst snap 0.00 px); labels inside flame chart bars are
  0.5 px off vertically, which rounds to the right row. Lane labels sit on
  their bars, y tick labels on their gridlines, tick labels under their
  ticks (centered labels go to the nearest cell, so up to half a cell off
  their tick, which isn't visible).
- **Sharpness:** compare `shots/crop-crisp-legend.png` with
  `crop-image-legend.png`, `crop-crisp-ticks.png` with
  `crop-image-ticks.png`, and `crop-crisp-flame.png` with
  `crop-image-flame.png`. Terminal text is as sharp as the prompt; the
  image's Inter text is visibly soft. The marks (bars, swatches, lines) are
  equally soft in both: the add-on still stores the image at CSS size.
- **Text inside bars** (the flame chart, and timeline bars wide enough for
  their state) works: white or black text over the bar's color, with no
  holes, because the text was written before the image. In the text-only
  fallback, the label's cells get the bar's color as their background.
- **Compactness:** a row of bars is one cell, so the timeline takes 14 rows
  instead of about 20, and the flame chart 13 instead of about 21. Bars are
  thinner (11 of 14 px) than today's 16–28 px rows.
- **Fewer labels fit.** Menlo at 7.22 px a character is wider than Inter at
  11–12 px, and the real cell (7.22 px) is narrower than the 8 px `render`
  assumes. So the daily-users chart at 100 columns gets 3 x ticks (monthly)
  instead of 12 (weekly), and "unit tests", "lint" and "restore" no longer
  fit in their flame chart bars.

### Rough numbers

Apple silicon, other agents building (load high), median of 30, `--bench`
(drawing to bytes, not writing to a terminal):

| Plan | Cols | Crisp: marks image | Crisp: bytes | Today: whole image | Today: bytes |
|---|---|---|---|---|---|
| timeline | 100 | 10.5 ms | 28 KB | 17.1 ms | 91 KB |
| timeline | 200 | 12.2 ms | 46 KB | 23.8 ms | 130 KB |
| flame chart | 100 | 3.8 ms | 20 KB | 11.7 ms | 138 KB |
| flame chart | 200 | 7.1 ms | 36 KB | 19.5 ms | 203 KB |
| daily users | 100 | 5.2 ms | 108 KB | 11.5 ms | 230 KB |
| daily users | 200 | 23.7 ms | 366 KB | 35.1 ms | 540 KB |

"Marks image" is rasterizing with resvg and PNG `Fast` encoding; drawing the
scene is under 0.4 ms either way. Crisp is faster because it rasterizes no
text and a shorter image, but the charts aren't the same size, so this
isn't a fair race; it says the text pass costs nothing.

**Size added,** release build stripped: 5,729,048 → 5,778,784 bytes,
+49.7 KB (+33 KB before the line chart and `--bench`). No new crates, so no
cargo feature.

### Resize doesn't reflow

The chart is drawn once for the width at the time. In xterm.js, narrowing
the terminal from 100 to 70 columns rewraps the long text lines (tick labels
spill onto the next row and push the axis title down) and the image's tiles,
which belong to cells, mostly vanish or scatter; widening to 130 does the
same to the image. Widening back to 100 restored it all, as xterm.js keeps
the buffer. Today's image-only chart scatters in the same way when narrowed
(`shots/resize-image-*`), so crisp isn't worse in VS Code; its text at least
stays readable. In iTerm2 and kitty, images stay put on the screen while
text reflows, so crisp text would slide off its marks until redrawn. Not
tested. Either way, a resize needs a redraw (for example on `SIGWINCH` in a
live chart), and a chart left in the scrollback stays broken.

### The text-only fallback (`--images-off`)

Readable and always sharp, and the same layout: legend, lanes, ticks and
labels are identical. Bars become eighth-cell blocks: dense timelines look
busy, flame charts look good (`shots/text-flame-dark-100.png`). The harness
exaggerates it: its DOM renderer draws block glyphs from Menlo, shorter than
the cell, so reverse-video and two-color cells show thin `┐`-like edges;
VS Code's WebGL renderer and iTerm2 draw blocks edge to edge. Lines, grid
and the axis aren't drawn in text: the line chart would need braille.

## Screenshots (`shots/`)

All from `live.ts` at 2× density, except the resize ones (`resize.ts`).

- `crisp-timeline-dark-100`, `image-timeline-dark-100`: 100 columns, dark.
- `crisp-timeline-dark-160`, `image-timeline-dark-160`: 160 columns, dark.
- `crisp-timeline-light-100`, `image-timeline-light-100`: light-modern.
- `crisp-flame-dark-100`, `image-flame-dark-100`: labels inside bars.
- `crisp-users-dark-100`, `image-users-dark-100`, `crisp-users-light-160`,
  `crisp-cidaily-dark-100`, `image-cidaily-dark-100`: line charts.
- `text-timeline-dark-100`, `text-flame-dark-100`: `--images-off`, in the
  harness with images off.
- `crop-crisp-*`, `crop-image-*`: the same regions, for sharpness.
- `resize-crisp-{before,after-70,back-100}`,
  `resize-crisp-wider-{before,after-130,back-100}`,
  `resize-image-{before,after-70,back-100}`.

## Problems found

- **The layout must know it's on cells.** Snapping after drawing isn't
  enough: margins, legend spacing, label fits and tick counts all depend on
  text widths, so the chart's own code has to measure in cells. The
  smallest change was a `Grid` passed through `Style`, used in place of
  `font::width` and a few constants (about 150 changed lines across bars,
  warnings and the line chart).
- **Rows are one cell tall.** A 2-cell row can't center a 1-cell label, so
  rows of bars are fixed at one cell; `Height::Fill` can't make bars thicker.
- **Line charts lose plot height.** Each panel is sized to a whole number
  of rows between ticks, so the plot can lose up to a third of its height
  (the ci-daily chart drew 16 rows, not about 20).
- **Wide text loses labels**, as above.
- **Fallback cell size is a guess.** Without `ReportCellSize`, `CSI 16 t`
  gives whole pixels (7, not 7.22, in VS Code: a 3% error, 22 px at
  100 columns) and no scale; iTerm2 3.7.10 answers in points and
  3.7.11beta1 in device pixels.
- **Files can't use it.** `--out` still needs labels in the image.
- **Order matters in xterm.js.** Any text written later into the image's
  cells erases the image there, so updating a label means placing the image
  again.
- **The query grew by two questions**, which every terminal must answer or
  ignore before DA1.

## What a real implementation would need

- Split layout from painting, as the layout report recommends: compute
  boxes and text positions once, in cells or pixels, then paint them as SVG,
  pixels, or terminal text plus an image. The `Grid` here is a shortcut for
  that.
- `unicode-width` (or our table) for text widths, and shortening by cells.
- Rows of 1 cell for bars, with an option for 2 and labels in the first
  cell; y ticks chosen so they fall on row middles without losing height
  (pick the tick count from the rows available).
- A redraw on resize for live charts; static charts stay as drawn.
- Detecting images off (no kitty reply) and using the text fallback, with
  braille for lines.
- Deciding what files do: keep today's drawing, or draw the cell layout
  with a monospace font, as malevich does.

## What I'd do differently

- Design the cell layout first, as its own painter of a shared layout,
  instead of bending the pixel layout to cells with a `Grid` threaded
  through `Style`.
- Try 2-cell rows with the label on the first row; the 1-cell rows look
  dense at 160 columns.
- Test iTerm2 before building the fallback, since `z=-1` there is the main
  unknown.

## Not verified

- Anything in iTerm2 or kitty: `z=-1` under text, the order rule, cell size
  replies, resize. The command above is ready to run.
- VS Code's WebGL renderer: the harness uses the DOM renderer, so block
  characters and text-over-image there were not seen.
- Timings are rough: the machine was loaded.
- The code wasn't reviewed by a second model.
