# GPU and GUI: live and interactive charts in a window

Which GPU or GUI toolkit, if any, should `render` use for live and
interactive charts in a window of its own? Surveyed on 2026-12-19 by a
research agent. Options: vello on wgpu, egui with egui_plot through eframe,
iced, Bevy, Xilem and Masonry, Makepad, gpui, Slint, Freya, Floem, Dioxus
Native from the window side, and the cheapest window: winit with softbuffer,
drawing on the CPU. Versions and dates were checked on crates.io, GitHub and
docs.rs that day. Twelve small programs were built and run on the Apple
silicon Mac (M1 Max, macOS) with the dev shell's Rust 1.99.1, in a scratch
folder outside the repo, against commit 29090be. Linux wasn't tested: there's
no Linux machine or Nix builder here.

## Summary

- **The cheapest window is also the best fit.** winit 0.30.13 with
  softbuffer 0.4.8, showing today's own drawing (plan → SVG → resvg), adds
  **0.86 MB stripped** to the program and keeps every line of the drawing
  code. It drew the timeline from a `--plan` file in a window, sharp at the
  screen's 2x, re-laid out to the window's size, and redrew from the plan in
  10–14 ms a frame at 1600×1000 pixels.
- **Any window costs about 0.2 s on macOS before the first frame,** whatever
  draws it: creating the event loop and window took 170–270 ms of that.
  GPU toolkits take longer: eframe with wgpu 0.25–0.27 s, iced 0.4–0.5 s,
  Bevy 0.4 s to its first update, and the first run after a build is slower
  still (0.7 s, 1.7 s, 5.5 s) while Metal compiles shaders.
- **GPU toolkits are big.** Added to `render` and stripped: eframe and
  egui_plot **+5.0 MB** with OpenGL (glow) or **+9.3 MB** with wgpu. Alone,
  vello_gpu with wgpu is about 4.8 MB, iced 7.9 MB, and Bevy, with only its
  "2d" features, **58 MB**.
- **egui_plot is the only one with hover, zoom and pan built in,** and it can
  draw all three charts: lines, and timelines and flame charts as horizontal
  bars with a start offset. It's a second renderer with its own look, though,
  and still has no date axis. It also rendered headless to a PNG through
  egui_kittest, 120–150 ms from start, which earlier research couldn't
  confirm.
- **vello has split.** The compute renderer published as `vello` 0.12.1 is
  now labelled research. Its successors, vello_gpu 0.5.0 (renamed from
  vello_hybrid) and vello_cpu 0.5.0, share one scene API: the same drawing
  code compiled against both and drew identical images. On the GPU a frame
  took 5–6 ms with read back, but the first run spent 2.7 s compiling shaders.
- **Two of the newest toolkits can't be built with our Rust.** Xilem 0.5.0
  needs Rust 1.100, and gpui 0.3.0 failed on an unstable library feature;
  nixpkgs-unstable is still at 1.99.1. gpui also wants Xcode's Metal tools,
  which Nix doesn't provide.
- **For interaction, a browser page is likely the better second renderer.**
  A window doesn't work over SSH or in VS Code's remote sessions, needs X11 or
  Wayland libraries on Linux, and with the GPU, drivers that Nix-built
  programs can't find outside NixOS. A window is worth adding only in its
  cheap CPU form, for big, sharp, live charts on the local machine.

## What changed since earlier research

- **egui_plot** is at 0.39.0 (2026-12-01), on egui 0.38. Its required Rust,
  1.95, which the [chart libraries report](../../2026-12-13-charts-in-nushell/reports/chart-libraries.md#egui_plot)
  flagged, is now below ours. Date ticks are still on its
  [wanted list](https://github.com/emilk/egui_plot/blob/0.39.0/WELCOME_CONTRIBUTIONS.md),
  so there's still no time axis. Offscreen PNG rendering, unverified then,
  works (below).
- **vello**: see the summary. The ideas list's "Bevy or wgpu" question is
  answered below: yes, a GPU draws charts fast without a window, but slower
  to start than today's CPU path, and with a cold-start cliff.

## Experiments

Each program closed its own window within 2 s. Times are from the start of
`main`, on the M1 Max, release builds. "Cold" is the first run after building,
when macOS has no compiled Metal shaders cached for the program.

### Size

Release builds for macOS on Apple silicon, as built and after `strip`. The
control is a scratch program linking the `render_press` library that reads a
`--plan` file and writes the PNG: smaller than `render`, which also has clap
and the terminal code, but it's the difference that counts.

| Program | Size | Stripped | Added, stripped | Crates (macOS / Linux) |
|---|---|---|---|---|
| hello world | 0.49 MB | 0.37 MB | – | – |
| control: plan → PNG with today's drawing | 5.54 MB | 4.50 MB | – | 102 / 102 |
| control + winit + softbuffer window | 6.59 MB | 5.37 MB | **+0.86 MB** | 132 / 165 |
| control + vello_cpu 0.5 | 6.14 MB | 4.96 MB | +0.46 MB | 114 / 114 |
| control + eframe (glow) + egui_plot, Inter only | 11.99 MB | 9.54 MB | **+5.03 MB** | 183 / 204 |
| control + eframe (wgpu) + egui_plot, Inter only | 17.41 MB | 13.75 MB | **+9.25 MB** | 202 / 225 |
| winit + softbuffer + tiny-skia, alone | 1.40 MB | 1.06 MB | +0.69 MB over hello | – |
| eframe defaults + egui_plot, alone | 15.06 MB | 11.89 MB | +11.5 MB over hello | – |
| vello_gpu + wgpu, headless, alone | 6.62 MB | 5.20 MB | +4.8 MB over hello | 149 / 153 |
| egui + egui_plot + egui_kittest (wgpu), headless | 11.48 MB | 9.05 MB | +8.7 MB over hello | – |
| iced 0.14 with canvas, alone | 10.87 MB | 8.24 MB | +7.9 MB over hello | 165 / 250 |
| Bevy 0.20.1, "2d" features only, alone | 90.79 MB | 58.06 MB | +57.7 MB over hello | 349 / 374 |

Crates are counted with `cargo tree -e normal,build` for each target.
eframe's defaults include AccessKit, the clipboard, system fonts and egui's
own fonts; the "Inter only" builds turned those off and loaded the embedded
Inter.

### Time to the first frame

| Program | First frame, warm | Cold | Each frame after |
|---|---|---|---|
| winit + softbuffer + tiny-skia | 193–215 ms | 290 ms | 8.1 ms (the 120 Hz display's pace) |
| winit + softbuffer + today's drawing, 800×500 window | 193–214 ms | – | 10–14 ms, of which resvg 5–8 ms |
| the same, 1512×921 window (3024×1842 px) | 209–345 ms | – | 26–28 ms, of which resvg 8.5 ms |
| eframe (wgpu) + egui_plot, 2,000 points | 250–272 ms | 732 ms | 9.1–9.4 ms |
| eframe (glow) + egui_plot | 302–323 ms | 559 ms | 9.5–9.7 ms |
| iced 0.14 canvas (wgpu) | 406–493 ms | 1,714 ms | 8.6 ms |
| Bevy 0.20.1 "2d", first update | 385–440 ms | 648 ms | 60 updates done at 1.1–1.25 s warm, 5.5 s cold |
| vello_gpu, headless, frame read back | 80–83 ms | 2,788 ms | 5.2–5.6 ms with read back |
| vello_cpu, same scene | 2–5 ms | 15.6 ms | 4.8–9.4 ms |
| egui_kittest (wgpu) headless, to PNG on disk | 121–151 ms total | – | 7.4–7.6 ms a render |

For comparison, today's `render` takes 28 ms from start to a PNG file. In the
windowed CPU runs at full-screen size, most of a frame was converting pixels
and handing them to the window (about 17 ms), not drawing, which a tighter
copy loop would shrink. vello_gpu's phases, warm: device 34–39 ms, pipelines
19–26 ms (2.7 s cold), first frame 20–25 ms.

### Opening a window from the terminal

Checked with `lsappinfo` while the winit window was open, run from VS Code's
terminal:

- **By default the program gets a Dock icon** (type "Foreground") **and takes
  focus** from VS Code. With winit's `ActivationPolicy::Accessory` it has no
  Dock icon or menu bar (type "UIElement") but still comes to the front.
- **It returns to the shell cleanly.** Every program here exited with 0 when
  its window closed, and focus went back to VS Code.
- **It blocks the shell** while the window is open, like `less`, unless
  `render` starts a separate viewer process.

## The options

### winit + softbuffer, drawing on the CPU

[winit](https://crates.io/crates/winit) 0.30.13 (2026-03-02; 0.31.0-beta.5
came out 2026-12-08), Apache-2.0, 23 million downloads in 90 days.
[softbuffer](https://crates.io/crates/softbuffer) 0.4.8 (2025-12-13), MIT or
Apache-2.0, both from rust-windowing and maintained.

- **How it works:** winit opens the window; softbuffer hands us a buffer of
  pixels to fill and shows it. We fill it with whatever draws the PNG today:
  `Plan::svg` at the window's size in CSS pixels, then resvg at the window's
  scale factor. The scratch program was about 150 lines.
- **Drawing shared with the inline images:** all of it. The window is just
  another place to put the pixels, and resizing re-plans nothing: it calls
  `draw` again with the new width and height, so the chart adapts the same
  way an inline one does to the terminal's width. If the "own drawing"
  family moves to vello_cpu or tiny-skia directly, the window follows for
  free.
- **Text:** as sharp as the PNG in iTerm2, because it's drawn at the screen's
  own pixels (1600×1000 for an 800×500 window on Retina). That fixes VS Code's
  blur for anyone willing to look at a window.
- **Live data:** a thread reads stdin and wakes the event loop through
  `EventLoopProxy::send_event`, as
  [winit's own example](https://docs.rs/winit/0.30.13/winit/event_loop/struct.EventLoopBuilder.html)
  does. Redrawing from a plan took 10–14 ms at 1600×1000 pixels, so 10 updates
  a second is easy; 60 a second at full-screen Retina isn't (26–28 ms).
- **Interaction:** none built in. Hover needs hit testing against the plan's
  data, which needs the plot area and scales that only the drawing code knows
  today; zoom means re-planning with a narrower range. That argues for
  deciding layout separately from drawing (question 3 in the brief).
- **Nix:** builds unchanged on macOS (the dev shell's SDK is enough). On Linux
  winit loads libxkbcommon, Wayland and X11 libraries at run time, so the
  package needs them added to the program's run path, as nixpkgs does for
  [rerun](https://github.com/NixOS/nixpkgs/blob/master/pkgs/by-name/re/rerun/package.nix)
  (unverified here). No GPU driver is involved.
- **Others like it:** [minifb](https://crates.io/crates/minifb) 0.29.1
  (2026-12-10) opens a pixel window without winit; [pixels](https://crates.io/crates/pixels)
  0.17.2 shows a pixel buffer through wgpu, which brings the GPU costs back.
  Neither was measured.

### egui and egui_plot, through eframe

[egui](https://crates.io/crates/egui) and [eframe](https://crates.io/crates/eframe)
0.38.1 (2026-12-15), [egui_plot](https://crates.io/crates/egui_plot) 0.39.0
(2026-12-01), MIT or Apache-2.0. Releases every month or two; egui has 33,000
stars on GitHub, egui_plot 500.

- **Interaction:** the best in this family. `Plot` has drag to pan, scroll
  and box zoom, a hover label formatter, linked axes and cursors across plots,
  and a legend that hides series
  ([plot.rs](https://github.com/emilk/egui_plot/blob/0.39.0/egui_plot/src/plot.rs)).
- **Our charts:** lines map to `Line`. Timelines and flame charts map to a
  horizontal `BarChart` whose bars have a `base_offset`
  ([bar_chart.rs](https://github.com/emilk/egui_plot/blob/0.39.0/egui_plot/src/items/bar_chart.rs)):
  the headless test drew 200 such bars. Dates need our own tick marks and
  labels through `x_axis_formatter`.
- **Drawing shared with the inline images:** none of today's. It's a second
  renderer, styled egui's way. It could make the inline images too:
  `egui_kittest`'s `Harness::render()` drew a plot with lines, bars, a legend
  and Inter labels to a 1600×1000 PNG, 14–17 ms for the first frame and 7.5 ms
  after, but kittest is a testing crate, and doing it properly means driving
  egui-wgpu's renderer into a texture ourselves. Either way the inline image
  would then need a GPU, and would start slower than today (0.12 s against
  28 ms).
- **Live data:** `Context::request_repaint()` can be called from any thread,
  so a stdin reader can wake it. egui redraws the whole frame each time, which
  is fine at these sizes (9 ms a frame with 2,000 points growing).
- **Window behavior:** `NativeOptions::run_and_return` (on by default) returns
  when the window closes, and `event_loop_builder` gives access to winit's
  builder, for the Accessory policy
  ([epi.rs](https://github.com/emilk/egui/blob/0.38.1/crates/eframe/src/epi.rs)).
- **Size and build:** +5.0 MB stripped with glow (OpenGL), +9.3 MB with wgpu,
  eframe 0.38's default. OpenGL is deprecated on macOS but still
  works. Builds in about a minute here. On Linux it needs the same window
  libraries as winit, plus OpenGL or Vulkan drivers; a Nix-built program on a
  distribution other than NixOS can't find the system's drivers without a
  wrapper such as [nixGL](https://github.com/nix-community/nixGL).
- **Text:** egui rasterizes its own glyphs into an atlas. At 2x, labels in
  Inter looked clean in the headless PNG.

### vello_gpu and vello_cpu (and vello) on wgpu

[vello_gpu](https://crates.io/crates/vello_gpu) and
[vello_cpu](https://crates.io/crates/vello_cpu) 0.5.0 (2026-12-07),
[vello](https://crates.io/crates/vello) 0.12.1 (2026-12-07), MIT or
Apache-2.0, from Linebender, released about monthly.

- **Which vello:** the [vello README](https://github.com/linebender/vello/blob/v0.12.1/README.md)
  now calls vello_cpu "the most mature choice", vello_gpu the future primary
  GPU renderer, and the original compute renderer (`vello`) experimental, kept
  under `research/`. vello_gpu is vello_hybrid renamed
  ([changelog](https://github.com/linebender/vello/blob/v0.12.1/vello_gpu/CHANGELOG.md)).
  Don't build on `vello` 0.12.
- **One scene API for two renderers:** a `macro_rules!` that fills rectangles
  and strokes paths compiled unchanged against vello_gpu's `Scene` and
  vello_cpu's `RenderContext`, and both drew the same 1600×1000 image (1,363
  bars and three 2,000-point lines). So inline PNGs from vello_cpu and a GPU
  window from vello_gpu could share all drawing code.
- **Speed:** a GPU frame took 5.2–5.6 ms including reading it back, about the
  same as vello_cpu's 4.8–9.4 ms for this scene. The GPU only pays off for
  bigger or more frequent frames than charts need. Its first run after a build
  spent 2.7 s compiling shaders; warm, 80 ms to the first frame. vello_gpu 0.4
  added an optional wgpu pipeline cache to cut startup, not tried here.
- **Text:** glyph runs through `glifo`, which need shaping by parley or
  harfrust first. That's the same move the "own drawing" family faces in
  leaving resvg, and wasn't tried here.
- **Window:** none of its own; vello_gpu's example uses winit and a wgpu
  surface. No widgets, so hover and zoom are ours to write, as with the CPU
  window.
- **Size and build:** vello_gpu with wgpu was 5.2 MB stripped alone (+4.8 MB);
  add winit for a window. wgpu on Linux needs Vulkan or OpenGL drivers, with
  the same Nix problem as egui.

### iced

[iced](https://crates.io/crates/iced) 0.14.0 (2025-12-07), MIT. The repo is
busy (0.15.0-dev, commits this week), but there's been no release for a year.

- **Charts:** a `canvas` widget with paths, fills and text; no plot widget.
  [plotters-iced](https://github.com/Joylei/plotters-iced) stopped at iced
  0.13 in 2024; a fork, [plotters-iced2](https://crates.io/crates/plotters-iced2)
  0.14.0, follows 0.14. [iced_plot](https://github.com/donkeyteethUX/iced_plot)
  0.6.0 (2026-12-06, 87 stars) is a new GPU plot widget with tooltips and
  crosshairs.
- **Headless:** [iced_test](https://crates.io/crates/iced_test) 0.14.0 runs
  apps headless and takes PNG snapshots with the tiny-skia renderer (from its
  description and dependencies; not run).
- **Measured:** 8.2 MB stripped alone, 0.4–0.5 s to the first frame warm and
  1.7 s cold. It uses wgpu 27, older than egui's and vello's 30.
- **Fit:** everything egui_plot offers has to be built or borrowed, at a
  bigger size and a slower start.

### Bevy

[Bevy](https://crates.io/crates/bevy) 0.20.1 (2026-10-28), MIT or Apache-2.0,
very active. A game engine: gizmos draw lines and `Text2d` draws labels.

- **Measured with only its "2d" features:** 58 MB stripped, 12 min 53 s to
  build (sharing the machine with another build), the first update at
  0.4–0.65 s and 60 frames done after 5.5 s cold, because it compiles
  pipelines in the background.
- **Fit:** none. Ten times the size of `render` for drawing lines and text.

### Xilem and Masonry

[xilem](https://crates.io/crates/xilem) and [masonry](https://crates.io/crates/masonry)
0.5.0 (2026-12-03), Apache-2.0, Linebender. The README calls it "an
experimental Rust architecture for reactive UI".

- **Can't build here:** `cargo build` refused it: xilem 0.5.0 and its parts
  require Rust 1.100, and both our dev shell and nixpkgs-unstable have 1.99.1
  (Rust 1.100.1 came out on 2026-11-25).
- **Fit:** a widget toolkit with no chart widget; it draws with the vello
  research renderer and pins resvg 0.47, older than ours. Interesting later as
  a vello-native home, not now.

### Makepad

[makepad-widgets](https://crates.io/crates/makepad-widgets) 1.0.0
(2025-05-13), MIT or Apache-2.0. The repo's main branch is at 2.0.0, unreleased,
with commits on 2026-12-02. Its own platform layer and shader language, no
winit or wgpu, and 1.0.0 bundles Chinese and emoji fonts. Not built: the published version is 19 months old, and there's
no chart widget. Not a fit.

### gpui

[gpui](https://crates.io/crates/gpui) 0.3.0 (2026-12-09), Apache-2.0, Zed's
toolkit, now published with `gpui_platform` and flexbox layout through taffy.

- **Can't build here:** it failed on Rust 1.99.1 with "use of unstable library
  feature `drop_guard`". Its [README](https://github.com/zed-industries/gpui)
  says it tracks the latest stable Rust, with no minimum.
- **Nix on macOS:** its [installation guide](https://gpui.rs/docs/installation/)
  asks for Xcode's Metal tools, which Nix can't supply; the `runtime_shaders`
  feature avoids them (not tried). Breaking changes come with Zed's needs.
- **Fit:** no chart widget, a moving target, and a toolchain we don't have.

### Slint, Freya, Floem

- **[Slint](https://crates.io/crates/slint) 1.19.1** (2026-11-24) has a
  software renderer that can draw to a buffer, so a window and a PNG could
  share drawing. But it's licensed under
  [GPLv3, a royalty-free license that requires showing you use Slint, or a commercial license](https://github.com/slint-ui/slint/blob/master/LICENSE.md),
  and charts would be written in its markup language. No.
- **[Freya](https://crates.io/crates/freya) 0.5.4** (2026-11-22; 0.6.0-alpha.5
  on 2026-12-13) draws with Skia through `freya-skia-safe` 0.104, so it brings
  the C++ build that the "own drawing" family weighs for skia-safe. It has an
  optional plotters backend. No.
- **[Floem](https://crates.io/crates/floem) 0.2.0** (2024-11-14) hasn't been
  released for two years, though the repo is active; the release uses wgpu 22
  and a forked winit. No.

### Dioxus Native and Blitz, as a window

[dioxus-native](https://crates.io/crates/dioxus-native) 0.7.10 (2026-07-30;
0.8.0-alpha.4 on 2026-11-27) and [blitz-shell](https://crates.io/crates/blitz-shell)
0.3.0-beta.8 (2026-12-17), MIT or Apache-2.0. Blitz lays out HTML and CSS,
with grid and flexbox, and paints through anyrender in a winit window: in
dioxus-native 0.7.10, onto the vello compute renderer (0.6, through
anyrender_vello) or vello_cpu. As a window it's the same winit story as above;
whether its HTML rendering is worth it is the web family's question, covered
by another report. Not built.

## Cross-cutting

### A window from a command-line program

- **The event loop must run on the main thread, once per process.**
  [winit's docs](https://docs.rs/winit/0.30.13/winit/event_loop/struct.EventLoopBuilder.html)
  say building it elsewhere panics, and that "constructing multiple event
  loops is not supported". So stdin goes to a thread, and each new chart either
  reuses the open loop or comes from another process.
- **Dock icon and focus:** see [Opening a window from the terminal](#opening-a-window-from-the-terminal).
  The Accessory policy is the right default for a chart viewer.
- **SSH and remote VS Code:** a window opens on the machine `render` runs on,
  so over SSH, or in a VS Code remote or dev container session, there's no
  window at all. A browser page reached through VS Code's port forwarding
  still works there.
- **Linux libraries:** winit loads libxkbcommon and the X11 or Wayland client
  libraries at run time; GPU toolkits also load Vulkan or OpenGL drivers,
  which Nix-built programs can't find outside NixOS without
  [nixGL](https://github.com/nix-community/nixGL). Not tested here.

### Fitting the architecture

- **Plans are enough to drive a window.** Every windowed and headless test
  here read the JSON that `render <chart> --plan` prints, deserialized
  `Plan`, and drew it, with no change to `src/`.
- **`render <chart> --window`** can plan once, then draw at the window's
  size on every resize. Because it blocks the shell, it should start a viewer
  process and return, rather than keep the terminal.
- **A viewer kept running** ([ideas.md](../../../ideas.md#rendering)) suits
  winit's one-loop-per-process rule: `render` sends plans over a local socket
  to one viewer, which opens or replaces a window per chart. That also saves
  the 0.2 s window startup and the Dock churn on each chart.
- **Choosing the renderer:** today's `Canvas` in `src/kit/svg/` has seven
  primitives (`rect`, `faded_rect`, `line`, `path`, `dashed`, `dot`, `text`).
  A vello_cpu, vello_gpu or egui painter could implement the same seven behind
  a trait, chosen by flag or build feature, keeping the 1,840 lines in
  `src/draw/` and the charts. egui_plot instead would be a separate drawing of
  each plan.

### Is a window worth it, against a browser page?

| | CPU window (winit + softbuffer) | GPU window (eframe + egui_plot) | Browser page |
|---|---|---|---|
| Hover, zoom, pan | Ours to write | Built in | Built in, with chart libraries |
| Looks like the inline image | Exactly | No | No, unless drawn from our SVG |
| Size added | +0.86 MB | +5.0 to +9.3 MB | A server and a script bundle (other report) |
| Over SSH, remote VS Code | No | No | Yes, through port forwarding |
| Linux needs | Window libraries | Window libraries and GPU drivers | A browser |
| Start | 0.2 s | 0.25–0.3 s, 0.7 s cold | A browser tab |
| Sharp text | Yes | Yes | Yes |

A window doesn't beat a browser page for interaction: the page gets it from
a chart library and works in more places. A window is worth having only where
it's nearly free: the CPU window, showing exactly what the inline image
shows, bigger, sharp in VS Code, and live.

## Verdict

| Option | For | Against | Verdict |
|---|---|---|---|
| winit + softbuffer, today's drawing | +0.86 MB; keeps all drawing code; same look as inline; sharp; 10–14 ms redraws; no GPU drivers | no interaction built in; 26–28 ms frames at full-screen Retina; Linux window libraries; no window over SSH | **bakeoff** |
| eframe + egui_plot (glow) | hover, zoom, pan, linked axes built in; draws lines and bars with offsets; renders headless too; maintained monthly | +5.0 MB (wgpu +9.3 MB); a second renderer with its own look; no date axis; GPU drivers on Linux | **bakeoff**, unless a browser page is chosen for interaction |
| vello_gpu + vello_cpu | one scene API for PNG and window; fast frames; maintained | +4.8 MB for the GPU half; 2.7 s cold start; text needs parley or harfrust; no widgets | later, only if the CPU window is too slow and vello_cpu is chosen for images |
| vello 0.12 (compute) | – | now labelled research | no |
| iced 0.14 | canvas; iced_plot and plotters-iced2 exist; headless tests | +7.9 MB; 0.4–0.5 s start, 1.7 s cold; a year since release | no |
| Bevy 0.20 | – | 58 MB stripped; 13 min build; 5.5 s cold | no |
| Xilem / Masonry 0.5 | vello-native, Linebender | needs Rust 1.100; experimental; no charts | no |
| Makepad | small, own stack | release 19 months old; no charts | no |
| gpui 0.3 | flexbox layout, fast | needs latest Rust and Xcode's Metal tools; API churn | no |
| Slint 1.19 | software renderer draws to a buffer | GPLv3 or attribution license; markup language | no |
| Freya 0.5 | plotters backend | Skia C++ build | no |
| Floem 0.2 | – | no release for 2 years | no |
| Dioxus Native / Blitz | CSS grid and flexbox in a window | the web family's question | see the web report |

## For the bakeoff

1. **The CPU window: winit 0.30 + softbuffer 0.4, drawing today's plans**
   (through resvg, or through vello_cpu or tiny-skia if the "own drawing"
   family wins). The spike must:
   - redraw a line chart live from JSON Lines on stdin at 5–10 updates a
     second, timing planning as well as drawing;
   - draw the 2×2 dashboard and re-lay it out as the window is resized;
   - show a hover readout, to find out what the drawing code must expose for
     hit testing;
   - try a viewer kept running, fed plans over a local socket, with the
     Accessory policy, and check focus and the Dock;
   - time frames at 1600×1000 and full-screen Retina, with a faster pixel
     copy than this survey's;
   - build with Nix on Linux, under X11 and Wayland, and fail with a clear
     message where there's no display.
2. **eframe + egui_plot, with glow,** only if Max wants interaction without
   a browser. The spike must:
   - draw all three charts from plans: lines, and timelines and flame charts
     as horizontal bars with offsets, with date ticks from the plan's format
     and time zone;
   - check hover, zoom and pan on each, and live updates through
     `request_repaint` from a stdin thread;
   - measure the size it adds with glow and with wgpu;
   - render the same charts headless to PNG, to compare the look with
     today's;
   - build with Nix on Linux, and run on a distribution other than NixOS.

## What was verified, and how

- **Measured here:** every size, crate count, build time and timing in the
  tables; the window's Dock and focus behavior (`lsappinfo`); clean exits;
  the CPU window showing the timeline plan (screenshot with `screencapture`);
  egui_plot's horizontal offset bars and headless PNG (image inspected);
  vello_gpu and vello_cpu drawing identical images from one macro; xilem's
  and gpui's build failures; nixpkgs-unstable's Rust version (`nix eval`).
- **Read at the source:** versions, dates, licenses, required Rust and
  dependencies (crates.io API); vello's renderer status and rename, winit's
  threading rules, eframe's options, egui_plot's API, egui_kittest's
  `render`, iced_test's purpose, gpui's install needs, Slint's license,
  nixpkgs' rerun package and nixGL (GitHub and docs.rs).
- **Not verified:** anything on Linux, including the run path and driver
  problems; iced_test and iced_plot; gpui with `runtime_shaders`; Makepad,
  Freya, Floem, Slint and Blitz builds; whether Cmd-Q and Ctrl-C close the
  windows cleanly; 4K frame times.
- **Caveats:** build times overlapped with each other, so they're rough; cold
  timings depend on macOS's shader cache; the PNG encoding in the vello test
  used the png crate's default settings, not today's.

## Versions used

Rust 1.99.1 and cargo 1.99.0 from the dev shell; macOS SDK 14.4 from nixpkgs;
winit 0.30.13, softbuffer 0.4.8, tiny-skia 0.12.0, resvg 0.51.0; egui,
eframe and egui_kittest 0.38.1, egui_plot 0.39.0; wgpu 30.0.2 (wgpu 27.0.1
in iced); vello_gpu and vello_cpu 0.5.0; iced 0.14.0; Bevy 0.20.1; xilem
0.5.0 and gpui 0.3.0 (failed to build). The experiments' code stayed in a
scratch folder outside the repo.
