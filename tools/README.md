# Tools

Development tools that are kept working. Run them from the repo root, inside
the dev shell (`nix develop`).

## check.nu

Runs the checks in CI's Test job, in order: formatting, spelling, clippy, that
`src/kit` uses nothing else in render-press, the Rust tests, the Nushell tests
and the TypeScript check. It stops at the first failure and exits 1; warm runs
take under 10 seconds.

```sh
nix develop -c nu tools/check.nu
```

## show-inline.nu

Displays a PNG inline in the terminal, with the kitty protocol (the default) or
iTerm2's OSC 1337. It's sized to `--cols` columns: by default the terminal's
width, at most 100.

```nu
use tools/show-inline.nu
show-inline chart.png
show-inline --protocol iterm2 --cols 80 chart.png
```

## term-harness

Shows terminal output as VS Code's terminal would draw it, without VS Code. A
page runs the xterm.js and image add-on versions that VS Code 1.150 ships, in
headless Google Chrome, by default at Retina density. `src/capture.ts` feeds
it raw terminal output, saves a screenshot, and prints JSON with the cursor
position and any replies the terminal sent.

```nu
pnpm install   # once, at the repo root
pnpm check     # type-check, after editing the .ts
nu -c 'use tools/show-inline.nu; show-inline chart.png' | save -f out.bin
node tools/term-harness/src/capture.ts shot.png out.bin
node tools/term-harness/src/capture.ts --images-off shot.png out.bin
```

- Inputs are files of raw terminal output, fed in order; `-` reads stdin.
- `--cols` and `--rows` set the terminal size (default 100×30).
- `--images-off` matches VS Code's default, where
  `terminal.integrated.enableImages` is off.
- `--sharp` draws at 1× density with a 24 px font, instead of 2× with VS
  Code's 12 px: the same layout, in a screenshot of nearly the same size. The
  image add-on draws in CSS pixels, so at 2× Chrome stretches its canvas and
  blurs the charts, as VS Code does on a Retina screen. Leave `--sharp` off to
  see what VS Code shows, and use it for screenshots people will look at, such
  as in a pull request.
- Text is drawn with xterm.js's DOM renderer, because headless Chrome draws no
  WebGL text. VS Code uses WebGL, but the image layer is the same.
- When VS Code updates xterm.js, update the pinned versions in the root
  `package.json`.
  VS Code's terminal reports its xterm.js version in reply to an XTVERSION
  query (`CSI > q`).

`src/live.ts` runs a command in a pseudo-terminal connected live to the page,
so the command's queries get the replies VS Code would send. When the command
exits, it prints JSON with the `exitCode`, the `replies` and the `screen`'s
text.

```nu
node tools/term-harness/src/live.ts --theme light-modern --shot /tmp/shot.png -- env TERM_PROGRAM=vscode render linechart data.csv
node tools/term-harness/src/live.ts --type-before-replies 'ls\r' -- bash -c 'TERM_PROGRAM=vscode render linechart data.csv; read line; echo "[$line]"'
```

- `--shot out.png` saves a screenshot once the command exits.
- `--theme dark-modern` or `--theme light-modern` gives the terminal VS
  Code's colors, which xterm.js answers color queries with. Without it, the
  terminal has xterm.js's default colors.
- `--type keys --type-at-ms N` types keys N milliseconds after the start
  (default 0); repeat both for more. `--type-before-replies keys` types them
  just before xterm.js's first reply, as if typed while the command waited
  for it. `\r` is Enter.
- `--cols`, `--rows`, `--images-off` and `--sharp` are as for `capture.ts`.
- `render` only draws in terminals it knows by `TERM_PROGRAM` or `TERM`, and
  the command gets the environment `live.ts` runs in, so set
  `TERM_PROGRAM=vscode` in the command, as above.

## iterm-capture.nu

Runs Nushell commands in a new iTerm2 window and screenshots just that window,
optionally again after resizing it. The window runs the same Nushell, with your
config, in the repo root, so each call must `use` any modules its commands
need. Returns `{screenshot, resized, text}`: the screenshot paths, and the
window's text, so a check can also look for stray output. The window is closed
even if something fails.

```nu
use tools/iterm-capture.nu
iterm-capture shot.png 'use tools/show-inline.nu' 'show-inline chart.png'
iterm-capture --resize 560,600 shot.png 'use tools/show-inline.nu' 'show-inline chart.png'
iterm-capture --one-by-one shot.png 'use ./render *' 'open data.csv | render linechart'
```

It needs macOS Screen Recording permission for the app that runs it (VS Code
has it), and briefly opens a window on screen. macOS can't capture windows
while the screen is locked, so it stops with an error instead.

By default it types every command at once, then a last line that prints its
done marker, so keys are waiting while each command runs. That tests keys typed
while `render` runs, but `render` doesn't ask the terminal for its colors while
keys are waiting, so charts are drawn in fixed dark colors. With
`--one-by-one`, it types each line only once the one before has finished, so
`render` asks. It knows a line has finished from a `pre_prompt` hook it adds,
so a command that replaces `$env.config.hooks.pre_prompt` makes it time out.
If your config already loads an installed `render` module, its display hook
stays when you `use ./render *`, so charts at the prompt go through the
installed module: pass `'$env.config.hooks.display_output = null'` as a command
before `'use ./render *'`.

For a picture that others will see, use `--clean`. The window skips your
Nushell config, has a plain `> ` prompt, runs the `render` on your `PATH` with
this checkout's module, and shows only the commands and what they print. The
screenshot includes the window's shadow, on a transparent background. The capture
fails if keys you typed got in too, or if another window was in front. `--size`
sets the window's size in points, and `--colors` changes the colors of that
window alone, by
[iTerm2's names](https://iterm2.com/documentation-escape-codes.html), including
`preset` for one of its presets:

```nu
iterm-capture --clean --size 900,500 --colors {preset: 'Tango Light'} shot.png '[1 3 2] | wrap n | render linechart'
```

## readme-pictures.nu

Builds `render`, redraws the pictures in the root `README.md`, and rewrites the
marked examples there, with their alt text. Run it after a change to how charts
look, or after editing the examples, which are in the script. Name some to redo
only those:

```sh
nix develop -c nu tools/readme-pictures.nu
nix develop -c nu tools/readme-pictures.nu barchart flamechart
```

The `terminal` example is an `iterm-capture.nu --clean` photo, so it needs
iTerm2, and uses iTerm2's default dark colors and your iTerm2 font. Don't type or
click while it's taken: iTerm2 comes to the front, so your keys would go to its
window. The others don't open a window, and each has a picture for light pages
and one for dark.

## repl.nu

Types commands into an interactive Nushell in a pseudo-terminal and saves
everything it printed, so term-harness can screenshot what a prompt session
looks like, such as a chart drawn by the display hook. The Nushell runs
without your config (`nu -n`), with `TERM_PROGRAM=vscode` by default.

```nu
nu tools/repl.nu /tmp/session.txt 'use render *' 'open data.csv | render linechart'
node tools/term-harness/src/capture.ts --rows 50 /tmp/shot.png /tmp/session.txt
```

Nothing answers the terminal's queries, so the prompt waits briefly for its
cursor-position replies; `--delay` (default 3 seconds) gives each command time
to finish. `--cols` and `--rows` set the terminal size (default 100×50); give
capture.ts the same size. For a session whose queries are answered, run
`nu -n` under `live.ts` instead. Type each command, and a last `exit\r`, with
its own `--type-at-ms`, spaced so that no keys are waiting when `render`
asks: if they are, it doesn't ask.
