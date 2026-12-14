# Terminal graphics protocols for a Nushell `render` command: research report

> [!NOTE]
> Source report for [research.md](../research.md), produced by a research agent on 2026-12-13 and kept unedited. Claims it could not check are marked unverified.

Research date: 2026-12-13. Versions and dates are stated inline. Everything below was checked against a primary source (spec, changelog, source code, issue) unless it is marked **[unverified]** or **[secondary]**. Terminals were not exercised interactively; the agent environment has no GUI, so "supports X" means documentation or source says so. The Nushell output tests were run locally, once with piped output and once under a pty.

## 1. Summary

- **Protocols that matter for Max.** Both his terminals can show inline PNG images.
  - iTerm2 supports OSC 1337, the Kitty graphics protocol (all but animation) and sixel.
  - VS Code's xterm.js supports OSC 1337, sixel and a partial Kitty implementation.
- **VS Code images are off by default.** `terminal.integrated.enableImages` defaults to `false` and is `restricted`, so it is ignored in untrusted workspaces. I read the compiled setting in the installed 1.150.0 (`default:!1`). Max's `settings.json` does not set it, so images are currently off in his VS Code terminal. VS Code's own docs page (`docs/terminal/advanced`, dated 12/9/2026) also says "disabled by default".
- **The two terminals overlap on Kitty PNG with direct, chunked transmission.** That means `f=100`, `t=d`, `m=` chunks, `a=T`, `c=`/`r=` cell sizing, `C=1`, `q=2`, and image ids with `a=d`.
  - VS Code lacks Unicode placeholders, animation, relative placements and `t=f`/`t=t`/`t=s`.
  - iTerm2 lacks animation. It gained placeholders and file/shm transmission only in 3.7.10.
- **iTerm2 version risk.** Max has iTerm2 3.7.9 installed. The 3.7.10 stable build is dated Dec 11, 2026, two days ago. Its changelog is dominated by Kitty-graphics fixes, so earlier 3.7.x Kitty behaviour should not be assumed correct.
  - 3.7.8 and 3.7.9 also have an inline-image regression, "brown rectangle once it scrolled into history" (iTerm2 issue 13235), fixed in 3.7.10. It affects OSC 1337 images, which is relevant to a chart tool whose output scrolls.
- **The portable fallback is OSC 1337 `File=`.** It is a single sequence, works in iTerm2 and VS Code, and is also supported by WezTerm and Warp. It has no image ids, so there is no in-place replacement. iTerm2 3.7.10 limits an inline image to 255 rows.
- **Nushell and escape sequences.** I tested Nushell 0.117.0 locally.
  - A final-value string, `print -n` and `print --raw` pass APC/OSC bytes through untouched.
  - Tables and records strip them.
  - A bare binary value is shown as a hexdump.
  - `term query` has no timeout and blocks if the terminal never answers.
- **Nushell plugin I/O.** A plugin in stdio mode has no terminal access on stdout. In LocalSocket mode its stdin/stdout/stderr are not redirected, so it can talk to the tty. Plugins must also match the Nushell minor version exactly.
- **Prompt-position bug.** Reedline cannot know the footprint of an image it did not write. Its issue #1237 (prompt misplaced after an inline image) was closed "not planned" on 2026-12-03 and folded into the open #1282. It was reproduced on WezTerm, not on iTerm2 or VS Code.
- **Prior art.** `wangjiawen2013/charton` is a Rust chart engine with an inline renderer for Kitty, iTerm2, sixel and text, and a Nushell pipeline workflow (details in section 9).

## 2. Support matrix (as of 2026-12-13)

| Terminal (latest) | Kitty graphics | iTerm2 OSC 1337 `File=` | Sixel | Notes |
|---|---|---|---|---|
| **iTerm2** 3.7.10 stable (Dec 11, 2026); Max has 3.7.9 | Yes, except animation. Added in 3.5.5beta1 (Sep 9, 2024); heavily fixed in 3.7.10, which adds Unicode placeholders, `t=f/t/s`, indexed-color formats and feature queries. Animation requests get an error reply. | Yes (own protocol, multipart since 3.5) | Yes (since 3.3.0 [secondary: arewesixelyet]). Images over 8192×8192 are rejected since 3.7.8. | DECSET 2026, 2031 and 1016 supported. Inline images are capped at 255 rows. |
| **VS Code** 1.150.0 (Dec 9, 2026); xterm.js 6.1.0-beta; addon-image 0.10.0-beta.335 | Partial since 1.110 (Mar 2026): PNG/RGB/RGBA, direct + chunked + zlib, c/r, crop, offsets, z, C, delete by id/all. **No** placeholders, animation, relative placements, `t=f/t/s`. | Yes: PNG/JPEG/GIF/QOI/WEBP/AVIF, no animation, Retina is blurry | Yes | **Default off.** Needs `gpuAcceleration` `on` or `auto`. Kitty works on all platforms; sixel and iTerm2 are documented for Linux and macOS only. |
| **Ghostty** 1.4.0 (Oct 27, 2026) | Full, including animation and relative placements, per its release notes | No. OSC 1337 `File` is parsed, then logged as "unimplemented OSC 1337". | No (maintainer decision, Nov 22, 2024) | Not installed on Max's machine |
| **WezTerm** last tag 20240203 (Feb 3, 2024); `main` active | Partial: RGB/RGBA/PNG, delete by id/all only, no animation, `enable_kitty_graphics` default true. Placeholder support not found in source. | Yes (`wezterm imgcat`, plus a `doNotMoveCursor=1` extension) | Yes (since 2020) | Tracking issue #986 is still open |
| **kitty** 0.51.1 (Nov 23, 2026) | Full (reference implementation) | No [unverified] | No (maintainer refused) | Indexed-color images (`f=8/16`) since 0.50.0 (Nov 3, 2026) |
| **Windows Terminal** 1.25.3131.0 (Nov 11, 2026) | No (issue #8389 open) | No [unverified] | Yes since 1.22 | ConPTY drops APC strings written on the input path (issue #20952, closed Nov 30, 2026, outcome unclear), so Kitty `a=q` replies may never arrive |
| **Konsole** 26.12.0 (Dec 3, 2026) | Partial. MR 594 was merged Feb 7, 2022 with direct transmission only and no animation at the time. | Yes (MR 594) | Yes (since 22.04) | Libraries such as ratatui-image blacklist its sixel and iTerm2 paths for bugs |
| **Alacritty** 0.17.0 (Apr 6, 2026) | No | No | No (rejected; issue #910 open) | |
| **macOS Terminal.app** | No [secondary] | No [secondary] | No | terminfo.dev claims Kitty ✓ for Terminal.app. I treat that as unreliable: its data also lists Alacritty "0.26.0" while the latest release is 0.17.0. |
| **Warp** | Yes [secondary: kitty docs link, a fastfetch issue, Warp issue #10020] | Yes [secondary] | No (issue #4282 closed not planned) | Images are dropped if emitted during shell init (issue #10020) |
| **tmux** 3.8a (Dec 9, 2026) | Only on `master` (`CHANGES` "FROM 3.8a TO 3.9"); not in 3.8a | Only via passthrough | Yes if built with `--enable-sixel`; the `master` flag is renamed `--enable-images` | `set -g allow-passthrough on` is required for wrapped sequences. ESCs inside the wrapper must be doubled. |
| **zellij** 0.46.1 (Nov 24, 2026) | Yes since 0.45.0 (Aug 20, 2026). Known gaps: no `t=s` (#5626), no `U=1` (#5530), startup race advertising support before host detection (#5811). | Not found [unverified] | Yes since 0.31.0 | |

## 3. Findings by question

### Q1. Kitty graphics protocol (spec https://sw.kovidgoyal.net/kitty/graphics-protocol/)

- **Formats.** `f=32` RGBA (default), `f=24` RGB and `f=100` PNG are mandatory. Raw formats need `s=`/`v=` width and height. `o=z` zlib compression is available (PNG plus compression needs `S=` set to the PNG size). RGB/RGBA must be sRGB. New in kitty 0.50: `f=8` and `f=16` indexed-color images drawn from the terminal palette. They are redrawn automatically when the color scheme changes, and the spec describes them as "useful for charts and diagrams". They have no animation. Support can be probed with `a=q,f=8`.
- **Transmission (`t=`).**
  - `d`: direct, inline base64.
  - `f`: regular file.
  - `t`: temporary file, deleted by the terminal only if its path contains `tty-graphics-protocol` and sits under a known temp dir.
  - `s`: POSIX or Windows shared memory.
  - Direct transmission must be chunked: base64 chunks of at most 4096 bytes, all multiples of 4 except the last, `m=1` on every chunk but the last, and only the first chunk carries the full control data.
  - Terminals must not display anything until the whole sequence has arrived.
  - Failures to read a file all return one identical error, so a remote program cannot probe the filesystem.
- **Placement.**
  - `a=T` transmits and displays. `a=t` only transmits. `a=p` places an existing id.
  - `c=` and `r=` set the cell box. With only one given, the other is computed to keep the aspect ratio. With both, the image is letterboxed.
  - `x,y,w,h` crop the source, `X,Y` give a sub-cell offset, and `z` sets stacking. A negative `z` draws under text, and below −1,073,741,824 under cell backgrounds.
  - `C=1` means do not move the cursor. Without it, the cursor position after an image that reaches the screen edge is implementation-defined.
- **Ids and replacement.**
  - Images use `i=` or `I=` (a number the terminal answers with an id). Placements use `p=`.
  - Sending a placement with the same `(i, p)` replaces the previous one "without flicker".
  - Re-transmitting data for an existing id deletes the old image and all its placements, and the new image is not shown until placed again.
- **Delete (`a=d`).** Selectors are `a/A`, `i/I`, `n/N`, `c/C`, `p/P`, `q/Q`, `r/R`, `x/X`, `y/Y`, `z/Z`, `f/F`. Lowercase keeps the image data, uppercase frees it.
- **Detection (`a=q`).** The spec's recipe is to send `ESC_Gi=31,s=1,v=1,a=q,t=d,f=24;AAAA ESC\` followed by `ESC[c`. If DA1 returns without a graphics reply, the terminal does not support the protocol. The `e=` feature query, new in 0.50, can ask about `e=T,U=1` (placeholders), `e=f` (frames) and similar. `q=1` and `q=2` suppress OK and error replies.
- **Quotas and animation.** Kitty's quota is 320 MB per buffer [secondary quote of the spec]. Animation uses `a=f` (frame data), `a=a` (control) and `a=c` (compose).
- **Unicode placeholders.** The character U+10EEEE, with the image id in the foreground color and row/column given by diacritics, lets images ride along with ordinary text. This is aimed at tmux, vim and similar hosts.
- **Strengths for charts.**
  - Small PNG payload. I measured a synthetic 1600×800 three-line chart: PNG 50,894 B (67,860 B base64, 17 chunks) versus raw RGBA 5,120,000 B (6,826,668 B base64) versus zlib-compressed RGBA 88,194 B.
  - Terminal-side scaling to a cell box means the program need not know exact pixel metrics.
  - Id-based delete and replace, z-ordering, alpha, and a clean query handshake.
  - The indexed-color formats follow light/dark themes (kitty 0.50+ and iTerm2 3.7.10; not VS Code as far as I can tell).
- **Weaknesses for charts.**
  - Uneven support, as shown in the matrix.
  - Animation is not available in iTerm2 or VS Code, so frame-based live updates are not portable.
  - Placeholders are not available in VS Code.
  - The undefined cursor-after-image behavior has to be handled by reserving rows yourself, as charton does.
  - Replies arrive on stdin and need raw-mode handling.

### Q2. Alternatives

- **iTerm2 OSC 1337 `File=`** (https://iterm2.com/documentation-images.html).
  - Sequence: `ESC ] 1337 ; File=[args] : base64 ^G`.
  - Arguments: `name`, `size`, `width`, `height` (units `N` cells, `Npx`, `N%` or `auto`), `preserveAspectRatio`, `inline=1`.
  - Any image format macOS decodes is accepted, including PNG, PDF and animated GIF. Retina is rendered at one display pixel per image pixel since 3.2.0.
  - There are no image ids, so no in-place replacement. Placement is the cursor position only.
  - Since 3.5 a multipart form (`MultipartFile` / `FilePart` / `FileEnd`) works in tmux integration mode, with a 1,048,576-byte limit per part.
  - iTerm2 3.7.10 caps an inline image at 255 rows and shrinks one that is too wide for the space right of the cursor.
  - No sixel-style palette limit applies. Color depth follows the source image.
- **Sixel.**
  - It is the oldest and most widely implemented protocol, but it is palette-based and the data is ASCII.
  - xterm.js's addon-image limits the palette to 256 by default, up to 4096, and processes colors per pixel ("high-color").
  - Sixel has binary transparency only (ratatui-image's docs say so).
  - Cursor positioning rules differ by terminal; the addon implements VT340 mode, and xterm and mintty behave differently.
  - Ghostty's maintainers declined it (discussion #2496) as a legacy protocol with unspecified edge cases and unclear performance.
  - It is only unsupported on Ghostty, kitty and Alacritty among the terminals in the matrix, but it gives the weakest control over placement and replacement.
- **Other options.**
  - Half-block and braille text rendering (chafa, timg, charton's text renderer) works everywhere but is not real images.
  - Terminology has proprietary extended escapes.
  - Newer iTerm2 `TERM_FEATURES` reporting exists, but it is not an image path.
- **Comparison for charts.**

| | Kitty | OSC 1337 | Sixel |
|---|---|---|---|
| Color | 24-bit + alpha; indexed-palette option | Whatever the image has | Palette (256 default) |
| Size limits | kitty quota 320 MB; PNG at most 10,000 px (as enforced by iTerm2 "as in kitty"); xterm.js `kittySizeLimit` 32 MB | iTerm2: 255 rows, 1 MiB per multipart chunk; xterm.js: `iipSizeLimit` 32 MB | iTerm2 8192×8192; xterm.js `sixelSizeLimit` 32 MB |
| Performance | Compact with PNG; raw RGBA is huge | Single base64 blob | Verbose ASCII |
| Scrollback | Scrolls with text; iTerm2 3.7.10 keeps images until they leave the scrollback | Same | Same |
| Placement control | Pixel offsets, z, ids, relative placements | Cursor position only | Cursor position only |
| In-place replacement | Yes (ids) | No | No |

### Q3. Terminal-specific evidence

- **iTerm2.**
  - The official images page says: "iTerm2 also supports the Kitty graphics protocol (using APC G escape sequences)".
  - The implementing commit is gnachman/iTerm2 `4fe5b21`, dated 2024-08-21, "Implement Kitty graphics protocol, except animation". It first shipped in the 3.5.5beta1 notes.
  - The 3.7.10 changelog lists dozens of Kitty fixes, including placeholders and the `e=` query.
- **VS Code.** The platform and renderer details above come from three sources:
  - `microsoft/vscode:src/vs/workbench/contrib/terminal/common/terminalConfiguration.ts:682-687` (`enableImages`, `restricted: true`, `default: false`).
  - The 1.110 release notes, which require `enableImages` true and `gpuAcceleration` on or auto, and list the unsupported features.
  - `addons/addon-image/README.md` (protocols and limits) and `xtermjs/xterm.js` discussion #5683 (Kitty feature inventory; PR #5619 merged Feb 16, 2026).
  - xterm.js master's Kitty handler has no placeholder or `t=f/t/s` support, consistent with the notes.
  - Release notes for 1.111–1.150 contain no later terminal-image entries, but notes are not proof.
- **Ghostty.** `https://ghostty.org/docs/install/release-notes/1-4-0`.
- **WezTerm.** `docs/imgcat.md` (iTerm2 protocol); `config/src/config.rs:257-258` and `docs/changelog.md:1793` (Kitty enabled by default, animation not implemented); `term/src/terminalstate/kitty.rs` (delete handling is only `ByImageId` and `All`, with a `log::warn!("unhandled …")` for the rest).
- **Windows Terminal.** Releases page and issues #8389, #17309 and #20952.
- **Alacritty.** Issue #910; arewesixelyet.com.
- **tmux.** `CHANGES` lines 1-12 (Kitty graphics, `--enable-images` flag); the `allow-passthrough` and doubled-ESC mechanism is documented on the tmux wiki and in third-party passthrough docs (tmux 3.3+).
- **zellij.** The 0.45.0 release body ("Zellij now implements the Kitty graphics protocol in addition to the existing Sixel support") and open issues #5530, #5626, #5811 and #5507.

### Q4. Detection

- **Query sequences (one batch, one read loop).** Kitty `a=q` plus an XTVERSION `CSI > q` plus `CSI 16t` plus OSC 11 plus DA1 (`CSI c`) as a sentinel.
  - ratatui-image (`src/picker.rs`, `src/picker/cap_parser/query.rs`) sends a similar batch, using DSR `CSI 5 n` as its sentinel and a 2000 ms timeout. It also sends iTerm2 `OSC 1337;ReportCellSize`.
  - iTerm2's `OSC 1337;Capabilities` / `TERM_FEATURES` returns feature codes `Sx` (sixel) and `F` (File/inline images). It is iTerm2-specific.
- **Per-terminal quirks.**
  - xterm.js answers XTVERSION (`InputHandler.ts:246`). With addon-image loaded, DA1 returns `ESC[?62;4;9;22c` (the 4 is sixel) (`ImageAddon.ts:289-294`).
  - iTerm2 answers `CSI 16t` in rounded points, not pixels (`documentation-escape-codes.html`). The Retina scale comes from `ReportCellSize=h;w;scale`.
  - Zellij can answer Kitty `a=q` with OK before host detection finishes (issue #5811).
  - Under ConPTY on Windows, APC replies never reach the program (issue #20952).
- **Environment variables (no I/O, but fallback only).**
  - VS Code sets `TERM_PROGRAM=vscode` (`terminalEnvironment.ts:65`).
  - iTerm2 sets `TERM_PROGRAM=iTerm.app` and `LC_TERMINAL=iTerm2`; the second is used by viuer and by iTerm2's own shell integration [partly secondary].
  - Variables can be stale inside tmux; ratatui-image notes this for `KITTY_WINDOW_ID`.
  - ratatui-image deliberately avoids Kitty on iTerm2, WezTerm, Konsole and contour, using each terminal's native path instead. Its comment "iTerm2 … has no unicode placeholders" predates iTerm2 3.7.10.
- **Pixel and cell size.**
  - Cell grid: Nushell's `term size` returns `columns` and `rows` only, no pixels.
  - `TIOCGWINSZ` `ws_xpixel`/`ws_ypixel`: iTerm2 fills them (`sources/Tasks/iTermTTYState.c:75-78`); the units, points versus pixels, are **[unverified]**.
  - VS Code: node-pty historically hardcoded 0 (`src/unix/pty.cc:406-407, 584-585`); xterm.js PR #5619 had to work around a zero ioctl for `kitten icat`. node-pty's `resize()` now takes an optional `pixelSize` (`typings/node-pty.d.ts:160-166`), and VS Code passes it through since the 2026-02-17 commit "Pass pixel dimension through terminal resize (#295820)" (`terminalProcess.ts:566-572`).
  - Fallbacks: `CSI 14t` / `CSI 16t`. The addon turns these reports on by default and Kitty's docs note that some terminals return 0.
- **Background color.**
  - OSC 11 queries are supported in iTerm2 and xterm.js (`InputHandler.ts:300-302`). Nushell's own docs show an OSC 10 / OSC 11 `term query` example.
  - Light/dark change notification: `DECSET 2031` and `CSI ? 996 n`. iTerm2 added them in 3.6.6 and 3.7.0; xterm.js master has `case 2031` and `case 996`.
- **Pitfalls.** Replies arrive on stdin, so raw mode and draining are required. Nushell's `term query` has no timeout (see Q9). Unknown queries on terminals that echo them can print junk.

### Q5. Interaction

- **Mouse.** SGR 1006 gives cell coordinates. SGR-Pixels (DECSET 1016) gives pixel coordinates, which is needed for hover over a plot.
  - iTerm2 supports 1016 since 3.5.0 (changelog "DEC(RE)SET 1016").
  - xterm.js master registers `case 1016` (`InputHandler.ts:2008`).
  - Nushell's `input listen --types [key mouse]` returns `{type: mouse, col, row, kind, modifiers}`, so it is cell-granular. Pixel-precise hover needs a plugin or raw-mode reader.
- **Keyboard.** iTerm2 supports the Kitty keyboard protocol (added 3.5.5beta1); xterm.js has a Kitty keyboard handler (`InputHandler.ts:261`).
- **Alternate screen versus inline region.**
  - iTerm2 3.7.10 keeps separate images for the main and alternate screens. xterm.js erases images on buffer switch.
  - Images drawn in an alternate screen disappear on exit, so an interactive session would need a final static render into the main screen.
  - Whether mouse-wheel scrolling conflicts with an inline interactive region was not verified.
- **Real tools doing interactive graphics.** `terminal-browser` (Chromium rendered via Kitty graphics with mouse and keyboard), mpv's terminal output, yazi, ranger, fzf and broot previews, notcurses, euporie (`euporie/core/graphics.py` has Sixel, iTerm and Kitty controls), neovim's `vim.ui.img` (0.12), chawan, and desktui.
- **What is given up versus a native window or browser.** The program owns all hit-testing and pixel-to-data mapping; every interaction re-renders and re-transmits a PNG; there is no GPU zoom or tooltips layer; scrollback fills with intermediate frames in an inline region; remote use is bandwidth-limited; and Windows ConPTY blocks Kitty replies.

### Q6. Live updates

- **Kitty.** Placing again with the same `(i, p)` replaces without flicker (spec). Re-transmitting to an existing id deletes the old image first. Practical pattern: transmit under a new id with `a=t`, place it at the same cell with `C=1`, then delete the old id (double-buffering). This is my inference from the spec text; I did not test it.
- **iTerm2 and sixel.** There are no ids, so replacement means moving the cursor up and re-emitting. Flicker and scrollback pollution under this approach are **[unverified]**.
- **Synchronized output.** DECSET 2026 is supported by iTerm2 (3.5.0) and xterm.js (`InputHandler.ts:2036`). Whether it also makes image placement atomic is **[unverified]**.
- **iTerm2 live-picture memory bug.** 3.7.8 fixed "Inline images drawn over by newer ones, as a program showing a live picture does, stayed in memory … gigabytes in minutes." That implies live inline-image updates were a real pattern.
- **Throughput.** From the measurement above, a PNG frame is about 68 KB of base64. A raw RGBA frame is about 6.8 MB, which is impractical through a pty host. Chunk sizes follow the 4096-byte spec limit.
- **Ghostty perf comment.** A Feb 2025 report in discussion #2496 says Kitty was about 3× slower than sixel for one mutt workload, "a known issue". Ghostty 1.4.0 claims large performance improvements, so this is likely outdated.

### Q7. Rust crates (crates.io, queried 2026-12-13)

| Crate | Latest | Protocols and notes |
|---|---|---|
| **viuer** 0.11.0 (Dec 9, 2025; master commit Dec 3, 2026) | Active | Kitty, iTerm2, sixel (feature-gated), half-blocks. **Kitty path sends raw RGBA** (`f=32`; a source TODO says PNG `f=100` is not used) via a local temp file (`t=t`) or remote chunks. Kitty is detected by `a=q`; iTerm2 by `TERM_PROGRAM`/`LC_TERMINAL` containing "iTerm" or "WezTerm". Windows is handled through crossterm's windows feature. |
| **ratatui-image** 12.0.0 (Dec 4, 2026); 13.0.0-rc.1 (Dec 12, 2026) | Very active | Kitty (Unicode placeholders only), iTerm2, sixel, half-blocks. Best detection of the lot: XTVERSION, DA1, cell size, optional background OSC, tmux passthrough, 2000 ms timeout. Tied to ratatui. |
| **icy_sixel** 0.7.0 (Sep 6, 2026) | Active | Pure-Rust sixel encoder and decoder |
| **sixel-rs** 0.5.1 (Dec 3, 2026) | Active | libsixel wrapper; non-Windows only |
| **kitty_image** 0.2.0 (Nov 3, 2026) | Small | LGPL-3.0, gitlab |
| **kitty-graphics-protocol** 0.1.3 (Feb 28, 2026) | Small | MIT, about 1,300 downloads |
| **imgcat** 0.1.3 (Sep 29, 2026) | Small | iTerm2 only |
| **viu** 1.6.1 (Dec 15, 2025) | Moderate | CLI built on viuer |

The Kitty and iTerm2 senders are short enough to hand-roll, as charton does (`src/terminal.rs:453-494`). Several maintained examples exist, but all three of viuer, ratatui-image and kitty_image carry assumptions that conflict with the two terminals Max uses (raw RGBA, placeholders, LGPL).

### Q8. Existing tools as evidence

- **kitten icat** (https://sw.kovidgoyal.net/kitty/kittens/icat/): talks to the tty and reads replies. It has `--place`, `--detect-support`, `--print-window-size` and `--transfer-mode`, and warns that multiplexers may not pass the protocol.
- **imgcat** (iTerm2 utility) and **wezterm imgcat**: both emit OSC 1337; WezTerm's also works in iTerm2.
- **timg** (v1.6.3, Sep 27, 2025): auto-detects Kitty, iTerm2 or sixel, else half and quarter blocks; has `--clear[=every]` for redraws and `--compress`.
- **chafa** (1.18.3, Sep 23, 2026): outputs sixels, Kitty, iTerm2 or Unicode mosaics.
- **matplotlib-backend-kitty** (last push 2023-09-08, 182 stars): renders with Agg and shells out to `kitten icat`. **itermplot** (last push 2023-06-06, 1,499 stars) does the same for iTerm2. Both are old but demonstrate the render-to-PNG pattern.
- **gnuplot 6.0:** `kittycairo` and `kittygd` terminals (Kitty protocol; `kittycairo` offers `anchor|scroll`), plus sixel terminals.
- **euporie** (2.10.4, Feb 23, 2026): Jupyter in the terminal with separate Sixel, iTerm and Kitty graphic controls.

### Q9. Nushell specifics

- **Tests on Nushell 0.117.0 (this Mac).**
  - A double-quoted string `"\e_Ga=T,f=100;AAAA\e\\X\e]1337;File=…\a"` as the final pipeline value is emitted byte-for-byte plus a trailing `\n`. The `\e` and `\a` escapes work (iTerm2's own `iterm2_shell_integration.nu` uses `\u{1B}`/`\u{07}` and notes `\e`/`\a` are accepted).
  - `print -n` is raw. `print --raw` of binary is raw. A bare `0x[…]` value prints a hexdump.
  - Inside a record or table cell, the escape string is **stripped**; my test cell rendered empty.
  - `$env.config.use_ansi_coloring = false` does not alter the pass-through.
  - Under a pty (macOS `script`), a 200,000-byte single-line string came through with no wrapping, newline insertion or truncation. This was tested under `script`, not in a real terminal app.
- **`term query`** (https://www.nushell.sh/commands/docs/term_query.html; `crates/nu-command/src/platform/term/term_query.rs:90-185`). It prints the query, enters raw mode, then blocks on `stdin.read_exact` one byte at a time until the terminator appears. There is no timeout; only a literal Ctrl-C byte (`0x03`) aborts it. It is therefore unsafe for probing unknown terminals.
- **`input listen`:** supports `focus`, `key`, `mouse`, `paste` and `resize` events, with `--timeout`.
- **Plugins** (https://www.nushell.sh/contributor-book/plugin_protocol_reference.html).
  - In stdio mode stdout carries the protocol and stderr is passed through. In LocalSocket mode stdin, stdout and stderr are not redirected, so a plugin can draw to and read from the terminal.
  - Version compatibility is strict: a plugin targeting 0.116 is refused by 0.117.
- **`display_output` hook:** runs for command output, including in scripts and `nu -c`. It could be used to render a chart value type.
- **Reedline prompt-position bug.** Issue #1237 (WezTerm 20240203 on Windows, iTerm2 protocol): after an image the prompt appeared at the image's right edge and later overlapped it. The thread says Reedline "has no way to learn the footprint of an image it did not write".
  - It was closed as not planned on 2026-12-03 and consolidated into open issue #1282.
  - It was reproduced without any plugin, using `wezterm imgcat`.
  - Whether iTerm2 or VS Code show it is **[unverified]**.
  - charton works around it by framing output as `CR payload (CR LF × rows) CR` and sending Kitty images with `C=1` (`src/terminal.rs:384-494`).
- **iTerm2 shell integration for Nushell exists.** `Resources/shell_integration/iterm2_shell_integration.nu` relies on Nushell's own OSC 133 prompt marks and adds OSC 7 and `SetUserVar`. iTerm2 3.7.10 also notes that images shown by a command run with shell integration no longer move into scrollback when the command moves the cursor up first.

## 4. Gaps and uncertainties

- **No hands-on terminal testing.** Nothing was rendered in iTerm2 or VS Code. Whether Reedline mis-places the prompt after an image in either of them is untested.
- **Secondary-only claims.** Terminal.app (no image support), Warp (Kitty + iTerm2), iTerm2's sixel start version (3.3.0) and Kitty's 320 MB quota rest on third-party aggregators or spec quotes.
- **Unverified items:**
  - iTerm2's exact XTVERSION reply (indirectly confirmed: ratatui-image checks the prefix `"iTerm2 "`).
  - Units of `ws_xpixel` in iTerm2.
  - Whether VS Code's xterm.js renders Kitty images crisply on Retina (its IIP path is documented as blurry at high DPI).
  - Whether kitty or Windows Terminal support OSC 1337.
  - Whether Zellij passes iTerm2 images.
  - Whether DECSET 2026 covers image placement atomically.
  - Whether crossterm's mouse capture includes 1016.
  - What flicker iTerm2 or sixel redraws produce in practice.
- **Conflicting sources.** terminfo.dev (2026-09-28) disagrees with other sources on VS Code (✗), Terminal.app (✓) and Alacritty's version. I discounted it.
- **Moving targets.** iTerm2 3.7.10 is two days old; WezTerm's behavior is from `main`, not a tagged release; tmux Kitty support exists only on `master`.

## 5. Sources

Specs and protocol docs
- https://sw.kovidgoyal.net/kitty/graphics-protocol/
- https://sw.kovidgoyal.net/kitty/kittens/icat/
- https://sw.kovidgoyal.net/kitty/changelog/
- https://iterm2.com/documentation-images.html
- https://iterm2.com/documentation-escape-codes.html
- https://iterm2.com/feature-reporting/
- https://iterm2.com/downloads.html (changelogs 3.5.5beta1, 3.5.0, 3.6.6, 3.7.0, 3.7.8, 3.7.9, 3.7.10)

Terminal sources
- https://github.com/gnachman/iTerm2/commit/4fe5b2173193b6c3e45234b6b2ab7a144a5cfa01
- https://github.com/gnachman/iTerm2/blob/master/sources/Tasks/iTermTTYState.c
- https://github.com/gnachman/iTerm2/blob/master/Resources/shell_integration/iterm2_shell_integration.nu
- https://code.visualstudio.com/docs/terminal/advanced
- https://code.visualstudio.com/updates/v1_110
- https://code.visualstudio.com/updates (1.150, Dec 9, 2026)
- https://github.com/microsoft/vscode/blob/main/src/vs/workbench/contrib/terminal/common/terminalConfiguration.ts
- https://github.com/microsoft/vscode/blob/main/src/vs/platform/terminal/node/terminalProcess.ts
- https://github.com/microsoft/vscode/blob/main/src/vs/workbench/contrib/terminal/common/terminalEnvironment.ts
- https://github.com/microsoft/node-pty
- https://github.com/xtermjs/xterm.js/blob/master/addons/addon-image/README.md
- https://github.com/xtermjs/xterm.js/blob/master/addons/addon-image/src/ImageAddon.ts
- https://github.com/xtermjs/xterm.js/blob/master/src/common/InputHandler.ts
- https://github.com/xtermjs/xterm.js/discussions/5683
- https://github.com/xtermjs/xterm.js/pull/5619
- https://github.com/xtermjs/xterm.js/issues/5592
- https://ghostty.org/docs/install/release-notes/1-4-0
- https://github.com/ghostty-org/ghostty/discussions/2496
- https://github.com/ghostty-org/ghostty/blob/main/src/terminal/osc/parsers/iterm2.zig
- https://wezterm.org/imgcat.html
- https://github.com/wezterm/wezterm/blob/main/docs/changelog.md
- https://github.com/wezterm/wezterm/blob/main/config/src/config.rs
- https://github.com/wezterm/wezterm/issues/986
- https://github.com/microsoft/terminal/issues/8389
- https://github.com/microsoft/terminal/issues/20952
- https://invent.kde.org/utilities/konsole/-/merge_requests/594
- https://github.com/alacritty/alacritty/issues/910
- https://github.com/warpdotdev/Warp/issues/4282
- https://github.com/warpdotdev/warp/issues/10020
- https://www.arewesixelyet.com/
- https://terminfo.dev/extensions/kitty-graphics-protocol (treated as unreliable)

Multiplexers
- https://github.com/tmux/tmux/blob/master/CHANGES
- https://github.com/zellij-org/zellij/releases/tag/v0.45.0
- https://github.com/zellij-org/zellij/issues/5811
- https://github.com/zellij-org/zellij/issues/5530
- https://github.com/zellij-org/zellij/issues/5626

Nushell
- https://www.nushell.sh/commands/docs/term_query.html
- https://www.nushell.sh/commands/docs/term_size.html
- https://www.nushell.sh/commands/docs/print.html
- https://www.nushell.sh/commands/docs/input_listen.html
- https://www.nushell.sh/contributor-book/plugin_protocol_reference.html
- https://github.com/nushell/nushell/blob/main/crates/nu-command/src/platform/term/term_query.rs
- https://github.com/nushell/reedline/issues/1237
- https://github.com/nushell/reedline/issues/1282

Crates and tools
- https://crates.io/crates/viuer
- https://crates.io/crates/ratatui-image
- https://crates.io/crates/icy_sixel
- https://crates.io/crates/sixel-rs
- https://crates.io/crates/kitty_image
- https://crates.io/crates/kitty-graphics-protocol
- https://github.com/atanunq/viuer (`src/printer/kitty.rs`, `src/printer/iterm.rs`)
- https://github.com/ratatui/ratatui-image (`src/picker.rs`, `src/picker/cap_parser/query.rs`)
- https://github.com/wangjiawen2013/charton (`charton-cli/src/inline.rs`, `src/terminal.rs`)
- https://github.com/hzeller/timg
- https://hpjansson.org/chafa/
- https://github.com/jktr/matplotlib-backend-kitty
- https://github.com/daleroberts/itermplot
- https://www.gnuplot.info/docs_6.0/loc21488.html (kittycairo)
- https://github.com/joouha/euporie

Third-party passthrough explainers, used only for the tmux wrapper mechanics
- https://brewedbits.dev/tip-tmux-allow-passthrough/
- https://github.com/cfoust/vtdn.dev/blob/main/docs/dcs/tmux-passthrough.mdx

Local measurements (this Mac, Nushell 0.117.0, VS Code 1.150.0 app bundle, iTerm2 3.7.9)
- Nushell escape-sequence passthrough tests (piped and under a pty).
- Synthetic 1600×800 chart payload sizes.
