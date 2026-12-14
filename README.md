# render-press

A command like Kusto's `render`, for Nushell and bash: pipe a table into
`render linechart` and see a real chart, drawn as an image, inline in the
terminal. It picks the columns to plot by itself; options only refine its
choices.

**Status:** [research](docs/research/2026-12-13-charts-in-nushell/README.md) is
done, and a one-day
[prototype](docs/research/2026-12-13-linechart-prototype/README.md) of
`render linechart` drew inline in iTerm2 and VS Code. v0.1, a Rust program
drawing line charts, timelines and flame charts with plotters, is being built,
as decided in
[RFC: render-press v0.1](docs/rfc/2026-12-13-first-release/README.md). What it
should look like is in the [vision](docs/vision.md).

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
   ← next
8. Use v0.1 to find the development aids still missing, such as agent skills.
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

`nix build` builds `render` into `./result/bin/render`, and
`nix profile install github:maxburs/render-press` installs it. The flake
supports macOS on Apple Silicon and Linux on x86-64 and ARM.

[CI](.github/workflows/ci.yml) runs `cargo fmt --check`,
`cargo clippy --all-targets -- -D warnings`, `cargo test` and `nix build` on
macOS and Linux for every push and pull request.

Conventions, for people and coding agents, are in [AGENTS.md](AGENTS.md).

## License

MIT, except the Seattle open data in
[tests/fixtures/seattle/](tests/fixtures/seattle/README.md), which is public
domain from the City of Seattle.
