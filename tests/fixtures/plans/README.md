# Saved plans

Plans saved by `render <chart> --plan` before the chart options RFC added
`options` to plans. `tests/draw.rs` checks that they still draw, and that
reading and writing one gives back the same JSON, so plans that a newer
`render` makes without options stay the same. Don't regenerate them.

| File | Made from |
|---|---|
| `linechart.json` | `render linechart --plan ../synthetic/daily-users-wide.json` |
| `timeline.json` | `render timeline --plan` with the first 40 rows of `../synthetic/ci-runs.json`, in `America/Los_Angeles` |
| `flamechart.json` | `render flamechart --plan ../synthetic/run-steps.json`, in `America/Los_Angeles` |

Each file holds only the `plan` field of what `--plan` prints.
