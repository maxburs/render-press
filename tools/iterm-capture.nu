# Run Nushell commands in a new iTerm2 window and screenshot just that window.
#
#   nu tools/iterm-capture.nu out.png 'use tools/show-inline.nu' 'show-inline chart.png'
#   nu tools/iterm-capture.nu --resize 560,600 out.png 'show-inline chart.png'
#   nu tools/iterm-capture.nu --one-by-one out.png 'use ./render *' 'open data.csv | render linechart'
#   nu tools/iterm-capture.nu --clean --size 900,500 out.png '[1 3 2] | wrap n | render linechart'
#
# The window runs this Nushell, with your config, in the repo root. Each
# command is typed in, all at once unless --one-by-one, and once they've all
# finished the window is captured and closed. With --clean, the window has none
# of your config, and shows only the commands and what they print, and the
# screenshot has its shadow, for pictures that others will see. Returns the
# screenshot paths and the window's text. Needs macOS Screen Recording
# permission for the app that runs it.

const ROOT = path self | path dirname | path dirname

def iterm [script: string] {
  ^osascript -e $'tell application "iTerm2" to ($script)' | str trim
}

def applescript-string [text: string] {
  let escaped = $text | str replace --all '\' '\\' | str replace --all '"' '\"'
  $'"($escaped)"'
}

def window-text [window: string] {
  iterm $"contents of current session of window id ($window)"
}

def screen-locked [] {
  let js = 'ObjC.import("CoreGraphics"); ObjC.deepUnwrap(ObjC.castRefToObject($.CGSessionCopyCurrentDictionary())).CGSSessionScreenIsLocked === true'
  (^osascript -l JavaScript -e $js | str trim) == "true"
}

# iTerm2 can ignore close requests for several seconds, for example while the
# screen is locked, so retry until the window is gone.
def close-window [window: string] {
  for _ in 1..15 {
    try { iterm $"close window id ($window)" }
    sleep 300ms
    if not ($window in (iterm "id of windows" | split row ", ")) { return }
    sleep 700ms
  }
  error make {msg: $"couldn't close iTerm2 window ($window)"}
}

def wait-for [window: string, text: string, timeout: duration] {
  let deadline = (date now) + $timeout
  loop {
    if ((window-text $window) | str contains $text) { return }
    if (date now) > $deadline {
      error make {msg: $"($text) never appeared in the iTerm2 window"}
    }
    sleep 200ms
  }
}

# Waits until `count` lines have finished, by the size of `notes`.
def wait-for-prompt [notes: path, count: int, line: string, timeout: duration] {
  let deadline = (date now) + $timeout
  loop {
    if (ls $notes | get 0.size) >= ($count * 1B) { return }
    if (date now) > $deadline {
      error make {msg: $"($line) didn't finish in the iTerm2 window"}
    }
    sleep 100ms
  }
}

# Types each line, waiting for the one before to finish if `notes` is set. A
# line with line breaks is pasted, as Enter would run its first part alone.
def type-lines [window: string, lines: list<string>, notes: any] {
  for line in ($lines | enumerate) {
    if $notes != null and $line.index > 0 {
      wait-for-prompt $notes $line.index ($lines | get ($line.index - 1)) 30sec
    }
    let session = $"tell current session of window id ($window) to write text"
    if "\n" in $line.item {
      iterm $"($session) (applescript-string $"\e[200~($line.item)\e[201~") newline NO"
      iterm $"($session) \"\""
    } else {
      iterm $"($session) (applescript-string $line.item)"
    }
  }
}

def bounds [size: string] {
  let size = $size | split row "," | into int
  $"{80, 80, (80 + $size.0), (80 + $size.1)}"
}

# What a --clean window runs first: your PATH, this checkout's `render`
# module, a plain prompt, a title that isn't the folder, and no prompt marks.
def clean-setup [hook: string, colors: record] {
  let colors = $colors | transpose name value
    | each {|color| $"\e]1337;SetColors=($color.name)=($color.value)\a" } | str join
  $"print --no-newline ($colors | to nuon)
$env.PATH = ($env.PATH | to nuon)
cd ($ROOT | to nuon)
use ($ROOT | path join render | to nuon) *
$env.PROMPT_COMMAND = ''
$env.PROMPT_COMMAND_RIGHT = ''
$env.PROMPT_INDICATOR = '> '
$env.PROMPT_MULTILINE_INDICATOR = ''
$env.config.show_banner = false
$env.config.shell_integration = {osc2: false osc7: false osc8: false osc9_9: false osc133: false osc633: false reset_application_mode: false}
($hook)
"
}

# iTerm2 comes to the front with the new window, so keys you're typing in
# another app can land in it.
def check-only-typed [text: string, commands: list<string>] {
  let squash = {|| str replace --all --regex '\s' '' }
  let seen = $text | do $squash
  let missing = $commands | where {|command| $">($command | do $squash)" not-in $seen }
  if ($missing | is-not-empty) or not ($seen | str ends-with ">") {
    error make {msg: $"the window doesn't show just the commands: don't type while it's open, or try a larger --size. It shows:\n($text)"}
  }
}

def capture [window: string, out: path, --shadow] {
  sleep 1sec # let the image layer draw
  ^screencapture -x ...(if $shadow { [] } else { [-o] }) -l $window $out
  # screencapture exits 0 even when it can't write the file.
  if not ($out | path exists) { error make {msg: $"screencapture didn't write ($out)"} }
  $out
}

export def main [
  out: path # PNG screenshot to write
  ...commands: string # Nushell commands to type, in order
  --size: string = "1200,800" # the window's W,H in points
  --resize: string # after the first screenshot, resize to W,H points and take another
  --one-by-one # type each command once the one before has finished, so no keys are waiting while it runs
  --clean # no config, a plain prompt, and nothing in the window but the commands, typed one by one
  --colors: record = {} # with --clean, colors to use instead of your profile's, by iTerm2's names, such as {bg: ffffff, fg: 1f2328, red: cf222e} or {preset: "Tango Light"}
] {
  let out = $out | path expand
  if (screen-locked) {
    error make {msg: "the screen is locked, so macOS can't capture windows; unlock it and try again"}
  }
  let token = random chars --length 8
  # A pre_prompt hook adds a byte to this file at each prompt, so its size
  # counts the lines that have finished
  let notes = if $one_by_one or $clean { mktemp --tmpdir iterm-capture.XXXXXX } else { null }
  let hook = if $notes == null { "" } else {
    let note = $"'.' | save --append ($notes | to nuon)"
    '$env.config.hooks.pre_prompt = ($env.config.hooks.pre_prompt? | default [] | append {|| ' + $note + ' })'
  }
  let setup = if $clean { mktemp --tmpdir iterm-capture.XXXXXX } else { null }
  if $clean { clean-setup $hook $colors | save -f $setup }
  let shell = if $clean { $"($nu.current-exe) -n -e 'source ($setup)'" } else { $nu.current-exe }
  let window = iterm $"id of \(create window with default profile command (applescript-string $shell)\)"
  let result = try {
    iterm $"set bounds of window id ($window) to (bounds $size)"
    if $clean {
      wait-for-prompt $notes 1 "the setup" 30sec
      for command in ($commands | enumerate) {
        type-lines $window [$command.item] null
        wait-for-prompt $notes ($command.index + 2) $command.item 30sec
      }
    } else {
      # Typed as "done-" + token but printed as done-<token>, so only the output matches.
      let lines = [$"cd ($ROOT | to nuon); ($hook)" ...$commands $"print \(\"done-\" + \"($token)\"\)"]
      type-lines $window $lines $notes
      wait-for $window $"done-($token)" 30sec
    }
    if $clean { iterm $"select window id ($window)"; iterm "activate" }
    let screenshot = capture $window $out --shadow=$clean
    if $clean and (iterm $"frontmost and id of front window is ($window)") != "true" {
      error make {msg: "another window was in front, so this one is drawn grayed out: don't click elsewhere while it's open"}
    }
    let text = window-text $window
    if $clean { check-only-typed $text $commands }
    let resized = if $resize == null { null } else {
      iterm $"set bounds of window id ($window) to (bounds $resize)"
      capture $window ($out | path parse | update stem { $in + "-resized" } | path join)
    }
    {ok: {screenshot: $screenshot, resized: $resized, text: $text}}
  } catch {|err|
    {err: $err.msg}
  }
  close-window $window
  for file in ([$notes $setup] | compact) { rm -f $file }
  if "err" in $result { error make {msg: $result.err} }
  $result.ok
}
