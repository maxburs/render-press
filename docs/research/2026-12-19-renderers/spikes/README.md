# The bakeoff's spikes

Five prototypes, built on 2026-12-20 on top of commit 29090be. Each is a
`git format-patch` series. Spike 1 applies to 29090be; spikes 2–5 were built
on spike 1's first two commits and apply on top of all of it, with
`git am -3`. They're kept as a record, and don't need to keep working.

```sh
git switch --detach 29090be
git am docs/research/2026-12-19-renderers/spikes/1-scene.patch
git am -3 docs/research/2026-12-19-renderers/spikes/2-vello.patch   # or 3, 4 or 5
```

Everything is behind hidden `render spike` commands, and new crates or
embedded files behind a cargo feature named after the spike: `vello`,
`window` and `browser`. Build with it, as
`cargo build --release --features window`; `render` itself behaves as
before. The browser spike embeds a page built first, with
`pnpm install --frozen-lockfile && pnpm build` in its `spikes/browser/`
folder.
Built with rustc 1.99.1 from the repo's dev shell, on an Apple silicon Mac.
Seven SVG snapshot tests in `tests/draw.rs` fail on every spike, because the
SVG text changed; every other test passes.

| Spike | What it is | New crates (exact versions) | Notes |
|---|---|---|---|
| [1-scene.patch](./1-scene.patch) | Charts record shapes into a `Scene`; our own SVG writer replaces plotters; resvg makes the PNG, encoded Fast or Balanced. `render spike dashboard` and `render spike live`. | png 0.18.1, which resvg already used; plotters removed | Below |
| [2-vello.patch](./2-vello.patch) | The same scene drawn by vello_cpu, with `RENDER_PAINTER=vello` and the `vello` feature | vello_cpu 0.5.0, harfrust 0.16.2, unicode-bidi 0.3.18 | [2-vello.md](./2-vello.md) |
| [3-window.patch](./3-window.patch) | `render spike window`: plans, the dashboard and the live chart in a window drawn on the CPU, with a hover readout; the `window` feature | winit 0.30.13, softbuffer 0.4.8, objc2 0.6.5 | [3-window.md](./3-window.md) |
| [4-browser.patch](./4-browser.patch) | `render spike open`: a page served on 127.0.0.1, drawing plans with ECharts or showing our SVG, live over Server-Sent Events; the `browser` feature | none in Rust; the page is a pnpm folder of its own, `spikes/browser/` in the patch, with ECharts 6.1.0, esbuild 0.28.2, TypeScript 7.0.2 and playwright-core 1.66.0 | [4-browser.md](./4-browser.md) |
| [5-crisp.patch](./5-crisp.patch) | `render spike crisp`: labels written as terminal text over a kitty image of the marks, placed under the text with `z=-1`; `--images-off` draws bars in block characters | none | [5-crisp.md](./5-crisp.md) |

The notes for spikes 2–5 are those their builders wrote. Their timings were
taken while other builds were running; the README's tables come from runs
taken one at a time on a quiet machine, with the commands below.

## Spike 1

Three commits:

1. **Record shapes, write SVG ourselves.** `src/kit/svg/mod.rs` keeps the
   canvas's seven calls (rect, faded rect, line, path, dashed path, dot,
   text) but records them as `Shape`s in a `Scene`, in CSS pixels.
   `Scene::svg()` writes the SVG in about 120 lines, in the same form
   plotters did, so pixels match. `Scene::pixels()` draws it with resvg at
   twice the size, and `svg::encode()` writes the PNG. Each chart's `draw`
   returns a `Scene`; `Plan::svg` and `Plan::png` work as before.
   `RENDER_PNG=fast` makes `--out` use Fast encoding, for timing.
2. **`render spike dashboard [--cols N] [--out x.png|x.svg] PLAN...`** lays
   up to four plans from `render <chart> --plan` out in two columns when
   each gets at least 560 CSS pixels, else one. Each row is drawn twice, so
   its charts share a height. **`render spike live [--fps N] [--frames N]
   [--cols N] [--rows N] [--null]`** draws a line chart of three hosts' CPU
   load, made up as it goes, replanned from CSV every frame. It shows each
   frame in place with two kitty image ids in turn (`C=1`, then deleting the
   other id), inside synchronized output, and prints how long each step took.
3. **Pixel snapping:** rectangle and line ends rounded to device pixels, as
   plotters did. Without it, resvg took 33 ms instead of 27 ms for the
   timeline, because bar edges fell between pixels.

## Measuring

The README's numbers came from these, run one at a time:

```sh
# Live frames, without a terminal: 200 frames back to back
render spike live --null --fps 1000 --frames 200 --cols 100
RENDER_PAINTER=vello render spike live --null --fps 1000 --frames 200 --cols 200

# In VS Code's terminal engine, and in iTerm2
node tools/term-harness/src/live.ts --theme dark-modern --cols 100 --rows 30 \
  --shot /tmp/live.png -- env TERM_PROGRAM=vscode render spike live --frames 30 --rows 15
nu tools/iterm-capture.nu --one-by-one /tmp/live.png 'clear' 'render spike live --frames 300 --rows 15'

# Size: strip a copy of each build, with and without the spike's feature
cargo build --release --features vello && strip -o /tmp/vello target/release/render
```

Start to file is the median of 21 runs of each program and chart, with
this Nushell function, `$R` being the repo:

```nu
def t [bin: string, chart: string, file: string, out: string, vars: record] {
  let times = (1..21 | each { with-env $vars { timeit { ^$bin $chart $file --out $out o+e>| ignore } } | into int } | sort)
  ($times | get 10) / 1_000_000 | math round --precision 1
}
# for each program, and each of linechart daily-users.csv, timeline
# ci-runs.json and flamechart run-steps.json from tests/fixtures/synthetic:
t $bin timeline $"($R)/tests/fixtures/synthetic/ci-runs.json" /tmp/t.png {RENDER_PNG: fast}
```
