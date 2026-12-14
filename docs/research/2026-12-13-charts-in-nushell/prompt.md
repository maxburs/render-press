# Research brief: charts in Nushell

This is the original request, with answers to follow-up questions folded in.
The findings are in [README.md](./README.md), and the recommendation became
[RFC: render architecture](../../rfc/2026-12-13-render-architecture/README.md).

## Goal

Render charts in Nushell, similar to how Kusto's `render` command works.
Ideally they render in full detail, not ASCII, maybe using the kitty terminal
graphics protocol or something similar. If we can't render inline, opening
another window with the results might be good enough.

## Use cases

- At home: Home Assistant device downtime.
- At work: ad-hoc investigations of pipeline reliability, user metrics, and so
  on.
- Later, if it proves useful at work: other output formats (Markdown, HTML),
  whole dashboards rather than single charts, and charts for reports.

## Priorities

1. Ease of use from Nushell, and flexibility with different data sources.
2. Good charts with few or no options. Like Kusto's `render`,
   `| render linechart` should produce a good chart on its own; built-in
   heuristics pick the columns. Options refine the result when the heuristics
   get it wrong; they're never required. Usually, naming, formatting, and
   filtering the input columns should be enough for the heuristics to work out
   what I want, the way dataexplorer.azure.com does most of the time.

## Scope

First version:

- For me only (maybe published later), on macOS.
- Inline in the terminal as a static image. Seeing results inline matters more
  than full capability.
- A few chart types: line charts and flamegraphs, or something flamegraph-like.
  Asked to choose during the research: a timeline of states over time (Home
  Assistant downtime) first, then a flame chart of one run's nested steps over
  time (a pipeline run). Not an icicle of totals across runs, for now.
- Built on an existing library.
- Data: thousands of rows per chart, maybe 100k+ at work. Under a second per
  chart is fine; instant would be great.
- Chart colors: probably follow the OS's light or dark setting.

Not in the first version, but used to judge how extensible each approach is:

- Live-updating charts. We may never add them, but they'd allow, for example,
  a dashboard written as a Nushell script.
- An external window, as a fallback or for extra features such as interaction.
- Libraries that can grow with more complex uses.
- Windows support and general-purpose plotting. Note any choice that would rule
  these out.

Environment: iTerm2 (3.7.9 at the start, 3.7.10 after an update during the
research) and the VS Code 1.150 integrated terminal, where Nushell is the
default profile. Nushell 0.117.0.

## Questions

- What existing tools can we learn from? Kusto's `render`, plus other charting
  commands or scripts.
- Is the kitty terminal graphics protocol appropriate? What are the
  alternatives, and their drawbacks? What do we give up compared to rendering
  in our own window? Can we support interaction with kitty?
- What form should the tool take (Nushell plugin, external program, or
  script), and in what language? Rust is the default guess, since Nushell is
  written in Rust.
- Does Nushell have built-in support for streaming data, and how would live
  updates work?
- Should `render` end the pipeline, pass the data through, or attach metadata?
  This matters only if it affects the use cases above.
- Which charting libraries could we build on?

## Process

1. Research tools we can learn from and libraries we might use.
2. Dig into specific approaches, documenting advantages and drawbacks.
3. Use GPT 6.2 Astra and Gemini 4 Carbon agents for brainstorming and review.
4. Test early which image protocols actually display in iTerm2 and VS Code's
   terminal.

## Deliverables

- `docs/research.md`: findings, a comparison of approaches, and a
  recommendation. Other files as needed. (Now [README.md](./README.md), with
  the recommendation in the RFC linked above.)
