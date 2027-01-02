# render-press

A command like Kusto's `render`, for Nushell and bash: pipe a table into
`render linechart` and see a real chart, drawn as an image, inline in the
terminal. It picks the columns to plot by itself; options only refine its
choices.

<!-- example: terminal -->
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/pictures/terminal-dark.png">
  <img src="docs/pictures/terminal-light.png" alt="A terminal window. Under the command `http get https://api.npmjs.org/downloads/range/2026-10-01:2026-12-15/esbuild,vite,webpack | values | flatten | flatten | render linechart` is a line chart of daily npm downloads of esbuild, vite and webpack, from October to mid-December 2026. Each line dips every weekend. On weekdays, esbuild rises from about 60 to 80 million, vite from 40 to 54 million, and webpack from 12 to 14 million.">
</picture>

<details>
<summary>The Nushell command, to copy</summary>

```nushell
http get https://api.npmjs.org/downloads/range/2026-10-01:2026-12-15/esbuild,vite,webpack
| values | flatten | flatten
| render linechart
```

</details>
<!-- /example -->

- **Charts in the terminal:** real images, drawn inline in iTerm2, kitty and
  VS Code's terminal.
- **Your terminal's colors:** text, grid, lines and states follow its theme.
- **Columns picked for you:** `--explain` says why, and flags such as `--x` and
  `--by` override it.
- **Units read from values,** such as `1.5s`, `12 MB` and `45%`, and from column
  names, such as `took_ms`.
- **Warnings under the chart** when data is left out or could mislead.
- **Line, bar and column charts, timelines and flame charts,** from Nushell or
  bash, inline or saved as PNG, SVG or Markdown.

**Status:** v0.1 works, but isn't published yet. What's next is in the
[backlog](docs/backlog.md), what else might be built is in the
[ideas](docs/ideas.md), and what we know is broken is in the
[bugs](docs/bugs.md). The decisions and the research behind them are in
[docs/](docs/README.md).

## Examples

Paste these into Nushell, once `render` is [set up](#install). Durations in
different units share one axis:

<!-- example: barchart -->
```nushell
[[endpoint p50 p99];
  [/login 120ms 480ms]
  [/search 310ms 1.9sec]
  [/export 650ms 4.2sec]
] | render barchart
```

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/pictures/barchart-dark.png">
  <img src="docs/pictures/barchart-light.png" alt="A bar chart with two bars for each endpoint, p50 and p99, on an axis in seconds: 0.12 and 0.48 for /login, 0.31 and 1.9 for /search, and 0.65 and 4.2 for /export.">
</picture>
<!-- /example -->

A flame chart shows where the time went in nested steps, such as a release's:

<!-- example: flamechart -->
```nushell
[[path start end result];
  [release 0sec 56sec failed]
  [release/build 0sec 21sec ok]
  [release/test 21sec 44sec ok]
  [release/test/browser 30sec 43sec ok]
  [release/deploy 44sec 56sec failed]
] | render flamechart
```

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/pictures/flamechart-dark.png">
  <img src="docs/pictures/flamechart-light.png" alt="A flame chart of a 56-second release. Under the release's bar are build, test and deploy, one after another, and under test is browser. Release and deploy are red, for failed, and the rest are green, for ok.">
</picture>
<!-- /example -->

## Install

v0.1 isn't published yet. Install it from this repo with Nix 2.30 or later:

```sh
nix profile add github:maxburs/render-press
```

Or, from a checkout, `nix develop -c cargo install --path .`.

For Nushell, save the `render` module each time Nushell starts, so it always
matches the program, and load it from Nushell's autoload folder. The module is
tested with Nushell 0.117. Add this to `config.nu` (open it with `config nu`),
after anything that puts `render` on `PATH`, then start a new Nushell:

```nu
mkdir ($nu.default-config-dir | path join scripts render)
render init nu | save -f ($nu.default-config-dir | path join scripts render mod.nu)
mkdir ($nu.data-dir | path join vendor autoload)
'use render *' | save -f ($nu.data-dir | path join vendor autoload render.nu)
```

Nushell loads the autoload folder after `config.nu`, so the module works from
the first start. The `scripts` folder is where `use` looks by default, so your
own modules and scripts can `use render *` too, even when run with
`nu script.nu`, which doesn't autoload. Without the module, `render` in Nushell
runs the program, and Nushell pipes tables to it drawn as text, which it can't
read.

For coding agents, the [render-press skill](skills/render-press/SKILL.md) says
when to draw a chart and how; `render <chart> --help` has the details. Install
it with the [skills](https://skills.sh) CLI, or with `gh skill install`:

```sh
npx skills add maxburs/render-press -g
```

## Use

`render` draws inline in iTerm2, kitty and VS Code's terminal. VS Code needs its
`terminal.integrated.enableImages` setting on. The examples below use fixtures
from this repo: `daily-users.csv`, `ci-runs.json` and `run-steps.json`
from [tests/fixtures/synthetic/](tests/fixtures/synthetic/README.md), and
`history.json` from [tests/fixtures/home-assistant/](tests/fixtures/home-assistant/README.md).

In Nushell, a chart is a value: it's drawn when it reaches the prompt, and it
can be kept and saved.

```nu
open daily-users.csv | render linechart
open daily-users.csv | render linechart --y [active_users] --by [platform]
open daily-users.csv | render linechart --explain  # the columns it picked, and why
open daily-users.csv | render linechart --title 'Daily users' --legend none
open ci-runs.json | select pipeline result | uniq --count | flatten | render barchart
open history.json | flatten | where entity_id =~ '^switch' | render timeline
open run-steps.json | render flamechart            # one run's stages, jobs and tasks
let chart = open daily-users.csv | render linechart
$chart | save users.png                            # or users.svg
$chart | render show                               # draw it from a script
```

From bash, or a coding agent, it reads CSV, JSON or JSON lines from a file or
stdin. Flags take a comma-separated list, such as `--y a,b`:

```sh
render linechart daily-users.csv
render linechart --y active_users --out users.png < daily-users.csv
# wrote users.png (linechart: x=date, y=active_users, by=platform, 355 rows)
render columnchart daily-counts.csv
render timeline ci-runs.json
render flamechart run-steps.json
```

`--out` writes a `.png`, a `.svg`, or a `.md` with a `.png` beside it.
Every chart takes `--title`, `--x-title` to rename the x axis, and
`--legend none` to leave the legend out. Line, bar and column charts take `--y-title`, and
`--y-min` and `--y-max` for the y axis's range. These take one value each, not
a list, and are repeated for each kind of measure, such as
`--y-max 100 --y-max 50% --y-max 2sec`; in Nushell, they take a list.
`--y-log` and `--x-log` draw an axis on a log scale; only line charts take
`--x-log`.
In a bar or column chart, `--x` always names the categories, even when
they run down the left. Summarize raw events first: use one row per category,
or per category and series when you have series. If the table isn't
summarized, the error shows how to fix it in Nushell or jq.
If no date, text, bool or ID column can be the category, a column such as
`10ms`, `100ms`, `+Inf` is read as text, with a warning about values that
don't fit. Plain numbers need `--x`.

Numbers in columns named like `took_ms` or `size_mb` are durations or file
sizes. Numbers in columns named like `ts_ms` or `start_ms` are Unix times if most
are large enough for dates after 2001, and durations if not. `--type` says what a
column holds when its name doesn't, as in `--type took=ms`, or when its name
misleads.

Timelines and flame charts draw spans from datetimes, or from durations since a
run began, such as `start_ms` and `end_ms`.

`render --help` and `render <chart> --help` say how it reads tables and picks
columns, what each flag does, what it does when it can't draw inline, and when
it warns.

## Where to look

- [docs/](docs/README.md): proposals and decisions (RFCs), and research, newest
  first.
- [docs/architecture.md](docs/architecture.md): a diagram of how a table
  becomes a chart.
- [tools/](tools/README.md): tools for checking how output renders in VS Code
  and iTerm2.

## Development

You need Nix with flakes enabled. The dev shell provides Nushell, Node, pnpm,
Rust and typos at pinned versions:

```sh
nix develop -c nu
```

`nix build` builds `render` into `./result/bin/render`. The flake supports
macOS on Apple Silicon and Linux on x86-64 and ARM.

`nix develop -c nu tools/check.nu` runs the checks: `cargo fmt --check`,
`typos` for spelling, `cargo clippy --all-targets -- -D warnings`,
`cargo test`, the Nushell tests in [tests/nushell.nu](tests/nushell.nu) and
`pnpm check`, which type-checks the TypeScript with the root `tsconfig.json`.
[CI](.github/workflows/ci.yml) runs it and `nix build` on macOS and Linux for
every push and pull request that changes files outside `docs/`.

Conventions, for people and coding agents, are in [AGENTS.md](AGENTS.md).

## License

MIT, except the Seattle open data in
[tests/fixtures/seattle/](tests/fixtures/seattle/README.md), which is public
domain from the City of Seattle.
