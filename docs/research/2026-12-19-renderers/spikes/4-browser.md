> These are the notes the agent that built this spike wrote. `$SCRATCH` stands
> for the scratch folder it worked in, which wasn't kept: the code is in
> [4-browser.patch](./4-browser.patch), and the overview in [README.md](./README.md).

# Spike 4: `render --open`, a browser page served by render

Done on 2026-12-20, on branch `spike/browser` in the worktree
`files/wt/browser`, on top of spike 1 (`spike/scene`, e142fd8). Other
agents were building at the same time, so times are rough.

## Summary

- **Both pages work**, served by `render` itself with only the standard
  library: a page that draws each plan with ECharts 6.1, and a page that
  shows our own SVG drawn at the width of its box. Both lay the four
  dashboard charts out in a CSS grid that drops from two columns to one
  between 1600 and 800 CSS pixels, and both show a live chart pushed over
  Server-Sent Events 10 times a second.
- **The SVG page looks the same as today's PNG,** text included: the page
  serves the Inter font `render` already embeds, and Chrome draws our SVG
  in it. Text stays sharp at any zoom.
- **ECharts gives hover, wheel zoom, drag to pan and a range slider for
  free,** but looks different: its own ticks, its own row heights, and
  labels it truncates with "…". Its layout (chart heights, margins,
  legend placement) had to be written again in TypeScript.
- **Live updates are cheap either way.** `render` spends about 0.6 ms an
  update (0.8 ms for SVG); the page spends 3–4.5 ms with ECharts and
  0.7 ms with SVG. Spike 1 spent about 11 ms and 133 KB a frame on a
  kitty PNG of the same chart.
- **Time zones work by shifting.** `render` gives the page the zone's
  offsets from jiff; the page adds them and ECharts draws in UTC. The
  canvas was pixel-identical with the browser in Los Angeles, Tokyo and
  UTC, and labels show local midnights on both sides of the 2026-11-01
  change.
- **Size:** the `browser` feature adds 361 KB to the stripped program
  (5.46 → 5.82 MiB): 203 KB of gzipped page and ECharts, and about 158 KB
  of code, much more than the survey's 36 KB for a bare server.

## What I built, and where

Commits on `spike/browser` (none pushed):

| Commit | What |
|---|---|
| 8f003ce | The server, `Plan::web`, `Zone::offsets`, the page, the build and the screenshot script |
| e83ff9c | Writes plans for the page with `serde_json::to_string`, as `--plan` does, not through `Value`: 50 KB smaller |
| 39aef18 | A unit test of `Zone::offsets` across the 2026-11-01 change |
| f6a6788 | Dark theme and narrower live screenshots, page load times |
| ca48437 | Fixes from a GPT review: escaped tooltips, one x extent across stacked panels, stale SVG answers dropped, each chart drawn once at its final width, clamped sizes |

Files:

- `Cargo.toml`: a `browser` feature with no new crates.
- `src/spike/open.rs` (308 lines): `render spike open`, the server.
  Routes: `/` and `/app.js` (embedded gzipped with `include_bytes!` from
  `spikes/browser/dist/`), `/inter.ttf` (the font `render` already
  embeds), `/plans.json?theme=`, `/svg?i=&w=&h=&theme=` (with a
  `Server-Timing` header), and `/events?mode=echarts|svg&w=&h=&theme=&fps=`.
  One thread per connection, `Connection: close`, `TCP_NODELAY` on the
  event stream. It prints each live stream's timings when the page goes.
- `src/spike.rs`: the `Open` subcommand, behind the feature, and
  `Metrics::plan()` taken out of `frame()` so both live commands share it.
- `src/charts/web.rs` and a `web` function at the end of each chart's
  `draw.rs`: `Plan::web(theme)`, what the page needs besides the plan: a
  color for each key or line, dashes, the legend, panel and axis titles,
  warnings, and the zone's offsets. It calls the same theme code the PNG
  uses, so the page doesn't copy `theme.rs`.
- `src/kit/zone.rs`: `Zone::offsets(low, high)`, the offset at `low` and
  each change up to `high`, from jiff.
- `src/kit/svg/`: `font()` and `hex()` made public for the server.
- `spikes/browser/`: a pnpm folder of its own (its own `package.json`,
  lockfile, `pnpm-workspace.yaml` and `tsconfig.json`; the root
  `tsconfig.json` now excludes `spikes/`).
  - `src/echarts.ts` (510 lines): plans to ECharts options: the timeline
    as lanes of bars in a custom series, the flame chart with its shaded
    bands and labels, line charts as one grid per panel.
  - `src/page.ts` (230 lines): the grid, both modes, resizing, the live
    chart, and timings in `window.spike`.
  - `src/index.html`: the CSS grid,
    `repeat(auto-fit, minmax(min(560px, 100%), 1fr))` with a 16 px gap,
    which gives the same 792 px columns as `spike::layout`.
  - `build.ts`: esbuild bundles and minifies `src/page.ts` with the parts
    of ECharts it imports, and gzips it and the HTML into `dist/`
    (gitignored).
  - `shoot.ts`: starts its own `render spike open` servers, drives
    headless Chrome through playwright-core, saves screenshots and
    `results-*.json`, and stops the servers.
- In this notes folder: `plans/` (the four `--plan` outputs), `shots/`
  (screenshots, results, and `today/` with today's PNGs), and
  `symbols.ts`, which compares `nm -n` listings to see what code a build
  adds.

## How to run it

```sh
W=$SCRATCH/wt/browser
N=$SCRATCH/spike-notes/browser
cd $W

# The page, then the program with it embedded
nix develop -c bash -c 'cd spikes/browser && pnpm install --frozen-lockfile && pnpm check && pnpm build'
nix develop -c cargo build --release --features browser
R=$W/target/release/render

# Plans
$R timeline tests/fixtures/synthetic/ci-runs.json --plan > $N/plans/1-timeline.json
$R linechart tests/fixtures/synthetic/daily-users.csv --plan > $N/plans/2-users.json
$R flamechart tests/fixtures/synthetic/run-steps.json --plan > $N/plans/3-flame.json
$R linechart tests/fixtures/derived/ci-daily.json --plan > $N/plans/4-ci-daily.json

# By hand: prints a URL for each mode; Ctrl-C stops it. --launch would open
# the browser with `open` or `xdg-open` (not run here). --port N, --seconds N.
$R spike open --live $N/plans/*.json
# URL parameters: mode=echarts|svg, theme=light|dark, zone=browser (no shift)

# Screenshots and timings; any of timeline, dashboard, live (all by default)
nix develop -c bash -c "cd spikes/browser && node shoot.ts --plans $N/plans --out $N/shots --seconds 10"

# Today's PNGs to compare
$R timeline tests/fixtures/synthetic/ci-runs.json --out $N/shots/today/timeline.png
$R spike dashboard --cols 200 --out $N/shots/today/dashboard-1600.png $N/plans/*.json
$R spike dashboard --cols 100 --out $N/shots/today/dashboard-800.png $N/plans/*.json

# Size, stripped, without and with the feature
nix develop -c bash -c 'cargo build --release && strip -o default target/release/render &&
  cargo build --release --features browser && strip -o browser target/release/render' && ls -l default browser
```

## Versions

ECharts 6.1.0, esbuild 0.28.2, TypeScript 7.0.2, @types/node 24.19.5 and
playwright-core 1.66.0, pinned exactly in `spikes/browser/package.json`.
pnpm 12.9.0 and Node 24.22.3 from the dev shell, rustc 1.99.1, Google
Chrome 158.0.8127.108 headless, macOS 27.2.1 on Apple silicon.

## Results

### The timeline (800 CSS px, 2x)

| | ECharts | Our SVG | Today's PNG |
|---|---|---|---|
| Screenshot | `shots/timeline-echarts.png` | `shots/timeline-svg.png` | `shots/today/timeline.png` |
| First draw in the page, median of 10 loads | 34 ms (66–79 ms on a fresh page): `init` and `setOption`, which paints the canvas | 9 ms: fetch, insert and lay out | about 26 ms to a PNG (the brief) |
| Work in `render` | none (the plan is 86 KB of JSON) | 0.4–1.8 ms to draw the scene, 1.4 ms to write 105 KB of SVG | |
| Hover | tooltip with lane, state, start → end in local time, duration: `timeline-echarts-tooltip.png` | none | |
| Zoom and pan | the wheel zoomed to 20.8–77.3 %, a drag panned to 40.2–96.7 %: `timeline-echarts-zoom.png`, `timeline-echarts-pan.png`; ticks change to every 4 days | none | |

The SVG page matches the PNG. The ECharts page differs from it:

- **Ticks:** ECharts picks days 1, 8, 15, 22 and 29 of each month plus
  the month's start ("Oct 08 … Oct 29, Nov, Nov 05 …"), where we tick
  Mondays ("Oct 05 … Nov 30"). It hid "Nov 08" for overlap with room to
  spare. Line chart y ticks also differ (18,000 in steps of 3,000, against
  20,000 in steps of 5,000).
- **Layout:** row heights, bar thickness, the gap above the axis, and a
  30 px slider are mine, chosen in TypeScript. Lane labels needed
  `align: left` with a margin to sit like ours. Lane dividers needed a
  custom series (see Problems).
- **Bars:** at least 1 px wide, as ours; open spans are drawn at 55 %
  opacity rather than fading out past the end.
- **Flame chart:** ECharts truncates labels that don't fit with "…" ("res…",
  "typec…", "sm…"), where we leave them out.
- **Warnings:** shown as HTML under the chart, as we draw them.
- **Colors, legend and titles** come from `Plan::web`, so they match,
  including the dark theme (`dashboard-*-1600-dark.png`).

### The dashboard

Screenshots: `shots/dashboard-{echarts,svg}-{1600,800}.png`, and
`-1600-then-800.png` after narrowing the window, next to
`shots/today/dashboard-{1600,800}.png`.

- Both modes reflow: two columns of 792 px at 1600, one of 800 at 800, the
  same widths as `render spike dashboard`. Narrowing the window reflows
  the grid; ECharts resizes its canvases, and the SVG page asks `render`
  for every chart again at its new width.
- Charts in a row match heights: in ECharts by CSS grid stretching the
  boxes; in SVG by drawing the shorter one again at the tallest one's
  height, as `spike::layout` does, which costs a second round trip.
- Hovering a line chart shows every series in both stacked panels, linked:
  `dashboard-echarts-tooltip.png`.

| First draw of each chart | Timeline | Users (2 panels) | Flame | CI daily |
|---|---|---|---|---|
| ECharts, in the page | 66 ms | 15 ms | 9 ms | 7 ms |
| SVG, fetch to laid out | 11 ms | 7 ms | 5 ms | 6 ms |
| SVG, of which `render` (draw + write) | 0.4 + 1.7 ms | 0.2 + 0.6 ms | 0.1 + 0.2 ms | 0.1 + 0.2 ms |

From navigation until every chart was drawn: about 155 ms with ECharts
(it parses 594 KB of JavaScript) and 70 ms with SVG.

### The live chart (800 × 320 CSS px, 10 updates a second, about 100 updates)

| Median (p95) | ECharts: a plan | Our SVG |
|---|---|---|
| In `render`: plan | 0.5 ms | 0.5 ms |
| In `render`: draw the scene | – | 0.05 ms |
| In `render`: write JSON or SVG | 0.07 ms | 0.2 ms |
| In `render`: write to the socket | 0.04 ms | 0.05 ms |
| In `render`: total | 0.6 (0.8) ms | 0.8 (1.1) ms |
| In the page: parse and draw, until laid out | 3.4–4.5 (6.1) ms | 0.7 (1.0) ms |
| In the page: the next frame's rendering on the main thread | 0.1 ms | 0.3 ms |
| From `render` starting the update to the page laying it out | 4–5.5 ms | 1.5–2 ms |
| Bytes an update | 10.1 KB | 9.1 KB |
| Gzipped one by one | 2.2 KB | 2.8 KB |
| As one gzip stream flushed after each update (not built) | 0.18 KB | 1.6 KB |
| Spike 1's kitty PNG, for comparison | | 11 ms and 133 KB |

Screenshots: `shots/live-echarts.png`, `shots/live-svg.png`, and
`shots/live-svg-600.png` after narrowing the window, when the page
reconnects and `render` draws at the new width. The page time for ECharts
is `JSON.parse`, mapping the plan to an option, and `setOption`, which
paints the canvas before it returns; for SVG it's `innerHTML` and a
forced layout. Neither counts the compositor's raster. The latency uses
`render`'s and Chrome's clocks on the same machine.

A plan streams small once gzipped because each update repeats most of the
last; SVG doesn't, because every x moves.

### Time zones

Plans hold UTC milliseconds and a zone name; ECharts can draw only in the
browser's zone or UTC. What I did:

- `render` gives the page, in `Plan::web`, the zone's offsets over the
  plan's domain, from jiff: the same time zone database as the PNG, and it
  works for POSIX `TZ` rules too, which `Intl` can't read.
- The page adds the offset in force at each instant to every time, and
  ECharts draws in UTC (`useUTC`). Tooltips format the shifted times in
  UTC. The axis title is ours: "started_at → finished_at (PDT/PST)".

Checks:

- ECharts' canvas was pixel-identical with Chrome set to
  America/Los_Angeles, Asia/Tokyo and UTC (`timeline-echarts-Asia-Tokyo.png`,
  `-UTC.png`).
- Nightly runs start at 03:00 UTC: shown as 20:00 on Oct 24 (PDT) and
  19:00 on Nov 2 (PST), as the PNG places them.
- Ticks fall on local midnights on both sides of 2026-11-01. Without the
  shift (`?zone=browser`) in Tokyo, ticks fall on Tokyo's midnights and a
  "Dec" label appears: `timeline-echarts-Asia-Tokyo-unshifted.png`.
- Labels name the same days as today's PNG, but on other days (see
  ticks, above).
- What shifting can't do: across the fall-back hour, 01:00–02:00 PDT and
  PST land on the same x, so the 25-hour day is drawn 24 hours wide, and a
  span straddling the change can come out shorter or reversed (drawn 1 px
  wide). The PNG keeps real elapsed time. Drawing in UTC and only
  labelling in local time would avoid that, but then ECharts can't put
  ticks on local midnights.

### Size

Release builds, stripped with `strip`, with Rust's default release
profile:

| | Bytes | |
|---|---|---|
| `render` without the feature | 5,728,976 | |
| with `--features browser` | 6,098,416 | +369,440 (+361 KB, +6.4 %) |
| of which `app.js.gz` | 206,894 | 594 KB minified: ECharts 405 KB, zrender 175 KB, tslib 0.4 KB, the page 11.5 KB |
| of which `index.html.gz` | 654 | |
| of which code and tables | about 162,000 | |

The ECharts bundle has the line and custom series, the grid, tooltip,
legend, title and both data zoom components, and the canvas renderer.
The font costs nothing: `render` already embeds it.

The code is about four times the survey's 36 KB for a bare server.
Comparing symbols with `symbols.ts`, very roughly: 34 KB is in the library
(`Plan::web`, mostly building JSON with `serde_json::json!`, and the zone
offsets), 15 KB in the program (the server and the event stream), 20 KB
in `std` (networking and threads), 43 KB generic `core` and `alloc` code,
and the rest unnamed code, unwind tables and constants. Inlining also
moved about 40 KB between functions, so these are estimates. The first version also turned each plan into a
`serde_json::Value`, which cost another 50 KB; writing it with
`to_string`, as `--plan` does, reuses code already in the program.

### Building

- `nix build` in the worktree, on macOS, built
  `/nix/store/wz5yv73fp1s9dkwbvqx088faspvh7qgc-render-press-0.1.0`, without
  the feature. The embedded files aren't in the flake's source (it takes
  `Cargo.toml`, `Cargo.lock`, `src/`, `assets/` and `render/`), and
  `spikes/browser/dist/` is gitignored, so a Nix build with the feature
  would need: `buildFeatures = [ "browser" ];`, and either the built
  `.gz` files committed somewhere in the fileset, such as `assets/`, or a
  Nix step building them with Node, pnpm's fetched dependencies and
  esbuild. I didn't change `flake.nix`.
- `cargo build` with the feature fails until `pnpm build` has made
  `dist/`. Without the feature nothing changes.
- `cargo test --release --no-fail-fast`: only the 7 SVG snapshot tests in
  `tests/draw.rs` fail, as on the base. The new zone test passes with
  `--features browser`.
- `cargo clippy --all-targets --features browser -- -D warnings` is clean
  apart from a `write_with_newline` in `src/kit/svg/mod.rs` from spike 1;
  `cargo fmt --check` also fails on the base's files. I left both.

## Problems found

1. **ECharts' category split lines went to the wrong rows** when given an
   `interval` function, so lane dividers are a custom series.
2. **`dataZoom` filtered out a custom series without x values,** so the
   dividers disappeared until each got an x range.
3. **ECharts' time ticks don't follow our calendar rules,** such as weeks
   that start on Mondays. ECharts 6.1's types have `axisTick.customValues`
   and `axisLabel.customValues`, a fixed list, so `render` could send its
   own ticks, but they'd have to be recomputed on each zoom. Not tried.
4. **ECharts needs sized boxes,** so each chart's preferred height is
   guessed again in TypeScript (`preferredHeight`), and line chart panels
   are placed by hand in pixels and recomputed on resize.
5. **On a page with one chart, auto-fit gives the first box the whole
   width** until the next box exists; the first version drew the timeline
   at 1600 px and then again at 792. The page now makes every box first.
6. **Each event stream has its own synthetic metrics,** so a reconnect,
   such as after a resize, starts the data again. A real `--open` would
   have one source and send it to every page.
7. **The server is minimal:** a thread per connection with no time limit,
   one request per connection, gzip sent without checking
   `Accept-Encoding` (`curl` needs `--compressed`). Fine on 127.0.0.1 for
   a spike.
8. **Plan labels went into ECharts tooltips as HTML;** now escaped.
9. **Stacked panels each took their own x extent** from their data; now
   they share one.

## What I'd do differently

- Write `Plan::web` with `#[derive(Serialize)]` structs rather than
  `json!`, to cut the code it adds, and consider making colors and titles
  part of a styled plan that both renderers read.
- Send the live chart from one source to every page, and gzip the event
  stream: a plan then costs about 0.2 KB an update.
- For ECharts, send our ticks with `customValues`, or accept its ticks.
- Choose by what's needed: the SVG page keeps one look and one renderer,
  is the cheapest per update, and needs 11.5 KB of page code; ECharts
  brings hover, zoom and pan for 203 KB more, at the cost of a second
  layout in TypeScript that will drift from ours.

## Not checked

- `--launch` opening a browser, and VS Code's port forwarding or its
  browser tab.
- Linux, and `nix build` with the feature.
- Brushing a range in ECharts, and hover in the SVG page.
- `--out chart.html`: not built. It would be the page with the plans
  inlined, about 600 KB plus the plan, and `render` would need the bundle
  uncompressed or a gzip decoder.
- Many pages at once, slow clients, and long runs.
