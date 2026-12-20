# Panel review of the recommendation

On 2026-12-20, before the README's recommendation was written, three
reviewers from different model families read the brief, the seven survey
reports, the five spikes (code and notes) and the measurements taken one at
a time on a quiet machine. They were Claude Opus 5.5, GPT 6.3 Astra and
Gemini 4 Carbon. Each was asked, separately and without our own view, what
`render` should draw with, and what was wrong with the evidence. Each finding
below was checked against the code and measurements; the result is in the
last column.

## Where they agreed

All three, independently:

- **Now:** spike 1's scene of shapes, our own SVG writer in place of
  plotters, and resvg for PNG. Fast PNG encoding inline and for live
  charts, and Balanced for files.
- **Next:** split working out the layout from painting it, in our own code,
  without taffy inside a chart. Fix the texts that have no width to fit.
- **Live charts:** kitty image ids, replaced in place, on resvg.
- **Interaction:** a browser page served by `render`, showing our own SVG
  first. ECharts only if library zoom and brushing turn out to be needed
  (Gemini: or for zoom in a saved `--out chart.html`).
- **Later, if measurements call for it:** vello_cpu, when rasterizing is
  what limits live dashboards or a window.
- **Not by default:** crisp terminal text; and not GPU toolkits, Typst,
  webviews or chart libraries.

GPT and Gemini also advised against a window for now; Claude didn't
mention one. Claude and Gemini raised a text fallback for when VS Code has
images off; spike 5's `--images-off` drew bars in block characters, a
start on one.

## Findings

| Finding | Found by | Checked | What we did |
|---|---|---|---|
| The own-drawing report said our charts are opaque, so PNGs could drop alpha. The dark and terminal themes leave the background transparent. | GPT, Gemini | Holds: `src/draw/theme.rs`, `background: None` | Corrected the report. Alpha stays for inline charts. |
| The speed-up comes from Fast PNG encoding, not from the new SVG writer; nothing measured plotters with Fast encoding. | GPT | Holds: spike 1 with Balanced encoding took 28.7 ms against today's 27.8 ms for the line chart | The README says so. Removing plotters is for flexibility, not speed. |
| Spikes 2–5 were cut before pixel snapping (69ea06a), so vello_cpu may have been compared with unsnapped resvg. | Claude, Gemini | Partly: the spike notes' timings were unsnapped, but the quiet table already used snapped resvg. With snapping ported into the vello branch, vello_cpu's times didn't change (timeline 19.5 ms, 12.9 ms with Fast). | Re-measured; the README uses the snapped numbers. |
| resvg's encode step copies and demultiplies the image, while the vello spike encodes in place, so part of the encode gap isn't the rasterizer. | GPT, Gemini | Holds: the survey measured the copy at 0.7–1.1 ms | Noted. It can be fixed in our encoder, and doesn't change the ranking. |
| Replacing resvg with vello_cpu, rather than adding it, might make the program smaller. | Claude | Doesn't hold: vello_cpu 0.5 with harfrust, bidi and PNG is 3.18 MB stripped, against 3.11 MB for resvg alone | Noted: vello_cpu in place of resvg is about size-neutral. |
| "A plan is enough to drive a second renderer" didn't hold: the browser page needed `Plan::web`, and the window's hover needed the plot rectangle and scales from the drawing. | Claude | Holds, from both spikes' code | The README makes this the case for a layout step. |
| Estimates from the survey that the spikes contradicted: the browser server added about 160 KB of code, not 36 KB; window frames for the timeline and dashboard took 21–42 ms, not 10–14 ms. | Claude, Gemini | Holds, from the spike notes and the quiet reruns | The README uses the spikes' numbers. |
| The live spike shows redrawing, not streaming input: 360 synthetic rows, fixed ids, and `render` still reads its input to the end. | GPT | Holds | The README limits its claim to redrawing. Streaming input is a separate question. |
| Crisp text costs labels: the line chart's x ticks went from 12 to 3, some flame chart labels didn't fit, and line panels lost up to a third of their height. Its benchmark compared images of different sizes, since the crisp image covers smaller cells. | Claude, Gemini, GPT | Holds, from the crisp notes and code | Not recommended by default. |
| The browser spike's SVG page still loads ECharts and fetches the plans, so the SVG-only page's size wasn't measured. Its ECharts time shift folds the fall-back hour backwards, and line charts have a fixed left margin. | GPT, Gemini | Holds, from the page's code | Noted as gaps. The 369 KB measured is an upper bound for an SVG-only page. |
| Spike 1's writer still imitates plotters: `dy` in ex and em, dashes cut in Rust, widths measured with ab_glyph. | Gemini | Holds, on purpose, so pixels match today's | Noted: the writer makes native dashes, clip paths and classes possible, but spike 1 didn't use them. |
| Nothing ran in iTerm2. | All three | Was true; since checked | Run in iTerm2 3.7.10: live redraw, crisp text and the dashboard all work. Memory rose from 285 MB to 413 MB over the first 300 frames, then stayed around 400 MB. |
| The window was timed with the screen locked. | Claude, Gemini | Holds | Re-timed unlocked: the same frame times, and a first frame of 220–234 ms instead of 158–169 ms. |
| The SVG page "works over SSH port forwarding". | Gemini | Not checked: nobody tried it | Dropped, and listed as a check before the RFC. |
| Not tested: Linux builds, VS Code's WebGL renderer, SSH and VS Code remote, 100,000-row charts, a layout step prototyped on the dashboard. | All three | Gaps | Listed as checks before the RFC. |

## What they would verify before the RFC

Merged from all three; items already done are marked.

1. **iTerm2:** live redraw for minutes, memory, crisp text. Done for two
   30-second runs, 900 frames in all (see the README); a run of several
   minutes isn't.
2. **A fair speed comparison:** snapping in every painter, and our own
   encoder without the extra copy. Snapping done.
3. **Linux:** `nix build` and the tests for spike 1, and with the vello
   and window features.
4. **Large data:** 100,000 rows to PNG and in a live chart, with points
   thinned before the scene.
5. **Remote:** `--open` over `ssh -L` and in a VS Code remote session, with
   hover on the SVG page drawn from the layout's scales.
6. **A layout step:** plan, then layout, then scene, on the 2×2 dashboard:
   one pass for heights, aligned plot areas, and nothing clipped.
