# Home Assistant history

`history.json` is a week of real Home Assistant history, anonymized, in the
shape `http get` gets from `/api/history/period`: a list of each entity's list
of states. `open history.json | flatten` makes it a table, a row per state.

To make it again, set `$env.HA_URL` to Home Assistant's address and
`$env.HA_TOKEN` to a long-lived access token from your profile's Security tab:

```nu
nu tests/fixtures/home-assistant/anonymize.nu pull /tmp/ha-raw/history.json  # raw, so outside the repo
nu tests/fixtures/home-assistant/anonymize.nu /tmp/ha-raw/history.json       # writes history.json
rm -r /tmp/ha-raw
```

Both steps leave out people, presence, location and security: the person,
device_tracker, zone, camera, lock, alarm_control_panel and media_player
domains, motion, occupancy, door, window and similar sensors, and names that
hint at them or at people. Add `--exclude 'name|other'` for anything else. The
entities kept get generic IDs and names, keep only their `unit_of_measurement`,
`device_class` and `state_class` attributes, and move in time so the week
starts on Monday 2026-01-05 at 00:00 UTC: weekdays, local times of day and
intervals stay the same, and the time zone is hidden.

What `render` should draw from each entity, as `anonymize.nu` prints it: _not
pulled yet._
