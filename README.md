# render-press

A command like Kusto's `render`, for Nushell and bash: pipe a table into
`render linechart` and see a real chart, drawn as an image, inline in the
terminal. It picks the columns to plot by itself; options only refine its
choices.

**Status:** v0.1 works. It's a Rust program that draws line charts, bar and
column charts, timelines and flame charts from Nushell and bash, inline or to
a file. Bar and column charts draw one bar per measure in each row of a
summarized table, with series side by side. Its
source is organized so each chart has a folder of its own, as an
[RFC](docs/rfc/2026-12-19-source-layout/README.md) decided. Charts are laid
out, then drawn as a scene of shapes that our own code writes as SVG, as
another [RFC](docs/rfc/2026-12-20-scene/README.md) decided, as the base for
the next charts and chart options. Every chart takes a title, an x axis title
and a choice of legend, and line charts a y axis title, a range and log
scales, as an [RFC](docs/rfc/2026-12-20-chart-options/README.md) decided.
It reads units from column names and text such as `1.5s`, `12 MB`, `45%` and
`1,234`. It warns when a drawn column's reading is ambiguous or when values
don't fit. Use `--type` to say how to read a column. This is the third of five
steps in the
[data types RFC](docs/rfc/2026-12-21-data-types/README.md).
What's next is in the [backlog](docs/backlog.md), in order. What else might be
built is in the [ideas](docs/ideas.md), and what we know is broken is in the
[bugs](docs/bugs.md). The decisions and the research behind them are in
[docs/](docs/README.md).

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

`render` draws inline in iTerm2, kitty and VS Code's terminal. The examples use
fixtures from this repo: `daily-users.csv`, `ci-runs.json` and `run-steps.json`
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
If the chart doesn't select a binned date, text or bool category, or a text ID,
a column with values that don't fit their inferred type, or durations, sizes,
percents or comma-grouped numbers parsed from text, can be read as a category
when a measure remains. Labels stay as written; bad values come with a
warning and a `--x` plus `--type` fix. Plain numbers still need `--x`. Repeated
durations, sizes and percents parsed from text can split rows that share a
category when they distinguish those rows and another measure remains.

Numbers in columns named like `took_ms` or `size_mb` are durations or file
sizes, and those named like `ts_ms` are Unix times. `--type` says what a column
holds when its name doesn't, as in `--type took=ms`, or when its name misleads.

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
