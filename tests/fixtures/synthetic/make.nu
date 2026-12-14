# Writes the synthetic fixtures in this folder, the same bytes every time.
#
#   nu tests/fixtures/synthetic/make.nu
#       rewrites ci-runs.json, daily-users.csv, daily-users-wide.json and
#       run-steps.json here
#   nu tests/fixtures/synthetic/make.nu --rows 200000 --out /tmp/ci-runs-200k.json
#       writes a longer ci-runs, for timing; don't commit it
#
# Nushell's `random` can't be seeded, so `rand` hashes its arguments instead:
# the same arguments always give the same number. The script avoids functions
# such as `math ln` whose last digit can differ between platforms.

const HERE = path self .
const SEED = "nu-render-fixtures-1"
const MINUTE = 60
const HOUR = 3600
const DAY = 86400

def main [
    --rows: int  # write this many ci-runs rows to --out instead of the fixtures
    --out: path  # where to write the --rows version
] {
    if $rows == null and $out == null {
        ci-runs | to json-lines | save --force ($HERE | path join ci-runs.json)
        let users = daily-users
        $users | to csv | save --force ($HERE | path join daily-users.csv)
        $users | widen | to json-lines | save --force ($HERE | path join daily-users-wide.json)
        run-steps | to json-lines | save --force ($HERE | path join run-steps.json)
        return
    }
    if $rows == null or $out == null or $rows < 1 {
        error make {msg: "use --rows and --out together, with at least one row"}
    }
    ci-runs --rows $rows | to json-lines | save --force $out
}

# Random numbers

# A number in [0, 1) that depends only on the arguments
def rand [...key]: nothing -> float {
    let hex = [$SEED ...$key] | str join ":" | hash sha256 | str substring 0..<8
    ($"0x($hex)" | into int) / 4294967296.0
}

# An integer from lo to hi, inclusive
def rand-int [lo: int, hi: int, ...key]: nothing -> int {
    $lo + ((rand ...$key) * ($hi - $lo + 1) | math floor)
}

# Roughly normal, with mean 0 and standard deviation 1: a scaled sum of four
# uniform numbers, which needs no square roots or logarithms
def rand-normal [...key]: nothing -> float {
    let sum = 0..3 | each {|i| rand ...$key $i } | math sum
    ($sum - 2) * 1.7320508
}

# One of the record's keys, chosen with the record's values as weights
def pick [weights: record, ...key]: nothing -> string {
    let target = (rand ...$key) * ($weights | values | math sum)
    mut total = 0
    for choice in ($weights | transpose name weight) {
        $total += $choice.weight
        if $target < $total { return $choice.name }
    }
    $weights | columns | last
}

# Times, as seconds since 1970

def seconds [iso: string]: nothing -> int {
    ($iso | into datetime | into int) // 1_000_000_000
}

def iso [s: int]: nothing -> string {
    $s * 1_000_000_000 | into datetime | format date "%Y-%m-%dT%H:%M:%S%:z"
}

def iso-date [s: int]: nothing -> string {
    $s * 1_000_000_000 | into datetime | format date "%Y-%m-%d"
}

# 0 for Monday to 6 for Sunday
def weekday [s: int]: nothing -> int {
    ($s * 1_000_000_000 | into datetime | format date "%u" | into int) - 1
}

# One JSON object per line: compact, but still readable in a diff
def "to json-lines" []: table -> string {
    let lines = $in | each { to json --raw } | str join ",\n"
    $"[\n($lines)\n]\n"
}

# ci-runs: one row per CI run of four pipelines over 60 days

const CI_FIRST_DAY = "2026-10-02T00:00:00+00:00"
const CI_DAYS = 60
# Tests time out often from a Monday afternoon to a Thursday evening, in days
# from the first day
const CI_INCIDENT = {from: 31.67, to: 34.92}
const BRANCHES = {
    main: 65
    "feature/search": 12
    "feature/export": 10
    "fix/retry-timeouts": 8
    "docs/readme": 5
}

def ci-runs [--rows: int]: nothing -> table {
    let first_day = seconds $CI_FIRST_DAY
    let runs = if $rows == null {
        let cutoff = $first_day + ($CI_DAYS - 1) * $DAY + 20 * $HOUR
        ci-days $first_day 0 $CI_DAYS | where start < $cutoff
    } else {
        # A day's runs all start before the next day's first run, so the
        # first rows of whole days have no gaps
        mut runs = []
        mut day = 0
        while ($runs | length) < $rows {
            $runs = $runs | append (ci-days $first_day $day 60)
            $day += 60
        }
        $runs | first $rows
    }
    # The data was fetched a minute after the last run started, so the last
    # few runs haven't finished
    let now = ($runs | last).start + $MINUTE
    $runs | enumerate | each {|row|
        let run = $row.item
        let end = $run.start + $run.duration
        let done = $end <= $now
        {
            run_id: (48_113 + $row.index * 3 + (rand-int 0 2 ci run_id $row.index))
            pipeline: $run.pipeline
            branch: $run.branch
            started_at: (iso $run.start)
            finished_at: (if $done { iso $end })
            duration_s: (if $done { $run.duration })
            result: (if $done { $run.result })
            trigger: $run.trigger
        }
    }
}

def ci-days [first_day: int, from: int, count: int]: nothing -> table {
    $from..<($from + $count)
    | par-each --keep-order {|day| ci-day $day ($first_day + $day * $DAY) }
    | flatten
    | sort-by start pipeline
}

def ci-day [day: int, midnight: int]: nothing -> table {
    let weekend = (weekday $midnight) >= 5
    let first_day = seconds $CI_FIRST_DAY
    let incident_from = $first_day + ($CI_INCIDENT.from * $DAY | math round)
    let incident_to = $first_day + ($CI_INCIDENT.to * $DAY | math round)

    # nightly runs at 03:00 every day and is flaky; on weekdays someone
    # reruns most failures by hand in the afternoon
    let nightly_at = $midnight + 3 * $HOUR + (rand-int 0 90 ci $day nightly at)
    let nightly = ci-run nightly main schedule $nightly_at 45 0.3 [ci $day nightly]
    let rerun = if $nightly.result == failed and not $weekend and (rand ci $day rerun) < 0.7 {
        let at = $midnight + 15 * $HOUR + (rand ci $day rerun at) * 4 * $HOUR | math round
        [(ci-run nightly main manual $at 45 0.3 [ci $day rerun])]
    } else { [] }

    # Pushes start build and test side by side, mostly in working hours
    # (14:00 to 01:00 UTC); on main, deploy follows if both succeed
    let pushes = if $weekend { rand-int 0 3 ci $day pushes } else { rand-int 9 15 ci $day pushes }
    let pushed = 0..<$pushes | each {|push|
        let key = [ci $day push $push]
        let hours = ((rand ...$key at a) + (rand ...$key at b)) / 2 * 11
        let at = $midnight + (14 + $hours) * $HOUR | math round
        let branch = pick $BRANCHES ...$key branch
        let trigger = if $branch == main { "push" } else { "pull_request" }
        let cancel = if $branch == main { 0.01 } else { 0.04 }
        let build_at = $at + (rand-int 5 40 ...$key build at)
        let build = ci-run build $branch $trigger $build_at 6 0.04 [...$key build] --cancel $cancel
        let test_at = $at + (rand-int 5 40 ...$key test at)
        let test = if $at >= $incident_from and $at < $incident_to {
            ci-run test $branch $trigger $test_at 14 0.65 [...$key test] --cancel $cancel --timeout 30
        } else {
            ci-run test $branch $trigger $test_at 14 0.06 [...$key test] --cancel $cancel
        }
        let deploy = if $branch == main and $build.result == succeeded and $test.result == succeeded {
            let after = [($build.start + $build.duration) ($test.start + $test.duration)] | math max
            [(ci-run deploy main push ($after + (rand-int 10 60 ...$key deploy at)) 4 0.03 [...$key deploy])]
        } else { [] }
        [$build $test ...$deploy]
    } | flatten

    # Now and then, someone deploys by hand
    let manual = if not $weekend and (rand ci $day manual) < 0.1 {
        let at = $midnight + 16 * $HOUR + (rand ci $day manual at) * 6 * $HOUR | math round
        [(ci-run deploy main manual $at 4 0.03 [ci $day manual])]
    } else { [] }

    [$nightly ...$rerun ...$pushed ...$manual]
}

# One run that takes about `minutes` when it succeeds. Failed and canceled
# runs stop partway, unless failures are timeouts.
def ci-run [
    pipeline: string, branch: string, trigger: string, start: int
    minutes: int, fail: float, key: list
    --cancel: float = 0.0
    --timeout: int  # failures run for this many minutes, then stop
]: nothing -> record {
    let usual = $minutes * $MINUTE * (1 + 0.12 * (rand-normal ...$key duration)) | math round
    let roll = rand ...$key result
    let result = if $roll < $fail { "failed" } else if $roll < $fail + $cancel { "canceled" } else { "succeeded" }
    let duration = if $result == succeeded {
        $usual
    } else if $result == failed and $timeout != null {
        $timeout * $MINUTE + (rand-int 5 40 ...$key teardown)
    } else {
        $usual * (0.15 + 0.75 * (rand ...$key stopped)) | math round
    }
    {pipeline: $pipeline, branch: $branch, trigger: $trigger, start: $start, duration: $duration, result: $result}
}

# daily-users: daily active users on four platforms over 90 days

const USERS_FIRST_DAY = "2026-09-01T00:00:00+00:00"
const USERS_DAYS = 90
# No data at all for one day, and none from tablets for another
const USERS_GAP_DAY = 40
const TABLET_GAP_DAY = 63

# Users on day 0, growth per day as a fraction of that, and relative activity
# from Monday to Sunday
const PLATFORMS = [
    {platform: desktop, users: 5200, growth: 0.0005, week: [1.12 1.14 1.13 1.10 1.00 0.75 0.76]}
    {platform: mobile, users: 8100, growth: 0.003, week: [0.95 0.95 0.96 0.97 1.02 1.10 1.08]}
    {platform: tablet, users: 1250, growth: 0.001, week: [0.92 0.92 0.93 0.95 1.00 1.15 1.13]}
    {platform: web, users: 11800, growth: 0.0015, week: [1.08 1.10 1.10 1.07 1.00 0.82 0.83]}
]

# The release each platform was on from a given day. Phones and tablets share
# an app; its release 90 crashed on start for some people until 91 fixed it.
const RELEASES = {
    desktop: [[from release]; [0 41] [20 42] [48 43] [76 44]]
    mobile: [[from release]; [0 87] [8 88] [22 89] [36 90] [38 91] [50 92] [64 93] [78 94]]
    web: [[from release]; [0 312] [6 313] [13 314] [20 315] [27 316] [34 317] [41 318] [48 319] [55 320] [62 321] [69 322] [76 323] [83 324]]
}
const CRASHING_RELEASE = 90

def daily-users []: nothing -> table {
    let first_day = seconds $USERS_FIRST_DAY
    0..<$USERS_DAYS | where $it != $USERS_GAP_DAY | each {|day|
        let midnight = $first_day + $day * $DAY
        $PLATFORMS | each {|p|
            let app = if $p.platform == tablet { "mobile" } else { $p.platform }
            let release = $RELEASES | get $app | where from <= $day | last | get release
            let crash = if $release == $CRASHING_RELEASE { 0.82 } else { 1.0 }
            let noise = 1 + 0.03 * (rand-normal users $day $p.platform)
            let week = $p.week | get (weekday $midnight)
            let users = $p.users * (1 + $p.growth * $day) * $week * $crash * $noise
            {
                date: (iso-date $midnight)
                platform: $p.platform
                release: $release
                active_users: ($users | math round)
            }
        } | where {|row| not ($day == $TABLET_GAP_DAY and $row.platform == tablet) }
    } | flatten
}

# One row per date, with a column of active users for each platform, largest
# first
def widen []: table -> table {
    let long = $in
    let platforms = $PLATFORMS | sort-by users --reverse | get platform
    $long | group-by date --to-table | each {|day|
        $platforms | reduce --fold {date: $day.date} {|platform, row|
            let found = $day.items | where platform == $platform
            $row | insert $platform (if ($found | is-empty) { null } else { $found.0.active_users })
        }
    }
}

# run-steps: the steps of one pipeline run, for flame charts. Stages run one
# after another; the jobs in a stage run in parallel, so their tasks overlap;
# and the tasks in a job run one after another. A smoke test fails, which
# fails its job, stage and run, and the docs job is skipped, so it has no
# times.

const RUN_START = "2026-11-16T09:00:00+00:00"
const RUN_STAGES = [
    {name: Build, jobs: [
        {name: Linux, queued: 5, tasks: [[checkout 12] [restore 48] [build 190] ["unit tests" 125] ["publish artifacts" 22]]}
        {name: macOS, queued: 40, tasks: [[checkout 15] [restore 80] [build 242] ["unit tests" 160] ["publish artifacts" 25]]}
        {name: Windows, queued: 70, tasks: [[checkout 30] [restore 120] [build 330] ["unit tests" 180] ["publish artifacts" 31]]}
    ]}
    {name: Test, jobs: [
        {name: Integration, queued: 8, tasks: [["start services" 45] ["integration tests" 360] ["stop services" 10]]}
        {name: Lint, queued: 12, tasks: [[lint 70] [typecheck 105]]}
    ]}
    {name: Deploy, jobs: [
        {name: Staging, queued: 6, tasks: [["download artifacts" 20] [deploy 150] ["smoke tests" 75 failed]]}
        {name: Docs, skipped: true, tasks: [[build 0] [publish 0]]}
    ]}
]

def run-steps []: nothing -> table {
    mut rows = []
    mut stage_start = (seconds $RUN_START) + 15
    let run_id = 1
    for stage in $RUN_STAGES {
        let stage_id = ($rows | length) + 2
        mut stage_rows = []
        for job in $stage.jobs {
            let job_id = $stage_id + ($stage_rows | length) + 1
            mut at = $stage_start + ($job.queued? | default 0)
            mut task_rows = []
            for task in $job.tasks {
                let id = $job_id + ($task_rows | length) + 1
                let times = if $job.skipped? == true { {start: null, end: null} } else { {start: $at, end: ($at + $task.1)} }
                $task_rows = $task_rows | append {id: $id, parent_id: $job_id, type: task, name: $task.0, started_at: $times.start, finished_at: $times.end, result: (if $job.skipped? == true { 'skipped' } else { $task.2? | default 'succeeded' })}
                if $job.skipped? != true { $at = $at + $task.1 }
            }
            let job_row = if $job.skipped? == true {
                {id: $job_id, parent_id: $stage_id, type: job, name: $job.name, started_at: null, finished_at: null, result: skipped}
            } else {
                {id: $job_id, parent_id: $stage_id, type: job, name: $job.name, started_at: ($stage_start + $job.queued), finished_at: $at, result: (worst ($task_rows | get result))}
            }
            $stage_rows = $stage_rows | append $job_row | append $task_rows
        }
        let jobs = $stage_rows | where type == job and started_at != null
        let stage_end = $jobs | get finished_at | math max
        $rows = $rows | append {id: $stage_id, parent_id: $run_id, type: stage, name: $stage.name, started_at: $stage_start, finished_at: $stage_end, result: (worst ($stage_rows | where type == job | get result))} | append $stage_rows
        $stage_start = $stage_end + 10
    }
    let stages = $rows | where type == stage
    let run = {id: $run_id, parent_id: null, type: run, name: "release #482", started_at: (seconds $RUN_START), finished_at: (($stages | get finished_at | math max) + 5), result: (worst ($stages | get result))}
    [$run] | append $rows | update started_at {|r| if $r.started_at == null { null } else { iso $r.started_at } } | update finished_at {|r| if $r.finished_at == null { null } else { iso $r.finished_at } }
}

# A parent's result: failed if any child failed, else succeeded; skipped
# children don't count
def worst [results: list<string>]: nothing -> string {
    if 'failed' in $results { 'failed' } else { 'succeeded' }
}
