# Tools

Development tools that are kept working. Run them from the repo root, inside
the dev shell (`nix develop`).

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
headless Google Chrome at Retina density. `src/capture.ts` feeds it raw
terminal output, saves a screenshot, and prints JSON with the cursor position
and any replies the terminal sent.

```nu
pnpm --dir tools/term-harness install   # once
pnpm --dir tools/term-harness check     # type-check, after editing the .ts
nu -c 'use tools/show-inline.nu; show-inline chart.png' | save -f out.bin
node tools/term-harness/src/capture.ts shot.png out.bin
node tools/term-harness/src/capture.ts --images-off shot.png out.bin
```

- Inputs are files of raw terminal output, fed in order; `-` reads stdin.
- `--cols` and `--rows` set the terminal size (default 100×30).
- `--images-off` matches VS Code's default, where
  `terminal.integrated.enableImages` is off.
- Text is drawn with xterm.js's DOM renderer, because headless Chrome draws no
  WebGL text. VS Code uses WebGL, but the image layer is the same.
- When VS Code updates xterm.js, update the pinned versions in `package.json`.
  VS Code's terminal reports its xterm.js version in reply to an XTVERSION
  query (`CSI > q`).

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
```

It needs macOS Screen Recording permission for the app that runs it (VS Code
has it), and briefly opens a window on screen. macOS can't capture windows
while the screen is locked, so it stops with an error instead.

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
capture.ts the same size.
