# render-press

A command like Kusto's `render`, for Nushell and bash: pipe a table into
`render linechart` and see a real chart, drawn as an image, inline in the
terminal. It picks the columns to plot by itself; options only refine its
choices.

**Status:** v0.1 is being built, as decided in
[RFC: render-press v0.1](docs/rfc/2026-12-13-first-release/README.md): a Rust
program that draws line charts, timelines and flame charts with plotters. All
three work from Nushell and bash, and since
[RFC: local time zones](docs/rfc/2026-12-18-local-time-zones/README.md)
they show times in the local time zone, and since
[RFC: asking the terminal for its colors](docs/rfc/2026-12-19-terminal-queries/README.md)
inline charts take the terminal's own colors and say when VS Code's images
are off; next is using them daily. Before that,
[research](docs/research/2026-12-13-charts-in-nushell/README.md) and a one-day
[prototype](docs/research/2026-12-13-linechart-prototype/README.md) showed that
charts can be drawn inline in iTerm2 and VS Code. What it should look like is
in the [vision](docs/vision.md).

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
render timeline ci-runs.json
render flamechart run-steps.json
```

In other terminals, or when its stdout isn't a terminal, `render` says why it
didn't draw on stderr and exits with 1. Use `--out` to write a `.png`, a `.svg`,
or a `.md` that links to a `.png` written beside it, or use `--explain`.

When `render` leaves data out of a chart, such as rows with no start time, or
finds data that doesn't add up, such as loops in parent ids or a few words like
`unavailable` keeping numbers as text, it warns on stderr and under the chart,
so saved images keep the warning. `--verbose` also lists the columns it
ignored.

## Plan

1. Agree on the [vision](docs/vision.md) and seed the [ideas](docs/ideas.md).
2. Collect a few real, anonymized tables as fixtures: Home Assistant
   history, pipeline runs, user metrics. Done: [tests/fixtures/](tests/fixtures/).
3. **Prototype `render linechart` end to end in about a day:** inline, `--out`,
   and `nu-render` (now `render`) from bash. Stop early if it grows. Done:
   [findings](docs/research/2026-12-13-linechart-prototype/README.md).
4. Try the prototype at the prompt and from an agent. Add the development aids
   it shows we need, and revise the vision or prototype again. Done.
5. Research wilder ideas the prototype points to, such as Bevy, each with a
   time limit. Later.
6. Revise the architecture RFC, and decide. Done:
   [RFC: render-press v0.1](docs/rfc/2026-12-13-first-release/README.md).
7. Build v0.1, MVP1 plus flame charts, with CI and tests, and use it daily.
   ← now; the three charts are done, and next is using them daily.
8. Use v0.1 to find the development aids still missing. The first, an
   [agent skill](skills/render-press/SKILL.md), is done.
9. Choose what's next from the [ideas](docs/ideas.md), such as publishing.

## Where to look

- [docs/](docs/README.md): proposals and decisions (RFCs), and research, newest
  first.
- [tools/](tools/README.md): tools for checking how output renders in VS Code
  and iTerm2.

## Development

You need Nix with flakes enabled. The dev shell provides Nushell, Node, pnpm
and Rust at pinned versions, and vl-convert on Apple Silicon Macs:

```sh
nix develop -c nu
```

`nix build` builds `render` into `./result/bin/render`. The flake supports
macOS on Apple Silicon and Linux on x86-64 and ARM.

`nix develop -c nu tools/check.nu` runs the checks: `cargo fmt --check`,
`cargo clippy --all-targets -- -D warnings`, `cargo test`, the Nushell tests in
[tests/nushell.nu](tests/nushell.nu) and the TypeScript check of the terminal
harness. [CI](.github/workflows/ci.yml) runs it and `nix build` on macOS and
Linux for every push and pull request that changes files outside `docs/`.

Conventions, for people and coding agents, are in [AGENTS.md](AGENTS.md).

## License

MIT, except the Seattle open data in
[tests/fixtures/seattle/](tests/fixtures/seattle/README.md), which is public
domain from the City of Seattle.
