# Seattle fixtures

Real data from the City of Seattle's open data portal,
[data.seattle.gov](https://data.seattle.gov), saved exactly as its SODA API
serves it as CSV. Both datasets are Public Domain according to their metadata,
and use is subject to the portal's
[terms of use](https://data.seattle.gov/stories/s/Terms-of-Use/6ukr-wvup/).
Credit "City of Seattle". The repo's MIT license doesn't cover these files.
The portal can revise its data, so tests must read
these files, never live fetches. To refresh them, run
`nu tests/fixtures/seattle/fetch.nu`, which repeats the same queries, and check
the diff.

| File | Rows | Source |
|---|---|---|
| `fremont-bridge.csv` | 1,464 | [Fremont Bridge bicycle and scooter counter](https://data.seattle.gov/d/65db-xm6k) (`65db-xm6k`): hourly counts, March and April 2025 |
| `drawbridges.csv` | 1,479 | [SDOT Drawbridge Status](https://data.seattle.gov/d/gm8h-9449) (`gm8h-9449`): bridge openings that began in July 2025 |

What `render` should draw by default, and what each file tests:

- **fremont-bridge.csv:** `render linechart` → x=`date`, one line per count. `fremont_bridge` is `fremont_bridge_nb + fremont_bridge_sb`, a redundant total at twice their scale, and the names are cryptic (the dataset's description and display names disagree about which direction is which, so don't rely on them). `date` has no timezone. Spring forward leaves 2025-03-09T02:00 with empty counts, which Nushell's `open` reads as empty strings rather than nulls, so the count columns come out as `oneof<int, string>`. The portal's JSON sends every number as a string.
- **drawbridges.csv:** `render timeline` → one lane per bridge, named by `entityname` rather than the numeric `entityid`, with bars from `opendatetime` to `closedatetime` (no timezone). `minutesopen` repeats close minus open, `entitytype` is always `Bridge`, and `latitude` and `longitude` are constant for each bridge, so none of them should be plotted. Openings last 1 to 16 minutes, except University's 745 minutes from 2025-07-14T20:50, which tests short bars beside a long outlier. Every field is quoted, numbers too.
