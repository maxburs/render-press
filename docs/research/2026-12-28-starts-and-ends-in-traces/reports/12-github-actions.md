# GitHub Actions

## Sources

| Source | Mark | Start column and value | Code | Unit | End: kind, column, value | Other time columns |
|---|---|---|---|---|---|---|
| [REST workflow runs](https://api.github.com/repos/cli/cli/actions/runs/52456042309) | seen | `run_started_at` `2026-12-29T05:23:29Z` | T | values: ISO 8601 | end `updated_at` `2026-12-29T05:23:48Z` (only when completed) | `created_at`, `run_attempt` |
| [REST jobs](https://api.github.com/repos/cli/cli/actions/runs/52456042309/jobs) | seen | `started_at` `2026-12-29T05:23:39Z` | T | values: ISO 8601 | end `completed_at` `2026-12-29T05:23:47Z` | `created_at` |
| [REST steps](https://api.github.com/repos/microsoft/vscode/actions/runs/52456485285/jobs) | seen | `started_at` `2026-12-29T05:28:08Z` | T | values: ISO 8601 | end `completed_at` `null` | `status`, `conclusion` |
| [REST run usage](https://api.github.com/repos/cli/cli/actions/runs/52456042309/timing) | seen | none seen | X | name: ms for lengths | length `run_duration_ms` `19000`; `duration_ms` `0` | `total_ms` `0` |
| [REST check runs](https://api.github.com/repos/cli/cli/commits/19a8e684264c8e5c7e89949c0363c4b9b86fbf06/check-runs) | seen | `started_at` `2026-12-29T05:21:44Z` | T | values: ISO 8601 | end `completed_at` `2026-12-29T05:21:43Z` | `status`, `conclusion` |
| [REST check suites](https://api.github.com/repos/cli/cli/commits/19a8e684264c8e5c7e89949c0363c4b9b86fbf06/check-suites) | seen | `created_at` `2026-12-28T14:40:20Z` | T | values: ISO 8601 | end `updated_at` `2026-12-28T14:49:21Z` (completed) | `status`, `conclusion` |
| [GraphQL WorkflowRun](https://docs.github.com/en/graphql/reference/actions#object-workflowrun) | seen | `createdAt` `2026-12-29T05:23:29Z` | T | values: ISO 8601 | end `updatedAt` `2026-12-29T05:23:48Z` (completed) | `runAttempt` `1`; `checkSuite.createdAt` |
| [GraphQL CheckRun/CheckStep](https://docs.github.com/en/graphql/reference/checks#object-checkrun) | seen | `startedAt` `2026-12-29T05:23:39Z` | T | values: ISO 8601 | end `completedAt` `2026-12-29T05:23:40Z`; length `secondsToCompletion` `1` | `status`, `conclusion` |
| [REST deployments](https://api.github.com/repos/cli/cli/deployments/8613270940) | seen | `created_at` `2026-12-16T21:01:21Z` | T | values: ISO 8601 | end `updated_at` `2026-12-16T21:46:01Z` (last change) | `environment` |
| [REST deployment statuses](https://api.github.com/repos/cli/cli/deployments/8613270940/statuses) | seen | `created_at` `2026-12-16T21:42:19Z` | T | values: ISO 8601 | next/pair: next `created_at` `2026-12-16T21:46:01Z`; not an end column | `updated_at`, `state` |
| [GraphQL deployment/status](https://docs.github.com/en/graphql/reference/deployments#object-deploymentstatus) | seen | `createdAt` `2026-12-16T21:42:19Z` | T | values: ISO 8601 | next/pair: `createdAt` `2026-12-16T21:46:01Z` | `updatedAt`, `state` |
| [gh run view --json](https://cli.github.com/manual/gh_run_view) | seen | `startedAt` `2026-12-29T05:23:29Z` | T | values: ISO 8601 | top-level `updatedAt` `2026-12-29T05:23:48Z`; job/step `completedAt` | `createdAt`, `attempt` |
| [gh run view --log](https://cli.github.com/manual/gh_run_view) | seen | timestamp prefix `2026-12-29T05:23:39.7782057Z` | T | values: ISO 8601 | next log timestamp; no end field | job/step columns |
| [GHALogs run](https://github.com/D2KLab/gha-dataset/blob/master/examples/run.json) | seen | `metadata.run_started_at` `2023-09-21T12:55:26Z` | T | values: ISO 8601 | end `metadata.updated_at` `2023-09-21T17:30:42Z` | `metadata.created_at`, `run_attempt` |
| [GHALogs log insights](https://github.com/D2KLab/gha-dataset/blob/master/examples/run.json) | seen | `start_date` `2023-09-21 17:21:41.391000` | T | values: datetime, no zone; parser strips `Z` | length `duration_sec` `3.420198`; next start, last log for final step | `type`, `action` |
| [Published workflow/job CSV](https://github.com/timbset/github-actions-data/blob/master/workflow_runs_date_spike.csv) | seen | `date` `2023-07-25` (daily aggregate only) | T | values: date, not a span start | length `main min duration` `0,0002662037037` | `main avg duration`, `main max duration` |

## Numbers with a unit in the name

`run_duration_ms`, `duration_ms`, `total_ms`: milliseconds, lengths, not Unix times or offsets. `run_duration_ms=19000` matched the 19-second run; `duration_ms=0` and `total_ms=0` were billing values for a public job lasting 8 seconds. GraphQL `secondsToCompletion` is an integer number of seconds, a length (`1`, `2`, `4`, `0`). GHALogs `duration_sec` is seconds, a length (`3.420198`). No first-party numeric start/end with a unit in its name was seen; no O/M/U/X timestamp was seen. The CSV duration headers have no unit; fractional values are consistent with Excel days, not proven by the source.

## Lengths of spans and runs

REST dispatch: job 8s; steps 0–4s; run 19s. A live job: 18m35s was the longest sampled step in a cancelled run; run 20m27s. GHALogs sample: shortest 0.025306s; longest 10,977.500073s (3h2m57.5s); run 4h35m16s. GHALogs earliest/latest parsed step starts were `12:55:37.649000`/`17:22:22.089000`. Deployment: created to success 44m40s; `in_progress` to success 3m42s.

## Unfinished or missing

Live REST job: `status=in_progress`, `completed_at=null`, `conclusion=null`. Live step `Run CSS order scan`: `started_at=2026-12-29T05:28:08Z`, `completed_at=null`. Pending step `Generate random commit SHA`: `started_at=null`, `completed_at=null`. Queued workflow `47899713679`: `created_at=run_started_at=updated_at=2026-12-07T19:14:10Z`, `conclusion=null`; jobs endpoint returned `[]`. REST check-run docs also show `completed_at=null`. No sentinel dates or `-1` seen.

## What the rules get wrong

- **Rule 4:** `run_started_at` and `updated_at` are datetime start/end for a completed run, but `updated_at` is not an end-word; a queued run’s `updated_at` is not completion. A chart must gate on `status=completed` or use jobs; otherwise a queued run can appear as a zero-width bar, and unfinished runs are indistinguishable from completed ones.
- **Rule 6:** `started_at=null` on the pending step is not an ongoing span; it has not begun. An empty end alone does not distinguish pending from in-progress; `status` does.
- **Rule 3/5:** REST check `pitch-surface`: `started_at=2026-12-29T05:21:44Z`, `completed_at=2026-12-29T05:21:43Z`, `conclusion=skipped`: a negative 1s span. The same row’s job `created_at=2026-12-29T05:21:44Z`. Do not silently draw backward.
- **Rule 4:** `start_date` (GHALogs) is not a start-word and its `duration_sec` is a length; a datetime axis would need explicit selection. It has no `end_date`.

## Surprises

- Workflow reruns reset `run_started_at` [per REST docs](https://docs.github.com/en/rest/actions/workflow-runs); a live run with `run_attempt=1` still had `created_at=2026-12-02T16:44:10Z` versus `run_started_at=2026-12-02T17:01:21Z`.
- [CLI issue #7788](https://github.com/cli/cli/issues/7788) reports 19m02s from `completedAt - startedAt` versus a displayed 15m30s; a later comment reports approval can inflate 1m22s to 18h. [#9769](https://github.com/cli/cli/issues/9769) shows a step beginning `12:19:45Z` before its job’s `12:19:46Z`.
- REST step `started_at=completed_at` occurs for both skipped and successful steps; GHALogs `duration_sec` is inferred from next parsed command, not an API end ([parser](https://github.com/D2KLab/gha-dataset/blob/master/src/logs/parser.py)).
