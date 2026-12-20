# Research brief: renderers

What Max asked this research to find out, with his notes on the first draft
folded in. The findings are in [README.md](./README.md).

## Goal

Find out what `render` should draw its charts with, and recommend an option,
before more is built on today's renderer. In Max's words: "Would like to do a
more thorough investigation before we built more on top of it", and
"consider a wider array of options, including non-svg options. Ideally,
something we'd be able to use for streaming results and complex layouts."

Two things prompt it: interaction, in the terminal or in a window drawn on the
GPU, and checking that we'd still make the choice v0.1 made.

## How `render` draws today

The [v0.1 RFC](../../rfc/2026-12-13-first-release/README.md#2-plotters-draws-an-svg-resvg-makes-the-png)
chose plotters to draw each chart as SVG and resvg to turn it into a PNG,
with the styling our own. In practice, plotters only writes SVG shapes and
text: `render` uses none of its chart features. The axes, ticks, legends,
bars and layout are our own code, about 1,840 lines in `src/draw/` and the
three charts' `draw.rs` files, plus about 320 lines in `src/kit/svg/` for the
canvas, the embedded Inter font and the PNG step.

Layout is arithmetic written by hand in each chart:

- fixed constants for font sizes, rows and padding;
- a left margin as wide as the widest label;
- a legend that wraps;
- the right edge pulled in so the last tick label fits;
- warnings wrapped, and cut off with "…" (`src/draw/warnings.rs`).

The timeline and flame chart share `src/draw/bars.rs`; the line chart has its
own layout in `src/charts/linechart/draw.rs`. Max has seen bars and errors
cut off.

The v0.1 RFC rejected three alternatives:

- **Vega-Lite in Node:** needs Node installed.
- **vl-convert-rs** (Vega-Lite in Rust): a 73 MB program, and V8 is hard to
  build with Nix.
- **charts-rs:** 1.2 s at 50,000 points, defaults that needed fixing, and one
  main maintainer.

## What we want from a renderer

One option doesn't have to do all of these alone: two renderers that fit
together may be better.

1. **Static images:** PNG shown inline with the kitty protocol, as today, and
   files: PNG, SVG, and possibly PDF.
2. **Streaming:** redrawing a live chart several times a second, for example
   replacing it in place with kitty image ids, or in a window or page that
   stays open.
3. **Complex, responsive layouts:** several charts in one image, dashboards,
   and charts that adapt to the space they're given.
4. **Interaction:** hover and zoom in a GPU window or a browser, or
   full-screen in the terminal with the mouse.
5. **Crisp text:** VS Code's terminal scales images up on Retina screens,
   which blurs them; [ideas.md](../../ideas.md#research-to-try) has "terminal
   text labels over image marks".
6. **A small program:** a release build of `render` is 7.0 MB today, or
   5.6 MB stripped, and what each option adds to that counts.
7. **Practical:** speed, building with Nix on macOS and Linux, licenses,
   maintenance, and how much of today's drawing code it keeps or replaces.
   Today a line chart takes 28 ms from start to PNG, but only 6 ms to SVG:
   turning the SVG into a PNG is most of the time.
8. **Fits the architecture:** plans are JSON, with no pixels or colors, and
   each chart's `draw` sits behind the `Chart` trait in `src/charts/mod.rs`.
   The [source layout RFC](../../rfc/2026-12-19-source-layout/README.md#room-for-later)
   left room for choosing a renderer with a flag or at build time.

## Families to compare

We add any others we find along the way.

1. **Our own drawing on a better base:**
   - writing SVG ourselves, perhaps with xmlwriter, which resvg already
     compiles in;
   - drawing pixels directly, with tiny-skia, or vello_cpu and vello_hybrid;
   - drawing with femtovg, a canvas for the GPU, or skia-safe, bindings to
     Google's Skia in C++.

   Any of these could use taffy for layout, and parley or harfrust for text.
2. **GPU and GUI:** vello on wgpu, egui with egui_plot, iced, Bevy, Xilem and
   Masonry, and Makepad, for live and interactive charts in a window.
3. **Typesetting:** Typst embedded as a library, with lilaq or cetz for
   charts. Its layout includes grids, and it makes PDF, SVG and PNG.
4. **The web:** Vega-Lite or Vega, ECharts, or Observable Plot in a page that
   stays open, in a browser or a webview (wry or Tauri), with updates pushed
   to it, or written once as an HTML file.
5. **The terminal itself:** ratatui with ratatui-image for full-screen
   interaction, kitty image ids and placement for live updates, and charts
   drawn in text where images aren't shown.
6. **Chart libraries again, at current versions:** charts-rs, kuva, charton,
   plotters, poloto, plotly.rs, charming, and newer ones.

## Questions

1. How well does each family do what we want from a renderer, above, at
   today's versions? How much of today's drawing code would it keep?
2. Can one option do static images, live charts and interaction, or should
   `render` keep one renderer for images and add another, such as a browser
   page, for interaction? Is a plan enough to drive a second renderer?
3. Should layout be decided separately from drawing? Would a layout engine,
   such as taffy with CSS's flexbox and grid, simplify today's arithmetic or
   make charts adapt better to their space? Max raised this while thinking
   aloud, not as a requirement: "Do we have responsive layout right now? We
   previously ran into issues with bars and errors getting cut off. If we had
   layout options like CSS's `grid` or `flexbox` then maybe we could simplify
   things, or make more responsive layouts?"
4. How many frames a second can each draw, and can the terminal show them
   that fast with kitty image ids?
5. Can any option make text sharp in VS Code's terminal?
6. Would we still choose plotters and resvg today? If not, what would moving
   cost?

## How

1. **Agree on this brief** with Max before the research starts.
2. **Survey each family in parallel** with research agents, saving their
   detailed findings in [reports/](./reports/), and check the claims the
   recommendation rests on.
3. **Shortlist the 3–5 most promising options,** and check them with Max
   before building spikes.
4. **Run a bakeoff** in [spikes/](./spikes/), where each option draws the
   same three things:
   - a timeline, from `tests/fixtures/synthetic/ci-runs.json`;
   - a 2×2 dashboard that adapts to two terminal widths;
   - a chart that updates live, several times a second.

   Spikes draw from the plans `render` makes today, which the hidden flag
   `render <chart> --plan` prints as JSON, so each option draws the same data,
   in Rust or TypeScript alike, without changing `src/`. An option that only
   replaces the canvas under today's drawing code can instead be a patch
   against today's commit, kept in [spikes/](./spikes/).

   For each, measure the time per frame, the size it adds to the program and
   how it builds, and check how it looks inline with `tools/term-harness`
   (VS Code's terminal engine) and `tools/iterm-capture.nu --one-by-one` (a
   real iTerm2 window). Screenshot options that draw in a window or browser
   too.
5. **Write the [README](./README.md):** a summary, a table comparing the
   options against what we want from a renderer, what the spikes showed, and
   a recommendation, including whether layout should be decided separately
   from drawing.

## Scope

- **Research only:** no changes to `src/` or the root `Cargo.toml`, and no
  RFC. If the recommendation is to change renderer, an RFC follows once Max
  has read the research.
- **Measuring text in today's renderer:** switching `src/kit/svg/font.rs` to
  harfrust is a separate pull request. Options here may still use harfrust or
  parley.
- **Spikes** are in Rust, TypeScript or Nushell, not Python. Each says which
  versions it used, and keeps its build output out of git. They use the
  fixtures in `tests/fixtures/`.

## Environment

An Apple silicon Mac running macOS, with iTerm2 3.7.10 and VS Code 1.150.0's
terminal (xterm.js 6.1.0-beta.337). Nushell 0.117.0, rustc 1.99.1 and Node
24.22.3, from the repo's dev shell.
