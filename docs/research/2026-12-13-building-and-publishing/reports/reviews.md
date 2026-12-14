# Report: reviews of the v0.1 plan

Two agents reviewed the plan for a publishable v0.1 on 2026-12-13, after the
[vision](../../../vision.md), the
[line chart prototype](../../2026-12-13-linechart-prototype/README.md) and the
then-proposed
[architecture RFC](../../../rfc/2026-12-13-render-architecture/README.md).
Max's starting guesses were Rust; Cargo, npm, Homebrew and Nix; and modules
for type detection, column-choice heuristics, PNG and ASCII renderers, a CLI
and a Nushell integration. Both reviews are lightly edited for length.

## GPT 6.2 Astra: what to decide, and a language comparison

There's enough to build a publishable line chart, but not enough reason to
build a renderer framework or four release pipelines. The prototype showed
that inline images work; the next test is whether someone can install the
tool, understand its column choices, and get the same chart from Nushell and
bash.

Decide before coding, in this order:

1. **Who owns column choice?** Put it in one shared program, with Nushell as
   an adapter rather than a second implementation. Define the typed table
   that crosses that boundary: Nushell can send JSON rows plus a schema and
   explicit units for durations and file sizes. Plain JSON loses that
   information, and NUON would need a parser outside Nushell.
2. **Freeze behavior with fixtures.** Specify the stdin format, tie-breaking,
   overrides, and what happens when no column qualifies. Have `--explain`
   return the very plan used to draw. Pin stdout, stderr and exit status for
   terminal, redirected and `--out` cases.
3. **Prove the Nushell chart value.** Test prompt display, assignment,
   `$c | save c.png` and `render show` together. A record containing PNG bytes
   isn't itself a PNG. Check that the hook recognizes only charts and keeps
   the previous hook. Don't promise `save` until it passes.
4. **Agree on the architecture with Max.** Moving the core out of Nushell
   changes both the proposed RFC and the repo's language rules.

The language comparison:

| Choice | Distribution | Speed and later work |
|---|---|---|
| TypeScript + Vega-Lite | npm is natural; a Homebrew tap and Nix flake can wrap Node; check resvg's native dependency on each Mac. No useful crates.io package. | Loading Node and Vega costs something, but Vega supplies scales, axes, and a spec reusable in HTML dashboards. The least new rendering work. |
| Rust + vl-convert-rs | A natural Cargo package; Homebrew and Nix possible; npm needs platform binaries or a wrapper. V8 complicates source builds. | Keeps Vega and HTML reuse, but also the roughly 70 MB engine. Embedding removes a subprocess, not the engine's start-up. |
| Rust + plotters | Cargo, Homebrew and Nix fit; npm again needs binaries or a wrapper. | The best for fast cold starts, but you own more chart layout and any interactive HTML. The wrong trade for "an easy renderer". |

It recommended TypeScript with Vega-Lite, timing cold CSV-to-PNG for agents
and warm redraws for live use separately, and no long-running process yet.

On the Nushell side: ship a module, not a plugin, bundled with the program,
with an explicit install command rather than silent edits to the user's
config, and have the module call `^render-press` to avoid recursion and the
clash with Render.com's CLI.

Its v0.1 cut: macOS, line charts, CSV on stdin and Nushell tables, type
detection with its switch, overrides, `--explain`, inline PNG and PNG files.
Keep the seams at typed input, column plan, drawing and PNG, with terminal
output separate from drawing. CI should test column choice on fixtures, an
install from the packed package, redirected output and the Nushell contract.
Defer timelines, Markdown and HTML, ASCII, renderer plugins, live updates and
extra registries.

## Gemini 4 Carbon: the module layout

Critique of the starting list:

- **Type detection and heuristics are one module.** Both inspect raw columns,
  share conversion rules, and feed `--explain`, which reports the chosen
  columns and the conversions together. Separating them passes half-planned
  columns between modules. Fold type detection into planning.
- **PNG and ASCII renderers split along the wrong line.** Grouping by output
  format mixes chart engines (Vega-Lite, ASCII) with delivery (escape codes
  inline, or files). Keep renderers to turning a plan into bytes or text.
- **Right:** the CLI and Nushell as separate front ends, and swappable
  renderers behind one small interface.
- **Missing:** reading input (CSV, JSON and Nushell values into one table),
  the terminal (the captured-output guard, the capability check, and the
  kitty, iTerm2 and sixel formats), and file outputs (PNG or Markdown files,
  and the one-line summary).

Its proposed layout, with the types that cross between modules:

- `RawTable`: ordered column names, optional type hints (Nushell has them, CSV
  doesn't), raw cells.
- `Plan`: chart kind, column roles (`x`, `y`, `by`), the conversions applied,
  normalized rows and the row count. It backs `--explain` and the summary
  line.
- `Artifact`: PNG bytes, SVG text or lines of text, with dimensions.

| Module | Interface | Hides |
|---|---|---|
| `ingest/` | input bytes or Nushell JSON → `RawTable` | CSV, JSON and Nushell parsers |
| `plan/` | `RawTable` + chart kind + options → `Plan` or an error | type detection, column scoring, per-chart rules |
| `render/` | `Plan` + options → `Artifact` | Vega-Lite now, ASCII later |
| `term/` | show an `Artifact` | the probe with a timeout, kitty, iTerm2 and sixel formats; never queries or writes escapes when output isn't a terminal |
| `out/` | write files, return the summary line | PNG and Markdown writers |
| `cli/` | flags and stdin, wired through the modules above | the "didn't draw" hint and exit 1 |
| `nushell/` | the `render` module | `--explain` as a record, chart values, the display hook, `save` |

Testing through each module's interface: plan snapshots on the fixtures (which
cover type detection without testing it separately), structural checks of the
drawn output (PNG header and size, SVG or spec snapshots), the terminal module
against fake streams (no escape bytes when captured, a clean timeout), and
end-to-end runs from bash and Nushell. Real pixels and sizing stay with the
screenshot tools.

Pipelines for v0.1: one CI workflow on pushes and pull requests, on Ubuntu and
macOS (lint, type check, tests, and a smoke run that checks the exit code, a
non-empty PNG, the one-line summary and an empty stderr), and a release
workflow on version tags that builds the artifacts, attaches them to a GitHub
release with checksums, and publishes. Leave the Homebrew tap and Nix until
the flags settle.
