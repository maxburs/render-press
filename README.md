# nu-render

A Nushell command like Kusto's `render`: pipe a table into `render linechart`
and see a real chart, drawn as an image, inline in the terminal. It picks the
columns to plot by itself; options only refine its choices.

**Status:** [research](docs/research/2026-12-13-charts-in-nushell/README.md) is
done, and the architecture is proposed in
[RFC: render architecture](docs/rfc/2026-12-13-render-architecture/README.md).
There's no code for `render` yet.

## Where to look

- [docs/](docs/README.md): proposals and decisions (RFCs), and research, newest
  first.
- [tools/](tools/README.md): tools for checking how output renders in VS Code
  and iTerm2.

## Development

You need Nix with flakes enabled. The dev shell provides Nushell, Node, pnpm,
Rust and vl-convert at pinned versions:

```sh
nix develop -c nu
```

Conventions, for people and coding agents, are in [AGENTS.md](AGENTS.md).
