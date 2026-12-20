# RFC: Asking the terminal for its colors

**Status:** accepted, with lines in the terminal's colors. See
[Outcome](#outcome).

`render` draws inline charts in fixed colors made for a dark terminal, and
never asks the terminal anything. This RFC proposes asking it, just before
drawing, for its colors and whether it can show the image, and then drawing
in its colors. The [research](../../research/2026-12-18-terminal-queries/README.md)
tested this in iTerm2 and in xterm.js, the engine VS Code's terminal uses.

Accepting this RFC means:

1. Before drawing a chart inline, `render` sends the terminal one batch of
   queries: its foreground, background and 16 ANSI colors, whether it shows
   kitty images, and a last query that nearly every terminal answers. It
   waits at most 1 second. Keys typed in the meantime are put back as input;
   where they can't be, it doesn't ask.
2. Inline charts draw text in the terminal's foreground color, and the grid
   and axes in blends of it with the background. Lines use the terminal's own
   colors, unless they're too alike, weren't answered, or the chart needs
   more than six. Then they use Tableau 10, as today. Either way, a line too
   faint on the background is darkened, or lightened, until it can be seen.
3. `--theme dark` and `--theme light` still give today's fixed colors, and so
   does a terminal that doesn't answer. In Nushell, `--theme` now applies to
   inline charts too. Files are drawn as today.
4. In VS Code with images turned off, its default, `render` says which
   settings to check, and exits with 1, instead of drawing an image that
   doesn't show.
5. `RENDER_NO_QUERIES=1` turns the queries off.
6. This reverses the [first release's](../2026-12-13-first-release/README.md#5-the-terminal)
   decision that `render` "never queries the terminal", for inline charts.

One choice was left for Max: whether lines use the terminal's colors, or only
the text, grid and axes do. He chose the terminal's colors; see
[Line colors](#line-colors).

## Why

- **Light terminals.** Inline text is `#d0d0d0`, which has 1.5:1 contrast
  on the background of VS Code's Light Modern theme. The terminal's own
  foreground has 10.5:1. Today the fix is `--theme light` on every chart,
  which draws on a white box.
- **Charts that match.** Max asked whether charts could use the terminal's
  colors. Today they're the same in every theme.
- **VS Code's images setting.** VS Code shows no images until
  `terminal.integrated.enableImages` is turned on, so a first chart there
  shows nothing, with no hint why. The first release left detecting it for a
  later version, as it needs a query.

## Proposal

**When it asks.** Only for an inline chart, once the checks `render` makes
today have passed: stdout is a terminal known to show images. Never with
`--out` or `--explain`, from `to png` or `to svg`, or when output is
captured. Only when stdout is the same terminal as `/dev/tty`, and `render`
is in its foreground process group, so a job in the background doesn't stop
to read it. On macOS, and on Linux where keys can be put back (below); on
Windows it doesn't ask, and draws as today, which leaves room to add it
there later. `--theme` doesn't stop the queries, as the images check below
needs them.

**What it asks.** One write to `/dev/tty`, which works with stdin piped:

- OSC (operating system command) 10 and 11, the foreground and background;
- OSC 4 for each of the 16 ANSI colors;
- a kitty graphics query, which a terminal answers with `OK` if it shows
  kitty images;
- DA1 (primary device attributes) last. Nearly every terminal answers it, in
  order, so its reply means no more are coming.

It reads until the DA1 reply or 1 second, the timeout terminal-colorsaurus
also uses. Terminals that answered did so in 5–55 ms; the rest leaves room
for a slow remote connection. The research also asked for the cell size;
this RFC doesn't use it.

**Keys typed meanwhile.** The query reads the terminal's input, which is
where keys go, so `render` guards them as the research did, and more
strictly:

1. Switch to raw mode with `TCSANOW`, which keeps keys already typed. Raw
   mode here also turns off signal keys, so Ctrl-C arrives as a byte instead
   of stopping `render` with the terminal still in raw mode.
2. If any keys are waiting (`FIONREAD`), or it can't tell, restore the
   terminal and skip the queries. The chart is drawn as if the terminal
   hadn't answered.
3. Otherwise send the queries and read the replies, waiting with `select()`,
   as [`poll()` doesn't wait](../../research/2026-12-18-terminal-queries/README.md#waiting-on-devtty-on-macos)
   on `/dev/tty` on macOS.
4. Keep only replies to what was asked: OSC 10, 11 and 4, the kitty reply
   with the query's id, and DA1. A reply split across reads is joined, and
   OSC replies may end in either of their two terminators, BEL (`\x07`) or
   ST (`ESC \`). Everything else, including keys such as the arrows, whose
   codes look like replies, is kept to put back. The spike took any escape
   sequence for a reply.
5. Restore the terminal, on every path out, including errors and panics. If
   a kept byte is Ctrl-C, `render` exits as interrupted, without drawing or
   putting anything back, as Ctrl-C would have thrown away the typed keys
   too. Otherwise it puts back the kept bytes with `TIOCSTI`, as if typed
   again.

On Linux 6.2 and later, `TIOCSTI` can be turned off
(`dev.tty.legacy_tiocsti`). It's on by default, but some distributions turn
it off. Keys couldn't be put back then, so `render` reads that setting
first, and doesn't ask when it's off.

**Colors.** When the terminal answers with its foreground and background, an
inline chart's colors are:

| Part | From the terminal | Today |
|---|---|---|
| Background | Transparent | Transparent |
| Text, and warnings under the chart | The foreground | `#d0d0d0`, and `#808080` for warnings |
| Axes | Half foreground, half background | `#808080` |
| Grid | 15% foreground, 85% background | `#3a3a3a` |
| Lines | The palette, below | Tableau 10 |
| Good and bad states | The palette's green and red, below | Tableau's |
| Off and unknown states | 40% and 20% foreground, the rest background | Grays |

The blends are solid colors mixed from the two in sRGB, not transparency. On
VS Code's dark background, today's colors are about these blends. Warnings
move from the axes' color to the foreground's, as a half blend has only
about 2.7:1 contrast on a light background. When the terminal answers DA1
but not its foreground or background, the chart uses today's colors.

Lines take the palette's blue, yellow, red, cyan, green and magenta, in that
order, which follows Tableau 10's hues. Each uses the bright variant when the
normal one has under 3:1 contrast with the background, the least WCAG asks
of graphics. When both have under 3:1, as yellow does in VS Code's Light
Modern, the one with more has its OKLab lightness moved toward white or
black, whichever has more contrast with the background, until it has 3:1:
darkened on a light background, lightened on a dark one. Tableau 10 is used
instead, with the same adjustment, when:

- two of the colors are closer than 0.05 in OKLab, a color space where
  distance matches what we see. The closest pair measured was 0.065, and
  Tableau's closest is 0.082;
- the chart needs more than six colors: one for each series or measure that
  gets its own color;
- or the terminal didn't answer for a color the chart needs.

States in timelines and flame charts use the same six colors, with the same
adjustment: green for good, red for bad, and blue, yellow, cyan and magenta
for other values. They use Tableau 10 instead, as today, when lines would,
or when there are more than four other values. Off and unknown stay blends
either way.

**`--theme`.** `--theme dark` and `--theme light` still draw in today's fixed
colors, ignoring the terminal's. Help for `--theme` says the default is the
terminal's colors inline and light in files. In Nushell, a chart drawn
inline ignores `--theme` today: the chart value keeps `--height` but not the
theme, and `render show`, which draws it, always passes `dark`. The chart
value will keep the theme too, and `render show` passes one only when the
chart or its own `--theme` has one.

**Images off.** The kitty protocol's
[spec](https://sw.kovidgoyal.net/kitty/graphics-protocol/#querying-support-and-available-transmission-mediums)
says a terminal that answers DA1 but not the kitty query doesn't support
kitty images. Then, in VS Code, `render` says to turn on
`terminal.integrated.enableImages`: VS Code 1.150 shows images only with
that on and its GPU renderer in use, so it names
`terminal.integrated.gpuAcceleration` too. Elsewhere, it says the terminal
didn't answer that it shows images. That includes GNU screen started in VS
Code, which keeps `TERM_PROGRAM=vscode`, so `render` takes a `TERM`
starting with `screen` as not VS Code. Either way it suggests `--out`, and
exits with 1, as for other terminals it can't draw in. With no answer at
all, it draws, as today.

**Turning it off.** `RENDER_NO_QUERIES=1` skips the queries: charts use
today's colors, and the images-off check is skipped.

**Code.** The terminal I/O goes in `src/terminal/`, beside the image code,
and turns replies into colors and an images answer. Turning those into chart
colors goes in `src/draw/theme.rs`. `render --help` says inline charts use
the terminal's colors.

**Tests.** Reading replies, and choosing colors from them, are functions
without I/O. Tests feed them the replies recorded in the research, and
palettes that hit each rule above. The I/O takes the terminal as a file, so
`cargo test` can run it against a pseudo-terminal, with a thread playing the
terminal: replies split across reads or ending in BEL, no reply, a reply
after the timeout, keys typed before and during the query, arrow keys and
Ctrl-C. After each, the test checks the terminal's settings were restored
and which bytes were kept. CI runs them on macOS and Linux. Putting keys
back needs the terminal `render` was started in, so it's checked by hand:
with tools/iterm-capture.nu, and with the research's xterm-live.ts, which
answers queries as VS Code's terminal would and moves into
tools/term-harness.

## Line colors

Max chose between lines in the palette, as above, and Tableau 10
everywhere. He chose the palette.

| | The palette | Tableau 10 |
|---|---|---|
| Looks like the terminal | Yes | No |
| Lowest contrast on iTerm2, Max's profile | 3.4:1 | 3.2:1 |
| Closest pair on iTerm2, Max's profile | 0.065 (blue, cyan) | 0.082 (orange, yellow) |
| Darkened to reach 3:1 on Light Modern | Yellow, from 2.9:1 | Orange, teal, yellow and green, from as low as 2.1:1 |
| Same in every terminal | No | Yes |
| Code | Bright variants, the distance check, and falling back | Only the contrast adjustment, which both need |

With Tableau 10, the grid, text and axes still follow the terminal, states
use Tableau's green and red, as today, and the terminal isn't asked for its
palette.

**Recommended: the palette.** It's what Max asked for, and a theme's author
picks its colors to read on its background: on Light Modern, only yellow
needs darkening, against four of Tableau's six. The checks fall back to
Tableau where a palette doesn't work for lines. The costs are more code, and
a closest pair in Max's iTerm2 profile a little closer than Tableau's.

## Choosing a library

| | Our own | terminal-colorsaurus 1.0.3 | termbg 0.6.2 |
|---|---|---|---|
| Asks for | Everything above, at once | Foreground and background | Background |
| Round trips | One | One, plus ours for the rest | One, plus ours for the rest |
| Used by | – | bat, delta, atuin, about 5.4M downloads | Fewer; last release January 2025 |

terminal-colorsaurus is well tested, and works on macOS and Windows
Terminal. It uses the DA1 trick and a 1 second timeout, and skips terminals
known not to answer. But it asks only for two colors. `render` would still
need its own code for the palette and the kitty query, so the terminal would
be asked twice, with two chances to read a key meant for the shell.

**Recommended: our own code,** following terminal-colorsaurus where it
applies. The spike's I/O, with its flags and output, is about 150 lines. It
would use rustix, already compiled into `render` through terminal_size, for
raw mode and `FIONREAD`, and libc for `select()` and `TIOCSTI`. Those two
calls need `unsafe` blocks, the first in `render`.

## Alternatives

- **No queries.** Users of light terminals pass `--theme light`. The least
  code, but a light terminal's first chart is unreadable, and VS Code's
  images setting stays silent.
- **An opaque theme** that draws its own background, so it reads in any
  terminal without asking, as `--theme light` does today. But it's a box
  that doesn't match the terminal.
- **macOS's light or dark appearance,** from `defaults read -g
  AppleInterfaceStyle`. No terminal I/O, but a terminal's theme needn't
  follow it, and it gives light or dark, not colors.
- **A setting,** such as `RENDER_THEME=light`. Explicit, but it's one more
  thing to set, and doesn't follow a theme change.
- **Checking for images only when asked,** with a command such as
  `render doctor`. But the first chart in VS Code would still show nothing,
  and you'd have to know to ask.
- **Nushell's `term query`.** No new Rust, but it has no timeout, as the
  [earlier research](../../research/2026-12-13-charts-in-nushell/README.md)
  found, and callers outside Nushell, such as bash, can't use it.
- **Asking once and caching the answer,** for example per terminal session.
  Saves 5–55 ms a chart, but misses theme changes, such as VS Code following
  the system's appearance. It could come later.

## Costs

- 5–55 ms on each inline chart in the terminals tested, and up to 1 second
  in one that answers DA1 slowly or not at all.
- While keys typed ahead are waiting, `render` doesn't ask, so the chart is
  drawn in today's colors, and in VS Code with images off shows nothing, as
  today.
- Replies arriving after the timeout show up as text at the prompt.
- On Linux where `TIOCSTI` is turned off, `render` never asks, so charts use
  today's colors and the images check is skipped. Asking anyway when no keys
  are waiting would lose only keys typed during the 5–55 ms wait, and could
  come later.
- `unsafe` code, in two small blocks.
- The same chart looks different in each terminal, and some of a theme's
  colors are darkened to be seen.
- Not yet tested: kitty, VS Code itself rather than its engine, SSH, and
  Linux. Each needs a check when this is built.

## Later

- **Sharper charts at large font sizes.** iTerm2 reports its cell size in
  points, and `render` could draw at a higher resolution when cells are
  larger than the 8×16 it assumes. Untested.
- **Caching,** as above.
- **More colors from the palette.** Where the palette's six colors aren't
  enough, derive more from them instead of falling back to Tableau 10. Max
  asked for this if the palette proves too restrictive.

## Outcome

Accepted on 2026-12-19, with lines in the palette. Max: "Let's use the
terminal palette. If that ever becomes too restrictive, let's derive
additional colors from it."

The first version falls back to Tableau 10 as proposed: when a chart needs
more than six line colors or more than four other state values, or when two
of the palette's colors are too alike. When the terminal doesn't answer its
colors, the chart is drawn in the fixed dark theme. Deriving more colors from
the palette instead of falling back is listed under [Later](#later).

### As built

Built as proposed, except:

- `render` waits for replies with the terminal's own read timeout (`VMIN` 0
  and `VTIME` 1, so each read gives up after a tenth of a second) instead of
  `select()`. That leaves one `unsafe` block, for `TIOCSTI`. A terminal that
  never answers costs 1 second and no CPU.
- It doesn't ask when the terminal is already in raw mode, as when another
  program, or another `render`, is reading keys one at a time.
- On macOS, turning canonical mode back on sets `PENDIN`, so unread keys
  typed before `render` started, already echoed once, are echoed again on the
  line where the next program reads them. So `render` also looks for waiting
  keys before switching to raw mode, and leaves the terminal alone if a
  finished line is waiting: only an unfinished line, which only raw mode
  counts, is echoed again. It skips that first look while `PENDIN` is set:
  then counting the waiting keys echoes them again on macOS, while switching
  to raw mode clears `PENDIN` without echoing.
- In the Nushell module, `to png` and `to svg` also use the chart's
  `--theme` unless given their own, as `render show` does.
- [`tools/term-harness/src/live.ts`](../../../tools/README.md#term-harness)
  runs a command connected live to xterm.js, which answers the queries in VS
  Code's Dark Modern or Light Modern colors.

Checked in xterm.js with both themes and with images off, with keys typed
before and during the queries, with Ctrl-C, and through the Nushell display
hook.

Then checked in iTerm2 3.7.10 on macOS with Max's profile, using
[`tools/iterm-capture.nu`](../../../tools/README.md#iterm-capturenu): line
charts and timelines were drawn in its palette, both through the display hook
and running `render` directly, and no reply showed up as text. With keys typed
ahead, `render` didn't ask, and drew in the fixed dark colors. Of 58 lines a
script typed while `render` ran, 15 arrived during the queries and were put
back, and all 58 were read intact afterwards. `RENDER_NO_QUERIES=1` and
`--theme light` drew in fixed colors. Asking added a median of 39 ms to a
small chart: 52 ms against 13 ms, and 8–56 ms over 10 pairs of runs of the
release build. Two problems showed up. On AC power, a chart's colors look a
little different from the same colors in iTerm2's text, as
[ideas](../../ideas.md#known-problems) describes. And 4 lines typed during a
loop of 20 charts were echoed 10 to 14 times in all, until `render` looked for
waiting keys before switching to raw mode, as above: after that, 4 times, as
with `RENDER_NO_QUERIES=1`.

kitty, VS Code itself, SSH and Linux are still untested. If another program
kills `render` with a signal during the wait, the terminal is left in raw mode.
