# Time the steps of `render linechart` on a file (prototype; Nushell 0.117).
# Writes nothing; profiling adds some overhead to the per-step times.
#
#   nu docs/research/2026-12-13-linechart-prototype/spikes/bench.nu tests/fixtures/synthetic/daily-users.csv

use render *

def main [file: path, --by: string] {
  let open_ms = (timeit { open $file | collect }) / 1ms
  let rows = open $file
  let total_ms = (timeit { $rows | render linechart --by $by | collect }) / 1ms
  let prof = debug profile --max-depth 3 { $rows | render linechart --by $by } | where depth in [2 3]
  let ms = {|depth, name| $prof | where depth == $depth and source == $name and instruction =~ '^call' | get duration_ms | append 0 | math sum }
  let make = do $ms 2 make-chart
  let parts = [normalize fill-gaps axis-groups vega-lite] | each {|n| {step: $"  ($n)", ms: (do $ms 3 $n)} }
  let chart = $rows | render linechart --by $by
  let json_ms = (timeit { $chart.spec | to json -r | collect }) / 1ms
  let png_ms = (timeit { $chart | to png | collect }) / 1ms
  let png = $chart | to png
  let kitty_ms = (timeit {
    let data = $png | encode base64
    seq 0 4096 (($data | str length) - 1) | each {|i| $"\e_Gm=1;($data | str substring $i..<($i + 4096))\e\\" } | str join
  }) / 1ms
  [[step ms]; ['open (parse the file)' $open_ms]] | append [
    {step: 'classify columns', ms: (do $ms 3 classify)}
    {step: 'pick roles', ms: (do $ms 2 pick)}
    {step: 'make-chart', ms: $make}
  ] | append $parts | append [
    {step: '  build table, series, line limit', ms: ($make - ($parts.ms | math sum))}
    {step: 'to json (spec)', ms: $json_ms}
    {step: 'vl-convert (to png minus to json)', ms: ($png_ms - $json_ms)}
    {step: 'base64 and kitty chunks', ms: $kitty_ms}
    {step: 'render linechart, unprofiled', ms: $total_ms}
  ] | update ms { math round }
  | append {step: $"rows ($rows | length), points in spec ($chart.spec.data.values | length), PNG ($png | bytes length | into filesize)", ms: null}
}
