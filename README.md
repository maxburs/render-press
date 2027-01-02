# render-press

A command like Kusto's `render`, for Nushell, bash and zsh: pipe a table into
`render linechart` and see a real chart, drawn as an image, inline in the
terminal. It picks the columns to plot by itself; options only refine its
choices.

<!-- example: terminal -->
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/pictures/terminal-dark.png">
  <img src="docs/pictures/terminal-light.png" alt="A terminal window. Under the command `http get https://api.npmjs.org/downloads/range/2026-10-01:2026-12-15/esbuild,vite,webpack | values | flatten | flatten | render linechart` is a line chart of daily npm downloads of esbuild, vite and webpack, from October to mid-December 2026. Each line dips every weekend. On weekdays, esbuild rises from about 60 to 80 million, vite from 40 to 54 million, and webpack from 12 to 14 million.">
</picture>
<!-- /example -->

- **Charts in the terminal:** real images, drawn inline in iTerm2, kitty and
  VS Code's terminal.
- **Your terminal's colors:** text, grid, lines and states follow its theme.
- **Columns picked for you:** `--explain` says why, and flags such as `--x` and
  `--by` override it.
- **Units read from values,** such as `1.5s`, `12 MB` and `45%`, and from column
  names, such as `took_ms`.
- **Warnings under the chart** when data is left out or could mislead.
- **Line, bar and column charts, timelines and flame charts,** inline or saved
  as PNG, SVG or Markdown.

**Status:** v0.1 works, but isn't published yet. What's next is in the
[backlog](docs/backlog.md), what else might be built is in the
[ideas](docs/ideas.md), and what we know is broken is in the
[bugs](docs/bugs.md). The decisions and the research behind them are in
[docs/](docs/README.md).

## Examples

Once `render` is [set up](#install), paste this into Nushell. Durations in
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

In bash or zsh, `render` reads CSV or JSON. A flame chart shows where the time
went in nested steps, such as a release's:

<!-- example: flamechart -->
```bash
render flamechart <<END
path,start,end,result
release,0s,56s,failed
release/build,0s,21s,ok
release/test,21s,44s,ok
release/test/browser,30s,43s,ok
release/deploy,44s,56s,failed
END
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

Or, from a checkout, `nix develop -c cargo install --path .`. In bash and zsh,
that's all.

Nushell also needs the `render` module, tested with Nushell 0.117. Add this to
`config.nu` (open it with `config nu`), after anything that puts `render` on
`PATH`, then start a new Nushell:

```nu
mkdir ($nu.default-config-dir | path join scripts render)
render init nu | save -f ($nu.default-config-dir | path join scripts render mod.nu)
mkdir ($nu.data-dir | path join vendor autoload)
'use render *' | save -f ($nu.data-dir | path join vendor autoload render.nu)
```

It saves the module each time Nushell starts, so the module always matches the
program. Your own modules, and scripts run with `nu script.nu`, need
`use render *` at the top. Without the module, Nushell pipes tables to `render`
drawn as text, which it can't read.

For coding agents, the [render-press skill](skills/render-press/SKILL.md) says
when to draw a chart and how; `render <chart> --help` has the details. Install
it with the [skills](https://skills.sh) CLI, or with `gh skill install`:

```sh
npx skills add maxburs/render-press -g
```

## Use

`render` draws inline in iTerm2, kitty and VS Code's terminal. VS Code needs its
`terminal.integrated.enableImages` setting on. In other terminals, add
`--out chart.png` to save the chart instead.

In Nushell, a chart is a value: it's drawn when it reaches the prompt, and it
can be kept and saved.

```nushell
let data = 'https://raw.githubusercontent.com/maxburs/render-press/main/tests/fixtures/synthetic'
let users = http get $'($data)/daily-users.csv'
$users | render linechart
$users | render linechart --explain          # the columns it picked, and why
let chart = $users | render linechart --y active_users --title 'Daily users'
$chart | save users.png                      # or users.svg
$chart | render show                         # draw it from a script
http get $'($data)/ci-runs.json' | render timeline
```

In bash and zsh, or from a coding agent, `render` reads CSV, JSON or JSON Lines
from a file or stdin:

```bash
data=https://raw.githubusercontent.com/maxburs/render-press/main/tests/fixtures/synthetic
curl -sO $data/daily-users.csv
render linechart daily-users.csv
render linechart --y active_users --out users.png daily-users.csv
curl -s $data/ci-runs.json | render timeline
```

To give a flag several columns, write `--y [p50 p99]` in Nushell, or
`--y p50,p99` in bash and zsh.

`render --help` says how `render` reads tables, including units, dates and time
zones. `render <chart> --help` says how that chart picks its columns, and what
each flag does. In Nushell, start that one with `^`, as in
`^render linechart --help`.

## Development

You need Nix with flakes enabled. The dev shell provides Nushell, Node, pnpm,
Rust and typos at pinned versions:

```sh
nix develop -c nu
```

`nix build` builds `render` into `./result/bin/render`. The flake supports
macOS on Apple Silicon and Linux on x86-64 and ARM.

`nix develop -c nu tools/check.nu` runs the checks: formatting, spelling, lints,
types and tests. [CI](.github/workflows/ci.yml) runs it and `nix build` on macOS
and Linux for every push and pull request that changes files outside `docs/`.

[docs/architecture.md](docs/architecture.md) is a diagram of how a table becomes
a chart, and [tools/](tools/README.md) has tools for checking how charts look in
VS Code and iTerm2.

Conventions, for people and coding agents, are in [AGENTS.md](AGENTS.md).

## License

MIT, except the Seattle open data in
[tests/fixtures/seattle/](tests/fixtures/seattle/README.md), which is public
domain from the City of Seattle.
