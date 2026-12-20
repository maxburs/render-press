# Research: libraries for kit/

Could open-source crates replace any of the code in `src/kit/`, the part of
`render` that isn't specific to render-press? Max asked once the
[source layout RFC](../../rfc/2026-12-19-source-layout/README.md) had moved
it there: 1,822 lines at ace138a, in five modules plus `mod.rs`. Two
research agents checked each module against crates.io, docs.rs and each
candidate's source on 2026-12-19, without running the candidates; their
reports are in [reports/](./reports/). The claims the verdicts rest on were
checked against our code and the embedded font, and the cleanup below was
tested with the full checks.

## Summary

- **No crate is worth adding.** Each module is either a thin layer over a
  library `render` already uses (plotters, resvg, csv, serde_json, jiff) or
  something no crate does.
- **The terminal code has no replacement.** No crate asks for the colors,
  the palette and kitty image support in one batch, and none puts back keys
  typed during the wait. The choice of our own code in the
  [terminal queries RFC](../../rfc/2026-12-19-terminal-queries/README.md#choosing-a-library)
  still holds.
- **Two cleanups needed no new crate:** removing a font setup for plotters
  that did nothing, and measuring text with its kerning. See
  [below](#what-was-found-along-the-way).

## The modules

### Terminal: images and color queries (885 lines)

| Crate | What it would replace | For | Against | Verdict |
|---|---|---|---|---|
| terminal-colorsaurus 1.0.3 | asking for colors | widely used; macOS, and Windows Terminal from 1.22 | foreground and background only, so the palette and kitty check need a second round trip; loses keys typed during the wait; Ctrl-C isn't handled | no |
| termbg, xterm-query, terminal-trx | parts of the queries | small helpers: one query at a time, or raw mode | none asks for the ANSI palette (OSC 4) or reads the kitty reply, and none puts keys back | no |
| termina, termwiz, crossterm | parts of the queries | full terminal libraries | the same gaps, and more crates: about 6, 50 and 9 | no |
| viuer 0.14 | showing the image | one call; sixel and iTerm2's protocol too | sends raw pixels, 11–24 times the size of our PNGs; checks the terminal with no timeout; about 20 more crates; three releases in three days | no |
| ratatui-image 12 | the checks and showing the image | asks for image support and cell size in one batch | made for full-screen terminal apps; about 50 more crates; needs a system library by default | no |
| kitty_image 0.2, termimage 1.2 | showing the image | kitty_image depends only on base64 | kitty_image is LGPL-3.0, and its chunking looks wrong for the 4096-byte limit; termimage draws with text characters, not images | no |
| xterm-color 1.0.2 | parsing color replies, about 30 lines | small, no dependencies | one more crate for 30 lines | no |
| icy_sixel 0.7 | nothing: it adds sixel | pure Rust, MIT or Apache-2.0, widely used; Windows Terminal shows sixel | about 15 more crates; 256 colors, so text looks rougher | only for [sixel](../../ideas.md#outputs) |

`terminal_size` stays. For sharper charts at large font sizes, listed under
Later in the terminal queries RFC, the window's pixel size can come from
`rustix::termios::tcgetwinsize`, already a dependency, or from a `CSI 16 t`
query added to the batch; ratatui-image's code is a useful reference there.
Details: [reports/terminal.md](./reports/terminal.md).

### Color, SVG, tables and time zones

| Module | Best crate | For | Against | Verdict |
|---|---|---|---|---|
| Color math, 65 lines | Linebender's `color`, or `colorsys` | about 45 lines fewer, no dependencies | `color` works in 32-bit floats, which risks landing on the 3:1 contrast limit; `colorsys` brings colors into range differently, so palettes would come out different; `palette` adds 4 crates and isn't WCAG's luminance formula | keep |
| SVG canvas and font, 330 lines | none | – | plotters takes whole-number coordinates and widths, and shrinks font sizes, which is why the canvas exists; only replacing plotters would remove it | keep |
| Table reading, 219 lines | none | – | csv's typed reading turns `007` into `7`; the JSON Lines crates wrap what we already use | keep |
| Time zones, 316 lines | jiff, already used | 5–10 lines fewer | the rest is chart-specific: skipped days, repeated midnights, "PDT/PST" labels | keep |

Details: [reports/color-svg-table-zone.md](./reports/color-svg-table-zone.md).

## What was found along the way

- **The font setup for plotters did nothing.** plotters' SVG backend writes
  only a font family name, and our font resolver gives resvg the embedded
  Inter for every family. With `font::register()` and plotters' `ab_glyph`
  feature removed, clippy and every test passed and no snapshot changed.
  Removed in d0914f7.
- **Text was measured without kerning.** `font::width` used ab_glyph's
  kerning, which reads only the old `kern` table. Inter has no `kern` table:
  its kerning is in `GPOS`, which resvg applies through harfrust when it
  draws. So labels were measured a little wider than drawn, and could be
  shortened sooner than needed. Measuring with harfrust, which `render`
  already compiles through resvg, is a separate follow-up.
