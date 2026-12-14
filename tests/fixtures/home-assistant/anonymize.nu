# Makes history.json, the Home Assistant fixture beside this script: a week of
# real history from Home Assistant's REST API, anonymized. See README.md.
#
#   $env.HA_URL = 'http://homeassistant.local:8123'
#   $env.HA_TOKEN = '<a long-lived access token>'
#   nu anonymize.nu pull /tmp/ha-raw/history.json   # the raw pull, outside the repo
#   nu anonymize.nu /tmp/ha-raw/history.json        # writes history.json
#
# Both steps leave out anything that could reveal people, presence, location
# or security, and the second keeps only a few entities, renamed by domain and
# role, with their timestamps moved to the week of 2026-01-05.

const HERE = path self .
const REPO = path self ../../..

# The Monday the fixture starts on.
const START = 2026-01-05T00:00:00Z

# Domains that track people, presence, location or security.
const PRIVATE_DOMAINS = [alarm_control_panel camera device_tracker lock media_player person zone]
# Domains that can be kept. Anything else, such as automations or weather, is left out.
const DOMAINS = [binary_sensor light sensor switch]
# Device classes that can be kept, by domain, in the order `main` prefers
# them. Motion, occupancy, presence, door, window, opening and the rest aren't.
const CLASSES = {
  binary_sensor: [problem plug power battery]
  sensor: [temperature humidity power battery signal_strength voltage]
}
# Words in an entity's ID or name that leave it out. A word matches itself,
# and words of four letters or more also match words they start, so `door`
# matches `doorbell` but not `indoor`. `s` is the possessive in `max_s_phone`.
const PRIVATE_WORDS = [
  s person people guest kid kids child baby nursery bed bedroom bedside sleep
  presence occupan motion arriv away home vacation
  door window opening garage gate lock alarm siren camera security privacy
  zone location gps latitude longitude geocod distance travel tracker
  phone iphone ipad pixel watch tablet laptop macbook car vehicle
  activity steps heart health
  ip mac serial address network wifi ssid bssid
  weather forecast outdoor outside sun moon
]
const ON_OFF = [on off unavailable unknown]
const GAP = [unavailable unknown]

# Anonymize a raw Home Assistant history pull into history.json.
#
# Keeps on/off entities (binary sensors, switches and lights) that changed
# only on a schedule, since people's switching shows their routines: those
# with the most unavailable gaps, one per pattern of gaps, then the most
# changes. And keeps one numeric sensor of each device class, with the most
# gaps, then states, thinned to the first state in each `--every` interval and
# those either side of a gap. Each gets a generic ID and name, such as
# sensor.temperature_1, and keeps only its unit_of_measurement, device_class
# and state_class attributes. Timestamps move by one constant offset, so that
# local midnight on the Monday the data starts in becomes
# 2026-01-05T00:00:00Z: weekdays, local times of day and every interval stay
# the same, and the time zone is hidden.
def main [
  raw: path                   # the raw history, a list of each entity's list of states, as `pull` saves it
  --out: path                 # where to write the fixture (default: history.json beside this script)
  --lanes: int = 7            # on/off entities to keep
  --lines: int = 4            # numeric sensors to keep
  --every: duration = 15min   # keep numeric sensors' first state in each interval this long
  --exclude: string           # also leave out entities whose ID or name matches this regex, such as people's names
]: nothing -> nothing {
  let out = $out | default ($HERE | path join history.json)
  let history = open $raw | where ($it | is-not-empty)
  let people = $history | each { first } | where entity_id starts-with 'person.' | people-words

  let entities = $history | each {|states|
    let id = $states.0.entity_id
    let attributes = $states | best-attributes
    let reason = private-reason $id $attributes $people $exclude
    if $reason != null { return {id: $id, reason: $reason} }
    $states | stats $id $attributes
  }
  let candidates = $entities | where reason? == null
  let excluded = $entities | where reason? != null | select id reason
    | append ($candidates | where kind == null | each { {id: $in.id, reason: 'state values'} })
    | append ($candidates | where kind == lane and not scheduled | each { {id: $in.id, reason: 'on/off changes not on a schedule'} })

  let lanes = $candidates | where kind == lane and scheduled
    | sort-by {|e| 0 - $e.gaps } {|e| 0 - $e.toggles } id
    | uniq-by gap_pattern
    | first $lanes
  let lines = $candidates | where kind == line | pick-lines $lines
    | each {|e| let states = $e.states | thin $every; $e | merge {states: $states, rows: ($states | length)} }
  let kept = $lanes | append $lines
  let excluded = $excluded | append ($candidates | where kind != null and id not-in $kept.id and id not-in $excluded.id | each { {id: $in.id, reason: 'not selected'} })

  if ($kept | is-empty) { error make --unspanned {msg: $"No entities in ($raw) could be kept."} }
  if ($lanes | where gaps > 0 | length) < 2 {
    print --stderr "Warning: fewer than two of the on/off entities kept have unavailable gaps."
  }

  let renamed = $kept | rename-generic | sort-by new_id
  let offset = $kept | get states | flatten | get last_changed | each { into datetime } | math min | offset
  let fixture = $renamed | each {|e| $e.states | each { anonymize-state $e.new_id $e.name $offset } }
  let json = $fixture | each {|states| $states | each { to json --raw } | str join ",\n" } | str join "\n],\n[\n" | $"[\n[\n($in)\n]\n]\n"
  let bytes = $json | str length --utf-8-bytes
  if $bytes > 1_000_000 {
    error make --unspanned {msg: $"The fixture would be ($bytes | into filesize), over 1 MB.", help: "Raise --every, or lower --lanes or --lines."}
  }
  $json | save --force $out

  print $"Wrote ($out): ($renamed | length) entities, ($fixture | flatten | length) states, ($bytes | into filesize)."
  print "Kept, as README.md lists them:"
  print ($renamed | each { describe-entity } | str join "\n")
  print "Left out:"
  $excluded | group-by reason | items {|reason, ids| {reason: $reason, entities: ($ids | length)} } | sort-by reason | print
}

# Pull a week of history from Home Assistant's REST API into `raw`, outside
# the repo, for `main` to anonymize. Needs $env.HA_URL, such as
# http://homeassistant.local:8123, and $env.HA_TOKEN, a long-lived access
# token from your Home Assistant profile's Security tab.
#
# Gets every entity's current state from /api/states, leaves out those that
# could reveal people, presence, location or security, and gets the history of
# the rest from /api/history/period, keeping its shape. Home Assistant keeps
# 10 days of history by default, so the default week is all there from Sunday
# to Wednesday.
def "main pull" [
  raw: path           # where to save the raw history
  --start: datetime   # when the week starts (default: midnight on the last Monday at least six days ago)
  --exclude: string   # also leave out entities whose ID or name matches this regex
]: nothing -> nothing {
  if ($raw | path expand) starts-with ($REPO | path expand) {
    error make --unspanned {msg: "Save the raw history outside the repo: it isn't anonymized."}
  }
  let url = $env.HA_URL? | default '' | str trim --right --char '/'
  if ($url | is-empty) or ($env.HA_TOKEN? | is-empty) {
    error make --unspanned {msg: "Set $env.HA_URL to Home Assistant's address and $env.HA_TOKEN to a long-lived access token."}
  }
  let headers = {Authorization: $"Bearer ($env.HA_TOKEN)"}
  let start = $start | default (last-monday)
  let end = $start + 1wk
  let time = {|t| $t | format date '%Y-%m-%dT%H:%M:%S%:z' | url encode }

  let states = http get --headers $headers $"($url)/api/states"
  let people = $states | where entity_id starts-with 'person.' | people-words
  let checked = $states | each {|s| {id: $s.entity_id, reason: (private-reason $s.entity_id $s.attributes $people $exclude)} }
  let ids = $checked | where reason == null | get id
  let history = $ids | chunks 40 | each {|chunk|
    http get --headers $headers $"($url)/api/history/period/(do $time $start)?end_time=(do $time $end)&filter_entity_id=($chunk | str join ',')"
  } | flatten

  mkdir ($raw | path dirname)
  $history | to json --raw | save --force $raw
  print $"Saved the history of ($history | length) of ($states | length) entities, for the week from ($start | format date '%F %R %:z'), to ($raw)."
  print "Left out:"
  $checked | where reason != null | group-by reason | items {|reason, ids| {reason: $reason, entities: ($ids | length)} } | sort-by reason | print
}

# Why an entity could reveal people, presence, location or security, or null
# if it doesn't look like it could.
def private-reason [id: string, attributes: record, people: list<string>, exclude: any]: nothing -> any {
  let domain = $id | split row '.' | first
  let name = $attributes.friendly_name? | default ''
  let words = [$id $name] | each { words } | flatten
  let has = {|word| $words | any {|w| $w == $word or (($word | str length) >= 4 and ($w | str starts-with $word)) } }
  if $domain in $PRIVATE_DOMAINS { return 'people, presence, location or security domain' }
  if $domain not-in $DOMAINS { return 'other domain' }
  if $domain in $CLASSES and $attributes.device_class? not-in ($CLASSES | get $domain) { return 'device class' }
  if ($PRIVATE_WORDS | any {|word| do $has $word }) { return 'name hints at people, presence, location or security' }
  if ($people | any {|person| $person in $words }) { return "person's name" }
  if $exclude != null and ($id =~ $exclude or $name =~ $exclude) { return 'matches --exclude' }
  null
}

# The lowercase words in an entity ID or name.
def words []: string -> list<string> {
  $in | str lowercase | split row --regex '[^a-z0-9]+' | where ($it | is-not-empty)
}

# The words in the IDs and names of `person` entities' states.
def people-words []: list<record> -> list<string> {
  each {|p| [($p.entity_id | str replace 'person.' '') ($p.attributes?.friendly_name? | default '')] | each { words } | flatten }
  | flatten | where ($it | str length) >= 3 | uniq
}

# The attributes of an entity's first state that isn't a gap, which has its
# device class and unit, or else of its first state.
def best-attributes []: list<record> -> record {
  let states = $in
  $states | where state not-in $GAP and attributes? != null | append $states | first | get attributes? | default {}
}

# An entity's states, with what `main` needs to choose and rename it: whether
# it's an on/off lane or a numeric line, if either, its unavailable gaps and
# when they started, and its on/off changes and whether they all came on a
# schedule, within seconds of a quarter hour.
def stats [id: string, attributes: record]: list<record> -> record {
  let states = $in
  let domain = $id | split row '.' | first
  let values = $states | get state
  let readings = $values | where $it not-in $GAP
  let numeric = $readings | all {|v| ($v | try { into float } catch { null }) != null }
  let kind = if $domain == sensor {
    if $numeric and ($readings | is-not-empty) and $attributes.unit_of_measurement? != null { 'line' }
  } else if ($values | all { $in in $ON_OFF }) { 'lane' }
  let gap_starts = [{state: start}] | append $states | window 2
    | where {|w| $w.0.state not-in $GAP and $w.1.state in $GAP }
    | each { $in.1.last_changed | str substring 0..15 }
  let changes = if $kind == lane {
    $states | where state not-in $GAP | window 2 | where {|w| $w.0.state != $w.1.state } | each { $in.1.last_changed | into datetime }
  } else { [] }
  {
    id: $id
    domain: $domain
    unit: $attributes.unit_of_measurement?
    device_class: $attributes.device_class?
    role: (role $domain $attributes $id)
    kind: $kind
    rows: ($states | length)
    readings: ($readings | length)
    first_reading: ($readings | first 1 | get 0?)
    gaps: ($gap_starts | length)
    # Entities of one device share their gaps, to the minute.
    gap_pattern: (if ($gap_starts | is-empty) { $id } else { $gap_starts | str join ',' })
    toggles: ($changes | length)
    scheduled: ($changes | all {|t| (($t | format date '%M' | into int) mod 15 == 0) and (($t | format date '%S' | into int) < 10) })
    states: $states
  }
}

# The first state in each `every` interval, and the states either side of a gap.
def thin [every: duration]: list<record> -> list<record> {
  let size = $every | into int
  let states = $in | each {|s| $s | insert bucket (($s.last_changed | into datetime | into int) // $size) }
  [{state: start, bucket: null}]
  | append $states
  | window 2
  | where {|w| $w.1.state in $GAP or $w.0.state in $GAP or $w.0.bucket != $w.1.bucket }
  | each { $in.1 | reject bucket }
}

# A generic role for an entity's new ID, such as temperature, plug or light.
def role [domain: string, attributes: record, id: string]: nothing -> string {
  match $domain {
    sensor | binary_sensor => $attributes.device_class
    switch => (if $attributes.device_class? == outlet or ($id | words | any { $in in [plug outlet] }) { 'plug' } else { 'switch' })
    _ => $domain
  }
}

# Up to `count` numeric sensors: the one with the most unavailable gaps, then
# states, of each device class in the order CLASSES lists, then the next best.
def pick-lines [count: int]: list<record> -> list<record> {
  let ranked = $in | sort-by {|e| 0 - $e.gaps } {|e| 0 - $e.rows } id
  let best = $CLASSES.sensor | each {|class| $ranked | where device_class == $class | first 1 } | flatten
  $best | append ($ranked | where id not-in $best.id) | first $count
}

# Each entity with a new ID and name, its domain and role numbered in the
# order kept, such as sensor.temperature_1 and "Temperature 1".
def rename-generic []: list<record> -> list<record> {
  let kept = $in
  $kept | enumerate | each {|e|
    let number = $kept | first ($e.index + 1) | where domain == $e.item.domain and role == $e.item.role | length
    $e.item
    | insert new_id $"($e.item.domain).($e.item.role)_($number)"
    | insert name $"($e.item.role | str replace --all '_' ' ' | str capitalize) ($number)"
  }
}

# How far to move timestamps so that local midnight on the Monday of the
# earliest one becomes START.
def offset []: datetime -> duration {
  let local = $in | date to-timezone local
  let midnight = $local | format date '%Y-%m-%dT00:00:00%:z' | into datetime
  let weekday = $local | format date '%u' | into int
  $midnight - (($weekday - 1) * 1day) - $START
}

# A state with only the fields and attributes the fixture keeps, renamed and
# moved in time.
def anonymize-state [id: string, name: string, offset: duration]: record -> record {
  let state = $in
  mut out = $state | select ...([entity_id state attributes last_changed last_updated] | where $it in $state)
  if 'entity_id' in $out { $out.entity_id = $id }
  if 'attributes' in $out {
    let attributes = $state.attributes
    $out.attributes = [state_class unit_of_measurement device_class] | where $it in $attributes
      | reduce --fold {} {|key, acc| $acc | insert $key ($attributes | get $key) }
      | insert friendly_name $name
  }
  for field in [last_changed last_updated] {
    if $field in $out { $out = $out | update $field { shift-time $offset } }
  }
  $out
}

# A Home Assistant timestamp moved back by `offset`, in the same format: UTC,
# with microseconds if it had any.
def shift-time [offset: duration]: string -> string {
  let text = $in
  let format = if $text =~ '\.\d' { '%Y-%m-%dT%H:%M:%S%.6f%:z' } else { '%Y-%m-%dT%H:%M:%S%:z' }
  $text | into datetime | $in - $offset | date to-timezone UTC | format date $format
}

# Midnight on the last Monday at least six days ago, in local time.
def last-monday []: nothing -> datetime {
  let day = (date now) - 6day
  let weekday = $day | format date '%u' | into int
  ($day | format date '%Y-%m-%d' | into datetime) - (($weekday - 1) * 1day)
}

# A line for README.md about what `render` should draw from an entity.
def describe-entity []: record -> string {
  let e = $in
  let gaps = match $e.gaps { 0 => 'no unavailable gaps', 1 => '1 unavailable gap', $n => $"($n) unavailable gaps" }
  if $e.kind == lane {
    let pattern = if $e.readings == 0 { 'unavailable all week' } else if $e.toggles == 0 { $"always ($e.first_reading), with ($gaps)" } else { $"on/off, ($e.toggles) changes and ($gaps)" }
    $"- `($e.new_id)`: timeline lane, ($pattern)."
  } else {
    $"- `($e.new_id)`: line, ($e.unit), ($e.rows) states and ($gaps)."
  }
}
