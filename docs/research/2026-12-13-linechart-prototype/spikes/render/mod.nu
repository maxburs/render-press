# Throwaway prototype of `render linechart` (Nushell 0.117, vl-convert 1.9.0).
#
#   use docs/research/2026-12-13-linechart-prototype/spikes/render *
#   open tests/fixtures/synthetic/daily-users.csv | render linechart
#
# `render linechart` returns a chart value: a record with a `nu-render` field.
# `use render *` installs a display_output hook that draws chart values at the
# prompt, and `save chart.png` works through `to png`. Set
# $env.NU_RENDER_MODE = "draw" to draw at once and return nothing instead.

const MARKER = "nu-render"
const ISO = '^\d{4}-\d{2}-\d{2}([T ]\d{2}:\d{2}(:\d{2}(\.\d+)?)?)?(Z|[+-]\d{2}:?\d{2})?$'
const NUMBER = '^[-+]?(\d+\.?\d*|\.\d+)([eE][-+]?\d+)?$'
const NULLISH = ["" "unavailable" "unknown" "none" "null" "nan" "NaN" "n/a" "N/A" "-"]
const TIME_NAME = '(?i)^(time|timestamp|date|datetime|ts)$|_(at|time|date|ts)$'
const MAX_LINES = 10
const SHARE_RATIO = 10

# ---- Column types

def is-id [name: string]: nothing -> bool {
  $name =~ '(?i)^(id|uuid|guid)$|_(id|uuid)$' or $name =~ '[a-z0-9]Id$'
}

# Top-level types in a list, from `describe`, without nothing
def value-types [values: list]: nothing -> list<string> {
  mut s = $values | describe | str replace -r '^list<(.*)>$' '$1' | str replace -r '^oneof<(.*)>$' '$1'
  loop { let t = $s | str replace -ra '<[^<>]*>' ''; if $t == $s { break }; $s = $t }
  $s | split row ', ' | where $it != nothing
}

# `str replace` runs over the whole list at once: 100x faster than `where $it =~`
def all-match [strs: list<string>, pattern: string]: nothing -> bool {
  ($strs | str replace -r $pattern '' | uniq) == ['']
}

# Strings that are all ISO dates or all numbers count as those, with
# "unavailable" and friends as nulls; ints mixed with "" are numbers.
def classify [name: string, values: list]: nothing -> record {
  let types = value-types $values
  let base = {name: $name, parsed: false, naive: false, distinct: null, sorted: false}
  let kind = if ($types | is-empty) { 'empty' } else if ($types | any {|t| $t not-in [int float number string datetime duration filesize bool] }) { 'nested' } else if $types == [datetime] { 'datetime' } else if ($types | all {|t| $t in [int float number] }) { 'number' } else if $types == [duration] { 'duration' } else if $types == [filesize] { 'filesize' } else if $types == [bool] { 'bool' } else if ($types | all {|t| $t in [string int float number] }) { 'string' } else { 'mixed' }
  if $kind == 'string' {
    let strs = if $types == [string] { $values | compact | uniq } else { $values | where {|v| ($v | describe) == string } | uniq }
    let real = $strs | where $it not-in $NULLISH
    let parsed = $base | merge {parsed: true}
    if $types != [string] and ($real | is-empty) { return ($parsed | merge {kind: number}) }
    if $types == [string] and ($real | is-not-empty) and (all-match $real $ISO) {
      return ($parsed | merge {kind: datetime, naive: ($real.0 !~ '(Z|[+-]\d{2}:?\d{2})$')})
    }
    if ($real | is-not-empty) and (all-match $real $NUMBER) { return ($parsed | merge {kind: number}) }
    let present = $values | compact
    return ($base | merge {kind: string, distinct: ($strs | length), unique: (($strs | length) == ($present | length))})
  }
  let sorted = $kind in [number duration] and ($values | compact) == ($values | compact | sort)
  $base | merge {kind: $kind, sorted: $sorted}
}

# Values ready for JSON: datetimes in UTC (wall clock kept for naive strings),
# durations in one unit, sizes in bytes, and null for gaps.
def normalize [col: record, values: list, unit?: duration]: nothing -> list {
  match $col.kind {
    'datetime' if $col.parsed => {
      let fix = {|v| $v | str replace -r '^(\d{4}-\d{2}-\d{2})$' '${1}T00:00:00' | str replace -r '([T ][\d:.]+)$' '${1}+00:00' }
      if ($values | any {|v| $v == null or $v in $NULLISH }) {
        $values | each --keep-empty {|v| if $v == null or $v in $NULLISH { null } else { do $fix $v | into datetime } }
      } else { do $fix $values | into datetime }
    }
    'number' if $col.parsed => { $values | each --keep-empty {|v| if ($v | describe) != string { $v } else if $v in $NULLISH { null } else { $v | into float } } }
    'duration' => { $values | each --keep-empty {|v| if $v == null { null } else { $v / $unit } } }
    'filesize' => { $values | each --keep-empty {|v| if $v == null { null } else { $v | into int } } }
    'bool' => { $values | each --keep-empty {|v| if $v == null { null } else if $v { 1 } else { 0 } } }
    _ => $values
  }
}

def duration-unit [values: list]: nothing -> record {
  let top = $values | compact | append 0sec | math max
  if $top < 1sec { {unit: 1ms, name: ms} } else if $top < 2min { {unit: 1sec, name: s} } else if $top < 2hr { {unit: 1min, name: min} } else { {unit: 1hr, name: h} }
}

# ---- Choosing columns

def fail [msg: string, cols: list] {
  let list = $cols | each {|c| $"($c.name) \(($c.kind)\)" } | str join ', '
  error make --unspanned {msg: $"render linechart: ($msg)", help: $"columns: ($list)"}
}

def pick [rows: list, cols: list, x?: string, y?: list<string>, by?: string]: nothing -> record {
  let names = $cols | get name
  for n in ([$x $by] | append $y | compact) {
    if $n not-in $names { fail $"no column named '($n)'" $cols }
  }
  let kind = {|n| $cols | where name == $n | first | get kind }
  let measure_kinds = [number duration filesize]
  let xcol = if $x != null {
    if (do $kind $x) not-in [datetime number duration] { fail $"--x ($x) is (do $kind $x), not a datetime or number" $cols }
    $x
  } else {
    let dts = $cols | where kind == datetime and name not-in ($y | default []) and name != $by
    let named = $dts | where name =~ $TIME_NAME
    let measures = $cols | where kind in $measure_kinds and not (is-id $it.name)
    if ($named | is-not-empty) { $named.0.name } else if ($dts | is-not-empty) { $dts.0.name } else {
      let sorted = $measures | where sorted and name not-in ($y | default [])
      if ($sorted | is-not-empty) and ($measures | length) > 1 { $sorted.0.name } else { null }
    }
  }
  let ycols = if $y != null {
    for n in $y { if (do $kind $n) not-in ($measure_kinds | append bool) { fail $"--y ($n) is (do $kind $n), not a number" $cols } }
    $y
  } else {
    let m = $cols | where kind in $measure_kinds and name != $xcol and not (is-id $it.name) | get name
    if ($m | is-not-empty) { $m } else { $cols | where kind == bool and name != $xcol | get name }
  }
  if ($ycols | is-empty) { fail "nothing to plot: no number, duration or file-size column; use --y" $cols }
  # Series: repeating strings, each kept only if it splits the lines further.
  let by_cols = if $by != null { [$by] } else {
    $cols | where kind == string and name not-in $ycols and name != $xcol and $it.distinct > 1 and not $it.unique
    | reduce --fold [] {|c, kept|
      let before = if ($kept | is-empty) { 1 } else { $rows | select ...$kept | uniq | length }
      if ($rows | select ...$kept $c.name | uniq | length) > $before { $kept | append $c.name } else { $kept }
    }
  }
  let used = [$xcol] | append $ycols | append $by_cols
  let skipped = $cols | where name not-in $used | each {|c|
    let why = if (is-id $c.name) and $c.kind != string { 'named like an ID' } else { match $c.kind {
      'string' => (if $c.unique { 'unique labels' } else if $c.distinct == 1 { 'one value' } else { "doesn't split the lines further" })
      'datetime' => 'another datetime'
      'nested' | 'mixed' | 'empty' => $c.kind
      _ => 'not needed'
    } }
    {column: $c.name, kind: $c.kind, why: $why}
  }
  {x: $xcol, y: $ycols, by: $by_cols, skipped: $skipped}
}

# ---- Building the chart

# Measures share an axis when they have the same kind and, for plain
# numbers, their largest values are within SHARE_RATIO of each other.
def axis-groups [data: list, ys: list<string>, kinds: record]: nothing -> list {
  $ys | each {|n| {name: $n, kind: ($kinds | get $n), top: ($data | get $n | compact | math abs | append 0 | math max)} }
  | sort-by top --reverse
  | reduce --fold [] {|m, groups|
    let i = $groups | enumerate | where {|g| $g.item.kind == $m.kind and ($m.kind != number or $g.item.top <= ($m.top * $SHARE_RATIO)) } | get -o 0.index
    if $i == null { $groups | append {kind: $m.kind, top: $m.top, names: [$m.name]} } else { $groups | update $i {|g| $g | update names { append $m.name } } }
  }
  | each {|g| $ys | where $it in $g.names }
}

# Evenly spaced x values get a null row for each missing step, per line, so
# the line breaks there; irregular ones are drawn as steps.
def fill-gaps [data: list, x: string, ys: list<string>, series?: string]: nothing -> record {
  let xi = $data | get $x | compact | each {|v| $v | into int } | uniq | sort
  if ($xi | length) < 4 { return {data: $data, regular: true, gaps: 0} }
  let step = $xi | first 501 | window 2 | each {|p| $p.1 - $p.0 } | uniq --count | sort-by count | last | get value
  if (($xi | last) - $xi.0) / $step > (($xi | length) * 1.25) { return {data: $data, regular: false, gaps: 0} }
  let grid = seq $xi.0 $step ($xi | last)
  let odd = $xi | append $grid | uniq --unique | length
  if ($xi | length) + $odd != ($grid | length) or $odd > (($grid | length) / 5) { return {data: $data, regular: false, gaps: 0} }
  let dates = ($data | get $x | compact | first | describe) == datetime
  let groups = if $series == null { [{key: null, items: $data}] } else { $data | group-by --to-table {|r| $r | get $series } | rename key items }
  let fill = $groups | each {|g|
    let have = $g.items | get $x | compact | each {|v| $v | into int } | uniq
    $have | append $grid | uniq --unique | each {|t|
      let row = $ys | reduce --fold {$x: (if $dates { $t | into datetime } else { $t })} {|y, r| $r | insert $y null }
      if $series == null { $row } else { $row | insert $series $g.key }
    }
  } | flatten
  {data: ($data | append $fill), regular: true, gaps: ($fill | length)}
}

def make-chart [rows: list, plan: record, cols: list]: nothing -> record {
  let col = {|n| $cols | where name == $n | first }
  let units = $plan.y | where {|n| (do $col $n).kind == duration } | each {|n| {name: $n, u: (duration-unit ($rows | get $n))} }
  let kinds = $plan.y | each {|n| {$n: (do $col $n).kind} } | into record
  # One series column, built from several if needed
  let series = match ($plan.by | length) { 0 => null, 1 => $plan.by.0, _ => ($plan.by | str join ' · ') }
  mut data = $plan.y | reduce --fold (if $plan.x == null { 0..<($rows | length) | wrap row } else { normalize (do $col $plan.x) ($rows | get $plan.x) | wrap $plan.x }) {|n, t|
    $t | merge (normalize (do $col $n) ($rows | get $n) ($units | where name == $n | get -o 0.u.unit) | wrap $n)
  }
  if ($plan.by | length) == 1 {
    $data = $data | merge ($rows | get $series | each {|v| if $v == null { 'null' } else { $v | into string } } | wrap $series)
  } else if $series != null {
    $data = $data | merge ($rows | each {|r| $plan.by | each {|c| $r | get $c | default 'null' | into string } | str join ' · ' } | wrap $series)
  }
  # At most MAX_LINES lines: the largest series by total when values add up, else the first seen.
  let names = if $series == null { [] } else { $data | get $series | uniq }
  let room = [1 ($MAX_LINES // ($plan.y | length))] | math max
  let dropped = if ($names | length) <= $room { [] } else {
    let adds = (do $col $plan.y.0).kind in [duration filesize] or ($data | get $plan.y.0 | compact | all {|v| ($v | describe) == int and $v >= 0 })
    let order = if $adds { $data | group-by --to-table {|r| $r | get $series } | rename key items | each {|g| {k: $g.key, t: ($g.items | get $plan.y.0 | compact | append 0 | math sum)} } | sort-by t --reverse | get k } else { $names }
    $order | skip $room
  }
  if ($dropped | is-not-empty) { $data = $data | where ($it | get $series) not-in $dropped }
  let xname = $plan.x | default row
  # Gaps and steps only for datetimes: a numeric x is drawn as straight lines.
  let filled = if $plan.x != null and (do $col $plan.x).kind == datetime { fill-gaps $data $xname $plan.y $series } else { {data: $data, regular: true, gaps: 0} }
  let steps = (not $filled.regular) or ($plan.y | all {|n| (do $col $n).kind == bool })
  let groups = axis-groups $filled.data $plan.y $kinds
  let summary = [$"x=($xname)" $"y=($plan.y | str join ',')"] | append (if $series == null { [] } else { [$"by=($series)"] }) | append $"($rows | length) rows" | str join ', '
  {
    $MARKER: linechart
    summary: $summary
    plan: ($plan | merge {lines: ((([($names | length) 1] | math max) - ($dropped | length)) * ($plan.y | length)), dropped: $dropped, axes: ($groups | each { str join ',' }), gaps_filled: $filled.gaps, steps: $steps})
    spec: (vega-lite $filled.data $plan {series: $series, groups: $groups, units: $units, steps: $steps, xcol: (if $plan.x == null { null } else { do $col $plan.x })})
  }
}

def field [name: string]: nothing -> string { $name | str replace -ra '([.\[\]])' '\$1' }

def vega-lite [data: list, plan: record, o: record]: nothing -> record {
  let series = $o.series; let groups = $o.groups; let units = $o.units; let xcol = $o.xcol
  let xname = $plan.x | default row
  let fold = ($plan.y | length) > 1
  let panels = ($groups | length) > 1
  let unit = $units | where name == $plan.y.0 | get -o 0.u.name
  let ytitle = if $fold { null } else if $unit == null { $plan.y.0 } else { $"($plan.y.0) \(($unit)\)" }
  let x = if $xcol != null and $xcol.kind == datetime {
    # One label format for the whole axis; Vega-Lite mixes "Fri 02" with "Oct 18".
    let span = ($data | get $xname | compact | math max) - ($data | get $xname | compact | math min)
    let format = if $span > 730day { "%Y-%m" } else if $span > 2day { "%b %d" } else { "%H:%M" }
    {field: (field $xname), type: temporal, scale: {type: utc}, axis: {format: $format}, title: (if $xcol.naive { $xname } else { $"($xname) \(UTC\)" })}
  } else { {field: (field $xname), type: quantitative, scale: {zero: false}, title: $xname} }
  let panel_of = $groups | enumerate | each {|g| $g.item | each {|n| {$n: ($g.item | str join ', ')} } } | flatten | into record
  mut enc = {x: $x, y: {field: (if $fold { 'value' } else { field $plan.y.0 }), type: quantitative, title: $ytitle}}
  if $series != null { $enc.color = {field: (field $series), type: nominal, title: $series, sort: null} } else if $fold { $enc.color = {field: measure, type: nominal, title: null, sort: $plan.y} }
  if $series != null and ($groups | any {|g| ($g | length) > 1 }) { $enc.strokeDash = {field: measure, type: nominal, title: null, sort: $plan.y} }
  if $panels { $enc.row = {field: panel, type: nominal, title: null, sort: ($groups | each { str join ', ' }), header: {labelAngle: 0, labelAlign: left, labelAnchor: start, labelOrient: top}} }
  {
    '$schema': 'https://vega.github.io/schema/vega-lite/v5.json'
    data: {values: $data}
    transform: (if $fold { [{fold: ($plan.y | each {|n| field $n }), as: [measure value]}] | append (if $panels { [{calculate: $"($panel_of | to json -r)[datum.measure]", as: panel}] } else { [] }) } else { [] })
    mark: {type: line, interpolate: (if $o.steps { 'step-after' } else { 'linear' }), strokeWidth: 1.5, invalid: break-paths-show-domains, clip: true}
    encoding: $enc
    resolve: (if $panels { {scale: {y: independent}} } else { {} })
  }
}

def theme [name: string]: nothing -> record {
  let text = if $name == dark { '#d0d0d0' } else { '#333333' }
  let lines = if $name == dark { {grid: '#3a3a3a', domain: '#808080'} } else { {grid: '#e6e6e6', domain: '#888888'} }
  let font = {labelFontSize: 12, titleFontSize: 12, labelColor: $text, titleColor: $text}
  {
    background: (if $name == dark { 'transparent' } else { 'white' })
    view: {stroke: null}
    axis: ($font | merge {gridColor: $lines.grid, domainColor: $lines.domain, tickColor: $lines.domain, titleFontWeight: normal})
    legend: ($font | merge {titleFontWeight: normal})
    header: ($font | merge {labelFontSize: 12})
    range: {category: {scheme: tableau10}}
  }
}

# ---- Output

def can-draw []: nothing -> bool {
  (is-terminal --stdout) and (is-terminal --stdin) and ($env.TERM_PROGRAM? in [iTerm.app vscode] or $env.TERM? == xterm-kitty)
}

def no-terminal-message [summary: string]: nothing -> string {
  let why = if not ((is-terminal --stdout) and (is-terminal --stdin)) { "output isn't a terminal" } else { $"TERM_PROGRAM=($env.TERM_PROGRAM? | default '') isn't known to show images" }
  $"render: didn't draw a linechart \(($summary)\): ($why). Use --out chart.png or --out chart.md to write a file, or --explain."
}

def kitty [png: binary, cols: int]: nothing -> nothing {
  let data = $png | encode base64
  let chunks = seq 0 4096 (($data | str length) - 1) | each {|i| $data | str substring $i..<($i + 4096) }
  let last = ($chunks | length) - 1
  $chunks | enumerate | each {|c|
    let keys = if $c.index == 0 { $"a=T,f=100,q=2,c=($cols),m=(if $last == 0 { 0 } else { 1 })" } else { $"q=2,m=(if $c.index == $last { 0 } else { 1 })" }
    $"\e_G($keys);($c.item)\e\\"
  } | str join | print -n
  print ""
}

# Convert a chart from `render linechart` to PNG bytes; `save chart.png` uses this
export def "to png" [
  --theme: string = light  # light or dark
  --width: int = 800       # in CSS pixels; the PNG is twice this
]: [record -> binary, binary -> binary] {
  let chart = $in
  # `save x.png` calls this for any binary value, not only charts: pass PNG bytes through.
  if ($chart | describe) == binary { return $chart }
  if ($chart | get -o $MARKER) == null { error make --unspanned {msg: "to png: the input isn't a chart from render linechart"} }
  let panels = ($chart.plan.axes | length)
  let height = if $panels > 1 { [120 ($width * 0.5 / $panels | math round)] | math max } else { $width * 0.4 | math round }
  $chart.spec
  # Vega-Lite can only fit a single view to a width; panels get room for labels and a legend.
  | merge (if $panels > 1 { {width: ($width - 170), height: $height} } else { {width: $width, height: $height, autosize: {type: fit-x, contains: padding}} })
  | merge {config: (theme $theme)}
  | to json -r
  | ^vl-convert vl2png -i /dev/stdin -o /dev/stdout --scale 2
  | into binary
}

# Draw a chart inline, or say why not
export def "render show" [
  --theme: string  # dark or light (default: $env.NU_RENDER_THEME, else dark)
]: record -> nothing {
  let chart = $in
  if not (can-draw) { print -e (no-terminal-message $chart.summary); return }
  let cols = [(term size).columns 100] | math min
  kitty ($chart | to png --theme ($theme | default ($env.NU_RENDER_THEME? | default dark)) --width ($cols * 8)) $cols
}

# Draw a line chart of a table, picking the columns by itself
export def "render linechart" [
  --x: string         # column for the x axis
  --y: list<string>   # columns to plot
  --by: string        # column with one line per value
  --explain           # return the chosen columns instead of drawing
  --out: path         # write a .png, or a .md with a .png beside it
]: any -> any {
  let input = $in
  let type = $input | describe
  let rows = if $type =~ '^(table|list)' and ($input | is-not-empty) and (($input | first | describe) starts-with record) { $input | select -o ...($input | columns) } else if $type =~ '^list<(int|float|number|duration|filesize)>' { $input | wrap value } else {
    error make --unspanned {msg: $"render linechart: expected a table or a list of numbers, got ($type)"}
  }
  let cols = $rows | columns | each {|c| classify $c ($rows | get $c) }
  let plan = pick $rows $cols $x $y $by
  let chart = make-chart $rows $plan $cols
  if $explain { return ($chart.plan | merge {rows: ($rows | length), types: ($cols | select name kind parsed)} | move skipped types --last) }
  if ($chart.plan.dropped | is-not-empty) or ($plan.skipped | is-not-empty) {
    print -e $"render: ($chart.summary) \(ignored: ($plan.skipped.column | str join ', ')\)(if ($chart.plan.dropped | is-empty) { '' } else { $'; left out ($chart.plan.dropped | length) lines: ($chart.plan.dropped | first 5 | str join ', ')' })"
  }
  if $out != null {
    let ext = $out | path parse | get extension
    if $ext not-in [png md] { error make --unspanned {msg: $"render linechart: --out must end in .png or .md, not '($ext)'"} }
    let png = $out | path parse | update extension png | path join
    let bytes = $chart | to png
    $bytes | save --force $png
    if $ext == md {
      $"![linechart: ($chart.summary)]\(($png | path basename)\)\n" | save --force $out
      print $"wrote ($out) and ($png) \(linechart: ($chart.summary)\)"
    } else { print $"wrote ($out) \(linechart: ($chart.summary)\)" }
    return
  }
  if ($env.NU_RENDER_MODE? | default value) == draw { $chart | render show; return }
  $chart
}

def is-chart [v: any]: nothing -> bool {
  ($v | describe) starts-with record and ($v | get -o $MARKER) != null
}

# Show anything else as before, without collecting streams. A string hook
# can't be run from a closure, so anything but a closure becomes the default.
def show-default [prev: any] {
  if ($prev | describe) == closure { do $prev } else if (term size).columns >= 100 { table -e } else { table }
}

# `peek` tells a record value from a stream without consuming the stream, so
# other output keeps streaming; collecting a record value is free.
export-env {
  let prev = $env.config?.hooks?.display_output?
  let ours = ($prev | describe) == closure and (view source $prev | str contains 'nu-render display hook')
  if not $ours {
    $env.config.hooks.display_output = {||
      # nu-render display hook
      peek | metadata access {|m|
        if $m.peek?.type? == record and not $m.peek.stream {
          let v = $in
          if (is-chart $v) { $v | render show } else { $v | show-default $prev }
        } else { show-default $prev }
      }
    }
  }
}
