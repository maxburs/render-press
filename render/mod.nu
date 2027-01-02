# render: charts of tables, drawn inline in the terminal, picking the columns
# by itself. `render init nu` prints this module, to save where `use render *`
# finds it; it passes tables to the `render` program, which plans and draws the
# charts.
#
#   open daily-users.csv | render linechart
#   open history.json | flatten | render timeline
#   open run-steps.json | render flamechart
#   let chart = open daily-users.csv | render linechart --y [active_users]
#   $chart | save users.png

const MARKER = 'render-press'

# Draw a line chart of a table, picking the columns by itself
#
# `^render linechart --help` says how it picks the columns.
export def "render linechart" [
  --x: string           # column for the x axis
  --y: oneof<string, list<string>>   # column or columns to plot
  --by: oneof<string, list<string>>  # column or columns that split the rows into one line per value
  --title: string       # a title above the chart
  --x-title: string     # names the x axis, in place of its column's name; "" leaves it out
  --legend: string      # where the legend goes: top, or none to leave it out
  --y-title: string     # names the y axis of a chart with one panel, in place of its measures' names; "" leaves it out
  --y-min: any          # where the y axis starts: a number, duration, file size or percent, or a list such as [0 2sec]
  --y-max: any          # where the y axis ends: a number, duration, file size or percent, or a list such as [100 2sec '75%']
  --y-log               # draw the y axis on a log scale, leaving out values at or below 0
  --x-log               # draw the x axis on a log scale, leaving out rows with x at or below 0
  --explain             # return its choices, reasons and warnings; with --out, also write the file
  --out: path           # write a .png, a .svg, or a .md with a .png beside it
  --theme: string       # dark or light (default: the terminal's colors inline, light in files)
  --height: int         # height in terminal rows; 16 pixels a row in an SVG, 32 in a PNG (default: what the chart needs, up to the terminal's height inline)
  --type: oneof<string, list<string>>  # how to read a column, such as took=ms or [took=ms day=datetime]
  --no-detect-types     # keep text columns as text, and ignore units in columns' names
  --verbose             # also print info on stderr, such as the columns ignored; warnings are always printed
]: any -> any {
  let flags = [] | append (flag x $x) | append (flag y $y) | append (flag by $by) | append (options $title $x_title $legend $type) | append (measure-axis linechart $y_title $y_min $y_max $y_log) | append (if $x_log { ['--x-log'] } else { [] })
  $in | chart linechart $flags {explain: $explain, out: $out, theme: $theme, height: $height, detect: (not $no_detect_types), verbose: $verbose}
}

# Draw horizontal bars of a summarized table, picking the columns by itself
#
# `^render barchart --help` says how it picks the columns.
export def "render barchart" [
  --x: string                        # column for the categories
  --y: oneof<string, list<string>>   # measure or measures to plot
  --by: oneof<string, list<string>>  # column or columns that split each category into series
  --title: string                    # a title above the chart
  --x-title: string                  # names the categories; "" leaves it out
  --legend: string                   # top, or none to leave it out
  --y-title: string                  # names the value axis of a chart with one panel; "" leaves it out
  --y-min: any                       # where the value axis starts, or a list with one end per kind
  --y-max: any                       # where the value axis ends, or a list with one end per kind
  --y-log                            # draw the value axis on a log scale
  --explain                          # return its choices, reasons and warnings; with --out, also write the file
  --out: path                        # write a .png, a .svg, or a .md with a .png beside it
  --theme: string                    # dark or light
  --height: int                      # height in terminal rows
  --type: oneof<string, list<string>> # how to read a column, such as took=ms
  --no-detect-types                  # keep text as text and ignore units in names
  --verbose                          # also print info on stderr; warnings are always printed
]: any -> any {
  let flags = [] | append (flag x $x) | append (flag y $y) | append (flag by $by) | append (options $title $x_title $legend $type) | append (measure-axis barchart $y_title $y_min $y_max $y_log)
  $in | chart barchart $flags {explain: $explain, out: $out, theme: $theme, height: $height, detect: (not $no_detect_types), verbose: $verbose}
}

# Draw vertical columns of a summarized table, picking the columns by itself
#
# `^render columnchart --help` says how it picks the columns.
export def "render columnchart" [
  --x: string                        # column for the categories
  --y: oneof<string, list<string>>   # measure or measures to plot
  --by: oneof<string, list<string>>  # column or columns that split each category into series
  --title: string                    # a title above the chart
  --x-title: string                  # names the categories; "" leaves it out
  --legend: string                   # top, or none to leave it out
  --y-title: string                  # names the value axis of a chart with one panel; "" leaves it out
  --y-min: any                       # where the value axis starts, or a list with one end per kind
  --y-max: any                       # where the value axis ends, or a list with one end per kind
  --y-log                            # draw the value axis on a log scale
  --explain                          # return its choices, reasons and warnings; with --out, also write the file
  --out: path                        # write a .png, a .svg, or a .md with a .png beside it
  --theme: string                    # dark or light
  --height: int                      # height in terminal rows
  --type: oneof<string, list<string>> # how to read a column, such as took=ms
  --no-detect-types                  # keep text as text and ignore units in names
  --verbose                          # also print info on stderr; warnings are always printed
]: any -> any {
  let flags = [] | append (flag x $x) | append (flag y $y) | append (flag by $by) | append (options $title $x_title $legend $type) | append (measure-axis columnchart $y_title $y_min $y_max $y_log)
  $in | chart columnchart $flags {explain: $explain, out: $out, theme: $theme, height: $height, detect: (not $no_detect_types), verbose: $verbose}
}

# Draw spans of time in lanes, picking the columns by itself: intervals with a
# start and an end or a duration, or state changes that last until the next
#
# `^render timeline --help` says how it picks the columns.
export def "render timeline" [
  --start: string       # column for when each span starts
  --end: string         # column for when each span ends
  --duration: string    # column for how long each span lasts, instead of --end
  --by: oneof<string, list<string>>  # column or columns that split the spans into one lane per value
  --color: string       # column that colors the spans, such as a state or result
  --title: string       # a title above the chart
  --x-title: string     # names the x axis, in place of its column's name; "" leaves it out
  --legend: string      # where the legend goes: top, or none to leave it out
  --explain             # return its choices, reasons and warnings; with --out, also write the file
  --out: path           # write a .png, a .svg, or a .md with a .png beside it
  --theme: string       # dark or light (default: the terminal's colors inline, light in files)
  --height: int         # height in terminal rows; 16 pixels a row in an SVG, 32 in a PNG (default: what the chart needs, up to the terminal's height inline)
  --type: oneof<string, list<string>>  # how to read a column, such as took=ms or [took=ms day=datetime]
  --no-detect-types     # keep text columns as text, and ignore units in columns' names
  --verbose             # also print info on stderr, such as the columns ignored; warnings are always printed
]: any -> any {
  let flags = [] | append (flag start $start) | append (flag end $end) | append (flag duration $duration) | append (flag by $by) | append (flag color $color) | append (options $title $x_title $legend $type)
  $in | chart timeline $flags {explain: $explain, out: $out, theme: $theme, height: $height, detect: (not $no_detect_types), verbose: $verbose}
}

# Draw nested spans of time as a flame chart, picking the columns by itself:
# spans with a start and an end or a duration, nested by an id and a parent id,
# or by a path such as a/b/c
#
# `^render flamechart --help` says how it picks the columns.
export def "render flamechart" [
  --start: string       # column for when each span starts
  --end: string         # column for when each span ends
  --duration: string    # column for how long each span lasts, instead of --end
  --name: string        # column that names the spans
  --color: string       # column that colors the spans (default: a state such as result, else the name)
  --id: string          # column that identifies each span, for --parent
  --parent: string      # column with the id of each span's parent
  --path: string        # column with each span's path: a list, or text split on / or ;
  --title: string       # a title above the chart
  --x-title: string     # names the x axis, in place of its column's name; "" leaves it out
  --legend: string      # where the legend goes: top, or none to leave it out
  --explain             # return its choices, reasons and warnings; with --out, also write the file
  --out: path           # write a .png, a .svg, or a .md with a .png beside it
  --theme: string       # dark or light (default: the terminal's colors inline, light in files)
  --height: int         # height in terminal rows; 16 pixels a row in an SVG, 32 in a PNG (default: what the chart needs, up to the terminal's height inline)
  --type: oneof<string, list<string>>  # how to read a column, such as took=ms or [took=ms day=datetime]
  --no-detect-types     # keep text columns as text, and ignore units in columns' names
  --verbose             # also print info on stderr, such as the columns ignored; warnings are always printed
]: any -> any {
  let flags = [] | append (flag start $start) | append (flag end $end) | append (flag duration $duration) | append (flag name $name) | append (flag color $color) | append (flag id $id) | append (flag parent $parent) | append (flag path $path) | append (options $title $x_title $legend $type)
  $in | chart flamechart $flags {explain: $explain, out: $out, theme: $theme, height: $height, detect: (not $no_detect_types), verbose: $verbose}
}

# Draw a chart inline, or say why not
export def "render show" [
  --theme: string  # dark or light (default: the chart's --theme, else the terminal's colors)
]: record -> nothing {
  let chart = $in | expect-chart 'render show'
  let theme = flag theme ($theme | default $chart.theme?)
  # render prints why it can't draw, so there's nothing to add.
  try { $chart.plan | ^render draw --to terminal ...$theme ...(flag height $chart.height?) } catch { null }
}

# Convert a chart to PNG bytes; `save chart.png` uses this
export def "to png" [
  --theme: string          # light or dark (default: the chart's --theme, else light)
  --width: int = 800       # in CSS pixels; the PNG is twice this
]: [record -> binary, binary -> binary] {
  let chart = $in
  # `save x.png` calls this for any value, not only charts: pass bytes through.
  if ($chart | describe) == binary { return $chart }
  let chart = $chart | expect-chart 'to png'
  let theme = $theme | default $chart.theme? | default light
  $chart.plan | ^render draw --to png --theme $theme --width $width ...(flag height $chart.height?) | into binary
}

# Convert a chart to SVG text; `save chart.svg` uses this
export def "to svg" [
  --theme: string          # light or dark (default: the chart's --theme, else light)
  --width: int = 800       # in CSS pixels
]: [record -> string, string -> string] {
  let chart = $in
  if ($chart | describe) == string { return $chart }
  let chart = $chart | expect-chart 'to svg'
  let theme = $theme | default $chart.theme? | default light
  $chart.plan | ^render draw --to svg --theme $theme --width $width ...(flag height $chart.height?) | decode utf-8
}

# ---- Running the program

# A flag and its value as one argument, `--name=value`, so that a value
# starting with - isn't read as a flag. Lists are joined with commas.
def flag [name: string, value: any]: nothing -> list<string> {
  match ($value | describe) {
    'nothing' => []
    $t if $t starts-with 'list' => [$"--($name)=($value | str join ',')"]
    _ => [$"--($name)=($value | into string)"]
  }
}

# A flag given once for each value, as `--name=value`: numbers as they are,
# durations in nanoseconds and file sizes in bytes, since `into string` writes
# `1sec 500ms` and rounds sizes.
def values [chart: string, name: string, value: any]: nothing -> list<string> {
  if $value == null { return [] }
  let list = if ($value | describe) starts-with 'list' { $value } else { [$value] }
  $list | each {|v|
    let text = match ($v | describe) {
      'duration' => $"($v | into int)ns"
      'filesize' => $"($v | into int)B"
      'int' | 'float' | 'string' => ($v | into string)
      $type => (error make --unspanned {msg: $"render ($chart): --($name) takes numbers, durations and file sizes, not ($type)"})
    }
    $"--($name)=($text)"
  }
}

def measure-axis [chart: string, title: any, min: any, max: any, log: bool]: nothing -> list<string> {
  [] | append (flag y-title $title) | append (values $chart y-min $min) | append (values $chart y-max $max) | append (if $log { ['--y-log'] } else { [] })
}

# The flags every chart takes.
def options [title: any, x_title: any, legend: any, type: any]: nothing -> list<string> {
  [] | append (flag title $title) | append (flag x-title $x_title) | append (flag legend $legend) | append (flag type $type)
}

def chart [name: string, flags: list<string>, o: record]: any -> any {
  let json = $in | as-rows $name | typed-json
  let flags = $flags | append (if $o.detect { [] } else { ['--no-detect-types'] })
  let saved = (flag out $o.out) | append (flag theme $o.theme) | append (flag height $o.height)
  if $o.explain { return (call-render $name ($flags | append '--explain' | append $saved) $json | from json) }
  if $o.out != null {
    let verbose = if $o.verbose { ['--verbose'] } else { [] }
    print -n (call-render $name ($flags | append $saved | append $verbose) $json)
    return
  }
  let made = call-render $name ($flags | append '--plan') $json | from json
  if $o.verbose { for info in $made.info { print -e $"render ($name): ($info)" } }
  for warning in $made.warnings { print -e $"render ($name): warning: ($warning)" }
  {$MARKER: chart, chart: $name, summary: $made.summary, theme: $o.theme, height: $o.height, plan: $made.plan}
}

# Runs render, turning a failure into a Nushell error with its help, and
# passing on what it prints on stderr when it works, such as warnings.
def call-render [name: string, flags: list<string>, input: string]: nothing -> string {
  let result = $input | ^render $name ...$flags | complete
  if $result.exit_code != 0 {
    let lines = $result.stderr | str trim | lines
    # If the chart was drawn but not written, its warnings come first.
    let warnings = $lines | take while {|line| $line starts-with $"render ($name): warning: " }
    let lines = $lines | skip ($warnings | length)
    let help = $lines | skip 1 | str replace -r '^help: ' '' | append $warnings | str join "\n"
    error make --unspanned {msg: ($lines | get -o 0 | default $"render ($name) failed"), help: (if $help == '' { null } else { $help })}
  }
  if $result.stderr != '' { print -e -n $result.stderr }
  $result.stdout
}

# The rows of a table, a dataframe or a list of numbers.
def as-rows [name: string]: any -> any {
  let input = $in
  let type = $input | describe
  if $type =~ 'lazyframe' { return ($input | polars collect | polars into-nu) }
  if $type =~ 'dataframe' { return ($input | polars into-nu) }
  if $type =~ '^(table|list)' and ($input | is-empty) { return [] }
  if $type =~ '^(table|list)' and (($input | first | describe) starts-with record) { return $input }
  if $type =~ '^list<(int|float|number|duration|filesize)>' { return ($input | wrap value) }
  error make --unspanned {msg: $"render ($name): expected a table or a list of numbers, got ($type)"}
}

# JSON with each column's Nushell type, since plain JSON turns durations and
# file sizes into bare numbers, and dates into text.
def typed-json []: list -> string {
  let rows = $in
  let columns = $rows | columns | each {|c|
    let type = $rows | get -o $c | compact | column-type
    if $type != null { {name: $c, type: $type} }
  }
  {$MARKER: table, columns: $columns, rows: $rows} | to json -r
}

# The type to declare for a column of these values, or null for render to look
# at them. Text beside durations, file sizes or datetimes doesn't change it,
# since in JSON those are bare numbers or text themselves.
def column-type []: list -> any {
  let type = $in | describe | str replace ' (stream)' '' | str replace -r '^list<(.*)>$' '$1'
  if $type !~ '^oneof<' {
    return (if $type in [int float number string bool datetime duration filesize] { $type })
  }
  let types = $type | str replace -r '^oneof<(.*)>$' '$1' | split row ', '
  let native = $types | where $it not-in [string glob]
  if ($native | all {|t| $t not-in [datetime duration filesize] }) { return null }
  if ($native | length) == 1 { $native.0 } else { 'mixed' }
}

def expect-chart [command: string]: any -> record {
  let value = $in
  if not (is-chart $value) {
    error make --unspanned {msg: $"($command): the input isn't a chart from render, it's ($value | describe)"}
  }
  $value
}

def is-chart [value: any]: nothing -> bool {
  ($value | describe) starts-with record and ($value | get -o $MARKER) == chart
}

# ---- Drawing at the prompt

# Show anything else as before, without collecting streams. A string hook
# can't be run from a closure, so anything but a closure becomes the default.
def show-default [previous: any] {
  if ($previous | describe) == closure { do $previous } else if (term size).columns >= 100 { table -e } else { table }
}

# `peek` tells a record value from a stream without consuming the stream, so
# other output keeps streaming; collecting a record value is free.
export-env {
  let previous = $env.config?.hooks?.display_output?
  let ours = ($previous | describe) == closure and (view source $previous | str contains 'render-press display hook')
  if not $ours {
    $env.config.hooks.display_output = {||
      # render-press display hook
      peek | metadata access {|m|
        if $m.peek?.type? == record and not $m.peek.stream {
          let value = $in
          if (is-chart $value) { $value | render show } else { $value | show-default $previous }
        } else { show-default $previous }
      }
    }
  }
}
