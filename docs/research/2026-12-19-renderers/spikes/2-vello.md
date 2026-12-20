> These are the notes the agent that built this spike wrote. `$SCRATCH` stands
> for the scratch folder it worked in, which wasn't kept: the code is in
> [2-vello.patch](./2-vello.patch), and the overview in [README.md](./README.md).

# Spike 2: the same scene drawn by vello_cpu

A second painter for spike 1's `Scene`, using vello_cpu 0.5.0 instead of
resvg. It's behind a cargo feature, `vello`, and chosen at run time with
`RENDER_PAINTER=vello`. resvg stays the default.

Built on 2026-12-20 on an Apple silicon Mac (10 cores), on a machine loaded
by other agents' builds (load average 12–25). All times are rough.

## What I built, and where

Worktree `wt/vello`, branch `spike/vello`, on top of spike 1 (e142fd8):

| Commit | What |
|---|---|
| 977bff3 | The painter, the `vello` and `vello-threads` features, and `RENDER_PAINTER` |
| b5a0442 | `render spike paint`: times each step from plan to PNG in one process |
| deb7a25 | `RENDER_VELLO_SCALE=1` and `RENDER_VELLO_HINT=1`, to try hinted text at 1× in VS Code |
| 0f853c5 | A test that vello_cpu draws a scene as resvg does |
| d1b8b46 | Fixes from a GPT review: bidi runs and white space as usvg does, size limit, thread cap |

Files:

- `src/kit/svg/vello.rs` (new, 339 lines with the test): the painter. It
  keeps one `RenderContext` and `Resources` and reuses them while the size
  stays the same. Rects are `fill_rect` with the opacity as alpha; lines and
  polylines are `stroke_path` with butt caps and round joins; dots are kurbo
  circles. Text is collapsed as SVG collapses white space, split into bidi
  runs with unicode-bidi, shaped with harfrust in the embedded Inter, placed
  by `Anchor::baseline()` and the shaped advance, and drawn as an unhinted
  vello_cpu glyph run.
- `src/kit/svg/mod.rs`: `Painter` (resvg or vello_cpu, from
  `RENDER_PAINTER`), `Pixels` (either painter's pixmap), and `write_png`,
  the PNG encoder both share. `Scene::png` goes through `Painter`, so
  `Plan::png`, `Plan::png_with`, inline drawing, `--out` and the dashboard
  all use it.
- `src/kit/svg/font.rs`: only `INTER` made `pub(crate)`.
- `src/spike.rs`: `spike live` times `Painter::paint` as "raster" and
  `Pixels::png` as "encode", and says which painter ran; `spike dashboard`
  says which painter ran; new `spike paint`.
- `Cargo.toml`: optional `vello_cpu = "=0.5.0"` (default features off;
  `std`, `text`, `u8_pipeline`), `harfrust = "=0.16.2"` and
  `unicode-bidi = "=0.3.18"`. Feature `vello` turns them on;
  `vello-threads` adds `vello_cpu/multithreading`.

The PNG step takes vello_cpu's pixels with `Pixmap::take_rgba8`, which
demultiplies in place and hands back the buffer, so there's no copy. resvg's
path still copies and demultiplies, as spike 1 does.

Options, read once per painter:

- `RENDER_PAINTER=vello` picks vello_cpu. Without the feature it warns and
  uses resvg.
- `RENDER_VELLO_THREADS=n` adds n worker threads (only with
  `vello-threads`; capped at 255; default 0).
- `RENDER_VELLO_SCALE=1` draws at 1× instead of 2×;
  `RENDER_VELLO_HINT=1` hints glyphs.

Scenes over 65,000 pixels on a side fall back to resvg, and the timings say
so.

## Versions

vello_cpu 0.5.0, with vello_common 0.5.0, glifo 0.6.0, peniko 0.6.1 and
fearless_simd 1.3.0. Shared with resvg 0.51.0: kurbo 0.13.1, skrifa 0.50.0,
read-fonts 0.47.0, harfrust 0.16.2, unicode-bidi 0.3.18, png 0.18.1. The lock
also moved hashbrown 0.17.0 to 0.17.2. rustc 1.99.1 from the dev shell,
ImageMagick 7.1.2-36, hyperfine 2.0.0.

`vello` adds 13 crates: vello_cpu, vello_common, glifo, peniko, color,
etagere, guillotiere, euclid, num-traits, linebender_resource_handle,
fearless_simd_macros, thiserror, thiserror-impl. `vello-threads` adds 9 more
(rayon, crossbeam, ordered-channel, thread_local, either).

## How to run it

From the worktree:

```sh
cd $SCRATCH/wt/vello
nix develop -c cargo build --release --features vello        # or vello-threads
R=target/release/render
NOTES=$SCRATCH/spike-notes/vello
F=tests/fixtures/synthetic

# Files, each painter
$R timeline $F/ci-runs.json --out tl-resvg.png
RENDER_PAINTER=vello $R timeline $F/ci-runs.json --out tl-vello.png

# Live chart, per-step timings
$R spike live --null --cols 100
RENDER_PAINTER=vello $R spike live --null --cols 100
RENDER_PAINTER=vello $R spike live --null --cols 200
# Threads (needs --features vello-threads)
RENDER_PAINTER=vello RENDER_VELLO_THREADS=3 $R spike live --null --cols 200

# Each step from plan to PNG in one process: first run and median of 20
RENDER_PAINTER=vello $R spike paint $NOTES/plans/1-timeline.json $NOTES/plans/2-users.json $NOTES/plans/3-flame.json

# Dashboard
RENDER_PAINTER=vello $R spike dashboard --cols 200 --out dash.png $NOTES/plans/*.json

# Start to PNG
nix shell nixpkgs#hyperfine -c hyperfine -N -w 5 -r 50 \
  "$R timeline $F/ci-runs.json --out t-r.png" \
  "env RENDER_PAINTER=vello $R timeline $F/ci-runs.json --out t-v.png" \
  "env RENDER_PNG=fast $R timeline $F/ci-runs.json --out t-rf.png" \
  "env RENDER_PNG=fast RENDER_PAINTER=vello $R timeline $F/ci-runs.json --out t-vf.png"

# Pixel difference
nix shell nixpkgs#imagemagick -c magick compare -metric AE -fuzz 10% tl-resvg.png tl-vello.png diff.png

# VS Code's terminal (from the main checkout)
cd $REPO   # the repo
nix develop -c node tools/term-harness/src/live.ts --theme dark-modern --cols 100 --rows 30 \
  --shot $NOTES/img/vscode-live-vello.png -- env TERM_PROGRAM=vscode RENDER_PAINTER=vello \
  $NOTES/bin/render-vello spike live --frames 50

# Size
cp target/release/render r && strip r && ls -l r

# Nix, default features, then with vello-threads
nix build --out-link $NOTES/result-default
nix build --impure --out-link $NOTES/result-vello --expr \
  "(builtins.getFlake \"git+file://$PWD\").packages.aarch64-darwin.render.overrideAttrs (o: { cargoBuildFeatures = [ \"vello-threads\" ]; })"
```

`bin/` here has stripped builds of d1b8b46: `render-resvg` (no feature),
`render-vello` and `render-vello-threads`. Each can use either painter.

## What I found

### Pictures: the same, apart from anti-aliased edges

At 2×, Light theme, against the resvg painter (`pixel-diff.txt`):

| Chart | `compare -metric AE -fuzz 10%` | Pixels differing at all | Max | Mean |
|---|---|---|---|---|
| Timeline, 1600×638 | 24 | 53,448 (5%) | 57 | 0.47 |
| Line chart, 1600×958 | 26 | 51,973 (3%) | 61 | 0.22 |
| Flame chart, 1600×652 | 10 | 27,209 (3%) | 60 | 0.21 |

Max and mean are of 255, on the worst channel. Zoomed crops (`img/zoom-*.png`,
resvg above, vello_cpu below) show:

- **Text:** same position, baseline and kerning for every anchor, including
  the "⚠" warning glyph. Differences are a level or two on glyph edges.
- **Lines:** butt ends and round joins match, including the ends at gaps.
- **Thin bars:** match; 1-pixel slivers and the faded "still running" bar
  look the same.
- **The dashboard** at 100 and 200 columns matches too (AE 81 and 72 of
  4.8 and 5.2 million pixels).

`matches_resvg` in `vello.rs` checks this on a small scene: text at each
anchor, a faded rect, a line, a polyline and a dot. Mean difference 0.24 of
255. Moving text half a CSS pixel makes it fail (mean 1.3–2.4).

### Rasterizing: 4× faster; encoding is now most of the time

`render spike live --null`, median of 100 frames, two rounds alternated
(`live-final.txt`):

| | 100 columns (1600×640 px) | 200 columns (3200×640 px) |
|---|---|---|
| resvg: raster | 4.8–5.2 ms | 8.2–8.6 ms |
| vello_cpu: raster | 1.1–1.3 ms | 1.8–2.1 ms |
| resvg: encode (`Fast`) | 5.1–5.4 ms | 9.5–9.9 ms |
| vello_cpu: encode (`Fast`) | 3.0–3.7 ms | 6.1–6.9 ms |
| resvg: total | 10.3–11.3 ms | 18.3–20.5 ms |
| vello_cpu: total | 4.7–5.6 ms | 8.8–9.7 ms |
| PNG a frame, resvg / vello_cpu | 145 / 156 KB | 244 / 268 KB |

Plan (0.4 ms) and draw (0.05 ms) are the same for both. vello_cpu's encode
is faster only because it skips the copy; its PNGs are bigger (below).

Threads (`live-threads-1.txt`, `vello-threads` build): 3 extra threads
halve the raster step (1.2 → 0.6 ms at 100 columns, 2.0 → 1.0 ms at 200),
but its p95 jumped to 19 ms once under load. 7 threads were no faster than
3. With encoding at 3–7 ms, threads aren't worth their 0.26 MB.

In VS Code's terminal (harness, 50 frames at 10 a second), vello_cpu's
frames took 6.7 ms median including the write, against 11.9 ms for resvg.

### Start to PNG: 1.5–2.2× faster, except Balanced line charts

hyperfine, 50 runs (`start-to-png.md`). Instructions don't depend on load:

| Run | Wall, median | Instructions |
|---|---|---|
| Timeline, resvg, `Balanced` (`--out` today) | 33.0 ms | 436 M |
| Timeline, vello_cpu, `Balanced` | 21.8 ms | 242 M |
| Timeline, resvg, `Fast` | 30.3 ms | 342 M |
| Timeline, vello_cpu, `Fast` | 16.0 ms | 131 M |
| Timeline, SVG only | 9.8 ms | 100 M |
| Line chart, resvg, `Balanced` | 29.3 ms | 355 M |
| Line chart, vello_cpu, `Balanced` | 29.5 ms | 313 M |
| Line chart, resvg, `Fast` | 19.6 ms | 194 M |
| Line chart, vello_cpu, `Fast` | 13.7 ms | 117 M |
| Line chart, SVG only | 5.6 ms | 45 M |

In one process (`render spike paint`, `paint-1.txt`), at 800 CSS px:

| Step, warm median (first run) | resvg | vello_cpu |
|---|---|---|
| Timeline, raster | 13.5 ms (19.9) | 1.0 ms (4.3) |
| Line chart, raster | 5.7 ms (6.2) | 1.3 ms (2.1) |
| Flame chart, raster | 7.7 ms (8.4) | 1.1 ms (1.3) |
| Line chart, encode `Balanced` | 16.1 ms | 18.3 ms |
| Line chart, encode `Fast` | 4.4 ms | 3.5 ms |

The first run costs 3 ms more with vello_cpu (setting up its context and
font) and 6 ms more with resvg.

### Size: +1.09 MB

Release, stripped, at d1b8b46:

| Build | Size | Added |
|---|---|---|
| No feature (resvg only) | 5,729,240 B | |
| `vello` | 6,818,376 B | +1,089,136 B (+1.09 MB) |
| `vello-threads` | 7,075,824 B | +1,346,584 B (+1.35 MB) |

That matches the survey's +1.04 MB. Without the feature the program is
unchanged except for the `Painter` enum.

### Nix

`nix build` works on macOS with the new lock entries: the default package
(no feature, 7.2 MB unstripped) and, through `overrideAttrs`, one with
`vello-threads` (9.0 MB unstripped), which drew the timeline. The flake
builds default features, so shipping the painter would mean a
`buildFeatures` line or making it the default.

Not tried on Linux: there's no Linux builder here. vello_cpu is pure Rust
with no system libraries, so the build should be the same. What would
differ: fearless_simd picks AVX2 or SSE4.2 at run time on x86_64 instead
of NEON, and vello says x86 has "more room for performance improvements";
`RenderSettings::default()` probes the CPU's SIMD level.

### Text in VS Code: 1× hinted isn't sharper

`img/vscode-text-compare.png` crops the line chart's legend from the
harness (device scale 2) for resvg 2×, vello_cpu 2×, 1×, 1× hinted and 2×
hinted. Every one is blurred by the upscale. 1× is blurrier than 2×, and
hinting at 1× only firms up horizontal stems. 2× stays the best choice;
vello_cpu doesn't change this.

## Problems

- **Bigger PNGs.** vello_cpu's anti-aliasing has many more coverage levels
  (654 colors in the timeline against resvg's 98), so PNGs compress worse:
  1.6× bigger with `Balanced` (timeline 49 KB against 30 KB; line chart
  139 KB against 88 KB), 7–10% bigger with `Fast`. That's why a `Balanced`
  line chart is no faster end to end. Live frames are 8–10% more bytes to
  send.
- **We'd own text layout.** resvg gave us usvg's text handling for free. To
  match it I had to collapse white space and split bidi runs as usvg does;
  the review found both, from labels like `אב xValue` (drawn backwards
  before the fix) and `alpha  beta`. Anything else usvg does to text
  (`xml:space`, letter spacing, fallback fonts) would be ours to copy.
- **Encoding is now the bottleneck,** at 3–7 ms a frame against 1–2 ms of
  drawing. Dropping alpha for opaque charts, or a faster encoder, matters
  more than threads.
- **vello_cpu's skrifa must match resvg's.** Built against vello_cpu
  0.4.0, the painter compiles unchanged, but glifo 0.5 brings skrifa 0.49
  and read-fonts 0.46 beside usvg's 0.50 and 0.47: a second copy. So the two
  must be upgraded together.
- **Glyphs are outlined again every frame.** glifo's atlas cache is marked
  experimental, so I left it off. Text is cheap anyway (about 0.4 ms).
- **Side finding on spike 1:** resvg rasterizes the timeline in 13.5 ms
  here, against 5.1 ms in the survey with plotters' whole-pixel
  coordinates. Rounding our SVG's coordinates saved 5 ms of 35 ms in
  resvg's own CLI, so part of the cost is anti-aliasing the bars' fractional
  edges. vello_cpu doesn't care.

## How much vello_cpu's API changes

Releases: 0.1.0 (2026-07-29), 0.2.0 (08-07), 0.3.0 (10-02), 0.4.0 (11-11),
0.5.0 (12-07). 0.5.0 is still the latest. Every minor is breaking, but
since 0.3 the breaks have been in parts we don't use:

- 0.3: `render_to_pixmap` became `render(&mut pixmap, &mut resources)`,
  `fill_glyphs` started returning a `Result`, `CompositeMode` became
  `TargetInit`. These touch our code.
- 0.4: images (the registry went), blurred rects, raster offsets, and
  fearless_simd 1.0. Not used here; the painter compiled against 0.4.0 with
  no changes.
- 0.5: `reset_and_resize` and `reset_and_shrink` became `reset_with`. Not
  used.

Older 0.0.x releases no longer build: 0.0.8 fails against the newest glifo
0.1.x that Cargo picks, so Cargo.lock is what keeps a pinned version
building.

Pinning means: exact versions in Cargo.toml (`=0.5.0`), as here, and
upgrading vello_cpu with resvg, when both move to the same skrifa. They're
both Linebender crates and released on the same day this time. The parts we
use (paths, strokes, rects, glyph runs, `render`, `take_rgba8`) have been
stable for two releases; expect about a release a month, and an hour's work
each when one breaks us.

## What I'd do differently

- Measure on a quiet machine, with instructions as well as time: the load
  moved medians by 10–20%.
- Try the PNG encoder separately: RGB for opaque charts, and whether the
  bigger PNGs from vello_cpu cost more on the wire than its faster drawing
  saves, on a slow link.
- Compare against resvg with pixel-snapped bars, since spike 1's
  fractional coordinates made resvg slower than it was before.

## Screenshots and images

All under `img/`:

- `tl-*.png`, `lc-*.png`, `fc-*.png`: each painter, `--out`, and
  `*-diff10.png` from `magick compare`.
- `zoom-*.png`: crops at 4×, resvg above vello_cpu.
- `dash-100-*.png`, `dash-200-*.png`: the dashboard at 100 and 200 columns.
- `vscode-live-vello.png`, `vscode-live-resvg.png`: the live chart in the
  VS Code harness, with its timings.
- `vscode-timeline-vello.png`: the timeline inline in the harness.
- `vscode-lc-*.png`, `vscode-text-compare.png`: 1× and hinted text in the
  harness.
- `scratch/bidi-*.png`: the bidi and white-space check.
