# Report: libraries for src/kit/terminal/

A research agent's report, 2026-12-19, on whether crates could replace the terminal code in `src/kit/terminal/`. It read the code, crates.io, docs.rs and each crate's repository, and ran none of the crates. Paths like `query.rs:148-156` are in `src/kit/terminal/` at ace138a.

## Summary

No crate replaces `src/kit/terminal/query.rs`.

- **viuer 0.14.0:** poor fit. It's one call to draw an image, but it sends raw RGBA (11–24× our PNG sizes), probes with no timeout or typed-ahead guard, and adds about 20 crates.
- **ratatui-image 12.0.0 / 13.0.0-rc.3:** poor fit. Its Picker queries protocol and font size, but it's a ratatui widget library that draws kitty via Unicode placeholders, adds about 50 crates, and its default feature needs system libchafa.
- **kitty_image 0.2.0:** poor fit. It has no dependencies beyond `base64`, but it's LGPL-3.0 and its chunking looks off against the 4096-byte limit.
- **termimage 1.2.2:** poor fit. It draws ANSI text, not graphics protocols, on an old dependency stack.
- **icy_sixel 0.7.0:** sits beside `show()` as a new sixel path for the ideas list. It's pure Rust and well maintained, but it's lossy 256-colour output and adds about 15 crates.
- **terminal-colorsaurus 1.0.3:** doesn't replace our code; the RFC decision still holds. It does fg/bg in one round trip, but our OSC 4 palette and kitty query would be a second one. It also loses typed-ahead keys and leaves Ctrl-C live in raw mode.
- **termbg 0.6.2:** poor fit. It asks background only, needs stdin, stdout and stderr all to be terminals, and discards pending input.
- **xterm-query 0.6.1:** poor fit. It's a one-query-per-call primitive with no batching or sentinel, and the caller must enter raw mode.
- **terminal-trx 0.2.6:** poor fit on Unix, possibly useful under a future Windows path. It can't set `VMIN`/`VTIME`/`ISIG`, so our Ctrl-C and put-back logic would break.
- **xterm-color 1.0.2:** the only clean drop-in. It could replace our `color()`/`channel()` (about 30 lines) with one dependency-free crate.
- **termwiz 0.23.3:** poor fit. It probes XTVERSION and cell size only, with no timeout, and adds about 50 crates.
- **crossterm 0.29.0:** poor fit. It can't send or parse OSC or kitty replies. Its `window_size()` has pixel fields that its own docs call unreliable.
- **termina 0.4.0:** poor fit. It parses OSC 10–19 but not OSC 4, and kitty replies (APC) would be read as keystrokes.
- **terminal_size 0.4.4:** keep it. It's cols/rows only, and `rustix::termios::tcgetwinsize` (already a dependency) is the zero-cost way to get pixel fields.
- **Others:** terminal-light (luma only), mdcat (a markdown renderer) and rasterm (C++ sixel engine for Windows Terminal) are poor fits.

**Recommendation:** keep our own `query.rs` and `mod.rs`. Three small options:
- Swap in `xterm-color` for `color()`, only if you want fewer lines.
- Use `rustix::termios::tcgetwinsize`, or add `CSI 16 t` to the batch, if you pursue the "sharper charts" idea.
- Add `icy_sixel` plus the DA1 `4` attribute for Windows Terminal sixel; our `da1()` parser currently ignores attributes.

---

## Full report

All figures were fetched on 2026-12-19/20 from the crates.io API, docs.rs and GitHub. "90-day" means crates.io's `recent_downloads`.

**Method note:** "New crates" counts are my estimate. I walked crates.io dependency metadata for non-optional dependencies on unix targets and compared it with our `cargo tree` (99 unique packages from `cargo tree -e normal`). I did not run `cargo tree` on a scratch project. Treat the counts as ±5.

### Re-check of the prior decision (RFC "Choosing a library")

- **terminal-colorsaurus:** 1.0.3 (2025-12-28) is still the latest, and the 5.43M total downloads match the RFC. Since the research, 1.0.2 (2025-12-23) added "do not query if all standard I/O streams are redirected" (`tautropfli/terminal-colorsaurus` commits "fix-hang").
- **termbg:** 0.6.2 (2025-01-06) is still the latest. Its repo master has a crossterm 0.29 bump (2025-04-09) and a deps trim (`39d4af3`, 2025-03-03) that were never released.
- **Mechanism the RFC relied on:** `QueryOptions` is `#[non_exhaustive]` with only `timeout` (`terminal-colorsaurus/src/lib.rs:132-143`). `color_palette()` writes OSC 10, OSC 11 and DA1 (`xterm.rs:37-45`). It can't be asked for OSC 4 or the kitty query.
- **Conclusion:** unchanged. A crate would mean a second round trip, which is the RFC's reason.

### Requirements our code meets (the yardstick)

| # | Requirement | Where in our code |
|---|---|---|
| R1 | One batch: OSC 10/11, OSC 4 ×16, kitty query, DA1 sentinel | `query.rs:148-156` |
| R2 | Read from `/dev/tty` with `VMIN=0`/`VTIME=1`, no poll | `query.rs:90-91` |
| R3 | Only when foreground and stdout is the tty | `query.rs:41-50` |
| R4 | Skip if keys are waiting (`FIONREAD`, with the macOS `PENDIN` rule) | `query.rs:65-80` |
| R5 | Put typed keys back with `TIOCSTI` | `query.rs:140-143` |
| R6 | Ctrl-C handled (`ISIG` off, byte seen); skip if already raw | `query.rs:81, 69` |
| R7 | Kitty APC `i=31` reply parsed (images off in VS Code) | `query.rs:279-294` |
| R8 | Direct placement `a=T,f=100,q=2,c=` of the existing PNG | `mod.rs:163-180` |

### Matrix

| Crate | Version / date | 90-day dl | License | New crates (est.) | R1 | R2/R3 | R4/R5 | R6 | R7 | R8 |
|---|---|---|---|---|---|---|---|---|---|---|
| terminal-colorsaurus | 1.0.3 / 2025-12-28 | 1.54M | MIT OR Apache-2.0 | ~4 | fg/bg only | timeout and macOS `pselect`; no pgrp check | no / no | no (`ISIG` stays on) | no | n/a |
| termbg | 0.6.2 / 2025-01-06 | 74k | MIT OR Apache-2.0 | ~25–30 | bg only | needs 3 ttys | clears pending input | no | no | n/a |
| xterm-query | 0.6.1 / 2026-08-23 | 337k | MIT | ~4–5 | one OSC per call | `select` on macOS | no / no | caller's job | no | n/a |
| terminal-trx | 0.2.6 / 2025-12-23 | 1.53M | MIT OR Apache-2.0 | 1 | tty handle only | `ICANON\|ECHO` only | no / no | no | no | n/a |
| termina | 0.4.0 / 2026-08-31 | 15.1M | MIT OR MPL-2.0 | ~6 | OSC 10–19 only | event reader | no / no | n/a | no | n/a |
| termwiz | 0.23.3 / 2025-03-20 | 18.8M | MIT | ~50 | XTVERSION and cell size | blocking, no timeout | no / no | n/a | no | n/a |
| crossterm | 0.29.0 / 2025-04-05 | 68.8M | MIT | ~9 | none | n/a | no / no | n/a | no | n/a |
| viuer | 0.14.0 / 2026-12-18 | 730k | MIT | ~20 | separate probes | no timeout | no / no | no | partial | raw RGBA |
| ratatui-image | 12.0.0 / 2026-12-04; 13.0.0-rc.3 / 2026-12-19 | 1.10M | MIT | ~50 | yes, a different set | `poll`, 2 s | no / no | no | yes | placeholders |
| kitty_image | 0.2.0 / 2026-11-03 | 3.8k | **LGPL-3.0** | ~0 | n/a | n/a | n/a | n/a | n/a | builder |
| icy_sixel | 0.7.0 / 2026-09-06 | 1.39M | MIT OR Apache-2.0 | ~15 | n/a | n/a | n/a | n/a | n/a | sixel only |

### Image crates

#### viuer 0.14.0 (poor fit)

- **Health:** MIT, MSRV 1.80, 12 open issues, last commit 2026-12-20. It shipped 0.12, 0.13 and 0.14 on 2026-12-16 to 12-18 with renames and a new `Config::protocol` field ([releases](https://github.com/atanunq/viuer/releases)), so it is churning.
- **Weight:** `image` (png only), `console`, `tempfile`, `termcolor`, `ansi_colours`, `crossterm` (no default features, so no mio) and `icy_sixel` by default (`viuer/Cargo.toml`). About 20 new crates.
- **What it would replace:** `show()` (`mod.rs:163-180`) and part of `fit()`.
- **Raw RGBA, not PNG.** The kitty path converts to RGBA and sends `f=32,a=T,t=d,q=2,...,c=,r=` (`viuer/src/printer/kitty.rs:246, 287, 304`). It has a "TODO: try compression" at line 280. On our own sample charts raw RGBA is 11–24× the PNG: for example 1000×787 is 186,560 B as PNG and 3,148,000 B as RGBA (`docs/research/2026-12-13-linechart-prototype/vscode-daily-users.png`).
  - **Behavior change:** the largest effect is over SSH.
  - **Code change:** we'd have to hand it a `DynamicImage`, either decoding our PNG (adds the `image` crate) or building one from the resvg pixmap.
- **Protocol choice.** `resolved_protocol` tries Sixel, then iTerm, then Kitty (`viuer/src/config.rs:58-70`). `absolute_offset` defaults to `true`, which moves the cursor to the top-left (`config.rs:83`). Forcing `Config::protocol = Some(Kitty)` skips detection, but then viuer adds nothing over our 15 lines.
- **Probes.**
  - **Detection:** it needs up to three separate probes, each in its own raw mode: DA1 for sixel, the kitty query plus DA1, then a kitty file-transfer test plus DSR (`printer/sixel_util.rs`, `kitty.rs:98-230`).
  - **Reading:** every reply loop is `while let Ok(key) = stdin.read_key()` with no timeout (`kitty.rs:141, 174, 219`). Issue #92 reports an infinite loop when the reply is eaten by another reader.
  - **Missing guards:** it has no foreground-group check, no `FIONREAD` guard and no put-back. Raw mode is crossterm's `enable_raw_mode` (`read_key.rs:9`).
- **Sizing:** it uses crossterm's `window_size()` pixels with a 2:1 fallback (`printer/mod.rs:178-203`).
- **Verdict:** doesn't replace our code. It's a candidate for the sixel/iTerm path only if we accept the dependency and probe costs.

#### ratatui-image 12.0.0 / 13.0.0-rc.3 (poor fit)

- **Health:** MIT, MSRV 1.86, 5 open issues, last commit 2026-12-19. 13.0.0-rc.3 came out the same day.
- **Weight:** `ratatui` 0.30 (no default features), `image` (png, but the default feature `image-defaults` turns on all of `image`'s defaults), `icy_sixel(_indexed)`, `rand`, `flate2`, `self_cell`, `base64-simd`, `thiserror`, and `rustix` (0.38 in 12.0.0, which duplicates our 1.x; 1.1.6 in the rc). About 50 new crates.
- **Default feature `chafa-dyn`:** this is in both versions' feature lists. In the rc source `build.rs` panics unless `libchafa` ≥ 1.8.0 is found via pkg-config (`build.rs:1-12`). You'd need `default-features = false`. I did not read 12.0.0's `build.rs`.
- **What the Picker queries.** One batch (`cap_parser/query.rs:195-274`):
  - kitty query, optional compression probe and shared-memory probe;
  - DA1, DA2 (tmux detection) and XTVERSION;
  - `CSI 16 t` and iTerm2 `ReportCellSize`;
  - optional OSC 11, plus `extra_queries`;
  - DSR sentinel (`CSI 5 n`).
- **I/O:**
  - **Timeout:** default 2000 ms (`picker.rs:84`).
  - **Raw mode:** `ICANON` and `ECHO` only, `TCSADRAIN` (`picker.rs:572-581`).
  - **Waiting:** `poll()` (`picker.rs:916-939`). Anything other than `POLLIN` or `POLLIN|POLLHUP` becomes `NoStdinResponse`. By our research, macOS `poll()` on `/dev/tty` returns `POLLNVAL` at once, so `stdio_dev_tty()` would likely end as no answer. This is inferred, not run.
  - **Missing guards:** no `FIONREAD`, no put-back, no foreground check, and `ISIG` stays on.
- **Not a drop-in for our batch.** `terminal_background_color_osc` adds OSC 11 only. Our OSC 10 and OSC 4 would go through `extra_queries`, and their replies come back as raw `Unhandled` bytes "that could also include any other unrelated input" (`query.rs:20-35`). We'd still write the OSC parser and the key guards.
- **Drawing:** kitty uses Unicode placeholders (U+10EEEE, `protocol/kitty.rs:1-6, 52`), not `a=T` direct placement. A non-TUI program must render into a ratatui `Buffer` and translate cells to escapes by hand, as its own `examples/dump.rs` does.
- **Behavior change:** it blacklists kitty in iTerm2 by XTVERSION and chooses protocols itself. I could not confirm how VS Code's xterm.js handles placeholders.
- **Useful as reference, not as a dependency.** Its notes on iTerm2 cell size (points with a scale factor) and tmux/XTVERSION quirks bear on the "sharper charts" idea. See `picker.rs` (`fontsize_from_points`, `font_size_fallback`).

#### kitty_image 0.2.0 (poor fit)

- **Health:** LGPL-3.0, GitLab `john_t/kitty-images`, 1 star, dependency on `base64` 0.23 only. About 3.8k 90-day downloads.
- **Evidence it's immature:** `send_chunked` uses `chunks(3096)` raw bytes, which is 4128 base64 characters and over the spec's 4096 limit. The first chunk's `m` flag uses `<=` while later ones use `<` (docs.rs source, `lib.rs` lines ~1056-1095). That looks like an off-by-one for exact multiples; this is my reading, not a run.
- **Verdict:** no gain over our 15 lines, plus LGPL friction for an MIT project.

#### termimage 1.2.2 (poor fit)

"Display images in your terminal, kind of": text-based, no graphics protocol. Last release 2025-05-03, 913 90-day downloads, depends on `clap` 2 and `term_size` 0.3.

#### icy_sixel 0.7.0 (sits beside; adds capability)

- **Health:** MIT OR Apache-2.0, 1.39M 90-day downloads, 0 open issues, last commit 2026-09-06, pure Rust. It is the sixel engine behind viuer and ratatui-image. Wu quantization plus Floyd–Steinberg dithering. About 15 new crates (`quantette`, `palette`, `wide`, `bitvec`, …).
- **API:** `SixelImage::try_from_rgba(rgba, w, h)?.encode()` ([README](https://github.com/mkrueger/icy_sixel)). We can feed it the resvg pixmap with no PNG decode.
- **Windows Terminal:** it supports sixel from 1.22 ([release notes](https://devblogs.microsoft.com/commandline/windows-terminal-preview-1-22-release/)).
- **What it can't do for us:** it doesn't detect support. DA1 attribute `4` already arrives in our sentinel reply, but `da1()` (`query.rs:296-317`) discards it. Our query code is Unix-only (`mod.rs:10-17`), so Windows detection would need env (such as `WT_SESSION`) or a separate Windows path.
- **Behavior change:** sixel is lossy (256 colours), so antialiased text would look different from the PNG path.

#### Others

- **rasterm 1.2.0:** a Windows-Terminal-only C++ sixel/framebuffer engine with Rust bindings, 47 downloads, created 2026-08. Poor fit.
- **mdcat / pulldown-cmark-mdcat 2.21.0:** a markdown renderer pulling `syntect`, `resvg` and `image`. Poor fit.

### Terminal query crates

#### terminal-colorsaurus 1.0.3 (beside at best)

- **Health:** MIT OR Apache-2.0, MSRV 1.74. Last release 2025-12-28; last repo commit 2026-05-06 (docs); 5 open issues, the oldest from 2024. Deps: `mio` (os-ext), `terminal-trx`, `xterm-color`, `memchr`, `cfg-if`, `libc` (macOS), `windows-sys`. About 4 new crates.
- **Why not:** described in the Re-check section above. It would replace our fg/bg part, `color()` and the read loop.
- **Silent skips:** it returns "unsupported" for `TERM` unset, `dumb`, `screen*` and `Eterm` (`quirks.rs`), and when no stdio stream is connected to the tty.
- **Behavior changes versus ours:**
  - **Round trips:** two.
  - **Typed-ahead keys:** they are read into the reply buffer by `read_until(ESC, …)`, then `parse_response` fails and the bytes are gone (`xterm.rs:134-152`).
  - **Raw mode:** `ICANON|ECHO` only (via terminal-trx), so Ctrl-C kills the process with raw mode still set.
  - **Foreground check:** none found in `xterm.rs:98-130`.
- **Platforms:** macOS uses `pselect` for the `/dev/tty` poll problem (`io/poll/macos.rs`). Windows works from Windows Terminal 1.22.

#### termbg 0.6.2 (poor fit)

- **Health:** last release 2025-01-06; 74k 90-day downloads; 10 open issues.
- **Dependencies:** the published 0.6.2 manifest lists `mockall` and `simplelog` as normal dependencies on crates.io, which pulls `time` and `predicates` (about 25–30 new crates). Master has them as dev-dependencies, but that is unreleased.
- **Behavior:**
  - **Terminals required:** `from_xterm` returns `Unsupported` unless stdin, stdout and stderr are all terminals (`src/lib.rs:247-252`), so `open x.csv | render …` gets nothing.
  - **Query channel:** it writes the query to stderr (`lib.rs:297`).
  - **Typed-ahead keys:** `clear_stdin()` (`lib.rs:447-455`) polls and discards pending input.
  - **Scope:** background only.

#### xterm-query 0.6.1 (poor fit)

- **Health:** MIT, Canop, 337k 90-day downloads, 0 issues, 7 stars. Added a Windows backend in 2026-06. Deps `nix` 0.31 and `thiserror`, about 4–5 new crates.
- **What it is:** `query_osc` writes one query to stdout plus a DSR fence, then reads `/dev/tty` into a 100-byte buffer (`src/lib.rs:40-60, 167-201`). The docs say the terminal must already be in raw mode.
- **Why not:** getting our 18 OSC replies through it would mean 18 round trips or the raw `query_buffer`, which is our loop again. At most it replaces our `VMIN`/`VTIME` reads with `select`.

#### terminal-trx 0.2.6 (poor on Unix; maybe under a Windows path)

- **Health:** MIT OR Apache-2.0, 1.53M 90-day downloads, 0 issues, deps `cfg-if`, `libc`, `windows-sys`.
- **What it gives:** `terminal()` picks stderr, then stdin, then stdout, then `/dev/tty` (`src/unix.rs:18-22`), reports `has_connected_stdio_stream`, and has a raw-mode guard that is `ICANON|ECHO` via `TCSADRAIN` (`src/unix/attr.rs:17-29`).
- **Why not on Unix:** we need `VMIN`/`VTIME`/`ISIG`/`IXON`/`IEXTEN`, and it has no hook to set them.
- **Windows:** it would give `CONIN$`/`CONOUT$` plus colorsaurus for fg/bg on Windows Terminal 1.22 and later, but kitty graphics isn't supported there.

#### xterm-color 1.0.2 (marginal drop-in)

Dependency-free parser: `Color::parse(&[u8])` for `rgb:`, `rgba:` and `#` forms, with 1–4 hex digits and 16-bit channels (`crates/xterm-color/src/lib.rs`). It could replace our `color()`/`channel()` (`query.rs:337-370`) and their tests. Check its handling against our test that rejects `rgb:+f/0/0` and the rounding to 8-bit before adopting it.

#### termina 0.4.0 (poor fit)

- **Health:** MIT OR MPL-2.0, 15.1M 90-day downloads, 9 open issues, last release 2026-08-31, deps `bitflags`, `parking_lot`, `rustix`, `signal-hook`. About 6 new crates.
- **Why not:**
  - **Parser:** `parse_osc` handles OSC 10–19 dynamic colours only, with a comment that OSC 4 "could be expanded" (`src/parse.rs:340-366`).
  - **APC:** the escape dispatch has `]` and `P` branches but none for `_` (`parse.rs:~189-190`). The kitty reply would fall into the Alt-key fallback and surface as keys. This is my reading, not a run.
  - **Reader:** its reader registers a `SIGWINCH` self-pipe (`src/event/source/unix.rs:54`), a global side effect.
  - **Put-back:** no.
- **Good as a model:** `examples/detect-features.rs` shows the DA1-sentinel pattern.

#### termwiz 0.23.3 (poor fit)

- **Health:** MIT, last release 2025-03-20 (21 months ago), though the wezterm repo is active.
- **What it probes:** `ProbeCapabilities::{xt_version, outer_xt_version, screen_size}` only (`termwiz/src/caps/probed.rs:77-190`). It reads one byte at a time with no timeout (lines 106, 180) and sleeps 100 ms on tmux and Windows.
- **OSC 10/4 and the kitty query:** not probed. About 50 new crates (`pest`, `fancy-regex`, `phf`, `sha2`, `terminfo`, `nix` 0.29, `termios`, `signal-hook`, `wezterm-*`).

#### crossterm 0.29.0 (poor fit)

- **Health:** MIT, 68.8M 90-day downloads, 285 open issues. Last release 2025-04-05, but master is active (2026-12-11), including `fix!: remove the implicit filedescriptor feature`.
- **Why not:**
  - **Replies:** its Unix event parser (`src/event/sys/unix/parse.rs`) has no OSC or APC handling I could find.
  - **Probing:** its one probe is `supports_keyboard_enhancement`, which sends `CSI ?u` plus DA1.
  - **Weight:** default features pull `mio`, `signal-hook` and `parking_lot`, about 9 new crates.
- **Sizing:** `window_size()` is covered below.

#### terminal-light 1.9.1 (poor fit)

Canop's crate, built on xterm-query and crossterm. It reports light or dark luma only.

### Sizing

- **terminal_size 0.4.4:**
  - **Health:** MIT OR Apache-2.0, 61.8M 90-day downloads, last release 2026-03-23, last commit 2026-12-08.
  - **Behavior:** it returns cols/rows only: `unix.rs:32-35` reads `ws_row` and `ws_col` and drops the pixel fields. It already depends on `rustix`'s `termios` feature, which we have. Keep it for Windows.
- **Pixel size options:**

| Option | New dependency | Evidence on reliability |
|---|---|---|
| `rustix::termios::tcgetwinsize` → `Winsize{ws_xpixel, ws_ypixel}` | none | crossterm's docs say pixel fields "may not be reliably implemented or default to 0" and aren't implemented on Windows; ratatui-image's code says there's "no way to get the font-size from ioctl / tcgetattr with enough reliability" (`picker.rs:292`). Untested in iTerm2 and VS Code. |
| `crossterm::terminal::window_size()` | ~9 | same ioctl underneath (`sys/unix.rs:27-39, 46-47`) |
| `CSI 16 t` in our batch | none | tested in the research: iTerm2 8×16 in points, xterm.js 7×14 in CSS px, so units differ |
| ratatui-image Picker | ~50 | handles the iTerm2 points-to-pixels scale |

### Recommendation

1. **Keep `src/kit/terminal/` as it is.** No candidate batches the four reply types, skips when keys are waiting or when not in the foreground, and puts keys back. The closest, terminal-colorsaurus, still leaves OSC 4 and the kitty query to us.
2. **Optional small wins:**
   - **`xterm-color`:** one crate for about 30 fewer lines. Marginal, and not needed.
   - **Pixel size:** try `tcgetwinsize` first (no dependency), then `CSI 16 t`, if you pursue the "sharper charts" idea. A first check is to print `ws_xpixel`/`ws_ypixel` in iTerm2 and VS Code.
   - **Sixel:** add `icy_sixel` and parse DA1 `4` for Windows Terminal. Expect about 15 new crates and lossy output.
3. **Revisit** terminal-trx plus terminal-colorsaurus only if a Windows query path is wanted. That yields fg/bg only.

### Gaps and uncertainties

- Dependency counts are estimates from crates.io metadata, not `cargo tree`.
- I did not run any candidate. The claims about macOS `poll` on `/dev/tty` (ratatui-image), kitty placeholders in VS Code, APC reply parsing in termina, and the `kitty_image` chunk off-by-one are from reading source and the existing research. The sandbox had no controlling tty to test.
- I read `ratatui-image`'s `build.rs` at the 13.0.0-rc.3 source only.
- I did not read the full 12.0.0 source.
- Whether `ws_xpixel`/`ws_ypixel` are filled in iTerm2 and VS Code is unverified.

Sources (all fetched 2026-12-19/20; HEAD SHAs at fetch time): [viuer](https://github.com/atanunq/viuer) @3553df535d, [ratatui-image](https://github.com/ratatui/ratatui-image) @3d588381a4, [terminal-colorsaurus](https://github.com/tautropfli/terminal-colorsaurus) @33e94ec57c, [terminal-trx](https://github.com/tautropfli/terminal-trx) @1df3c8963c, [termbg](https://github.com/dalance/termbg) @20854fb69e, [xterm-query](https://github.com/Canop/xterm-query) @05e3e116d2, [termina](https://github.com/helix-editor/termina) @7be7389fd3, [crossterm](https://github.com/crossterm-rs/crossterm) @cbffe2e24f, [terminal-size](https://github.com/eminence/terminal-size) @330a2dc19e, [icy_sixel](https://github.com/mkrueger/icy_sixel) @18a36d36c1, [termwiz](https://github.com/wezterm/wezterm/tree/main/termwiz) @e832d45d26, [kitty_image docs](https://docs.rs/kitty_image/0.2.0/kitty_image/), [crates.io API](https://crates.io/data-access).