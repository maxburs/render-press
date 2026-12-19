# Working in this repo

render-press is a `render` command for Nushell and bash that draws charts
inline in the terminal and picks columns by itself, like Kusto's `render`. Read
[README.md](README.md) for the current status, then [docs/](docs/README.md) for
the RFCs (the plan and the decisions made) and the research behind them. The
newest accepted RFC is the current plan; don't build from a proposed RFC unless
Max asks you to.

## Where things go

| Path | Contents |
|---|---|
| `docs/vision.md` | Example commands for MVP1. Living: update it as we learn. |
| `docs/ideas.md` | Every feature we might build, one line each, tagged MVP1 or later. Living. |
| `docs/research/YYYY-MM-DD-slug/` | One investigation: `README.md` with the findings, and optionally `prompt.md` (the questions asked), `reports/` (detailed sources) and `spikes/` (prototypes and experiments). |
| `docs/rfc/YYYY-MM-DD-slug/` | One proposal: `README.md` beginning with a `**Status:**` line. |
| `tools/` | Development tools that are kept working, such as the rendering checks. |
| `Cargo.toml`, `src/` | The `render` program, in Rust. |
| `render/` | The Nushell module, embedded in the program. |
| `skills/render-press/` | The agent skill that tells coding agents when to use `render`. Details belong in `render --help`; keep the skill matching it. |
| `tests/` | Tests of the program and the module, and their fixtures. |

- **Name folders** with the date they were created and a kebab-case slug, with
  no spaces: `2026-12-13-charts-in-nushell`.
- **Research is a record.** Once it's finished, don't rewrite a research
  folder's findings. Fixing typos and links is fine, and so is a short note
  pointing to newer research. Put new findings in a new folder. Spikes don't
  need to keep working, but should say which versions they used.
- **RFCs are where decisions happen.** Write one for an inflection point, such
  as architecture, user-facing behavior or a new dependency, not for routine
  changes. Status is one of proposed, accepted, rejected, or superseded by a
  newer RFC. Discuss an RFC in its pull request; only Max accepts or rejects
  one. Then write the outcome into the RFC and update its status. Accepted RFCs
  are the record of what was decided.
- **Keep the indexes current.** Add each new RFC and research folder at the top
  of its table in [docs/README.md](docs/README.md), newest first, and update the
  status in [README.md](README.md) when an RFC is decided or the project's
  status changes.
- **Code that's kept goes in `src/`, `render/`, `tools/` or `tests/`**, not
  inside a research folder.
- **Keep examples and data generic.** This is a personal project: use public,
  synthetic or anonymized data, and don't refer to anyone's employer.

## Languages

- **Rust** for the program, `render`.
- **Nushell** for the module, and Nushell or TypeScript for repo scripts.
- **TypeScript** for anything in the JavaScript ecosystem, such as the xterm.js
  harness or HTML output. Node 24 runs `.ts` files directly without
  type-checking, so run `pnpm check` after editing. Use pnpm.
- **No Python** in new code. Some research spikes use it; leave them as they
  are.
- **Nix** pins the tools that language package managers can't, in
  [flake.nix](flake.nix).

## Environment

- Run commands in the dev shell, which has Nushell, Node, pnpm, Rust and
  vl-convert at the versions `flake.nix` pins: `nix develop -c <command>`, or
  `nix develop -c nu` for an interactive shell.
- On this Mac, rustup's default Rust is the Intel build, which fails to link.
  Use the dev shell's Rust.
- Before pushing, run `nix develop -c nu tools/check.nu`, the checks in
  [CI](.github/workflows/ci.yml)'s Test job, and `nix build` too after
  changing `flake.nix` or adding a folder the program builds from. Don't pipe
  it through `head` or `tail`: bash then reports their exit code, so a failure
  looks like a pass.
- The VS Code harness drives the installed Google Chrome.
- The iTerm2 capture needs macOS Screen Recording permission for the app that
  runs it. VS Code has it.

## Checking how output renders

Check rendering yourself with the tools in [tools/](tools/README.md), rather
than asking Max to look:

- `tools/term-harness` screenshots output in VS Code's terminal engine, headless.
- `tools/iterm-capture.nu` screenshots a real iTerm2 window.

Write screenshots and captured output outside the repo, for example in `/tmp`.

## Commits

Write subjects in plain sentence case, under 72 characters, saying what changed
and why, for example "Add research on rendering charts inline from Nushell".
