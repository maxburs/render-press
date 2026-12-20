# RFC: render-press v0.1

**Status:** accepted, 2026-12-13. Supersedes
[RFC: render architecture](../2026-12-13-render-architecture/README.md),
keeping that RFC's column rules. Max accepted it after two changes: the
command is `render` everywhere, and v0.1 draws timelines and flame charts
before anything is published.

What to build as render-press v0.1: a Rust program, `render`, that reads a
table, picks its columns, draws a line chart, timeline or flame chart with
plotters, and shows it inline or writes a file, plus a small Nushell module
that gives Nushell the same `render`. Publishing to package registries comes
after v0.1; the design keeps it easy. The evidence is in
[Research: building and publishing v0.1](../../research/2026-12-13-building-and-publishing/README.md),
the [line chart prototype](../../research/2026-12-13-linechart-prototype/README.md)
and [Research: charts in Nushell](../../research/2026-12-13-charts-in-nushell/README.md).

Accepting this RFC means:

1. One Rust program does the work, and the Nushell module only adapts it.
2. plotters draws each chart as an SVG, and resvg turns it into a PNG.
3. The command is `render`, in bash and Nushell alike. The project is
   render-press.
4. v0.1 draws line charts, then timelines, then flame charts, as listed in
   [Scope](#scope).
5. v0.1 is installed from this repo. Publishing to registries comes after it;
   [Publishing, after v0.1](#publishing-after-v01) sketches a plan to decide
   then.

## Why change the plan

The earlier RFC built `render` as a Nushell module that runs vl-convert. That
suited a prototype, with no build step and column rules that were quick to
tune, but not a tool for everyday use:

- **Bash needs Nushell, and the module can't be published.** A Nushell module
  that needs a 70 MB program on the PATH fits no registry.
- **It's slow on big tables.** 100,000 rows took 3.7 s at the prompt and 6 s
  from bash, more than half of it in Nushell's per-row work.
- **Publishing later settles the language now.** Rust reaches every registry
  on the list with one release tool. A Node program needs Node installed, or
  becomes a single file of 100 MB or more.
- **We'd rather write styling code than ship a JavaScript engine.** Vega-Lite
  in Node is the least drawing work, but needs Node. Vega-Lite in Rust means
  embedding V8: a 73 MB program, fragile Nix builds, and a 2.0 release stuck
  as a release candidate. plotters drew the bakeoff's line chart in 31 ms, as
  a 1.1 MB program, but we style its charts ourselves. That's the trade: v0.1
  settles the commands, column rules and Nushell setup for all three charts,
  and keeps plotters behind one module so it can be replaced.

## Recommendation

### 1. One program; Nushell adapts it

`render` does everything. It reads CSV or JSON from a file or stdin, picks the
columns, draws the chart, and shows it inline or writes a file. The column
rules exist once, so bash and Nushell can't disagree, and the program works
without Nushell.

The Nushell module, also `render`, doesn't pick columns or draw:

- **It sends the table as JSON with each column's type,** since plain JSON
  turns durations and file sizes into bare numbers. Polars dataframes are
  converted to tables first, with type detection off, since they're already
  typed.
- **It plans the chart at once and returns a chart value.** The module runs
  the program, as `^render`, to make the plan, so a wrong column fails
  straight away, as in the prototype, and the value holds the plan rather
  than the raw table. The display hook, `render show`, `to png` and `to svg`
  each pass the plan back to the program to draw: dark and sized to the
  terminal at the prompt, light when saved.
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
  legend, and stacked panels for measures that can't share an axis. Timelines
  and flame charts add bars with labels that fit inside them, and fixed
  colors for common states such as failed. A basic line chart took about 45
  lines in the bakeoff; with the prototype's rules, expect a few hundred per
  chart kind.
- **The renderer can be swapped.** The plan holds no plotters types, colors or
  pixel sizes, so moving to charts-rs or our own SVG, or adding ASCII, changes
  only `draw`.

### 3. Modules

> **Note:** After v0.1, the [source layout RFC](../2026-12-19-source-layout/README.md)
> reorganized `src/` around the charts, each with a folder of its own. The
> layout below is the one planned for v0.1.

```
Cargo.toml        the render-press package; [[bin]] names the program render
src/
  main.rs         flags, a file or stdin, exit codes, --out files, the summary line
  input/          bytes → Table                   CSV, JSON, the module's typed JSON
  plan/           Table + chart + options → Plan  type detection, column choice per chart kind, normalized rows
  draw/           Plan + style → SVG or PNG       plotters, resvg, the font
  terminal/       PNG → shown inline, or why not  image format, size; nothing when output is captured
render/mod.nu     the Nushell module, embedded in the program
tests/            command-line tests; fixtures stay in tests/fixtures/
```

Each module exposes one or two functions, and Rust's privacy rules hide the
rest. Each chart kind has its own rules in `plan` and its own drawing in
`draw`, sharing type detection, axes, colors and text. The types that cross
between modules:

- **Table:** column names, cells, and any types the input declared, as
  Nushell's do.
- **Plan:** the chart kind, the column roles, the type conversions, the
  normalized rows, and the choices that depend on the data itself: for line
  charts, which lines are kept or left out, axes and panels, gaps, and steps;
  for timelines, lanes and where each state ends; for flame charts, each
  span's row. `--explain` prints it as JSON without the rows, as the
  prototype did, and the Nushell module parses that into a value. The
  module's chart values hold all of it, and pass it back to be drawn.
- **Style:** theme and size, passed to `draw` separately so the plan stays the
  same for every output.

Compared with the starting list, type detection and the column heuristics are
one module, `plan`, because they share conversion rules and `--explain`
reports both. Drawing a chart is separate from delivering it: `draw` makes
images, `terminal` shows them, and `main.rs` writes files. `input` and
`terminal` are new.

### 4. Commands

```sh
render linechart daily-users.csv
render linechart --y active_users --by platform --out users.png < daily-users.csv
# prints: wrote users.png (linechart: x=date, y=active_users, by=platform, 355 rows)
```

```nu
use render *
open daily-users.csv | render linechart --y [active_users]
open ha-history.json | flatten | where entity_id =~ router | render timeline
```

- **The command is `render` everywhere.** Bash, agents and Nushell use the
  same name and flags, so examples and agent instructions carry over. In
  Nushell, `use render *` takes precedence over the program, which the module
  runs as `^render`. Render.com's CLI also installs as `render`, from Homebrew
  core and nixpkgs; on a machine with both, the first on the PATH wins.
  Publishing decides whether to add a second command name, such as `r-press`.
- **Flags follow the vision,** with `--y a,b` from bash and `--y [a b]` in
  Nushell. Each role a chart picks has a flag that overrides it:
  - line charts: `--x`, `--y` and `--by`;
  - timelines: `--start`, `--end` or `--duration`, `--by` for the lanes, and
    `--color`. A state change has only a start, and its state is the color;
  - flame charts: the same time flags, `--name`, `--color`, and `--id` with
    `--parent`, or `--path`.

  The names can change while building. From bash, the table comes from a file
  path or stdin; agents often try a path first.
- **`render init nu` prints the module.** The README's setup has Nushell save
  it at each start, as zoxide's setup does, to a directory where
  `use render *` finds it, so the module always matches the program. Nothing
  edits the user's config for them.

  **Changed on 2026-12-18:** `render init nu` now prints the module wrapped in
  a script that loads it (`module render { … }` and `use render *`). The setup
  saves it from `config.nu` to Nushell's autoload folder,
  `$nu.data-dir/vendor/autoload`, which interactive Nushell sources after
  `config.nu`, as Starship's setup does. Saving from `env.nu` failed where
  `config.nu` puts `render` on `PATH`. Autoload sources the file, so wrapping
  the module keeps its helpers private instead of defining them globally.

  **Changed again on 2026-12-18:** `render init nu` prints the plain module
  again. The setup saves it to `scripts/render/mod.nu` in Nushell's config
  folder, which is on `$NU_LIB_DIRS` by default, and writes an autoload file
  that runs `use render *`. Interactive Nushell still loads it at start, and
  your own modules and scripts can `use render *` as well, even when run with
  `nu script.nu`, which doesn't autoload. Nushell resolves `use` when it
  parses a file, so a missing module is an error then, instead of `render`
  running the program with tables drawn as text. Using a Home Assistant repo's
  scripts showed the need.

### 5. The terminal

`render` checks its output, not its input, as the vision says: unlike the
prototype, which also required stdin to be a terminal, it draws with data
piped in. It draws only when stdout is a terminal that's known to show
images: `TERM_PROGRAM` is `iTerm.app` or `vscode`, or `TERM` is
`xterm-kitty`. It sends a PNG drawn at 2x, as the prototype did, for sharp
text on Retina screens, using the kitty protocol with replies turned off, and
never queries the terminal.

Anywhere else, including captured output and other terminals, it prints a
hint to use `--out` or `--explain` to stderr and exits with 1. `--out` prints
one summary line, and `--explain` prints the plan; neither writes escape
codes.

### 6. Installing v0.1

v0.1 isn't published. It installs from this repo: v0.1 adds a package to this
repo's flake, built with `buildRustPackage`, for
`nix profile install github:maxburs/render-press`, and
`cargo install --path .` works from a checkout in the dev shell. Then
`render init nu` sets up Nushell, as above.

### 7. Pipelines

On every push and pull request, on macOS and Linux, CI runs in the Nix dev
shell, so it uses the same Rust and Nushell as local work: formatting, lints,
and the Rust and Nushell tests. The release pipeline comes with
[publishing](#publishing-after-v01).

### 8. Tests

Tests call each module's public functions, or run the program:

- **Column choice:** plan snapshots (with insta), approved by hand, which
  cover type detection too:
  - line charts: the prototype's seven fixture cases;
  - timelines: intervals from `ci-runs.json`, and state changes from the
    Home Assistant history;
  - flame charts: a new synthetic fixture, one pipeline run with stages, jobs
    and tasks, where two jobs run in parallel and their tasks overlap.
- **Drawing:** SVG snapshots for a few plans, and a check that every line,
  bar or span the plan keeps appears in the SVG, which catches charts that
  come out empty.
- **Captured output:** the prototype's agent-path cases, run with output
  captured. Any escape byte, wrong exit code or wrong summary line fails.
- **The terminal:** the image format chosen for each environment, with fake
  environments.
- **Nushell:** a script checks `--explain`, `let`, `$chart | save c.png`
  (which must write a PNG), `render show`, and a user's closure hook still
  running. The prompt cases use the prototype's REPL driver, moved to
  `tools/`.
- **Speed:** line charts at 355, 1,464 and 100,000 rows (`daily-users.csv`,
  `fremont-bridge.csv` and generated CI runs, as the prototype measured), and
  each timeline and flame chart fixture. Aim for about 0.1 s from Enter to
  picture for typical tables, against the prototype's 0.5 s, and under 1 s for
  100,000 rows.
- **How it looks:** the screenshot tools in iTerm2 and VS Code, before each
  chart kind is called done.

## Scope

In v0.1, in this order:

1. **`linechart`,** with the
   [line chart rules](../2026-12-13-render-architecture/README.md#render-linechart)
   from the earlier RFC, plus the prototype's additions.
2. **`timeline`,** with the
   [timeline rules](../2026-12-13-render-architecture/README.md#render-timeline):
   lanes of intervals, or of state changes such as Home Assistant history.
3. **`flamechart`,** with the
   [flame chart rules](../2026-12-13-render-architecture/README.md#render-flamechart):
   one run's nested steps over time, with parallel jobs kept apart.

Each is done when its fixtures pass and it looks right in iTerm2 and VS Code.
That's MVP1 from the [vision](../../vision.md), plus flame charts. Across all
three:

- **Inputs:** Nushell tables and dataframes, and CSV or JSON (an array of
  records, or JSON Lines) from a file or stdin. Type detection is on by
  default; `--no-detect-types` turns it off.
- **Options:** each chart's role flags (see [Commands](#4-commands)),
  `--explain`, `--out` (`.png`, `.svg` or `.md`, which writes the Markdown
  and a PNG beside it), and `--theme`.
- **Nushell:** chart values, `render show`, `save chart.png` and
  `save chart.svg`.
- **Output:** inline in iTerm2, VS Code and kitty; dark inline, light when
  saved.
- **Platforms:** macOS. CI runs the tests on Linux too.

Not in v0.1: publishing to registries (next), icicles and flame graphs that
total time across runs, ASCII, HTML, live updates, terminal queries and
background detection, sixel, Windows, and downsampling, unless 100,000 rows
misses its target.

## Publishing, after v0.1

The plan for the release after v0.1, from the
[research](../../research/2026-12-13-building-and-publishing/README.md#publishing).
The package is render-press everywhere, and installs the `render` command.

| Where | How |
|---|---|
| GitHub Releases | `dist`'s release workflow, on a version tag: programs for macOS (arm64 and Intel) and Linux (x64 and arm64), with checksums and a shell installer |
| Homebrew | A tap, `brew install maxburs/tap/render-press`, with the formula pushed by `dist` |
| npm | `dist`'s npm package, which downloads the program when installed |
| crates.io | `cargo install render-press`. The first publish is by hand, then from CI. |
| Nix | The flake from v0.1; nixpkgs later |

- **The `render` name:** a tap formula that installs `render` must declare
  that it conflicts with Homebrew core's `render`, which Homebrew calls a last
  resort. If that matters, add a second command name such as `r-press`; no
  crate or Homebrew formula uses it.
- **Homebrew core** can come once the repo qualifies (30 days old and, for a
  self-submission, 225 stars), and nixpkgs after that.
- **The release pipeline:** on `v*` tags, `dist`'s generated workflow builds
  the programs, creates the GitHub release, updates the tap and publishes to
  npm; a separate job publishes the crate. CI adds `dist plan` to catch
  release configuration errors. Versions are bumped by hand; release-plz can
  automate that if releases get frequent.
- **Secrets:** a token that can push to the tap repo, and an npm token unless
  `dist`'s npm package works with trusted publishing, which is unverified.
  crates.io uses trusted publishing after the first manual publish.

## Effect on later goals

- **Icicles and flame graphs:** `plan` totals each path's time across runs;
  `draw` reuses the flame chart's bars.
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
| TypeScript and Vega-Lite in Node | The best charts for the least drawing code, at 0.21 s; timelines and flame charts are Vega-Lite bars with a start and an end; native to npm; the spec carries over to HTML | Needs Node; no crates.io; a single file is 100 MB or more; resvg's native module under Homebrew is unverified |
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
- **plotters hasn't drawn a timeline or flame chart for us.** The bakeoff
  tried it only on a line chart. Its flame graph came from inferno, which
  totals stacks rather than drawing one run over time. Both charts are bars
  and text, which plotters draws, so try a timeline early.
- **Measuring text:** plotters needs a font to size labels, even for SVG, and
  flame-chart labels must fit their spans. Confirm in the first build step
  that it can use the embedded font (through its `ab_glyph` feature) and that
  resvg draws the same one.
- **Chart values:** the prototype proved them with a record holding the plan
  and the Vega-Lite spec, drawn by Nushell itself. Confirm that
  `$chart | save c.png` works with the program behind them, and that the
  program run from the display hook sees the terminal as its stdout. If
  Nushell captures it instead, the module asks for the image's escape codes
  and prints them itself.
- **VS Code shows nothing with images off,** its default. The README explains
  the setting to turn on; detecting it would need a terminal query, which
  waits for a later version.
- **Name clashes:** the `render` program clashes with Render.com's CLI, and
  the module with `fdncred/nu_plugin_render`, if both are installed.

## On acceptance

- Rename this repo to `maxburs/render-press`, the project's name. The name is
  free on crates.io, npm and Homebrew.
- Mark the earlier RFC superseded by this one.
- AGENTS.md: Rust for the program, Nushell for the module and repo scripts,
  and `src/` and `render/` in the table of where things go.
- Vision: flame charts join MVP1; bash examples no longer need Nushell; and
  the note on the command name follows [Commands](#4-commands), with no
  `render-press` command.
- Ideas: plotters as the renderer; flame charts and a standalone program
  move to MVP1; packages install `render`, not `render-press`.
- README: status and plan.
