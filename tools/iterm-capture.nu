# Run Nushell commands in a new iTerm2 window and screenshot just that window.
#
#   nu tools/iterm-capture.nu out.png 'use tools/show-inline.nu' 'show-inline chart.png'
#   nu tools/iterm-capture.nu --resize 560,600 out.png 'show-inline chart.png'
#   nu tools/iterm-capture.nu --one-by-one out.png 'use ./render *' 'open data.csv | render linechart'
#
# The window runs this Nushell, with your config, in the repo root. Each
# command is typed in, all at once unless --one-by-one, and once they've all
# finished the window is captured and closed. Returns the screenshot paths and
# the window's text. Needs macOS Screen Recording permission for the app that
# runs it.

const ROOT = path self | path dirname | path dirname
const BOUNDS = "{80, 80, 1280, 880}"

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

# Types each line, waiting for the one before to finish if `notes` is set.
def type-lines [window: string, lines: list<string>, notes: any] {
  for line in ($lines | enumerate) {
    if $notes != null and $line.index > 0 {
      wait-for-prompt $notes $line.index ($lines | get ($line.index - 1)) 30sec
    }
    iterm $"tell current session of window id ($window) to write text (applescript-string $line.item)"
  }
}

def capture [window: string, out: path] {
  sleep 1sec # let the image layer draw
  ^screencapture -x -o -l $window $out
  # screencapture exits 0 even when it can't write the file.
  if not ($out | path exists) { error make {msg: $"screencapture didn't write ($out)"} }
  $out
}

export def main [
  out: path # PNG screenshot to write
  ...commands: string # Nushell commands to type, in order
  --resize: string # after the first screenshot, resize to W,H points and take another
  --one-by-one # type each command once the one before has finished, so no keys are waiting while it runs
] {
  let out = $out | path expand
  if (screen-locked) {
    error make {msg: "the screen is locked, so macOS can't capture windows; unlock it and try again"}
  }
  let token = random chars --length 8
  # A pre_prompt hook adds a byte to this file at each prompt, so its size
  # counts the lines that have finished
  let notes = if $one_by_one { mktemp --tmpdir iterm-capture.XXXXXX } else { null }
  let window = iterm $"id of \(create window with default profile command (applescript-string $nu.current-exe)\)"
  let result = try {
    iterm $"set bounds of window id ($window) to ($BOUNDS)"
    let hook = if $notes == null { "" } else {
      let note = $"'.' | save --append ($notes | to nuon)"
      '; $env.config.hooks.pre_prompt = ($env.config.hooks.pre_prompt? | default [] | append {|| ' + $note + ' })'
    }
    # Typed as "done-" + token but printed as done-<token>, so only the output matches.
    let lines = [$"cd ($ROOT | to nuon)($hook)" ...$commands $"print \(\"done-\" + \"($token)\"\)"]
    type-lines $window $lines $notes
    wait-for $window $"done-($token)" 30sec
    let screenshot = capture $window $out
    let text = window-text $window
    let resized = if $resize == null { null } else {
      let size = $resize | split row "," | into int
      iterm $"set bounds of window id ($window) to {80, 80, (80 + $size.0), (80 + $size.1)}"
      capture $window ($out | path parse | update stem { $in + "-resized" } | path join)
    }
    {ok: {screenshot: $screenshot, resized: $resized, text: $text}}
  } catch {|err|
    {err: $err.msg}
  }
  close-window $window
  if $notes != null { rm -f $notes }
  if "err" in $result { error make {msg: $result.err} }
  $result.ok
}
