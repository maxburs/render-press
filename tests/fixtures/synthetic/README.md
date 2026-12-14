# Synthetic fixtures

Made-up tables for testing which columns `render` picks. [make.nu](make.nu)
writes them, the same bytes every time. After changing it, run
`nu tests/fixtures/synthetic/make.nu` and commit the script and files together.
For timing, `nu tests/fixtures/synthetic/make.nu --rows 200000 --out /tmp/ci-runs-200k.json`
writes a longer ci-runs (about 40 MB, running into 2049) whose first rows match
ci-runs.json; don't commit it.

| File | Rows | Contents |
|---|---|---|
| `ci-runs.json` | 1,363 | CI runs of four pipelines (build, test, deploy, nightly) over 60 days, oldest first |
| `daily-users.csv` | 355 | Daily active users over 90 days, one row per date and platform |
| `daily-users-wide.json` | 89 | The same users, one row per date with a column per platform |
| `run-steps.json` | 36 | The stages, jobs and tasks of one pipeline run |

What `render` should draw by default, and what each file tests:

- **ci-runs.json:** `render timeline` → one lane per pipeline, bars from `started_at` to `finished_at`, colored by `result`. `run_id` is a unique, sorted integer that must not be plotted; timestamps are ISO strings with an offset; the last run hasn't finished, so its `finished_at`, `duration_s` and `result` are null. Tests time out (failed, about 30 minutes) from 2 to 5 November, nightly fails about 30% of the time, and weekends are quiet.
- **ci-runs.json, aggregated:** daily success rate or median `duration_s` per pipeline → `render linechart` with one line per pipeline. On the raw rows, pipeline, branch, trigger and result all repeat, which tests the limit of about 10 lines.
- **daily-users.csv:** `render linechart` → x=date, y=active_users, one line per platform. `release` is an integer code that comes before `active_users` and isn't named like an ID, so it tests whether `render` can tell codes from measures. Dates are date-only strings; 11 October is missing for every platform and 3 November for tablet only, so lines should break there. Desktop and web dip at weekends; mobile and tablet peak.
- **daily-users-wide.json:** `render linechart` → x=date, one line for each of `web`, `mobile`, `desktop` and `tablet`. They're all user counts but range from about 1,000 to 15,000, which tests when measures share an axis; `tablet` is null on 3 November.
- **run-steps.json:** `render flamechart` → the run on the top row, its stages below it, then jobs, then tasks, linked by `id` and `parent_id`, from `started_at` to `finished_at`, colored by `result`. The Build stage runs three jobs in parallel and Test runs two, so their tasks overlap in time and each job needs its own band of rows. A smoke test fails, which fails its job, its stage and the run. The Docs job and its tasks were skipped, so their times are null; `type` (run, stage, job or task) and `id` shouldn't be drawn.
