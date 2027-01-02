# Tests the Nushell module against the render program cargo built.
#
#   nix develop -c cargo build
#   nix develop -c nu tests/nushell.nu

use std/assert
use ../render/mod.nu *

const REPO = path self | path dirname | path dirname
const DAILY_USERS = $REPO | path join tests/fixtures/synthetic/daily-users.csv
const HA_HISTORY = $REPO | path join tests/fixtures/home-assistant/history.json
const RUN_STEPS = $REPO | path join tests/fixtures/synthetic/run-steps.json

def main [] {
  $env.PATH = $env.PATH | prepend ($REPO | path join target debug)
  let results = tests | transpose name run | each {|test|
    try { do $test.run; {test: $test.name, error: null} } catch {|e| {test: $test.name, error: $e.msg} }
  }
  let failed = $results | where error != null
  for result in $results { print $"(if $result.error == null { 'ok  ' } else { 'FAIL' }) ($result.test)" }
  if ($failed | is-not-empty) {
    print ($failed | table -e)
    exit 1
  }
}

def tests [] {
  {
    "--explain returns the plan": {||
      let plan = open $DAILY_USERS | render linechart --explain
      assert (($plan | describe) starts-with record)
    }
    "bar and column charts save the same SVG they draw directly": {||
      let table = [[pipeline result runs]; [build succeeded 22] [build failed 3] [test succeeded 17]]
      let dir = mktemp -d
      let bars = $dir | path join bars.svg
      let columns = $dir | path join columns.svg
      $table | render barchart --y-max 30 --out $bars
      $table | render columnchart --title 'Runs per pipeline' --out $columns
      let bar_plan = $table | render barchart --y-max 30
      let column_plan = $table | render columnchart --title 'Runs per pipeline'
      assert equal $bar_plan.chart barchart
      assert equal $column_plan.chart columnchart
      assert equal ($bar_plan | to svg) (open --raw $bars)
      assert equal ($column_plan | to svg) (open --raw $columns)
      let picks = $table | render columnchart --explain
      assert equal [($picks | used x) ($picks | used y) ($picks | used by)] [pipeline runs result]
      rm -r $dir
    }
    "the suggested aggregation preserves Nushell value types": {||
      let check = {|table, expected|
      let error = try { $table | render barchart } catch {|e| $e}
      assert ($error.rendered | str contains 'math sum') $error.rendered
      let command = $error.rendered
        | str replace -ra '\s*\n\s*' ' '
        | parse -r '(?<command>group-by city --to-table .*?rename city took)'
        | get 0.command
      let script = $"'($table | to nuon)' | from nuon | ($command) | to nuon"
      let result = ^$nu.current-exe -n -c $script | from nuon
      assert equal ($result | get took) $expected
      }
      do $check [[city took]; [Oslo 3] [Oslo 4] [Rome 1]] [7 1]
      do $check [[city took]; [Oslo '3'] [Oslo '4'] [Rome '1']] [7.0 1.0]
      do $check [[city took]; [Oslo 3sec] [Oslo 4sec] [Rome 1sec]] [7sec 1sec]
      do $check [[city took]; [Oslo 3kB] [Oslo 4MB] [Rome 1kB]] [(3kB + 4MB) 1kB]
    }
    "a chart is a value that can be kept": {||
      let chart = open $DAILY_USERS | render linechart --y [active_users]
      assert equal ($chart | get render-press) chart
      assert ($chart.summary | str contains 'y=active_users')
    }
    "save writes PNG and SVG": {||
      let dir = mktemp -d
      let chart = open $DAILY_USERS | render linechart
      $chart | save ($dir | path join c.png)
      $chart | save ($dir | path join c.svg)
      assert equal (open --raw ($dir | path join c.png) | first 4) 0x[89 50 4E 47]
      assert (open --raw ($dir | path join c.svg) | str contains '<svg')
      rm -r $dir
    }
    "save still writes bytes and text that aren't charts": {||
      let dir = mktemp -d
      0x[01 02 03] | save ($dir | path join b.png)
      '<svg/>' | save ($dir | path join s.svg)
      assert equal (open --raw ($dir | path join b.png) | into binary) 0x[01 02 03]
      assert equal (open --raw ($dir | path join s.svg) | decode utf-8) '<svg/>'
      rm -r $dir
    }
    "--out writes Markdown with a PNG beside it": {||
      let dir = mktemp -d
      let result = open $DAILY_USERS | render linechart --out ($dir | path join report.md)
      assert equal $result null
      assert (open --raw ($dir | path join report.md) | str contains '](report.png)')
      assert (($dir | path join report.png) | path exists)
      rm -r $dir
    }
    "--height is kept with the chart and used by --out": {||
      let dir = mktemp -d
      let out = $dir | path join c.svg
      let kept = open $DAILY_USERS | render linechart --height 40 | to svg
      open $DAILY_USERS | render linechart --height 40 --out $out
      for svg in [$kept (open --raw $out)] {
        assert ($svg | str contains '<svg width="800" height="640"')
      }
      rm -r $dir
    }
    "durations stay durations": {||
      let plan = [[at took]; [2026-01-01T00:00:00Z 1sec] [2026-01-02T00:00:00Z 3min] [2026-01-03T00:00:00Z 2min]]
      | render linechart --explain
      assert ($plan | to json | str contains 'duration')
    }
    "native values keep their kinds and roles after to csv": {||
      let table = [[tick elapsed output healthy]; [1 (-90sec) 1.5MB true] [2 2200ms 2MB false]]
      let native = $table | render linechart --x tick --y [elapsed output healthy] --explain
      let csv = $table | to csv | ^render linechart --x tick --y elapsed,output,healthy --explain | from json
      assert equal ($native | select columns panels) ($csv | select columns panels)
      let native_points = $table | render linechart --x tick --y [elapsed output healthy] | get plan | from json | get lines
      let csv_points = $table | to csv | ^render linechart --x tick --y elapsed,output,healthy --plan | from json | get plan | from json | get lines
      assert equal $native_points $csv_points
    }
    "duration and size texts shared with Nushell read alike": {||
      let table = [[tick elapsed output]; [1 '1min 30sec' '1.25GiB'] [2 '00:01:30' '512 B'] [3 '1.25hr' '1.5M']]
      let native = $table | update elapsed { into duration } | update output { into filesize }
      let interpreted = $table | render linechart --x tick | get plan | from json | get lines
      let as_native = $native | render linechart --x tick | get plan | from json | get lines
      assert equal $interpreted $as_native
    }
    "percentage range text reaches its own panel": {||
      let plan = [[tick cpu]; [1 '24%'] [2 '45%']] | render linechart --y-max '75%' --explain
      assert equal $plan.options.y_max '75%'
    }
    "a list of numbers is a table": {||
      let plan = [3 1 4 1 5] | render linechart --explain
      assert (($plan | describe) starts-with record)
    }
    "a dataframe plans as the Nushell values it holds": {||
      # polars into-df stores durations as integers, so they're cast.
      let script = $"
        use '($REPO)/render/mod.nu' *
        let df = [
          [n small ratio stage ok at took size day code wait_ms];
          [1 5 1.5 build true 2026-01-02T10:00:00Z 2sec 1MB '2026-01-02' '12' 5]
          [2 6 2.5 test false 2026-01-02T11:00:00Z 3sec 2MB '2026-01-03' '13' 6]
          [3 null null null null null null null null null null]
        ] | polars into-df | polars cast i8 small | polars cast f32 ratio | polars cast duration<ns> took
        | polars with-column \(polars col at | polars cast date | polars as date\) | polars collect
        let values = $df | polars into-nu
        {
          dataframe: \($df | render linechart --x n --y ratio --explain\)
          lazy: \($df | polars into-lazy | render linechart --x n --y ratio --explain\)
          values: \($values | render linechart --x n --y ratio --explain\)
        } | to nuon"
      let polars = which nu_plugin_polars | get path.0
      let result = ^$nu.current-exe -n --plugins $"[($polars)]" -c $script | complete
      assert equal $result.stderr ''
      let plans = $result.stdout | from nuon
      assert equal $plans.dataframe $plans.values
      assert equal $plans.lazy $plans.values
      assert equal ($plans.dataframe | types) ([
        'n: number' 'small: number' 'ratio: number' 'stage: string' 'ok: bool' 'at: datetime'
        'took: duration' 'size: number' 'day: datetime' 'code: number'
        'wait_ms: duration (ms, from its name)' 'date: datetime'
      ] | str join ', ')
    }
    "a timeline reads Home Assistant history as state changes": {||
      let plan = open $HA_HISTORY | flatten | where entity_id =~ '^(binary_sensor|light|switch)\.' | render timeline --explain
      assert equal [($plan | used start) ($plan | used by) ($plan | used color)] [last_changed entity_id state]
      assert equal ($plan.lanes | length) 7
    }
    "a column has the type of its values that aren't text": {||
      for case in [
        [values kind];
        [[2sec 1sec] duration]
        [[2sec 'unavailable'] duration]
        [[2kB 'unavailable'] filesize]
        [[2026-01-02 'unavailable'] datetime]
        [[1 2.5] 'duration (ms, from its name)']
        [[1 '2'] 'duration (ms, from its name)']
        [[true 'false'] bool]
        [['a' 'b'] string]
        [[2sec 150] mixed]
        [[2sec 2kB 'unavailable'] mixed]
        [[2sec true] mixed]
        [[2sec 1..2] mixed]
        [[2sec ('150' | into glob)] duration]
        [[2026-01-02 1] mixed]
        [[2sec [1 2]] mixed]
        [[1 [1 2]] nested]
      ] {
        # The name gives a unit only to numbers.
        let table = $case.values | enumerate | each {|r| {x: $r.index, y: $r.index, elapsed_ms: $r.item} }
        let types = $table | render linechart --x x --y y --explain | types
        assert equal $types $"x: number, y: number, elapsed_ms: ($case.kind)" ($case.values | to nuon)
      }
    }
    "--type takes text or a list": {||
      let runs = [[n dist took]; [1 '5 km' 90] [2 '6 km' 30]]
      let text = $runs | render linechart --type 'dist=number,took=ms' --explain
      let list = $runs | render linechart --type [dist=number took=ms] --explain
      assert equal $list $text
      assert equal ($list | types) 'n: number, dist: number (from --type), took: duration (ms, from --type)'
    }
    "--type says how to convert a column Nushell typed": {||
      for case in [
        [value type converted];
        [2sec number 2.0]
        [2sec string '2sec']
        [2kB number 2000]
        [2026-01-02T10:00:00+01:00 string '2026-01-02T10:00:00+01:00']
      ] {
        for last in [$case.value null] {
          let table = [[n took]; [1 $case.value] [2 $last]]
          let error = try { $table | render linechart --type $"took=($case.type)" } catch {|e| $e }
          assert ($error.msg | str contains $"took is a ($case.value | describe) in Nushell") $error.msg
          let command = $error.rendered | str replace -ra '\s*\n\s*' ' ' | parse -r '`(?<command>[^`]+)`' | get 0.command
          let script = $"'($table | to nuon)' | from nuon | ($command) | to nuon"
          let converted = ^$nu.current-exe -n -c $script | from nuon
          assert equal $converted.took [$case.converted (if $last == null { null } else { $case.converted })] $command
        }
      }
    }
    "a timeline takes a duration column": {||
      let plan = [[stage at took]; [build 2026-01-01T00:00:00Z 5min] [test 2026-01-01T00:05:00Z 12min] [build 2026-01-01T01:00:00Z 4min]]
      | render timeline --duration took --explain
      assert equal ($plan | used duration) took
      assert equal ($plan.lanes | get name) [build test]
    }
    "a timeline chart saves as PNG": {||
      let dir = mktemp -d
      let chart = open $HA_HISTORY | flatten | where entity_id =~ '^(binary_sensor|light|switch)\.' | render timeline --by [entity_id]
      assert equal $chart.chart timeline
      $chart | save ($dir | path join t.png)
      assert equal (open --raw ($dir | path join t.png) | first 4) 0x[89 50 4E 47]
      rm -r $dir
    }
    "a flame chart nests pipeline steps by their parent ids": {||
      let plan = open $RUN_STEPS | render flamechart --explain
      assert equal [($plan | used name) ($plan | used id) ($plan | used parent) ($plan | used color)] [name id parent_id result]
      assert equal $plan.left_out [Docs build publish]
    }
    "a flame chart nests spans by a list path": {||
      let plan = [[path start took]; [[main] 2026-01-01T00:00:00Z 9sec] [[main load] 2026-01-01T00:00:00Z 2sec] [[main run] 2026-01-01T00:00:02Z 7sec]]
      | render flamechart --explain
      assert equal [($plan | used path) $plan.split_on ($plan | used duration)] [path lists took]
      assert equal [$plan.spans $plan.levels] [3 2]
    }
    "a flame chart converts to SVG with its warnings under it": {||
      let chart = open $RUN_STEPS | render flamechart --theme light
      assert equal $chart.chart flamechart
      let svg = $chart | to svg
      assert ($svg | str contains 'release #482')
      assert ($svg | str contains 'left out 3 spans with no started_at: Docs, build, publish')
    }
    "a chart keeps its theme, unless to svg is given one": {||
      let chart = open $DAILY_USERS | render linechart --theme dark
      assert ($chart | to svg | str contains 'fill="#D0D0D0"')
      assert ($chart | to svg --theme light | str contains 'fill="#333333"')
      assert (open $DAILY_USERS | render linechart | to svg | str contains 'fill="#333333"')
    }
    "warnings go to stderr, with --out too, and info only with --verbose": {||
      let dir = mktemp -d
      let out = $dir | path join steps.svg
      let make = {|flags| $"use '($REPO)/render/mod.nu' *; open '($RUN_STEPS)' | render flamechart ($flags) | ignore" }
      let warning = 'render flamechart: warning: left out 3 spans with no started_at: Docs, build, publish'
      for flags in ['' $"--out '($out)'"] {
        let quiet = ^$nu.current-exe -n -c (do $make $flags) | complete
        assert equal $quiet.exit_code 0
        assert equal ($quiet.stderr | lines) [$warning]
        let verbose = ^$nu.current-exe -n -c (do $make $"($flags) --verbose") | complete
        assert equal ($verbose.stderr | lines) ['render flamechart: ignored: type' $warning]
      }
      assert (open --raw $out | str contains 'left out 3 spans')
      rm -r $dir
    }
    "drawing a saved chart doesn't repeat plan warnings": {||
      let code = $"use '($REPO)/render/mod.nu' *; let table = [[day temp]; ['2026-03-01' 20] ['2026-03-01' 21] ['2026-13-45' 22] ['2026-03-02' 23]]; let chart = $table | render linechart; $chart | to png | ignore"
      let result = ^$nu.current-exe -n -c $code | complete
      assert equal $result.exit_code 0
      let warnings = $result.stderr | lines | where {|line| $line | str contains 'warning:'}
      assert equal ($warnings | length) 1 $result.stderr
    }
    "a misspelled column is an error with help": {||
      let error = try { open $DAILY_USERS | render linechart --x datee; null } catch {|e| $e }
      assert ($error.msg | str contains "no column named 'datee'")
      assert ($error.details.help | str contains 'date (datetime)')
    }
    "an empty table says it has no rows": {||
      for input in [[] ([[a]; [1]] | where a > 5)] {
        let error = try { $input | render timeline; null } catch {|e| $e }
        assert equal $error.msg 'render timeline: nothing to draw: the table has no rows'
      }
    }
    "--y and --by take one column or a list": {||
      let one = open $DAILY_USERS | render linechart --y active_users --by platform --explain
      let list = open $DAILY_USERS | render linechart --y [active_users] --by [platform] --explain
      assert equal [($one | used y) ($one | used by)] [active_users platform]
      assert equal $one $list
    }
    "--title, --x-title and --legend reach every chart, with --out too": {||
      let dir = mktemp -d
      let flags = {title: '-5% faster', x_title: '', legend: none}
      for chart in [
        (open $DAILY_USERS | render linechart --title $flags.title --x-title $flags.x_title --legend $flags.legend --explain)
        (open $HA_HISTORY | flatten | where entity_id =~ '^light\.' | render timeline --title $flags.title --x-title $flags.x_title --legend $flags.legend --explain)
        (open $RUN_STEPS | render flamechart --title $flags.title --x-title $flags.x_title --legend $flags.legend --explain)
      ] {
        assert equal $chart.options $flags
      }
      # The same options draw the same chart from a chart value as with --out.
      let out = $dir | path join c.svg
      for draw in [
        {|out| open $DAILY_USERS | render linechart --title $flags.title --x-title $flags.x_title --legend $flags.legend --out $out }
        {|out| open $HA_HISTORY | flatten | where entity_id =~ '^light\.' | render timeline --title $flags.title --x-title $flags.x_title --legend $flags.legend --out $out }
        {|out| open $RUN_STEPS | render flamechart --title $flags.title --x-title $flags.x_title --legend $flags.legend --out $out }
      ] {
        do $draw $out | ignore
        let saved = open --raw $out
        assert ($saved | str contains "\n-5% faster\n")
        assert equal $saved (do $draw null | to svg)
      }
      let out = $dir | path join c.md
      open $DAILY_USERS | render linechart --title '-5% faster' --out $out
      assert equal (open --raw $out) "![linechart: -5% faster](c.png)\n"
      rm -r $dir
    }
    "--y-min and --y-max take numbers, durations and sizes, one or a list": {||
      let rows = 0..9 | each {|i| {t: $i, took: ($i * 100ms), size: ($i * 1MB), count: ($i * 3)} }
      let chart = $rows | render linechart --x t --y-min [-5 150ms] --y-max [30 2sec 5MB] --explain
      assert equal $chart.options {y_min: '-5, 150 ms', y_max: '30, 2 s, 5 MB'}
      let one = $rows | render linechart --x t --y-min 0.5 --y-max 1.5e1 --explain
      assert equal $one.options {y_min: '0.5', y_max: '15'}
      let dir = mktemp -d
      let out = $dir | path join c.svg
      let draw = {|out| $rows | render linechart --x t --y-title Load --y-min [-5 150ms] --y-max [30 2sec 5MB] --out $out }
      do $draw $out | ignore
      assert equal (open --raw $out) (do $draw null | to svg)
      rm -r $dir
      let error = try { $rows | render linechart --y-max [2026-01-01]; null } catch {|e| $e }
      assert equal $error.msg 'render linechart: --y-max takes numbers, durations and file sizes, not datetime'
    }
    "--y-log and --x-log draw durations on log scales": {||
      let rows = 1..6 | each {|i| {size: (10 ** $i), took: ((2 ** $i) * 1ms)} }
      let chart = $rows | render linechart --x size --y-log --x-log --explain
      assert equal $chart.options {y_log: true, x_log: true}
      let dir = mktemp -d
      let out = $dir | path join c.svg
      let draw = {|out| $rows | render linechart --x size --y-log --x-log --y-min 1ms --out $out }
      do $draw $out | ignore
      let saved = open --raw $out
      assert ($saved | str contains "\n10ms\n")
      assert equal $saved (do $draw null | to svg)
      rm -r $dir
    }
    "--explain with --out writes the same file and returns what it drew": {||
      let dir = mktemp -d
      let out = $dir | path join c.svg
      let explained = open $DAILY_USERS | render linechart --explain --out $out --theme dark --height 40
      let saved = open --raw $out
      open $DAILY_USERS | render linechart --out $out --theme dark --height 40
      assert equal $saved (open --raw $out)
      assert equal $explained.wrote [$out]
      assert equal ($explained | reject wrote) (open $DAILY_USERS | render linechart --explain | reject wrote)
      rm -r $dir
    }
    "a file that can't be written is the error, with the warnings as help": {||
      for explain in [true false] {
        let error = try {
          [[x y]; [1 1] [2 0] [3 2]] | render linechart --y-log --out /no-such-folder/c.svg --explain=$explain
          null
        } catch {|e| $e }
        assert ($error.msg | str starts-with "render: can't write /no-such-folder/c.svg") $error.msg
        assert ($error.details.help | str contains 'left out 1 point of y') $error.details.help
      }
    }
    "render show without a terminal says why and prints no image": {||
      let script = $"use '($REPO)/render/mod.nu' *; open '($DAILY_USERS)' | render linechart | render show"
      let result = with-env {TERM_PROGRAM: vscode} { ^$nu.current-exe -n -c $script | complete }
      assert equal $result.exit_code 0
      assert not ($result.stdout | str contains "\u{1b}")
      assert ($result.stderr | str contains "didn't draw")
    }
    "the display hook keeps a closure hook running": {||
      let script = $"
        $env.config.hooks.display_output = {|| $in | each {|v| $'mine: \($v\)' } | str join ',' | print }
        use '($REPO)/render/mod.nu' *
        [1 2] | do $env.config.hooks.display_output
      "
      let result = ^$nu.current-exe -n -c $script | complete
      assert equal ($result.stdout | str trim) 'mine: 1,mine: 2'
    }
    "render init nu prints a module that keeps its helpers private": {||
      let dir = mktemp -d
      mkdir ($dir | path join render)
      ^render init nu | save ($dir | path join render mod.nu)
      let script = 'use render *
        {
          commands: (scope commands | where name in [chart flag "render linechart"] | get name)
          hook: ($env.config.hooks.display_output | describe)
        } | to nuon'
      let result = ^$nu.current-exe -n -I $dir -c $script | complete
      rm -r $dir
      assert equal ($result.stdout | from nuon) {commands: ['render linechart'], hook: closure}
    }
    "the README's install steps load the module from the first start": {||
      let home = mktemp -d
      let config = $home | path join config nushell
      mkdir ($config | path join scripts mine)
      readme-nushell-setup | save ($config | path join config.nu)
      # Your own module can use render, even in a script, which doesn't autoload
      $"use render *\nexport def x [] { open '($DAILY_USERS)' | render linechart --explain | get drawn_as }"
      | save ($config | path join scripts mine mod.nu)
      "use mine\nmine x | print" | save ($home | path join script.nu)
      let dirs = {XDG_CONFIG_HOME: ($home | path join config), XDG_DATA_HOME: ($home | path join data)}
      let shell = with-env $dirs {
        '' | ^$nu.current-exe -e 'scope commands | where name == "render linechart" | length | print; exit' | complete
      }
      let script = with-env $dirs { ^$nu.current-exe ($home | path join script.nu) | complete }
      let saved = $config | path join scripts render mod.nu | path exists
      rm -r $home
      assert equal [($shell.stdout | str trim) ($script.stdout | str trim) $saved] ['1' lines true]
    }
  }
}

# The columns `--explain` says were used for a flag, as in `cpu, mem`.
def used [flag: string]: record -> string {
  $in.columns | where {|c| $flag in $c.use } | get name | str join ', '
}

# Each column's type in what `--explain` returned, as in `n: number, took: duration`.
def types []: record -> string {
  $in.columns | each {|c| $'($c.name): ($c.type)' } | str join ', '
}

# The Nushell setup in the README's Install section, so the test follows the
# steps people copy.
def readme-nushell-setup []: nothing -> string {
  let setup = open --raw ($REPO | path join README.md) | lines
  | skip until {|l| $l == '## Install' }
  | skip until {|l| $l == '```nu' } | skip 1
  | take until {|l| $l == '```' }
  | str join "\n"
  assert ($setup | str contains 'render init nu')
  $setup
}
