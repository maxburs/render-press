# Home Assistant history

A real week of Home Assistant history, in the shape `http get` gets from
`/api/history/period`. To make it again, set `$env.HA_URL` and `$env.HA_TOKEN`:
```nu
nu anonymize.nu pull /tmp/ha-raw/history.json  # raw: keep it outside the repo
nu anonymize.nu /tmp/ha-raw/history.json; rm -r /tmp/ha-raw
```

This leaves out people, presence, location and security, and on/off entities
switched off schedule, which show routines. IDs, names and attributes are
generic, numeric sensors keep a state per 15 minutes, and the week starts on
Monday 2026-01-05 at 00:00 UTC, keeping weekdays, local times and intervals.

- `binary_sensor.battery_1`: timeline lane, always off, with 1 unavailable gap.
- `binary_sensor.problem_1`: timeline lane, on or unavailable, with 90 unavailable gaps that add up to most of the week.
- `light.light_1`: timeline lane, on/off, 39 changes and 1 unavailable gap.
- `light.light_2`: timeline lane, unavailable all week.
- `sensor.battery_1`: line, %, 23 states and 1 unavailable gap.
- `sensor.humidity_1`: line, %, 653 states and 1 unavailable gap.
- `sensor.power_1`: line, W, 9 states and 4 unavailable gaps.
- `sensor.temperature_1`: line, °F, 646 states and 1 unavailable gap.
- `switch.switch_1`: timeline lane, always off, with 7 unavailable gaps.
- `switch.switch_2`: timeline lane, always off, with 5 unavailable gaps.
- `switch.switch_3`: timeline lane, always off, with 4 unavailable gaps.
