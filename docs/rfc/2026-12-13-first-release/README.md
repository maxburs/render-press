# RFC: render-press v0.1

**Status:** proposed, 2026-12-13. If accepted, it supersedes
[RFC: render architecture](../2026-12-13-render-architecture/README.md),
keeping that RFC's column rules.

What to build and publish as render-press v0.1: a Rust program,
`render-press`, that reads a table, picks its columns, draws a line chart with
plotters, and shows it inline or writes a file, plus a small Nushell module
that gives Nushell users `render`. The evidence is in
[Research: building and publishing v0.1](../../research/2026-12-13-building-and-publishing/README.md),
the [line chart prototype](../../research/2026-12-13-linechart-prototype/README.md)
and [Research: charts in Nushell](../../research/2026-12-13-charts-in-nushell/README.md).

Accepting this RFC means:

1. One Rust program does the work, and the Nushell module only adapts it.
2. plotters draws each chart as an SVG, and resvg turns it into a PNG.
3. The program is `render-press`; in Nushell, the command is `render`.
4. v0.1 is published to GitHub Releases, crates.io, a Homebrew tap, this
   repo's Nix flake and npm.
5. v0.1 covers line charts only, as listed in [Scope](#scope).

## Why change the plan

The earlier RFC built `render` as a Nushell module that runs vl-convert. That
suited a prototype, with no build step and column rules that were quick to
tune, but not a release:

- **It can't be published.** A Nushell module that needs a 70 MB program on
  the PATH fits no registry, and bash users would need Nushell too.
- **It's slow on big tables.** 100,000 rows took 3.7 s at the prompt and 6 s
  from bash, more than half of it in Nushell's per-row work.
- **Publishing settles the language.** Rust reaches every registry on the list
  with one release tool. A Node program needs Node installed, or becomes a
  single file of 100 MB or more.
- **We'd rather write styling code than ship a JavaScript engine.** Vega-Lite
  in Node is the least drawing work, but needs Node. Vega-Lite in Rust means
  embedding V8: a 73 MB program, fragile Nix builds, and a 2.0 release stuck
  as a release candidate. plotters drew the bakeoff's line chart in 31 ms, as
  a 1.1 MB program, but we style its charts ourselves. That's the trade: v0.1
  settles the commands, column rules, Nushell setup and publishing, and keeps
  plotters behind one module so it can be replaced.

## Recommendation

### 1. One program; Nushell adapts it

`render-press` does everything. It reads CSV or JSON from a file or stdin,
picks the columns, draws the chart, and shows it inline or writes a file. The
column rules exist once, so bash and Nushell can't disagree, and the program
works without Nushell.

The Nushell module, `render`, doesn't pick columns or draw:

- **It sends the table as JSON with each column's type,** since plain JSON
  turns durations and file sizes into bare numbers. Polars dataframes are
  converted to tables first, with type detection off, since they're already
  typed.
- **It plans the chart at once and returns a chart value.** `render` runs
  `render-press` to make the plan, so a wrong column fails straight away, as
  in the prototype, and the value holds the plan rather than the raw table.
  The display hook, `render show`, `to png` and `to svg` each pass the plan
  back to `render-press` to draw: dark and sized to the terminal at the
  prompt, light when saved.
- **It talks to the program through commands kept out of `--help`:** one
  returns the whole plan, rows included, as JSON, and one draws a plan,
  either to the terminal or as PNG or SVG bytes on stdout for `save`.
- **`--explain` and `--out` work as in the [vision](../../vision.md):**
  `--explain` returns the plan as a value, and `--out` writes files and
  returns nothing.
- **It keeps the prototype's display hook,** which uses `peek` so streams
  aren't collected, and keeps a user's own closure hook running.

### 2. plotters draws an SVG; resvg makes the PNG

- **One drawing path.** `draw` makes an SVG with plotters' SVG backend, and
  resvg turns it into a PNG. That gives `--out chart.svg` for free, and SVG
  snapshots to test against.
- **One font, built in.** An openly licensed sans-serif, such as Inter, is
  embedded in the program and used both to measure and to draw text. Charts
  look the same on every machine, and resvg never scans the system's fonts,
  which cost 0.8 s in the Node test.
- **The styling is ours.** That means a palette that reads on dark and light
  backgrounds, a quiet grid, time labels in one format chosen from the span
  (the prototype's fix for Vega-Lite's mixed labels), thousands separators, a
  legend, and stacked panels for measures that can't share an axis. A basic
  chart took about 45 lines in the bakeoff; with the prototype's rules, expect
  a few hundred.
- **The renderer can be swapped.** The plan holds no plotters types, colors or
  pixel sizes, so moving to charts-rs or our own SVG, or adding ASCII, changes
  only `draw`.

### 3. Modules

```
Cargo.toml        the render-press package, one program
src/
  main.rs         flags, a file or stdin, exit codes, --out files, the summary line
  input/          bytes → Table                   CSV, JSON, the module's typed JSON
  plan/           Table + chart + options → Plan  type detection, column choice, normalized rows
  draw/           Plan + style → SVG or PNG       plotters, resvg, the font
  terminal/       PNG → shown inline, or why not  image format, size; nothing when output is captured
render/mod.nu     the Nushell module, embedded in the program
tests/            command-line tests; fixtures stay in tests/fixtures/
```

Each module exposes one or two functions, and Rust's privacy rules hide the
rest. The types that cross between modules:

- **Table:** column names, cells, and any types the input declared, as
  Nushell's do.
- **Plan:** the column roles, the type conversions, the normalized rows, and
  the choices that depend on the data itself: which lines are kept or left
  out, axes and panels, gaps, and steps. `--explain` prints it as JSON
  without the rows, as the prototype did, and the Nushell module parses that
  into a value. The module's chart values hold all of it, and pass it back to
  be drawn.
- **Style:** theme and size, passed to `draw` separately so the plan stays the
  same for every output.

Compared with the starting list, type detection and the column heuristics are
one module, `plan`, because they share conversion rules and `--explain`
reports both. Drawing a chart is separate from delivering it: `draw` makes
images, `terminal` shows them, and `main.rs` writes files. `input` and
`terminal` are new.

### 4. Commands

```sh
render-press linechart daily-users.csv
render-press linechart --y active_users --by platform --out users.png < daily-users.csv
# prints: wrote users.png (linechart: x=date, y=active_users, by=platform, 355 rows)
```

```nu
use render *
open daily-users.csv | render linechart --y [active_users]
```

- **The program installs only as `render-press`.** Homebrew core and nixpkgs
  both install Render.com's CLI as `render`. In Nushell, `render` is the
  module's command, which runs `^render-press`. Bash users can add
  `alias render=render-press`; agents call `render-press`, since their shells
  don't load aliases.
- **Flags follow the vision,** with `--y a,b` from bash and `--y [a b]` in
  Nushell. From bash, the table comes from a file path or stdin; agents often
  try a path first.
- **`render-press init nu` prints the module.** The README's setup saves it
  each time Nushell starts, where `use render *` finds it, as zoxide
  regenerates its setup, so the module always matches the program. Nothing
  edits the user's config for them.

### 5. The terminal

`render-press` checks its output, not its input, as the vision says: unlike
the prototype, which also required stdin to be a terminal, it draws with data
piped in. It draws only when stdout is a terminal that's known to show
images: `TERM_PROGRAM` is `iTerm.app` or `vscode`, or `TERM` is
`xterm-kitty`. It sends a PNG drawn at 2x, as the prototype did, so text is
sharp on Retina screens, with the kitty protocol, asking the terminal not to
reply, and never queries the terminal.

Anywhere else, including captured output and other terminals, it prints a
hint to use `--out` or `--explain` to stderr and exits with 1. `--out` prints
one summary line, and `--explain` prints the plan; neither writes escape
codes.

### 6. Publishing

| Where | How |
|---|---|
| GitHub Releases | `dist`'s release workflow, on a version tag: programs for macOS (arm64 and Intel) and Linux (x64 and arm64), with checksums and a shell installer |
| Homebrew | A tap, `brew install maxburs/tap/render-press`, with the formula pushed by `dist` |
| npm | `dist`'s npm package, which downloads the program when installed |
| crates.io | `cargo install render-press`. The first publish is by hand, then from CI. |
| Nix | `nix run github:maxburs/render-press`, built with `buildRustPackage` in this repo's flake |

Homebrew core can come once the repo qualifies (30 days old and, for a
self-submission, 225 stars), and nixpkgs after that.

### 7. Pipelines

- **On every push and pull request,** on macOS and Linux, in the Nix dev
  shell so CI uses the same Rust and Nushell as local work: formatting,
  lints, the Rust and Nushell tests, and `dist plan` to catch release
  configuration errors.
- **On `v*` tags,** `dist`'s generated release workflow builds the programs,
  creates the GitHub release, updates the tap and publishes to npm; a
  separate job publishes the crate. Versions are bumped by hand; release-plz
  can automate that if releases get frequent.
- **Secrets:** a token that can push to the tap repo, and an npm token unless
  `dist`'s npm package works with trusted publishing. crates.io uses trusted
  publishing after the first manual publish.

### 8. Tests

Tests call each module's public functions, or run the program:

- **Column choice:** the prototype's seven fixture cases as plan snapshots
  (with insta), approved by hand. They cover type detection too.
- **Drawing:** SVG snapshots for a few plans, and a check that every line the
  plan keeps appears in the SVG, which catches charts that come out empty.
- **Captured output:** the prototype's agent-path cases, run with output
  captured. Any escape byte, wrong exit code or wrong summary line fails.
- **The terminal:** the image format chosen for each environment, with fake
  environments.
- **Nushell:** a script checks `--explain`, `let`, `$chart | save c.png`
  (which must write a PNG), `render show`, and a user's closure hook still
  running. The prompt cases use the prototype's REPL driver, moved to
  `tools/`.
- **Speed:** a benchmark at 355, 1,464 and 100,000 rows. Aim for about 0.1 s
  from Enter to picture for typical tables, against the prototype's 0.5 s,
  and under 1 s for 100,000 rows.
- **How it looks:** the screenshot tools in iTerm2 and VS Code, before each
  release.

## Scope

In v0.1:

- **`linechart` only,** with the
  [line chart rules](../2026-12-13-render-architecture/README.md#render-linechart)
  from the earlier RFC, plus the prototype's additions.
- **Inputs:** Nushell tables and dataframes, and CSV or JSON (an array of
  records, or JSON Lines) from a file or stdin. Type detection is on by
  default; `--no-detect-types` turns it off.
- **Options:** `--x`, `--y`, `--by`, `--explain`, `--out` (`.png`, `.svg` or
  `.md`, which writes the Markdown and a PNG beside it), and `--theme`.
- **Nushell:** chart values, `render show`, `save chart.png` and
  `save chart.svg`.
- **Output:** inline in iTerm2, VS Code and kitty; dark inline, light when
  saved.
- **Platforms:** macOS, tested. Linux programs are built but untested.

Not in v0.1: timelines (next, completing MVP1), flame charts, ASCII, HTML,
live updates, terminal queries and background detection, sixel, Windows, and
downsampling, unless 100,000 rows misses its target.

## Effect on later goals

- **Timelines and flame charts:** plotters draws rectangles; `plan` assigns
  the lanes and rows.
- **ASCII and Mermaid:** another `draw` from the same plan.
- **HTML with hover and zoom:** write the plan as a Vega-Lite spec into a page
  that loads Vega, so the browser draws it and the program never runs
  JavaScript. The cost is a second renderer whose charts look different from
  the PNGs.
- **Dashboards:** plotters splits one image into a grid of charts; an HTML
  dashboard would use Vega-Lite's layouts.
- **Live updates:** the bakeoff's plotters chart took 31 ms from start to
  PNG, so redrawing several times a second looks possible, with kitty image
  ids replacing the picture in place.
- **A Nushell plugin:** the same Rust code could become one if starting a
  process per chart turns out to matter, at the cost of a rebuild for every
  Nushell release.
- **Windows:** `dist` builds Windows programs, but Windows Terminal shows
  sixel images, not kitty's, so it needs a sixel encoder in `terminal`.

## Alternatives

| Option | For | Against |
|---|---|---|
| TypeScript and Vega-Lite in Node | The best charts for the least drawing code, at 0.21 s; native to npm; the spec carries over to HTML | Needs Node; no crates.io; a single file is 100 MB or more; resvg's native module under Homebrew is unverified |
| Rust and vl-convert-rs | Vega-Lite's charts from a Rust program | 73 MB (113 MB for 2.0); 0.4 s a chart; V8 is hard to build with Nix; 2.0 is stuck as a release candidate |
| Rust and charts-rs | A good default theme; three releases in the past two weeks | 1.2 s at 50,000 points; defaults need fixes (the y axis ran to 1.2, every point had a marker); one main maintainer |
| The earlier RFC: a Nushell module running vl-convert | No build | Can't be published; bash needs Nushell; 3.7–6 s at 100,000 rows |
| A Nushell plugin instead of a module | No process to start for each chart | Rebuilt for every Nushell release; bash still needs a program |

## Risks and open questions

- **plotters is quiet:** no release since September 2024, and nothing merged
  since March 2026. Pin it. If a bug blocks us, fork it, or move `draw` to
  charts-rs or to our own SVG, which resvg already renders.
- **Chart quality is ours to get right.** plotters' defaults had a busy grid
  and a yellow line that was hard to see. Compare with vl-convert's charts
  using the screenshot tools.
- **Measuring text:** plotters needs a font to size labels, even for SVG.
  Confirm in the first build step that it can use the embedded font (through
  its `ab_glyph` feature) and that resvg draws the same one.
- **Chart values:** the prototype proved them with a record holding the plan
  and the Vega-Lite spec, drawn by Nushell itself. Confirm that
  `$chart | save c.png` works with the program behind them, and that
  `render-press` run from the display hook sees the terminal as its stdout. If
  Nushell captures it instead, the module asks for the image's escape codes
  and prints them itself.
- **VS Code shows nothing with images off,** its default. The README explains
  the setting to turn on; detecting it would need a terminal query, which
  waits for a later version.
- **npm through `dist`:** the package downloads the program at install time,
  and trusted publishing is unverified.
- **Name clashes:** `render` in Nushell clashes with `fdncred/nu_plugin_render`
  if both are installed.

## On acceptance

- Rename this repo to `maxburs/render-press`, which the publishing table
  assumes. The name is free on crates.io, npm and Homebrew.
- Mark the earlier RFC superseded by this one.
- AGENTS.md: Rust for the program, Nushell for the module and repo scripts,
  and `src/` and `render/` in the table of where things go.
- Vision: bash examples use `render-press` and no longer need Nushell, and the
  note on the command name follows [Commands](#4-commands).
- Ideas: plotters as the renderer, and publishing and a standalone program
  move to v0.1.
- README: status and plan.
