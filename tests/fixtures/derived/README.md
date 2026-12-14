# Derived fixtures

Tables made from the other fixtures with the pipelines the
[line chart prototype](../../../docs/research/2026-12-13-linechart-prototype/README.md)
used, saved so tests read them as files. [make.nu](make.nu) writes them; after
changing it or the fixtures it reads, run `nu tests/fixtures/derived/make.nu`
and commit the script and files together.

| File | Rows | Contents |
|---|---|---|
| `ci-daily.json` | 225 | Each pipeline's daily success rate, from `synthetic/ci-runs.json` |
| `ci-daily-median.json` | 225 | The same, with each day's median `duration_s` |
| `ha-sensors.json` | 1,331 | Home Assistant's numeric sensors, from `home-assistant/history.json`, with states that aren't numbers as nulls |
| `ha-states.json` | 270 | Home Assistant's on/off entities, the timeline lanes, from `home-assistant/history.json` flattened once, so `attributes` stays a record |
