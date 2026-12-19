# Research: querying the terminal

Can `render` ask the terminal for its colors, cell size and image support
before drawing an inline chart, quickly and without losing keys typed in the
meantime? Max asked whether charts could use the terminal's own colors. Today
`render` never sends the terminal a query, a decision of the
[first release](../../rfc/2026-12-13-first-release/README.md#5-the-terminal),
so this tests what that would take. The code is in [spikes/](./spikes/).

Tested on macOS 27.2.1 (arm64) with Nushell 0.117.0, Rust 1.99.1 and Node
24.22.3 from the Nix dev shell, iTerm2 3.7.10, and the xterm.js build that
VS Code 1.150 ships (xterm.js 6.1.0-beta.337 with addon-image
0.10.0-beta.335), run in Google Chrome 158 through Playwright 1.66.0.

## Summary

- **Fast.** One batch of queries got every reply in 5–10 ms from xterm.js
  and 23–55 ms from iTerm2 (median 33 ms over 10 runs). A terminal that
  doesn't answer costs the whole timeout.
- **Works where `render` runs:** with stdin piped, and from Nushell's
  display hook, which is how chart values are shown. No reply leaked onto the
  screen, and Nushell's line editor, Reedline, kept working afterwards.
- **Light themes need it.** Today's inline text color has 1.5:1 contrast on
  VS Code's Light Modern background; the terminal's own foreground has 10.5:1.
- **The terminal's palette works for lines,** with a contrast check. On dark
  backgrounds its blue, yellow, red, cyan, green and magenta read about as
  well as today's colors. On a light one, yellow fails, as today's yellow
  does.
- **VS Code's images-off setting is detectable:** with images off, xterm.js
  doesn't answer the kitty graphics query.
- **Keys typed during a query are lost, unless `render` guards them.**
  Skipping the query when keys are waiting, and putting back keys read during
  it, lost nothing in either terminal.
- **On macOS, `poll()` doesn't work on `/dev/tty`:** it returns at once, so a
  loop around it spins. `select()` waits as it should.

## How the spike asks

[query-terminal](./spikes/query-terminal/src/main.rs) does what `render`
could do, and prints what came back as JSON:

1. Opens `/dev/tty`, so it works with stdin piped.
2. Turns off line buffering and echo (raw mode), with `TCSANOW`. `TCSAFLUSH`,
   the usual choice, throws away keys typed ahead.
3. Writes all the queries at once. OSC (operating system command) and CSI
   (control sequence introducer) are the two kinds of escape sequence used:
   - OSC 10 and OSC 11, the foreground and background colors;
   - OSC 4 for each of the 16 ANSI colors;
   - CSI 16 t, the cell size in pixels, and CSI 14 t, the window size;
   - a kitty graphics query (`a=q`), which a terminal that shows kitty images
     answers with `OK`;
   - DA1 (CSI c, primary device attributes) last. Nearly every terminal
     answers DA1, and terminals answer in order, so its reply means no more
     are coming.
4. Reads until the DA1 reply or a timeout, then restores the terminal.

[terminal-colorsaurus](https://docs.rs/terminal-colorsaurus/1.0.3), the Rust
crate bat, delta and atuin use to tell dark terminals from light, uses the
same DA1 sentinel, with a 1 s default timeout.

[xterm-live.ts](./spikes/xterm-live.ts) runs a command in a pseudo-terminal
connected live to xterm.js in headless Chrome, so the command gets the
replies VS Code would send. [tools/term-harness](../../../tools/README.md)
only plays back output that was already captured, so it can't answer.
xterm-live.ts can also type keys at set times.

## What came back

| | iTerm2 3.7.10 | xterm.js, images on | xterm.js, images off |
|---|---|---|---|
| Time to the DA1 reply | 23–55 ms | 5–10 ms | 6 ms |
| Foreground, background | `#c6c8c6`, `#292929` (Max's profile) | The theme's: `#ffffff`, `#1f1f1f` in the harness | Same |
| ANSI colors 0–15 | All 16 | All 16 | All 16 |
| Cell size | 8×16 points | 7×14 CSS pixels at font size 12 | Same |
| Kitty query | `OK` | `OK` | No reply |
| DA1 | `?64;1;2;4;6;17;18;21;22;52c` | `?62;4;9;22c` | `?1;2c` |

- **Nothing answering:** a pseudo-terminal with nothing behind it gave no
  replies, and the spike gave up at the timeout, 300 ms in that test.
- **Stdin piped,** as in `open x.csv | render linechart`: the same replies,
  read through `/dev/tty`.
- **Nushell's display hook,** which shows chart values: replies in 5.4 ms
  from xterm.js and 52–54 ms from iTerm2, with nothing stray. In xterm.js,
  Reedline's next cursor-position query was answered as usual.
- **Colors** come from the terminal's theme. In xterm.js the background was
  the harness theme's `#1f1f1f`, and the rest were xterm.js's defaults, as
  the harness sets only the background. VS Code passes its color theme to
  xterm.js. We didn't run the spike in VS Code itself.
- **Cell sizes** are in different units: points in iTerm2, CSS pixels in
  xterm.js, as the
  [earlier research](../2026-12-13-charts-in-nushell/README.md#what-we-tested-in-your-terminals)
  found.
- **Images off,** VS Code's default: xterm.js still answers DA1, with sixel
  (4) missing, but not the kitty query. So `render` could say "turn on
  `terminal.integrated.enableImages`" instead of drawing nothing.

Not tested: Terminal.app, where driving it from a script stopped at a macOS
permission prompt; kitty; VS Code itself; SSH; and Linux.

## Keys typed during a query

A query reads the terminal's input, which is also where your keys go. Each
case below typed into an interactive `nu -n` through xterm-live.ts while the
spike waited 1.5 s before querying, unless noted. `FIONREAD` asks the kernel
how many bytes of input are waiting to be read.

| Keys | No guard | Guarded |
|---|---|---|
| A whole line, `print typed-ahead` and Enter, before the query | Read as a stray reply and lost. The echo stayed on screen, but the command never ran. | Skipped: the line was waiting before raw mode (`FIONREAD` 18), so the spike didn't query, and the command ran. |
| Half a line, `print partial`, no Enter, before the query | Lost | Skipped: until raw mode, the kernel holds an unfinished line back and `FIONREAD` counts 0; raw mode releases its 13 bytes. Reedline kept `print partial`, and finishing the line ran `print partial more`. |
| Keys arriving while the replies come in (iTerm2) | Lost: iterm-capture typed the next command, `source …`, during a query, and it never ran. | Put back: the spike restored the terminal, then pushed the keys back as input with `TIOCSTI`. The command ran, and the queries after it saw keys waiting and skipped. |
| A whole line before the query, put back instead of skipped | – | Ran, but the line showed twice: once when typed, and again when pushed back. Skipping is better here. |

So the guard is: switch to raw mode, then skip the query if any keys are
waiting; afterwards, push back anything that wasn't a reply.
[iterm-capture.nu](../../../tools/README.md) types all its commands at once,
so the ones after a loop of queries arrive while it runs. Without the guard,
a loop of 10 lost two of the three commands typed after it; with it, a loop
of 20 lost none of four. `TIOCSTI` works on macOS; Linux 6.2 and later can
turn it off (`dev.tty.legacy_tiocsti`).

Two limits of the spike, found in review rather than tested:

- It takes any escape sequence for a reply, so keys whose codes are escape
  sequences, such as the arrows, would be lost if typed during a query.
- Its raw mode leaves signal keys on, so Ctrl-C during a query would stop it
  before it restores the terminal.

## Waiting on `/dev/tty` on macOS

The first spike waited with `poll()`. On macOS that returns at once for
`/dev/tty`, flagged `POLLNVAL`, so the loop spun: 6,782 times in 8 ms with
xterm.js, and 159,589 times in a 300 ms timeout with nothing answering.
`select()` waited as it should: once when nothing answered, and 22 times for
xterm.js's replies. terminal-colorsaurus
[notes the same](https://docs.rs/crate/terminal-colorsaurus/1.0.3/source/src/io/poll/macos.rs)
for kqueue, and uses `pselect()` on macOS.

## Colors

[palette-contrast.ts](./spikes/palette-contrast.ts) picks six line colors
from each palette: blue, yellow, red, cyan, green and magenta, following
Tableau 10's order of hues. It takes the bright variant when the normal one
has under 3:1 contrast with the background, the minimum WCAG asks of
graphics. It reports the lowest contrast and the closest pair, as distance in
OKLab, a color space where equal distances look about equally different;
larger is easier to tell apart. VS Code's palettes are its defaults, from
`terminalColorRegistry.ts`; its terminal background defaults to the panel's.

| Theme | Text contrast: terminal's, today's | Palette lines: lowest contrast, closest pair | Today's lines: lowest, closest |
|---|---|---|---|
| iTerm2, Max's profile (`#292929`) | 8.6:1, 9.4:1 | 3.4:1, 0.065 (blue, cyan) | 3.2:1, 0.082 (orange, yellow) |
| VS Code Dark Modern (`#181818`) | 11.1:1, 11.5:1 | 3.4:1, 0.152 (blue, cyan) | 3.9:1, 0.082 |
| VS Code Light Modern (`#f8f8f8`) | 10.5:1, **1.5:1** | 2.9:1 (yellow), 0.167 (yellow, green) | 2.1:1, 0.082 |

Today's lines are the first six of Tableau 10, and today's inline text is
`#d0d0d0`, drawn for a dark terminal. In Light Modern neither yellow reaches
3:1: the normal one, `#949800`, has 2.9:1, and the bright one, `#b5ba00`, is
lighter, with 2.0:1. Bright variants help on dark backgrounds and hurt on
light ones. Four of Tableau's six have under 3:1 there: orange 2.3:1, teal
2.2:1, yellow 2.1:1 and green 2.98:1, which the spike rounds to 3.0:1.

## Running the spikes

In the dev shell, from this folder:

```sh
cd spikes/query-terminal
CARGO_TARGET_DIR=/tmp/rp-tq-target cargo build --release
q=/tmp/rp-tq-target/release/query-terminal
$q                          # in iTerm2 or VS Code: prints the replies as JSON
cd ..
node xterm-live.ts -- $q    # the same, answered by xterm.js
node xterm-live.ts --images-off -- $q
# Type half a line into nu while the spike waits, then finish it
node xterm-live.ts --kill-after-ms 6000 --shot /tmp/ahead.png \
  --type "^$q --wait-ms 1500 --skip-if-pending --json /tmp/ahead.json\r" --type-at-ms 1500 \
  --type "print partial" --type-at-ms 2300 --type=" more\r" --type-at-ms 4500 -- nu -n
node palette-contrast.ts
```

xterm-live.ts uses tools/term-harness's page and Playwright, so run
`pnpm install` in tools/term-harness first. For iTerm2, type the same
commands into a window, or use [iterm-capture.nu](../../../tools/README.md).
