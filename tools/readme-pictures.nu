# Redraws the pictures in README.md, and writes its examples and alt text.
#
#   nix develop -c nu tools/readme-pictures.nu            # all of them
#   nix develop -c nu tools/readme-pictures.nu barchart   # only this one
#
# To change an example, edit it below, with its alt text, and run this. Each
# goes in README.md between `<!-- example: name -->` and `<!-- /example -->`.
#
# An example with a `window` size gets a photo of a real iTerm2 window, by
# iterm-capture.nu. That needs a Mac, unlocked, and the window takes the keyboard
# for a few seconds, so don't type. The others get a code block, then the chart
# it draws, as a picture for light pages and one for dark.

use iterm-capture.nu

const ROOT = path self | path dirname | path dirname
const PICTURES = "docs/pictures"
const END = "<!-- /example -->"

# `alt` says what the chart shows. A photo's alt text also gives the command.
# Commands are for Nushell, unless `shell` says bash.
const EXAMPLES = [
  {
    name: terminal
    window: "900,488"
    command: "http get https://api.npmjs.org/downloads/range/2026-10-01:2026-12-15/esbuild,vite,webpack
| values | flatten | flatten
| render linechart"
    alt: "a line chart of daily npm downloads of esbuild, vite and webpack, from October to mid-December 2026. Each line dips every weekend. On weekdays, esbuild rises from about 60 to 80 million, vite from 40 to 54 million, and webpack from 12 to 14 million."
  }
  {
    name: barchart
    command: "[[endpoint p50 p99];
  [/login 120ms 480ms]
  [/search 310ms 1.9sec]
  [/export 650ms 4.2sec]
] | render barchart"
    alt: "A bar chart with two bars for each endpoint, p50 and p99, on an axis in seconds: 0.12 and 0.48 for /login, 0.31 and 1.9 for /search, and 0.65 and 4.2 for /export."
  }
  {
    name: flamechart
    shell: bash
    command: "render flamechart <<END
path,start,end,result
release,0s,56s,failed
release/build,0s,21s,ok
release/test,21s,44s,ok
release/test/browser,30s,43s,ok
release/deploy,44s,56s,failed
END"
    alt: "A flame chart of a 56-second release. Under the release's bar are build, test and deploy, one after another, and under test is browser. Release and deploy are red, for failed, and the rest are green, for ok."
  }
]

# This preset has the dark colors of iTerm2's default profile. Photos are dark on
# light pages too, as Nushell's commands are bright cyan, hard to read on white.
const COLORS = {preset: "Smoooooth"}

# Draws the example's pictures, and returns what goes in the README.
def draw [example: record]: nothing -> string {
  let file = $PICTURES | path join $example.name
  if "window" in $example {
    photograph $example $"($file).png"
    let command = $example.command | str replace --all "\n" " "
    let alt = escape-alt $"A terminal window. Under the command `($command)` is ($example.alt)"
    return $"<img src=\"($file).png\" alt=\"($alt)\">"
  }
  let shell = $example.shell? | default "nushell"
  for theme in [light dark] {
    let png = $"($file)-($theme).png"
    if $shell == "bash" {
      ^bash -c $"render\(\) { command render \"$@\" --theme ($theme) --out ($png); }\n($example.command)"
    } else {
      ^$nu.current-exe -n -c $"use ./render *; ($example.command) --theme ($theme) | save -f ($png)"
    }
  }
  $"```($shell)
($example.command)
```

<picture>
  <source media=\"\(prefers-color-scheme: dark\)\" srcset=\"($file)-dark.png\">
  <img src=\"($file)-light.png\" alt=\"(escape-alt $example.alt)\">
</picture>"
}

def escape-alt [alt: string] {
  $alt | str replace --all "&" "&amp;" | str replace --all '"' "&quot;"
}

def photograph [example: record, png: string] {
  let text = iterm-capture --clean --size $example.window --colors $COLORS $png $example.command | get text
  if "Error:" in $text { error make {msg: $"($example.name) failed:\n($text)"} }
}

def write-example [name: string, text: string] {
  let start = $"<!-- example: ($name) -->"
  let readme = open --raw README.md
  let parts = $readme | split row --number 2 $start
  if ($parts | length) != 2 or $END not-in $parts.1 {
    error make {msg: $"README.md has no ($start) and ($END)"}
  }
  let after = $parts.1 | split row --number 2 $END | last
  $"($parts.0)($start)\n($text)\n($END)($after)" | save -f README.md
}

def main [
  ...names: string # the examples to redo (default: all)
] {
  cd $ROOT
  let unknown = $names | where $it not-in $EXAMPLES.name
  if ($unknown | is-not-empty) {
    error make {msg: $"no example named ($unknown | str join ', '): there's ($EXAMPLES.name | str join ', ')"}
  }
  ^cargo build --quiet
  $env.PATH = ($env.PATH | prepend ($ROOT | path join target debug))
  mkdir $PICTURES
  for example in ($EXAMPLES | where ($names | is-empty) or $it.name in $names) {
    write-example $example.name (draw $example)
    print $"wrote ($example.name)"
  }
}
