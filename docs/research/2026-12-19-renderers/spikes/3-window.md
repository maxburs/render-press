> These are the notes the agent that built this spike wrote. `$SCRATCH` stands
> for the scratch folder it worked in, which wasn't kept: the code is in
> [3-window.patch](./3-window.patch), and the overview in [README.md](./README.md).

# Spike 3: a CPU window (winit + softbuffer) showing our own drawing

Built on 2026-12-20 on branch `spike/window`, on top of spike 1
(`spike/scene`, e142fd8). One commit: **5f84e79** "Spike: show plans and the
live chart in a CPU window, with a hover readout".

## What I built

A hidden command, `render spike window`, behind a cargo feature `window`.
winit opens the window. Today's drawing makes a `Scene` at the window's size
in CSS pixels. resvg paints it at the window's scale factor (2 here), and
softbuffer shows the pixels.

- **One plan** fills the window. **Several plans** make the dashboard with
  `spike::layout` at the window's width, so it reflows between two columns
  and one as the window resizes.
- **`--live`** draws the live chart from `render spike live`: the same
  `Metrics`, replanned from CSV at `--fps` (10), with per-step timings at
  the end.
- **Hover readout:** moving the mouse over a chart draws a crosshair and a
  label with the time or x value (and y, for line charts), and puts the same
  text in the window title.
- **`--seconds N`** quits after N seconds from start (0: after the first
  frame). Esc, q and the close button should quit too (not tried: the
  screen was locked).
- **Measuring:** `--bench N` redraws N times; `--bench-hover N` moves the
  readout N times; `--resize WxH` (repeatable) with `--every S` resizes the
  window on a timer; `--shots DIR` saves each size's frame; `--hover X,Y`
  shows the readout without a mouse; `--size screen` opens it at the
  screen's full width.
- macOS: winit's Accessory activation policy, so no Dock icon or menu bar.
  `lsappinfo` shows the process as type "UIElement".
- Where there's no display it says so before trying: macOS checks
  `CGSessionCopyCurrentDictionary` (null outside a login session, as over
  SSH); Linux checks `WAYLAND_DISPLAY`, `WAYLAND_SOCKET` and `DISPLAY`.
  The message: "render spike window: can't open a window: there's no
  display: … Draw the chart inline in the terminal, or write it to a file
  with --out, instead." A build without the feature says how to build one.

### Files

- `src/spike/window.rs` (new, ~800 lines with the macOS helpers): the app.
- `src/spike.rs`: the `Window` subcommand and its flags (always parsed; the
  feature only adds the window), `live_plan` split out of `frame`, and
  `report` taking the names of its last two steps.
- `src/kit/svg/mod.rs`: `Scene.plots`, `Plot`, `Scale`, `Values`,
  `Canvas::plot`, `Plot::readout`, `text_width`, and `Scene::paint`, which
  draws onto any pixmap at any scale (`pixels()` uses it at 2x, unchanged).
- `src/charts/linechart/draw.rs`, `src/draw/bars.rs`: record each plot area
  (about 15 lines each).
- `Cargo.toml`: optional `winit` and `softbuffer`, and on macOS `objc2`
  (already compiled in by softbuffer), behind `window`.

Inline output is unchanged: SVG and PNG from `render draw` are byte-identical
to spike 1's binary for all four plans.

## Versions

winit **0.30.13**, softbuffer **0.4.8**, objc2 **0.6.5**, pinned with `=`.
resvg 0.51.0 and tiny-skia 0.12 as before. Rust 1.99.1 from the dev shell.
macOS 27.2.1 (26B131), Apple silicon, built-in 3024×1964 Retina display.

## How to run

From the worktree (`…/files/wt/window`), with `N` the notes folder:

```sh
nix develop -c cargo build --release --features window
N=$SCRATCH/spike-notes/window
P=$N/plans
R=./target/release/render

# One chart, and the dashboard
$R spike window $P/1-timeline.json --seconds 3
$R spike window $P/1-timeline.json $P/2-users.json $P/3-flame.json $P/4-ci-daily.json --size 1200x800 --seconds 5

# Reflow on a timer, saving each size
$R spike window $P/1-timeline.json $P/2-users.json $P/3-flame.json $P/4-ci-daily.json \
  --size 1200x800 --resize 700x800 --resize 400x300 --every 2 --seconds 6.5 --shots $N/shots/reflow

# Hover readout, as if the mouse were at 430,150 (move the real mouse to try it)
$R spike window $P/1-timeline.json --hover 430,150 --seconds 2 --shots $N/shots/hover/timeline

# Live, at 800×500 and the screen's full width
$R spike window --live --seconds 6
$R spike window --live --size screen --seconds 6

# Frame times: full redraws, then hover-only redraws
$R spike window $P/2-users.json --bench 40 --bench-hover 60 --seconds 0
$R spike window $P/2-users.json --size screen --bench 40 --bench-hover 60 --seconds 0

# Time to the first frame, 5 runs
nix develop -c node $N/first-frame.ts --runs 5 -- $R spike window $P/1-timeline.json --seconds 0

# Size: strip a copy of each build
nix develop -c cargo build --release && cp $R norender && strip norender
nix develop -c cargo build --release --features window && cp $R withwindow && strip withwindow

# Nix, default and with the feature
nix build
nix build --impure --expr "(builtins.getFlake \"git+file://$PWD\").packages.aarch64-darwin.default.overrideAttrs (o: { cargoBuildFeatures = [ \"window\" ]; })"
```

With `--shots`, each size gives `frame-N-WxH.png`, the exact pixels handed to
the window, and `window-N-WxH.png` from `screencapture -l`, which needs the
Screen Recording permission and an unlocked screen.

## Numbers

Rough: other agents were building (load average 10–20), and **the screen was
locked** the whole time (see Problems). Medians.

### Time to the first frame (5 runs each, warm)

| Plan | Window made | First frame presented | Process exited |
|---|---|---|---|
| timeline, 800×500 | 139 ms | 170 ms | 218 ms |
| line chart, 800×500 | 137 ms | 153 ms | 187 ms |
| dashboard, 1200×800 | 143 ms | 185 ms | 259 ms |

For comparison, `render draw --to png` of the line chart plan took about 40 ms.
Creating the event loop and window is most of it, as the survey found.

### Per frame, full redraw from a plan

Steps: plan (live only), draw (scene), raster (resvg), copy (into
softbuffer's buffer), present (softbuffer, then Core Animation's commit).

| What | Pixels | draw | raster | copy | present | total |
|---|---|---|---|---|---|---|
| line chart, 800×500 | 1600×1000 | 0.07 | 6.4 | 0.3 | 4.6–4.9 | 11–12 ms |
| timeline, 800×500 | 1600×1000 | 0.3 | 16.3 | 0.3 | 4.8 | 22 ms |
| dashboard, 1200×800 | 2400×1600 | 0.9 | 29.2 | 0.8 | 11.3 | 42 ms |
| line chart, full width 1512×918 | 3024×1836 | 0.07 | 13.1 | 1.2 | 16.2 | 31 ms |
| timeline, full width | 3024×1836 | 0.4 | 17.2 | 1.2 | 16.4 | 35 ms |
| dashboard, full width | 3024×1836 | 0.9 | 34.1 | 1.1 | 15.6 | 52 ms |

### Live chart at 10 a second (6 s, 58 frames, all on time)

| Window | plan | draw | raster | copy | present | total |
|---|---|---|---|---|---|---|
| 800×500 | 0.34 | 0.04 | 6.1 | 0.3 | 4.7 | 11.5 ms |
| full width 1512×918 | 0.33 | 0.05 | 13.9 | 1.2 | 16.1 | 32 ms |

Spike 1's inline live chart at 800 CSS px (320 tall) took about 11 ms too
(raster 4.3, encode 4.2, write 2.2), so the window is no faster per frame
at the same size; it's sharper and bigger.

### Hover redraw (cached chart pixels, overlay, copy, present)

6.4 ms at 800×500 and 18 ms at full width: nearly all present. So hover
keeps up with the mouse in a small window, and runs at about 50 a second
full-screen.

### Size

| Build | As built | Stripped |
|---|---|---|
| spike 1 (e142fd8), no window | 7.10 MB | 5.73 MB |
| this commit, without `window` | 7.14 MB | 5.76 MB |
| this commit, with `window` | 7.83 MB | **6.25 MB (+0.49 MB)** |
| `nix build` (strips with `-S`), default / with `window` | 7.22 / 7.93 MB | +0.71 MB |

The plot areas and the flags cost 33 KB without the feature. Crates
(`cargo tree -e normal,build`): macOS 96 → 126, Linux 96 → 159.

## What worked

- **Drawing:** every chart and the dashboard drew in the window exactly as
  inline, sharp at 2x, from the same scene. No drawing code changed.
- **Reflow:** the dashboard went from two columns at 1200 wide to one at 700
  and 400 when resized on a timer (`request_inner_size`). Frames:
  `shots/reflow/`.
- **Hover:** the readout worked on line charts (x and y), timelines and flame
  charts (x), single and in the dashboard. Frames: `shots/hover/`.
- **Live:** 10 a second at both sizes, with headroom: 11.5 ms and 32 ms of
  100.
- **Builds:** `cargo build`, and `nix build` with and without the feature on
  macOS, unchanged: the dev shell's SDK is enough.
- **Windows closed themselves** every time, and the process exited 0.

## Hover: what the drawing had to expose

The smallest change: the scene carries, besides its shapes, a list of plot
areas, `Plot { from, to, x: Scale, y: Option<Scale>, values }`, where a
`Scale` is the domain and pixel range the chart already computed, and
`values` says whether x is a number (with its unit) or a time (with its
zone). The line chart records one per panel, with its y scale; bars record
one per chart, x only. `Scene::place` moves them with the shapes, so the
dashboard gets them for free. `Plot::readout` turns a mouse position into
labels, precise to a pixel: a date, minutes, seconds or milliseconds by how
much time a pixel covers, with the zone's abbreviation.

A real implementation would need more:

1. **What's under the mouse, not only where.** The nearest point of each
   line, or the bar under the mouse, needs marks tied to the plan's data:
   each bar's span index, each line's series and points in data units. The
   scene only has pixels.
2. **Labels at the data's precision.** Daily data reads "2026-10-27 03:40",
   which is noise; snapping to the nearest x in the data fixes it, and needs
   (1).
3. **Layout before drawing.** Today the plot rectangle and scales exist only
   inside each chart's `draw`. A layout step that returns them, before any
   shapes, would let a window or the terminal's mouse mode hit-test without
   drawing, and let zoom re-plan a narrower range. This is question 3 in the
   brief.
4. **Rows for bars:** which lane or band a y position is in.

## Problems found

1. **Presenting costs about 3 ns a pixel on macOS:** 4.7 ms at 1600×1000,
   16 ms full-width. softbuffer 0.4.8 allocates a fresh zeroed buffer each
   frame, wraps it in a `CGImage` in DeviceRGB and sets it as a layer's
   contents; Core Animation's commit then copies it, and perhaps color
   matches it to the display (not verified). The survey's "17 ms converting
   pixels" at full screen was this, not the copy loop, which takes 0.3–1.2
   ms. softbuffer's unreleased master presents the same way. Avoiding it
   means our own IOSurface-backed layer, or a GPU texture (bringing back the
   GPU's costs). Not tried.
2. **Changing the title hid that cost.** `set_title` opens an implicit Core
   Animation transaction, so softbuffer's commit waited until the end of the
   event loop's turn, outside my timer: hover redraws first measured 2.7 ms
   full-width, really 18. The code now sets the title after presenting and
   flushes the transaction.
3. **resvg is the other half:** 16 ms for the timeline at 1600×1000, 29–34
   ms for the dashboard. A full-width dashboard redraws at about 19 a
   second, so dragging the window's edge would lag. resvg uses one core; the
   dashboard's four cells could raster on four threads.
4. **A one-column dashboard is taller than the window** and is cut off:
   `layout` takes only a width. A window needs a height budget, or
   scrolling.
5. **Timelines and flame charts stop short** with `Height::Fill`, leaving
   the window's bottom empty (as inline).
6. **No window screenshots.** The screen was locked throughout
   (`CGSSessionScreenIsLocked = Yes`, loginwindow in front), so
   `screencapture -l` failed ("could not create image from window"), and
   capturing our own window in-process with `CGWindowListCreateImage`
   returned only transparent pixels. The window server also reported our
   window's bounds scaled by 0.9 (720×476 points for 800×500 plus title
   bar), probably the lock screen's zoomed-out desktop. The PNGs in `shots/`
   are the exact pixels handed to softbuffer, not screen captures. Window
   timings may differ unlocked.
7. **The window blocks the shell** until it closes, as the survey said.
8. **Line thinning assumes 2x.** `thin` keeps points per pixel column at
   2x whatever the window's scale; fine at 1x and 2x, could drop detail at
   3x.

## Not verified

- **Over SSH:** there's no sshd here. A job in launchd's background domain
  (`user/501`, `nodisplay/job.plist`) still reached the window server and
  drew (`nodisplay/stderr.txt`; the binary it names was a copy of the
  `--features window` build, since deleted), so it's no stand-in. The
  check relies on Apple's documented `CGSessionCopyCurrentDictionary`
  behavior.
- **Focus:** with the screen locked, loginwindow stayed in front, so I
  couldn't see whether the window takes focus from the terminal. The survey
  found it does, even as an Accessory app.
- **Linux, X11 and Wayland:** not built or run. From the crates' sources,
  winit and softbuffer load these at run time:
  - X11: `libX11.so.6`, `libX11-xcb.so.1`, `libXcursor.so.1`,
    `libXrandr.so.2`, `libXi.so.6`, `libxkbcommon.so.0`,
    `libxkbcommon-x11.so.0`, and `libxcb.so.1` (softbuffer);
  - Wayland: `libwayland-client.so.0`, `libwayland-cursor.so.0`,
    `libxkbcommon.so.0`.

  The flake would add them to the program's run path on Linux, as nixpkgs'
  rerun does: `postFixup = "patchelf --add-rpath ${lib.makeLibraryPath [
  libX11 libXcursor libXrandr libXi libxcb libxkbcommon wayland ]}
  $out/bin/render"`. No GPU driver is involved (softbuffer uses X11 shared
  memory or `wl_shm`), so it should run outside NixOS without nixGL. With
  no `DISPLAY` or `WAYLAND_DISPLAY`, winit itself returns an error ("neither
  WAYLAND_DISPLAY nor WAYLAND_SOCKET nor DISPLAY is set."), which the
  command checks for first.
- winit's default features include client-side title bars on Wayland
  (sctk-adwaita); turning off default features and keeping `x11` and
  `wayland` would trim it. Not measured.

## Screenshots

All are the window's pixels at 2x, saved by `--shots`:

- `shots/reflow/frame-1-1200x800.png`, `frame-2-700x800.png`,
  `frame-3-400x300.png`: the dashboard at two columns, then one (cut off).
- `shots/hover/timeline/frame-1-800x500.png`,
  `shots/hover/users/frame-1-800x500.png`,
  `shots/hover/dashboard/frame-1-1200x800.png`: the readout.
- `shots/live/frame-1-800x500.png`: the live chart with the readout.
- `shots/screen/frame-1-1512x918.png`: the dashboard at full width.

## What I'd do differently

- Run on an unlocked, quiet machine, to get window screenshots, check focus
  and confirm the present cost.
- Present through an IOSurface-backed layer on macOS, or draw only the
  overlay's region, before judging full-screen hover.
- Make layout a step before drawing that returns plot areas and scales, and
  have draw return marks tied to data, rather than reading them off a drawn
  scene.
- Raster the dashboard's cells in parallel.
- Keep one viewer process running, fed plans over a socket, as the survey
  suggests: it saves the 140 ms window start and stops blocking the shell.
