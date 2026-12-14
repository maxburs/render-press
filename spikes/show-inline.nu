# Display a PNG inline in the terminal, sized to a number of columns.
#
#   use spikes/show-inline.nu
#   show-inline spikes/bakeoff/out/vl-convert/line-dark.png
#   show-inline --protocol iterm2 --cols 80 chart.png
export def main [
  path: path                    # PNG file to display
  --cols: int                   # width in terminal columns (default: terminal width, at most 100)
  --protocol: string = "kitty"  # kitty or iterm2
] {
  let cols = $cols | default ([(term size).columns 100] | math min)
  let png = open --raw $path
  let data = $png | encode base64
  match $protocol {
    "kitty" => {
      # Direct transmission must be split into base64 chunks of at most 4096 bytes.
      # q=2 on every chunk: some terminals read it from the last chunk and reply otherwise.
      let chunks = seq 0 4096 (($data | str length) - 1) | each {|i| $data | str substring $i..<($i + 4096) }
      let last = ($chunks | length) - 1
      $chunks | enumerate | each {|c|
        let more = if $c.index == $last { 0 } else { 1 }
        let keys = if $c.index == 0 { $"a=T,f=100,q=2,c=($cols),m=($more)" } else { $"q=2,m=($more)" }
        $"\e_G($keys);($c.item)\e\\"
      } | str join | print -n
    }
    "iterm2" => {
      print -n $"\e]1337;File=inline=1;size=($png | bytes length);width=($cols);preserveAspectRatio=1:($data)\u{7}"
    }
    _ => { error make {msg: $"unknown protocol: ($protocol)"} }
  }
  print ""
}
