# Writes the tables in this folder, derived from the other fixtures with the
# pipelines the line chart prototype used, so tests can read them as files.
#
#   nu tests/fixtures/derived/make.nu

const HERE = path self .
const FIXTURES = path self ..

def main [] {
    let daily = ci-daily
    $daily | select day pipeline success_rate | to json-lines | save --force ($HERE | path join ci-daily.json)
    $daily | to json-lines | save --force ($HERE | path join ci-daily-median.json)
    ha-sensors | to json-lines | save --force ($HERE | path join ha-sensors.json)
    ha-states | to json-lines | save --force ($HERE | path join ha-states.json)
}

# Each pipeline's daily success rate and median duration
def ci-daily []: nothing -> table {
    open ($FIXTURES | path join synthetic ci-runs.json)
    | where result != null
    | insert day {|r| $r.started_at | into datetime | format date '%Y-%m-%d' }
    | group-by day pipeline --to-table
    | each {|g| {
        day: $g.day
        pipeline: $g.pipeline
        success_rate: (($g.items | where result == succeeded | length) / ($g.items | length) * 100)
        median_s: ($g.items.duration_s | math median)
    } }
}

# Home Assistant's numeric sensors, with states that aren't numbers as nulls
def ha-sensors []: nothing -> table {
    open ($FIXTURES | path join home-assistant history.json)
    | flatten
    | flatten
    | where entity_id starts-with 'sensor.'
    | update state { try { into float } }
}

# Home Assistant's on/off entities, the timeline lanes, as rows of state changes
def ha-states []: nothing -> table {
    open ($FIXTURES | path join home-assistant history.json)
    | flatten
    | where not ($it.entity_id starts-with 'sensor.')
}

# One record per line, so diffs stay readable
def "to json-lines" []: table -> string {
    let lines = $in | each { to json --raw } | str join ",\n"
    $"[\n($lines)\n]\n"
}
