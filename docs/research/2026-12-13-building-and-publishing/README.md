# Research: building and publishing v0.1

What a first published version of render-press needs: a language and
renderer, registries, a way to ship the Nushell side, and release pipelines.
Done on 2026-12-13, with sources checked that day. The decision is proposed in
[RFC: render-press v0.1](../../rfc/2026-12-13-first-release/README.md).

The evidence:

- [reports/publishing.md](./reports/publishing.md): a research agent's survey
  of release tooling for Rust and Node, npm, Homebrew, Nix, Nushell's options,
  and vl-convert's Rust crate.
- [reports/node-vega-timing.md](./reports/node-vega-timing.md): Vega-Lite run
  in Node, timed against vl-convert. The code is in
  [spikes/node-vega/](./spikes/node-vega/README.md).
- [reports/reviews.md](./reports/reviews.md): GPT 6.2 Astra and Gemini 4
  Carbon on what to decide first, the language, and the module layout.
- plotters' release history, checked on crates.io and GitHub (below).

## Questions

1. Can Vega-Lite run in Node fast enough to replace vl-convert?
2. What does each language need to publish to crates.io, npm, Homebrew and
   Nix?
3. How do other tools ship their Nushell setup?
4. Are vl-convert's Rust crate and plotters still moving?
5. Which modules should v0.1 have?

## Summary

- **Vega-Lite in Node takes 0.21 s per chart, against vl-convert's 0.40 s,**
  but only when it loads one font. Scanning the system's fonts costs 0.8 s.
- **Rust is easier to publish everywhere.** `dist` generates a release
  workflow, a Homebrew tap formula, and shell and npm installers. A Node
  program needs Node installed, and as a single file it would be 100 MB or
  more.
- **Homebrew core is out for now.** It requires a repo 30 days old and 75
  stars (225 for a self-submission), and its `render` formula is Render.com's
  CLI. A tap works today.
- **Vega-Lite in Rust is heavy:** vl-convert's crate makes a 73 MB program
  (113 MB for 2.0, which is still a release candidate), and its V8 engine is
  fragile to build with Nix.
- **plotters is quiet:** no release since 0.3.7 in September 2024, and nothing
  merged since March 2026.
- **The Nushell side should be a module that calls the program,** installed
  by a command like `starship init nu`. Plugins must be rebuilt for every
  Nushell release, and nupm is still experimental.
- **Module layout:** fold type detection into column choice, and separate
  drawing a chart from showing it. Add modules for reading input and for the
  terminal.

## Vega-Lite in Node

A Node script ran vega and vega-lite to draw an SVG, then @resvg/resvg-js to
make the PNG ([report](./reports/node-vega-timing.md)). On daily-users.csv,
355 rows, unless noted:

| Command | Median | Peak memory |
|---|---|---|
| Node, all system fonts | 1.024 s | 282 MiB |
| Node, Arial only | 0.213 s | 95 MiB |
| vl-convert 1.9.0, PNG at 2x | 0.400 s | 80 MiB |
| Node, Arial only, 100k rows | 0.607 s | 323 MiB |
| vl-convert, 100k rows | 0.971 s | 312 MiB |

- **resvg's font scan is the cost,** about 820 ms of the 1 s. This applies
  to resvg from Rust too: a program should load its own font, not the
  system's.
- **The chart matched vl-convert's,** with the same ticks, thousands
  separators, date labels and legend.
- **The install is 27 MB** of packages, against vl-convert's 70 MB program.

## Publishing

From [reports/publishing.md](./reports/publishing.md):

- **Rust:** `dist` 0.34.0 (November 2026) builds release archives on GitHub
  Actions, and publishes a Homebrew formula to a tap and an npm package that
  downloads the program at install time. crates.io takes the crate itself;
  release-plz can publish to it from CI after a manual first release. Nix
  builds it with `buildRustPackage`.
- **Node:** npm takes it directly, and publishes from GitHub Actions without a
  stored token. Homebrew wraps it with `depends_on "node"`, but builds native
  modules from source, and resvg's is Rust; whether that works is unverified.
  Nix has `buildNpmPackage` and pnpm support. A single-file Node or Bun
  program is about 100–160 MB, and loading resvg's native module from one
  needs a workaround.
- **Homebrew core** needs at least 75 stars (225 for a self-submission) and a
  repo at least 30 days old, and builds from source. A tap,
  `brew install maxburs/tap/render-press`, works now.
- **The `render` name:** Homebrew core's `render` formula and nixpkgs'
  `render-cli` both install a `render` command for Render.com. A tap that also
  installs `render` must declare the conflict, which Homebrew calls a last
  resort.

## Nushell

- **Plugins** must use the same plugin protocol version as Nushell, which
  releases about every 4–6 weeks.
- **nupm**, Nushell's package manager, says it's experimental and has no
  releases.
- **Generated setup is the common pattern:** starship, zoxide, carapace and
  atuin each print their Nushell code from a subcommand, which the user saves
  into an autoload directory or sources from their config. `nu -c` skips
  autoload directories.

## vl-convert and plotters

- **vl-convert-rs:** 1.9.0 is the latest stable release. 2.0.0-rc7 came out in
  September 2026, with no code committed since, and pulls in Deno's runtime.
  nixpkgs builds V8 from source with patches, or downloads a prebuilt library;
  an open issue tracks build failures on most platforms.
- **plotters** (checked on crates.io and GitHub): 0.3.7, released 2024-09-08,
  is still the latest. The last merged change was on 2026-03-17, and the repo
  has 191 open issues and pull requests, some filed this month. It's widely
  used, with about 78 million recent downloads on crates.io. In the
  [earlier bakeoff](../2026-12-13-charts-in-nushell/spikes/bakeoff/RESULTS.md)
  it drew a line chart in 31 ms and 50,000 points in 127 ms, from start to
  PNG through its bitmap backend, as a 1.1 MB program, but needed about 45
  lines of styling, and its default grid was busy.

## Module layout

Both reviewers ([report](./reports/reviews.md)) recommended one program that
owns column choice, with Nushell as a thin adapter that sends JSON plus each
column's type, since plain JSON loses durations and file sizes. Carbon's
critique of the starting list:

- **Type detection belongs with column choice:** `--explain` reports both, and
  splitting them passes half-planned columns between modules.
- **Separate drawing from delivery:** a PNG renderer and an ASCII renderer mix
  making the chart with showing it inline or writing a file.
- **Missing:** reading input into one table, and the terminal: never writing
  escape codes when output is captured, and choosing the image format.

Astra recommended TypeScript with Vega-Lite as the least rendering work, and
called Rust with plotters "the wrong trade for an easy renderer", since we'd
lay out charts ourselves.
