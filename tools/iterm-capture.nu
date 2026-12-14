# Run Nushell commands in a new iTerm2 window and screenshot just that window.
#
#   nu tools/iterm-capture.nu out.png 'use tools/show-inline.nu' 'show-inline chart.png'
#   nu tools/iterm-capture.nu --resize 560,600 out.png 'show-inline chart.png'
#
# The window runs this Nushell, with your config, in the repo root. Each
# command is typed in, and once they've all finished the window is captured
# and closed. Returns the screenshot paths and the window's text. Needs macOS
# Screen Recording permission for the app that runs it.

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
] {
  let out = $out | path expand
  if (screen-locked) {
    error make {msg: "the screen is locked, so macOS can't capture windows; unlock it and try again"}
  }
  let token = random chars --length 8
  let window = iterm $"id of \(create window with default profile command (applescript-string $nu.current-exe)\)"
  let result = try {
    iterm $"set bounds of window id ($window) to ($BOUNDS)"
    # Typed as "done-" + token but printed as done-<token>, so only the output matches.
    let lines = [$"cd ($ROOT | to nuon)" ...$commands $"print \(\"done-\" + \"($token)\"\)"]
    for line in $lines {
      iterm $"tell current session of window id ($window) to write text (applescript-string $line)"
    }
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
  if "err" in $result { error make {msg: $result.err} }
  $result.ok
}
