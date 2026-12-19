# Type commands into an interactive `nu -n` in a pseudo-terminal and save
# everything it printed, for tools/term-harness to screenshot (Nushell 0.117).
#
#   nu tools/repl.nu /tmp/session.txt "use render *" "open data.csv | render linechart"
#   node tools/term-harness/src/capture.ts --rows 50 /tmp/shot.png /tmp/session.txt
#
# Nothing answers the terminal's queries, so reedline waits briefly for its
# cursor-position replies; give each command time to finish with --delay.
# `to text` matters: a list piped straight into an external is drawn as a table.
export def main [
  out: path              # where to write the raw terminal output
  ...commands: string    # Nushell commands to type, in order
  --delay: duration = 3sec
  --cols: int = 100
  --rows: int = 50
  --term-program: string = vscode
] {
  let lines = $commands | append exit
  with-env {TERM_PROGRAM: $term_program} {
    0..($lines | length) | each {|i|
      sleep (if $i == 0 { 1sec } else { $delay })
      if $i < ($lines | length) { $lines | get $i } else { "" }
    }
    | to text | ^script -q $out bash -c $"stty cols ($cols) rows ($rows); exec nu -n" | ignore
  }
}
