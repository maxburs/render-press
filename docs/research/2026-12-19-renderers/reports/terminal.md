# Report: the terminal itself

What the terminal itself can do for `render`, beyond showing one PNG: redraw
a chart in place several times a second with kitty image ids; write the
labels as terminal text over an image of the marks, so text stays sharp in
VS Code; a full-screen or inline interactive mode with the mouse; and charts
drawn in text where images aren't shown. Done on 2026-12-19 and 20 by a
research agent. Versions were checked that day on crates.io, npm and GitHub,
and terminal behavior was read in the source of iTerm2 (the 2026-12-11
nightly, the closest tag to 3.7.10) and xterm.js (master at 196f7bc,
2026-11-27, from which `@xterm/addon-image` 0.10.0-beta.335 was published the
same day). Experiments ran in the repo's dev shell (rustc 1.99.1, Node
24.22.3) in a scratch folder outside the repo, against `tools/term-harness`
(xterm.js 6.1.0-beta.337 with addon-image 0.10.0-beta.335, as in VS Code
1.150, in headless Chrome at 2× density). Other agents were building at the
same time (load average 80 to 340), so times are best cases or rough
medians. Nothing was run in iTerm2: `tools/iterm-capture.nu` was off limits.
Earlier findings that still hold, such as the support matrix and the
detection queries in [charts-in-nushell](../../2026-12-13-charts-in-nushell/reports/terminal-graphics.md),
aren't repeated.

## Summary

- **Live charts in place work in both terminals today, with no new crate.**
  In VS Code's terminal engine, 30 frames at 10 a second left no blank frame
  and no growing memory, whether each frame reused one image id, or used a
  new id and deleted the old one. A frame took 4–7 ms to decode and place.
  iTerm2's source handles both the same way as kitty. The safe recipe is two
  alternating ids, the frame placed with `C=1` at a fixed cell, the old id
  deleted, all inside synchronized output (mode 2026).
- **Send PNG, encoded fast.** At 1600×640 a frame is 39–83 KB of base64 as
  `render` writes PNGs today, and 90–176 KB with the `png` crate's `Fast`
  setting, which takes 1.4–2 ms instead of 9–12 ms. Raw RGBA is 5.4 MB a
  frame and took 41 ms to show. VS Code only takes direct transmission;
  shared memory and files work only in iTerm2 and kitty.
- **Text labels over image marks make text sharp in VS Code now.** Writing
  the labels first, then placing the image with `z=-1`, drew sharp terminal
  text over the marks in xterm.js. Text written after the image still erases
  the image in those cells ([xterm.js#6132](https://github.com/xtermjs/xterm.js/issues/6132)
  is open), so any change to that text means placing the image again. Text
  kept beside the plot area, as malevich 1.25.0 does, needs no such care.
  The marks themselves stay blurred, and the layout has to snap to cells.
- **VS Code won't stop blurring soon.** The two xterm.js pull requests that
  draw images at device resolution are still open: [#6145](https://github.com/xtermjs/xterm.js/pull/6145)
  is a draft that a tester found breaks the DOM renderer, and
  [#5775](https://github.com/xtermjs/xterm.js/pull/5775) has been idle since
  September, when a maintainer pointed to #6145 instead. xterm.js has had no
  commit since 2026-11-27, and VS Code's main branch (1.152) still uses the
  same xterm.js.
- **A full-screen mode is feasible, but not with ratatui-image.** Both
  terminals report the mouse in pixels (mode 1016). ratatui-image 13.0.0-rc.3
  chose kitty's Unicode placeholders in VS Code's engine, which xterm.js
  doesn't support, and filled the screen with boxes. crossterm 0.29.0 failed
  to read keys on macOS when stdin was a pipe, as in `cmd | render`, unless
  built with `use-dev-tty`. termina 0.4.0, which uses `select` on macOS and
  rustix like `render`, adds 123 KB.
- **Text charts are a good fallback where images are off, VS Code's
  default.** A timeline drawn from `render timeline --plan` in block
  characters fit 4 lanes in 10 rows and read well; a braille line chart was
  readable but gives each cell one color. Braille, quadrants and sextants
  show in both terminals; octants (Unicode 16) show as boxes with macOS
  fonts. Our own code adds nothing to the program; ratatui adds 346–398 KB.
- **For the bakeoff:** spike the live kitty loop, which any image renderer
  needs, and a cell-grid layout that writes labels as text with the marks as
  an image, falling back to marks in text when images are off.

## What has changed since 2026-12-13

- **xterm.js:** [#6145](https://github.com/xtermjs/xterm.js/pull/6145) (draft,
  last commit 2026-09-05) got a test on 2026-11-12: it fixes the blur with
  the WebGL renderer, but with the DOM renderer images vanish on the next
  write, and it makes `CSI 16 t` report device pixels while mouse reports
  stay in CSS pixels. [#5775](https://github.com/xtermjs/xterm.js/pull/5775)
  is open and not a draft, last updated 2026-09-01. Neither has merged. The
  image add-on's source hasn't changed since 2026-08-30.
- **xterm.js text over images:** [#6131](https://github.com/xtermjs/xterm.js/pull/6131),
  merged 2026-08-24, restored "text erases image tiles" on purpose, and
  [#6132](https://github.com/xtermjs/xterm.js/issues/6132), which would keep
  kitty placements apart from the text, is open (last updated 2026-10-29).
  So xterm.js#6132's behavior is current, and it is the rule, not a bug
  about to be fixed.
- **VS Code:** `terminal.integrated.enableImages` still defaults to off on
  main (1.152.0). Turning it on also turns on `allowTransparency`
  ([xtermTerminal.ts](https://github.com/microsoft/vscode/blob/main/src/vs/workbench/contrib/terminal/browser/xterm/xtermTerminal.ts)),
  which is what lets `z<0` images show under text.
- **iTerm2:** 3.7.10 (2026-12-11) is still the latest release.
  [3.7.11beta1](https://iterm2.com/appcasts/testing_changes3.txt) (the same
  day) makes `CSI 16 t` reply in device pixels instead of points (issue
  13267), so code that reads the cell size must handle both, or use
  `OSC 1337;ReportCellSize`, which also gives the scale.
- **ratatui-image:** 13.0.0-rc.0 to rc.3 (2026-12-08 to 12-19) added
  alternating kitty ids, which "keeps the image visible during replacement
  on slow connections", a `delete_sequence`, and blacklists kitty in iTerm2
  by its XTVERSION reply, so it uses OSC 1337 there. It still draws kitty
  only with Unicode placeholders, and doesn't blacklist xterm.js ([CHANGELOG](https://github.com/ratatui/ratatui-image/blob/main/CHANGELOG.md)).
- **crossterm:** no release since 0.29.0 (2025-04-05), but the repository is
  active (commits on 2026-12-11, including "remove the implicit
  filedescriptor feature").

## 1. Live charts in place, with kitty image ids

### How each terminal replaces an image

| Command | kitty spec | iTerm2 3.7.10 (source) | xterm.js add-on 0.10.0-beta.335 (source, and tested) |
|---|---|---|---|
| `a=T` again with the same `i` | The old image and its placements are deleted, then the new one shown | The same, but the old one is deleted when the new transmission *starts*, so it is gone while chunks arrive | The old one is deleted when the last chunk arrives, a few ms before the new one has decoded, but nothing is redrawn in between unless other output asks. Tested: no blank frame |
| New `i`, then `a=d,d=I` on the old one | Works | Works | Works. Tested: no blank frame. An image whose cells are all covered is freed even without the delete |
| `a=p` again with the same `i` and `p` | "will replace the first … without flicker" | Replaces it, keeping its identity | `p` is ignored; each `a=p` adds a new copy, and the old one is freed once its cells are covered. Tested: no blank frame, 3.9 ms |
| `d=i` (keep data) vs `d=I` (free it) | Different | Different | Both free the data. Only the `a`/`A` and `i`/`I` selectors work ([#5710](https://github.com/xtermjs/xterm.js/issues/5710) is open) |
| Stacking with `z` | Any number of layers | Three: under cell backgrounds, under text, over text | Two canvases: `z<0` under text, `z≥0` over it. Each cell holds one image tile, so two images can't overlap |

Sources: the [spec](https://sw.kovidgoyal.net/kitty/graphics-protocol/) (kitty
0.51.1, 2026-11-23), iTerm2's [KittyImageController.swift](https://github.com/gnachman/iTerm2/blob/v20261211-nightly/sources/InlineImages/KittyImageController.swift)
(`unloadedImages`, `executeDisplay`, `KittyImageLayer`), and xterm.js's
[KittyGraphicsHandler.ts](https://github.com/xtermjs/xterm.js/blob/196f7bca6f8c60137c8ee7dbfdbb7859c5b2fe7b/addons/addon-image/src/kitty/KittyGraphicsHandler.ts),
[KittyImageStorage.ts](https://github.com/xtermjs/xterm.js/blob/196f7bca6f8c60137c8ee7dbfdbb7859c5b2fe7b/addons/addon-image/src/kitty/KittyImageStorage.ts)
and [ImageStorage.ts](https://github.com/xtermjs/xterm.js/blob/196f7bca6f8c60137c8ee7dbfdbb7859c5b2fe7b/addons/addon-image/src/ImageStorage.ts).

**Recipe for a frame,** which works in all three:

```text
ESC[?2026h                          start synchronized output
ESC[<row>;<col>H                    the frame's top-left cell
ESC_Ga=T,f=100,i=<A>,q=2,C=1,c=<cols>,r=<rows>;<base64 PNG, chunked>ESC\
ESC_Ga=d,d=I,i=<B>,q=2 ESC\         delete the previous frame
ESC[?2026l                          end synchronized output
```

The next frame swaps A and B. Alternating ids avoids iTerm2's and kitty's
gap while a same-id transmission arrives, as ratatui-image found; the
synchronized output hides any partial state. xterm.js holds back drawing rows,
and with them the image layer, until mode 2026 ends (`RenderService.ts`; the
add-on draws from `onRender`).

### Transmission formats

| | iTerm2 3.7.10 | VS Code (xterm.js) |
|---|---|---|
| PNG `f=100` | Yes | Yes |
| Raw RGB/RGBA `f=24`/`f=32` | Yes | Yes |
| zlib `o=z` | Yes | Yes, through the browser's `DecompressionStream` |
| Indexed colors `f=8`/`f=16` | Yes (new in 3.7.10) | No |
| Direct `t=d` | Yes | Yes, the only one |
| File, temp file, shared memory `t=f`/`t=t`/`t=s` | Yes ("now honor the size, offset and compression keys") | No. Tested: it answers `EINVAL:unsupported transmission medium` |
| Size limits | 320 MB image cache, least recently used images evicted, images without placements first | 32 MB per transmission, 128 MB of stored pixels, 256 stored kitty images |

So for VS Code, a frame is base64 in the terminal stream. Shared memory would
save iTerm2 the PNG encode, but only locally and not in VS Code; it isn't
worth a second path.

### Bytes and time per frame

Measured with a short Rust program using png 0.18.1 and flate2 1.1.11
(both already in `render`'s tree), on the PNGs `render` writes for
`ci-runs.json` (timeline, 1600×638) and `daily-users.csv` (line chart,
1600×640). Times are the best of 30 runs on a loaded machine.

| Encoding | Timeline bytes (base64) | Line chart bytes (base64) | Encode time |
|---|---|---|---|
| PNG, `Balanced`: what `render` writes today (tiny-skia's `encode_png`) | 38,868 | 82,504 | 8.7–11.8 ms |
| PNG, `Fast` | 90,304 | 175,804 | 1.4–2.0 ms |
| PNG, `Fastest` | 195,776 | 448,608 | 0.7–1.0 ms |
| RGBA, zlib level 1 (`f=32,o=z`) | 180,704 | 137,656 | 1.5–1.9 ms |
| RGBA, zlib level 6 | 61,668 | 69,372 | 9.8 ms |
| RGBA, raw (`f=32`) | 5,444,268 | 5,461,336 | none |

So about half of today's 17–22 ms of rasterizing and encoding is the PNG
encode. With `Fast`, a live frame costs about 10–15 ms in `render` (an
estimate: today's raster time plus the fast encode), and
0.9–1.8 MB/s at 10 frames a second, which a local pty carries easily.

In xterm.js (tools/term-harness, frames alternating timeline and line chart,
fed at 10 a second, 100 columns, sampled every animation frame):

| Method | Largest frame (bytes) | Decode and place, median / max | Blank samples | Stored at the end |
|---|---|---|---|---|
| Same id, `a=T` | 82,804 | 4.8 / 15.2 ms | 0 | 1 image, 0.85 MB |
| Same id, inside mode 2026 | 82,820 | 4.9 / 7.5 ms | 0 | 1 image, 0.85 MB |
| New id, delete old | 82,826 | 5.8 / 22.2 ms | 0 | 1 image, 0.85 MB |
| New id, no delete | 82,805 | 6.0 / 15.0 ms | 0 | 1 image, 0.85 MB |
| `a=t`, then `a=p`, delete old | 82,847 | 5.3 / 8.7 ms | 0 | 1 image, 0.85 MB |
| `a=p` again of one stored image | 39,045 once | 3.9 / 10.7 ms | 0 | 1 image, 0.85 MB |
| New id, PNG `Fast` | 176,412 | 6.9 / 17.2 ms | 0 | 1 image, 0.85 MB |
| New id, RGBA zlib level 1 | 181,354 | 6.9 / 10.8 ms | 0 | 1 image, 0.85 MB |
| New id, raw RGBA (6 frames) | 5,478,739 | 41 / 55 ms | 0 | 1 image, 0.85 MB |

- **The 0.85 MB is the blur, measured.** The add-on stores a 1600×640 PNG
  sent with `c=100` at about 722×289: the CSS pixels of 100 columns of
  7.22 px. The browser then scales that up 2× on a Retina screen.
- **The headless page sampled at about 30 Hz,** so a blank of a few
  milliseconds could be missed. The code agrees with the result for a new
  id: the old image's cells are swapped for the new one's in one step
  (`addImage`). With the same id, the old image is deleted before the new
  one decodes, without asking for a redraw; a redraw of those rows in that
  gap, say from the cursor blinking or other output, would show a blank
  strip. Mode 2026 closes that gap, because xterm.js waits for the decode
  before it reads the end of mode 2026.
- **iTerm2 wasn't measured.** Its source decodes the image when the
  transmission completes, and prunes cached GPU textures every frame, "so a
  program that retransmits under one image id" doesn't add a texture a
  frame. 3.7.8 fixed a leak of "gigabytes in minutes" from live pictures, so
  memory over a long run still needs a check.

| For | Against | Verdict |
|---|---|---|
| Works today in both of Max's terminals, keeps all of today's drawing code, adds no crate. 4–7 ms a frame in VS Code's engine. Ids, `C=1` and mode 2026 are in both. | VS Code still blurs, and images are off there by default. Each frame redraws the whole chart. Not measured in iTerm2. | Adopt for live charts, whatever draws the PNG. |

## 2. Terminal text labels over image marks

Draw the marks (bars, lines, grid) into a transparent image sized to whole
cells, and write the title, axis labels, ticks, legend and warnings as
terminal text around and over it.

**Tested in the harness:** four panels with the same image and the same
text, in different orders.

| Order | Result in xterm.js |
|---|---|
| Text, then the image with `z=-1` | Sharp text over the marks. This is the one that works |
| Text, then the image with `z=0` | The image covers the text |
| Image with `z=-1`, then text | The text cells erase the image: dark holes behind the text |
| Image with `z=0`, then text | The same holes |

A check of the buffer agreed: placing an image keeps the characters already
in its cells, and writing text removes the image tile from each cell written.
In a chart drawn this way, the terminal text was crisp and a label drawn into
the image beside it was visibly soft.

**In iTerm2, by its source and changelog,** placements are kept apart from
the text as in kitty: `z<0` draws under text, `z≥0` over it, and writing text
doesn't remove them. So order doesn't matter there, and "text first, image
last" works in both.

**Simpler still: keep the text beside the image, not over it.** If the image
covers only the plot area, and the title, axes, ticks and legend sit in the
cells around it, no text ever lands on the image, and order and `z` don't
matter. Only text inside the plot area, such as an inside legend, an
annotation or a hover tooltip, needs `z=-1` and text first. This is what
[malevich](https://github.com/shergin/malevich) 1.25.0 does with its `pixel`
feature: "only the plot rectangle becomes pixels", "title, axes, and legend
stay crisp text cells", and in a ratatui app the panel is written after
`terminal.draw` in "one synchronized write, new kitty placements created
before the old are retired" ([docs/pixels.md](https://github.com/shergin/malevich/blob/main/docs/pixels.md)).
It sends raw RGBA for kitty, and sizes the panel from `CSI 16 t`. Read, not
run.

**What it takes:**

- **Lay out in cells.** Labels can only sit at whole cells, so ticks go where
  a label can be centered on them, or the label goes to the nearest cell.
  Labels can't rotate, and they use the terminal's font and size.
- **Know the cell size.** Draw the image at exactly `c` × cell width ×
  scale by `r` × cell height × scale. With both `c` and `r`, the kitty spec
  letterboxes an image of another shape (and iTerm2 says it places images
  as kitty does), but xterm.js stretches it, so a mismatch moves the marks
  against the labels by different amounts in each. Tested replies in VS
  Code's engine: `CSI 16 t` gave `6;14;7` (rounded CSS pixels; the real
  cell is 7.22 px wide) and `OSC 1337;ReportCellSize` gave
  `14.000;7.220;2.000`, exact and with the scale. iTerm2 3.7.10 answers
  `16 t` in points and 3.7.11beta1 in device pixels.
- **Place the image again after any text change in its cells** (VS Code
  only). `a=p` of the stored image took 3.9 ms.
- **Files still need labels in the image.** `--out chart.png` and `.svg`
  can't use terminal text, so either the existing drawing stays for files
  and a cell layout is added for the terminal, or the cell layout is also
  drawn into SVG with a monospace font, which makes files look like the
  terminal. malevich does the second (`Plot::to_svg_pixels`).
- **Resizing differs.** xterm.js keeps image tiles in cells, which move with
  the text when lines rewrap (by design; not tested), while iTerm2
  3.7.11beta1 keeps kitty images in place on the screen as kitty does. A
  resized chart can come apart until it's redrawn.

**What it gains beyond sharp text:** labels that are real text can be
selected and copied, warnings wrap by columns instead of being cut off with
"…", and the same cell layout can draw its marks in text when images are off
(section 4).

| For | Against | Verdict |
|---|---|---|
| The only way to sharp text in VS Code until xterm.js changes. Tested there. Same layout serves a text-only fallback. Labels are selectable. A library (malevich) already ships the idea. | Lines and bars stay blurred. Layout snaps to cells. A second layout path: the files still need labels drawn. Text inside the plot relies on xterm.js's text-first rule. | Worth a spike. |

## 3. A full-screen or inline interactive mode

### Mouse in pixels

- **Both terminals have SGR-Pixels (mode 1016).** xterm.js reports
  CSS pixels, floored and clamped to the canvas ([MouseCoordsService.ts](https://github.com/xtermjs/xterm.js/blob/196f7bca6f8c60137c8ee7dbfdbb7859c5b2fe7b/src/browser/services/MouseCoordsService.ts)).
  iTerm2 reports the point in its view ([VT100Output.m](https://github.com/gnachman/iTerm2/blob/v20261211-nightly/sources/VT100/VT100Output.m)),
  which by its units elsewhere should be points; not run.
- **The units must match the cell size.** In VS Code, pixel reports match
  `CSI 16 t` today, but wouldn't if #6145 merged as it is.

### Terminal crates

| Crate | Version / date | macOS with stdin piped | Mouse 1016 | Size added (stripped) | New crates |
|---|---|---|---|---|---|
| crossterm | 0.29.0 / 2025-04-05 | Tested: fails, "Failed to initialize input reader" (probably because macOS's kqueue, which mio uses, can't watch `/dev/tty`). Works with the `use-dev-tty` feature (tested) | Doesn't turn it on, but parses the reports as cells, which carries pixel values | +125 KB | 15 |
| termina | 0.4.0 / 2026-08-31 | Uses `select` on macOS because `poll` fails on `/dev/tty` (source) | Parses SGR mouse reports; pixel values not checked | +123 KB | 7 |
| termion | 4.0.6 / 2025-11-21 | Unix only; not checked | Not checked | not measured | – |
| termwiz | 0.23.3 / 2025-03-20 | Not checked | Not checked | not measured; about 50 crates by the earlier report | – |

termina, from the Helix editor, is MIT OR MPL-2.0, has 96 stars and was
last released on 2026-08-31, and ratatui 0.30 has a backend for it.
crossterm is far more used (68.8M downloads in 90 days). Either covers raw
mode, events and resizes; `render` would still write the kitty and mode
1016 escapes itself.

### ratatui and ratatui-image

- **ratatui 0.30.2** (2026-06-19) gives layout, widgets and diffing, with
  backends for crossterm, termion, termwiz and termina, and
  `Viewport::Inline` for drawing in the normal screen instead of the
  alternate one. With crossterm and its default features, a Chart program
  added 398 KB; with termina and no default features, 346 KB.
- **ratatui-image 12.0.0** (2026-12-04) and **13.0.0-rc.3** (2026-12-19)
  query the terminal (kitty, DA1, XTVERSION, `CSI 16 t`, `ReportCellSize`)
  and re-encode the image when its area changes (`Resize::Fit`, `Crop`,
  `Scale`, optionally on a thread). Kitty goes only through Unicode
  placeholders, as raw RGBA, optionally `o=z` or shared memory
  ([kitty.rs](https://github.com/ratatui/ratatui-image/blob/main/src/protocol/kitty.rs)).
- **Tested in VS Code's engine:** 13.0.0-rc.3 picked kitty (xterm.js
  answers the kitty query; only WezTerm, Konsole, contour, iTerm2 and Zellij
  are blacklisted), sent placeholders that xterm.js doesn't support
  ([#5711](https://github.com/xtermjs/xterm.js/issues/5711) is open), and the
  screen filled with boxes over a sliver of the image. The caller could
  blacklist kitty, and it would then use OSC 1337, which has no ids.
- **Size:** ratatui, ratatui-image without default features, and `image`
  (PNG only) together added 736 KB (12.0.0) or 752 KB (rc.3), and about 80
  crates, including `rand`, `palette`, and in 12.0.0 a second `rustix`
  (0.38). Its default feature `chafa-dyn` needs the system's libchafa.
- **Verdict:** don't use it. Draw with ratatui if a widget layout is wanted,
  then write our own kitty escapes for the chart at its area, as today.

### Hover, alternate screen, and a copy left behind

- **Hover without redrawing the chart.** In xterm.js a second image over the
  chart would replace its tiles (one tile per cell), so a crosshair or
  tooltip is best as terminal text, with the chart image placed again
  (`a=p`, 3.9 ms) after the text, as in section 2. In iTerm2 the text can
  simply be written and erased. Redrawing the whole chart per mouse move
  costs about 10–15 ms in `render` plus 5–7 ms in xterm.js, which is still
  usable at 30 moves a second.
- **Hit-testing needs the layout.** Mapping a pixel to a time and value
  needs the plot area and scales that `draw` computes today and throws
  away, so `draw` would have to return them.
- **The alternate screen loses the images.** xterm.js wipes images drawn on
  the alternate screen, and their kitty data, when the screen switches
  (`wipeAlternate`); iTerm2 keeps each screen's images apart. To leave a
  copy, send the last frame again on the main screen after leaving.
- **Or skip the alternate screen.** An inline region (ratatui's
  `Viewport::Inline`, or rows reserved by hand) redraws in place in the
  normal screen, leaves the last frame in the scrollback, and mouse
  reporting still works there; while it's on, the wheel goes to `render`
  instead of scrolling. This suits `render --live` better than taking over
  the screen.

| For | Against | Verdict |
|---|---|---|
| Hover and zoom without leaving the terminal; 1016 in both terminals; re-placing an image is cheap; termina is small. | The most work of any option here: an event loop, hit-testing, input from `/dev/tty` while data arrives on stdin. VS Code blurs and has images off by default. A browser page does interaction better (see the web report). | Later, as an inline mode after the live loop exists. Not a renderer choice. |

## 4. Charts drawn in text

### Which characters show

| Characters | Dots a cell | VS Code 1.150 (WebGL) | iTerm2 3.7.10 | macOS fonts (tested, xterm.js DOM renderer with Menlo) |
|---|---|---|---|---|
| Braille U+2800 | 2×4, with gaps | Drawn by xterm.js itself | Font | Shown |
| Half blocks and quadrants U+2580 | 1×2, 2×2 | Drawn by xterm.js | Drawn by iTerm2 | Shown |
| Sextants U+1FB00 | 2×3 | Drawn by xterm.js | Drawn by iTerm2 | Boxes |
| Octants U+1CD00 (Unicode 16) | 2×4, solid | Not drawn; font only | Not found in its source | Boxes |

Sources: xterm.js's [CustomGlyphDefinitions.ts](https://github.com/xtermjs/xterm.js/blob/196f7bca6f8c60137c8ee7dbfdbb7859c5b2fe7b/addons/addon-webgl/src/customGlyphs/CustomGlyphDefinitions.ts)
(box drawing, blocks, U+1FB00–1FBFA, braille), iTerm2's
[iTermBoxDrawingBezierCurveFactory.m](https://github.com/gnachman/iTerm2/blob/v20261211-nightly/sources/Drawing/iTermBoxDrawingBezierCurveFactory.m)
(sextants). So in Max's terminals: braille, quadrants and sextants; not
octants, unless the user's font has them.

### Crates

| Crate | Version / date | What it draws | Notes |
|---|---|---|---|
| ratatui | 0.30.2 / 2026-06-19 | Chart (line, scatter, bar datasets with axes, labels and legend), Canvas, BarChart, Sparkline; markers Dot, Block, Bar, Braille, HalfBlock, Quadrant, Sextant, Octant | No timeline. Renders into a buffer, which a few lines turn into colored text for printing. +346–398 KB |
| textplots | 0.8.7 / 2025-02-20 | Braille line, point and step plots | 302k downloads in 90 days; +51 KB, 5 crates; numeric axes, with labels formatted by a closure |
| rasciigraph | 0.3.0 / 2025-06-09 | asciigraph-style line charts in box drawing | Line charts only |
| drawille | 0.3.0 / 2021-08-12 | A braille canvas | Unchanged since 2021; +17 KB |
| malevich | 1.25.0 / 2026-11-02 | Eight marks (line, points, bars, area, cells, range, rule, text) in blocks, braille and octants, calendar time axes, SVG and HTML of the same cell grid, and kitty, sixel or iTerm2 images for the plot area | New (2026-08), 38 releases in 3 months, 2 contributors, 216 stars, MIT OR Apache-2.0. Whether `range` can draw a timeline wasn't checked |
| tui-chart | 0.7.4 / 2026-12-17 | ratatui widgets: line, bar, candlestick, heatmap… | New (2026-10) |

None of the others draws a timeline of spans in lanes, so `render` would
most likely draw that itself either way.

### Tested: a timeline and a line chart from the plans

A 120-line TypeScript prototype read `render timeline --plan` and
`render linechart --plan` and wrote colored text at 100 columns.

- **Timeline:** one row per sub-row of a lane, so `ci-runs.json` took 10 rows
  plus an axis and a legend, where the image takes about 20. Bars start and
  end to an eighth of a cell, with the left-block characters, and reverse
  video for bars that end at a cell's right edge. Where runs of different
  results share a cell, the failure wins. Lanes, gaps and clusters of
  failures were easy to read.
- **Line chart:** braille at 2×4 dots a cell. Lines were clear, but a cell
  can have only one color, so where two series cross, the later one wins.
- **The plan was enough.** Both charts came from the JSON alone, which
  answers the brief's question about driving a second renderer.
- **The harness exaggerates gaps.** Its DOM renderer draws block characters
  from the font, leaving thin gaps; VS Code's WebGL renderer and iTerm2 draw
  them edge to edge.

| For | Against | Verdict |
|---|---|---|
| Works everywhere text does: VS Code with images off, SSH, logs, an agent's output. Always sharp. Small, or nothing added if our own. Can share the cell layout of section 2. | Coarse: 1/8 cell for bars, 2×4 dots for lines, one color a cell. Not a file format. Octants unusable on macOS fonts. | Build as the fallback where images are off, with our own code. |

## What a live or full-screen mode adds to `src/kit/terminal/`

Today it has 885 lines: queries in one batch, `fit()`, and `show()`, which
writes one PNG with `a=T,f=100,q=2,c=`. A live mode adds:

- **Frames:** `show` gains an id, a position (`CSI row;col H`), `C=1`, `r=`,
  `z=`, a delete, a re-place (`a=p`), and mode 2026 around it. About 40
  lines.
- **The cell size,** from `OSC 1337;ReportCellSize` (iTerm2 and xterm.js
  both answer it) and `CSI 16 t`, added to the existing batch. About 30
  lines.
- **A session that restores the terminal** on exit, panic or signal: raw
  mode for the whole run, hidden cursor, mouse modes 1002/1003, 1006 and
  1016, optionally the alternate screen, and `SIGWINCH` for resizes.
- **Input from `/dev/tty` while rows arrive on stdin:** keys (q, Esc,
  Ctrl-C), mouse reports, and a timer for the frame rate. On macOS this
  needs `select`, as `query.rs` and termina do, not `poll` or kqueue.
- **An inline region:** reserve rows, remember where they start, and redraw
  there.

With our own code, that is perhaps 400–600 lines; with termina for raw mode,
events and resizes, about 250, plus 123 KB. A frame of the image itself also
wants PNG `Fast` instead of tiny-skia's `encode_png`, a small change in
`src/kit/svg/`.

## Verdict

| Option | For | Against | Verdict |
|---|---|---|---|
| Live updates in place with kitty ids | Tested in VS Code's engine with no flicker or growing memory; same rules in iTerm2's source; keeps all drawing code; no new crate | Whole-chart redraw each frame; VS Code blurs and has images off by default; not run in iTerm2 | Adopt for live charts, with any image renderer |
| Text labels as terminal text, marks as an image | Sharp text in VS Code now, tested; labels selectable; layout shared with text fallback; prior art in malevich | Marks stay blurred; cell-snapped layout; files need a second path; text inside the plot depends on xterm.js's text-first rule | Spike |
| Full-screen or inline interaction | 1016 in both terminals; cheap re-place; termina small and macOS-safe | Most work; crossterm needs `use-dev-tty`; ratatui-image broken in VS Code; a browser does it better | Later, inline, after live updates |
| Charts in text | Works with images off; sharp; tiny | Coarse; one color a cell; no files | Build as the fallback, our own code |
| ratatui + ratatui-image | Mature widgets and layout | +750 KB, ~80 crates, wrong kitty mode for VS Code | Reject ratatui-image; ratatui only if a TUI is wanted |

## For the bakeoff

1. **The live kitty loop,** as the "chart that updates live" for every image
   renderer in the bakeoff, since they all end in a PNG. It must:
   - redraw the line chart at 10 frames a second for a few minutes, with
     alternating ids, a delete and mode 2026, in iTerm2 (`--one-by-one`) and
     the harness;
   - measure the time a frame in `render` with PNG `Fast` and `Balanced`,
     and iTerm2's memory (its process's RSS) before and after;
   - check for flicker by eye in iTerm2, and that nothing is left in the
     scrollback but the last frame;
   - try a terminal resize mid-run, and a 2×2 dashboard as one image versus
     four images with four ids.
2. **A cell-grid layout with terminal text and image marks,** drawing the
   timeline from `ci-runs.json`. It must:
   - write the title, lane names, ticks, legend and warnings as text in the
     cells around the plot area, then the bars as one image fitted exactly
     to the plot area's cells, from the cell size in `ReportCellSize`; and
     one label inside the plot, with `z=-1`, to test that case;
   - check alignment and sharpness in the harness and in iTerm2, at two
     widths, and after a resize;
   - draw the same layout with the bars in block characters when images are
     off, and compare the two;
   - say what files would do: keep today's drawing, or draw the cell layout
     as SVG, as malevich does;
   - try malevich's `pixel` feature on the same data in both terminals, as a
     reference.

## Method and versions

All in a scratch folder outside the repo; none of it is kept.

- **Frame sizes:** Rust, png 0.18.1, flate2 1.1.11, base64 0.23.1; best of
  30 runs.
- **Live frames, text over images, ratatui-image and glyphs:** TypeScript
  driving the repo's `tools/term-harness/index.html` through playwright-core
  1.66.0 and the installed Chrome, and `tools/term-harness/src/live.ts` for
  programs that query the terminal.
- **Binary sizes:** hello-world programs in one workspace, each built alone
  with `cargo build --release` (the default release profile, as `render`
  uses) and stripped with `strip`. The baseline prints a line: 505,632 B, or
  391,944 B stripped. "New crates" are those not in `render`'s
  `cargo tree -e normal` at 29090be (99 crates); `render` already has png,
  flate2, fdeflate, miniz_oxide, rustix and libc.

| Program | Release | Stripped | Added, stripped | New crates |
|---|---|---|---|---|
| crossterm 0.29.0: raw mode, alternate screen, mouse, one event | 677,424 | 517,248 | +125 KB | 15 |
| termina 0.4.0: raw mode, one event | 676,336 | 514,928 | +123 KB | 7 |
| ratatui 0.30.2, default features (crossterm), a Chart | 1,010,224 | 790,352 | +398 KB | 49 |
| ratatui 0.30.2, termina, no default features, a Chart | 933,568 | 737,768 | +346 KB | 34 |
| ratatui + ratatui-image 12.0.0 + image (png) | 1,422,000 | 1,127,960 | +736 KB | 81 |
| ratatui + ratatui-image 13.0.0-rc.3 + image (png) | 1,443,760 | 1,144,376 | +752 KB | 79 |
| textplots 0.8.7 | 568,976 | 443,144 | +51 KB | 5 |
| drawille 0.3.0 | 528,480 | 409,152 | +17 KB | 4 |

## Not verified

- **Anything in iTerm2:** replacing frames, flicker, memory over a long run,
  decode time, mode 2026 holding back images, and `z<0` under text were read
  in its source and changelog, not run. Its source is the 2026-12-11
  nightly, as 3.7.10 has no tag on GitHub.
- **iTerm2's mouse 1016 units:** points, by inference.
- **VS Code's WebGL renderer:** the harness uses the DOM renderer, because
  headless Chrome draws no WebGL text. The image layer is the same, but the
  custom block and braille glyphs and `allowTransparency` were read in
  source, not seen.
- **Timings** were taken while other agents were building, so they are
  rough; the byte counts are exact.
- **Over SSH:** not tried. Direct transmission should work; frame bytes
  matter more there.
- **termion and termwiz** weren't built or run.
