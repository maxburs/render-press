# Working in this repo

render-press is a `render` command for Nushell and bash that draws charts
inline in the terminal and picks columns by itself, like Kusto's `render`. Read
[README.md](README.md) for the current status, [docs/backlog.md](docs/backlog.md)
for what's planned next, and [docs/](docs/README.md) for the RFCs (the
decisions made) and the research behind them. Don't build from a proposed RFC
unless the user asks you to.

## Where things go

| Path | Contents |
|---|---|
| `docs/principles.md` | The outcomes we want for users, the design principles that lead to them, and examples from decisions made. Living. |
| `docs/vision.md` | The example commands v0.1 worked towards. Frozen: don't update it. |
| `docs/ideas.md` | Features we might build. None is a commitment. Living. |
| `docs/bugs.md` | Bugs we know about and haven't fixed. Living. |
| `docs/glossary.md` | The meaning to use for words that have caused a mix-up. Living. |
| `docs/backlog.md` | The pull requests we've decided on and haven't merged, in order, and tests and research we've decided on. Living. |
| `docs/architecture.md` | A diagram of how a table becomes a chart. Living: update it in the change that adds, removes or moves a box or an arrow, so the change's diff shows the architecture before and after. |
| `docs/research/YYYY-MM-DD-slug/` | One investigation: `README.md` with the findings, and optionally `prompt.md` (the questions asked), `reports/` (detailed sources) and `spikes/` (prototypes and experiments). |
| `docs/rfc/YYYY-MM-DD-slug/` | One proposal: `README.md` beginning with a `**Status:**` line. |
| `docs/pictures/` | The pictures in `README.md`. Don't edit them, or the marked examples there, by hand: [readme-pictures.nu](tools/readme-pictures.nu) makes both. |
| `tools/` | Development tools that are kept working, such as the rendering checks. |
| `Cargo.toml`, `src/` | The `render` program, in Rust: one folder per chart in `src/charts/`, shared planning and drawing in `src/plan/` and `src/draw/`, and code not specific to render-press in `src/kit/`. `src/lib.rs` has the overview. |
| `render/` | The Nushell module, embedded in the program. |
| `skills/render-press/` | The agent skill that tells coding agents when to use `render`. Details belong in `render --help`; keep the skill matching it. |
| `tests/` | Tests of the program and the module, and their fixtures. |
| `package.json`, `tsconfig.json` | The TypeScript setup, shared by all of the repo's TypeScript. |

- **Name folders** with the date they were created and a kebab-case slug, with
  no spaces: `2026-12-13-charts-in-nushell`.
- **Research is a record.** Once it's finished, don't rewrite a research
  folder's findings. Fixing typos and links is fine, and so is a short note
  pointing to newer research. Put new findings in a new folder. Spikes don't
  need to keep working, but should say which versions they used.
- **Check proposals against the principles.** Read
  [docs/principles.md](docs/principles.md) before writing an RFC or a pull
  request that changes what `render` does. If your proposal departs from a
  principle, explain why in the RFC or pull request. Before changing a
  principle, or telling other chats about it, show the user which accepted
  decisions it affects.
- **Work goes from idea to RFC to backlog to pull request.**
  - *Idea:* anything we might build goes in [docs/ideas.md](docs/ideas.md).
    A bug you don't fix right away goes in [docs/bugs.md](docs/bugs.md), and
    comes out in the change that fixes it.
  - *RFC:* decides whether and how to build it. Small changes don't need one,
    nor a row in the backlog if they're built right away, and
    [Workflow](#workflow) says when they can go straight to main.
  - *Backlog:* once an RFC is accepted, add its pull requests to
    [docs/backlog.md](docs/backlog.md) where they fit in the order, and take
    the idea out of the ideas list. Anything cut from the RFC goes back in the
    ideas list.
  - *Pull request:* start one when the user asks, not because it's next. The
    backlog says how to update its row when it opens and when it merges.

  Edit the backlog on main, not in a feature branch, so that pull requests
  open at the same time don't conflict over it.
- **RFCs are where decisions happen.** Write one for an inflection point, such
  as architecture, user-facing behavior or a new dependency, not for routine
  changes. Cover only what the next few pull requests build. If several RFCs
  need the same decision, make it in its own RFC first. Status is one of
  proposed, accepted, rejected, or superseded by a newer RFC. For now RFCs are
  discussed in chat, not in pull requests, and only the user accepts or rejects
  one. Then update the status and write a short Outcome: what changed and why,
  or why it was rejected. If it's accepted, edit the body to match, and again if
  a decision changes later, rather than adding notes.
- **Keep the indexes current.** Add each new RFC and research folder at the top
  of its table in [docs/README.md](docs/README.md), newest first, and update its
  status there when it's decided. Update the status in [README.md](README.md)
  when what `render` can do changes.
- **Code that's kept goes in `src/`, `render/`, `tools/` or `tests/`**, not
  inside a research folder.
- **Keep examples and data generic.** This is a personal project: use public,
  synthetic or anonymized data, and don't refer to anyone's employer.
- **Don't name people.** In docs, code, commits and pull requests, say what was
  decided and why, not who decided it: "Accepted on 2026-12-22", with no name.

## Languages

- **Rust** for the program, `render`.
- **Nushell** for the module, and Nushell or TypeScript for repo scripts.
- **TypeScript** for anything in the JavaScript ecosystem, such as the xterm.js
  harness or HTML output. Node 24 runs `.ts` files directly without
  type-checking, so run `pnpm check` after editing. Use pnpm, with the one
  `package.json` and `tsconfig.json` at the repo root.
- **No Python** in new code. Some research spikes use it; leave them as they
  are.
- **Nix** pins the tools that language package managers can't, in
  [flake.nix](flake.nix).

## Environment

- Run commands in the dev shell, which has Nushell, Node, pnpm, Rust and
  typos at the versions `flake.nix` pins: `nix develop -c <command>`, or
  `nix develop -c nu` for an interactive shell.
- On this Mac, rustup's default Rust is the Intel build, which fails to link.
  Use the dev shell's Rust.
- The VS Code harness drives the installed Google Chrome.
- The iTerm2 capture needs macOS Screen Recording permission for the app that
  runs it. VS Code has it.

## Workflow

- **Run the checks before pushing:** `nix develop -c nu tools/check.nu` runs
  what [CI](.github/workflows/ci.yml)'s Test job runs. Also run `nix build`
  after changing `flake.nix` or adding a folder the program builds from.
  Don't pipe either through `head` or `tail`: bash then reports their exit
  code, so a failure looks like a pass.
- **Push once, when a task is done.** Commit as you go, then push to main, so
  CI runs once. Use a branch and pull request instead for a change the user may
  want to look at first or revert, such as implementing an RFC or adding or
  replacing a dependency. Without asking, push to the branch of a pull request
  your chat opened, with `--force-with-lease` after a rebase. Ask before merging
  it.
- **Show how charts look with PNG snapshots.** Add some with a new kind of chart
  or option. GitHub's diff shows changed ones before and after, and
  [pictures/mod.rs](tests/pictures/mod.rs) says how to accept them. Put before
  and after [screenshots](#checking-how-output-renders) in a pull request only
  for what snapshots don't show, such as how a chart sits in a terminal. Upload
  screenshots with `--attach` on `gh pr create` or `gh pr edit` (gh 2.99 or
  later), as Markdown images such as `![alt](/tmp/shot.png)`, not `<img>`. If
  `gh pr edit` says its token lacks `read:org`, put `env -u GITHUB_TOKEN` before
  it.
- **Add a test that fails without your change** if it changes what `render`
  does or how fast it is. Put it in the `tests/` file whose opening comment
  covers it, or beside the code if it tests one function. For a speed-up, draw
  the table that was slow, with a limit well above the new time and well below
  the old. Add new kinds of chart and value formats to
  [random_tables.rs](tests/random_tables.rs) too; it finds new options itself.
- **Before a change to how charts are planned or drawn reaches main, hunt for
  bugs in it.** Draw 100,000 random tables as each kind of chart it affects,
  which takes about a minute each, with the command at the top of
  random_tables.rs. If you change a module that has its own `proptest`, such as
  `size`, run that the same way: `cargo test --lib size`.
- **Put what must be true of every chart in the program,** not in one test.
  Development builds check it, so every test does too; releases don't. Each step
  checks what it hands to the next: a parsed value or a plan with
  `debug_assert!`, and a drawn chart, such as "no text overlaps", in
  [rules.rs](src/draw/rules.rs). What compares two runs, such as "a saved plan
  draws the same chart", goes in [random_tables.rs](tests/random_tables.rs).
  Give a module that takes many kinds of input its own `proptest`, as
  [size.rs](src/plan/types/size.rs) has.
- **Don't wait for CI** after pushing. Check the run only after changing the
  workflow, `flake.nix`, or code that differs between macOS and Linux. If a
  run fails later, fix it then.
- **Have a GPT model review non-trivial changes** to Rust code, the Nushell
  module or an RFC before committing them, using a code-review subagent. Skip
  the review for docs and small fixes.
- **Don't merge a draft pull request.** Its chat isn't done with it, and GitHub
  won't stop you pushing it to main. Before you have an agent review yours,
  make it a draft with `gh pr ready <number> --undo`, and mark it ready with
  `gh pr ready <number>` once you've dealt with the findings. A review by the
  user doesn't need this.
- **Try new features on a real task,** and on tables they're likely to misread,
  not only on the fixtures. For example, have an agent chart real Home Assistant
  data with the skill, then read its session for where the skill or `--help`
  misled it.

## Checking how output renders

Check rendering yourself with the tools in [tools/](tools/README.md), rather
than asking the user to look:

- `tools/term-harness` screenshots output in VS Code's terminal engine,
  headless. Pass `--sharp` for screenshots in pull requests, so charts aren't
  blurred.
- `tools/iterm-capture.nu` screenshots a real iTerm2 window.

Write screenshots and captured output outside the repo, for example in `/tmp`.

## Commits

Write subjects in plain sentence case, under 72 characters, saying what changed
and why, for example "Add research on rendering charts inline from Nushell".
