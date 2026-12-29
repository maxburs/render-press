# Cloud operations

## Sources

| Source | Mark | Start column and one value as written | Code | Unit location; unit | End (column and value) | Other time columns in same row |
|---|---|---|---|---|---|---|
| [AWS Step Functions history](https://docs.aws.amazon.com/step-functions/latest/apireference/API_GetExecutionHistory.html) | seen | `timestamp`: `1525283875.58` | U | docs: Unix seconds, fractional milliseconds | pair: `timestamp`: `1525283875.612`, `type`: `ExecutionSucceeded` | `id`, `previousEventId` (sequence, not time) |
| [CloudFormation stack events](https://docs.aws.amazon.com/cli/latest/reference/cloudformation/describe-stack-events.html) | seen | `Timestamp`: `2019-10-02T05:34:29.127Z` | T | values: ISO timestamp | pair: `Timestamp`: `2019-10-02T05:34:29.556Z`, `ResourceStatus`: `UPDATE_COMPLETE` | `OperationId`, `ClientRequestToken` (identifiers) |
| [CloudFormation stack summary](https://docs.aws.amazon.com/cli/latest/reference/cloudformation/describe-stacks.html) | seen | `CreationTime`: `2013-08-23T01:02:15.422Z` | T | values: ISO timestamp | end: `DeletionTime` (none seen); `LastUpdatedTime` is another event | `StackStatus`: `CREATE_COMPLETE`; `StackStatusReason`: `null` |
| [Lambda plain REPORT](https://docs.aws.amazon.com/lambda/latest/dg/lambda-runtime-environment.html#runtimes-lifecycle-invoke-with-errors) | seen | `START`: `2022-12-20T01:00:00.000-08:00` | T | values: ISO timestamp; `ms` in values | pair: `END`: `2022-12-20T01:00:02.500-08:00`; length: `Duration: 3022.91 ms` | `Billed Duration: 3000 ms` |
| [Lambda Telemetry API](https://docs.aws.amazon.com/lambda/latest/dg/telemetry-schema-reference.html) | seen | `start`: `2022-08-02T12:01:23.521Z` (span) | T | values: ISO timestamp; `durationMs` name: ms | length: `durationMs`: `80.0` | enclosing `time`: `2022-10-12T00:01:15.000Z`; `metrics.durationMs`: `140.0` |
| [Azure Activity Log](https://learn.microsoft.com/en-us/azure/azure-monitor/fundamentals/activity-log-schema) | seen | `eventTimestamp`: `2018-01-29T20:42:31.3810679Z` | T | values: ISO timestamp | pair: `eventName.value`: `EndRequest`, `status.value`: `Succeeded`; no second timestamp seen | `submissionTimestamp`: `2018-01-29T20:42:50.0724829Z`; `operationId` |
| [Azure ARM deployment](https://learn.microsoft.com/en-us/azure/azure-resource-manager/templates/deployment-history) | seen | `properties.timestamp`: `2019-11-26T14:18:36.4518358Z` (start vs end unspecified) | T | values: ISO timestamp; duration: ISO 8601 | length: `properties.duration`: `PT26.2091817S` | `provisioningState`: `Failed`; `correlationId` |
| [Azure ARM deployment operation](https://learn.microsoft.com/en-us/azure/azure-resource-manager/templates/deployment-history#deployment-operations-and-error-message) | seen | `properties.timestamp`: `2019-11-26T14:18:36.3177613Z` (start vs end unspecified) | T | values: ISO timestamp; duration: ISO 8601 | length: `properties.duration`: `PT21.0580179S` | `provisioningOperation`: `Create`; `provisioningState`: `Failed` |
| [Google Compute operations](https://cloud.google.com/compute/docs/api/how-tos/api-requests-responses#handling-api-responses) | seen | `startTime`: `2016-03-24T14:53:38.397-07:00` | T | values: RFC3339 | end: `endTime`: `2016-03-24T14:54:07.119-07:00` | `insertTime`: `2016-03-24T14:53:37.788-07:00`; `status`: `DONE` |
| [Google generic long-running operations](https://cloud.google.com/service-usage/docs/reference/rest/v1/operations) | described | none seen; service-specific `metadata` may hold create time | — | docs: service-specific | end: `done`: `true` (documented, no sample value seen); no universal end column | `name`; `error`/`response` |
| [Terraform machine-readable UI](https://developer.hashicorp.com/terraform/internals/machine-readable-ui) | seen | `@timestamp`: `2021-05-25T13:32:41.825308-04:00` | T | values: RFC3339; `elapsed_seconds` name: seconds | pair: `@timestamp`: `2021-05-25T13:32:41.826179-04:00`; length: `elapsed_seconds`: `0` | `type`: `apply_start`/`apply_complete`; `hook.resource.addr` |
| [Pulumi engine events](https://github.com/pulumi/pulumi/blob/master/pkg/engine/lifecycletest/testdata/output/TestAliasURNs/urn-alias-order-0-0/eventstream.json) | seen | `timestamp`: `0` (fixture) | U | [docs](https://www.pulumi.com/docs/reference/pkg/dotnet/Pulumi.Automation/Pulumi.Automation.Events.EngineEvent.html): Unix seconds | pair: `resOutputsEvent`/`resourcePreEvent`, both `timestamp`: `0` | `sequence`: `0`; `summaryEvent.durationSeconds`: `1` |

## Numbers with a unit in the name

- Lambda `durationMs`, `billedDurationMs`, `initDurationMs`, `restoreDurationMs`: lengths in milliseconds, not moments. AWS Step history `timeoutInSeconds`, `heartbeatInSeconds`: limits/lengths, not starts; no actual values seen.
- Terraform `elapsed_seconds`: length in seconds, not a start; seen `0`, `10`, `30`.
- Pulumi `durationSeconds`: total update length in seconds, not a start; fixture `1`. Its event `timestamp` is **Unix seconds** but has no suffix. AWS Step history `timestamp` likewise is Unix, also with no suffix.
- No start/end name with a unit was found holding an offset or arbitrary origin; `startTime`/`endTime` in Compute are datetime text.

## Lengths of spans and runs

- Step: state `0 ms`; execution `32 ms` (sample). CloudFormation: cleanup-to-complete `429 ms` (not full creation).
- Lambda: [report](https://docs.aws.amazon.com/lambda/latest/dg/python-logging.html) `2.75–15.74 ms`, init `113.51–130.49 ms`; telemetry `23.02 ms` response latency, `693.92 ms` invocation, `397.68 ms` init, `15.19 ms` restore (separate examples).
- ARM: failed deployment `26.2091817 s`; operation `21.0580179 s`. Compute: `28.722 s` server span; request-to-end `29.331 s`; another [migration sample](https://cloud.google.com/compute/docs/instances/viewing-compute-operations) shows `0 ms`. Terraform: `0` rounded seconds; timestamps differ by `0.871 ms`; whole sample `593.921 ms`. Pulumi fixture reports `1 s`. No cross-source extrema or full production runs observed.

## Unfinished or missing

- Step history: no terminal event means unfinished; `previousEventId: 0` is a link sentinel, not a time. CloudFormation summary: absent `LastUpdatedTime` until first update; `StackStatusReason: null`.
- Compute: `PENDING` response omits `startTime`/`endTime`; `progress: 0`. Generic Google operations: `done: false` means in progress; neither `error` nor `response` is set.
- Azure activity: `subStatus.value: ""`, `relatedEvents: []`; ARM operation: `statusCode` may be absent before provider response. Pulumi: fixture `timestamp: 0` is not an observed production missing value.

## What the rules get wrong

- **1/2:** AWS `timestamp: 1525283875.58` and Pulumi `timestamp: 0` are Unix seconds despite no suffix; the rule would require a flag, and a bare `timestamp` would not qualify as Unix. Pulumi fixture `0` would otherwise resemble an offset.
- **3/4:** Lambda has `start: 2022-08-02T12:01:23.521Z` plus `durationMs: 80.0`; this is fine, but `initDurationMs` is not a start, and generic `timestamp`/`time` do not identify event pairs. Step events share `timestamp`; choosing a datetime-like start alone cannot produce state spans.
- **4:** CloudFormation `Timestamp` is event time, not a named start/end; Azure `eventTimestamp` is likewise an event. Pairing requires `ResourceStatus` or `operationId`/`eventName`, not adjacent rows.
- **6:** Google `endTime` absent is consistent with unfinished, but a `PENDING` operation's `insertTime` is request time, not server start; don't invent a `startTime`.

## Surprises

- Azure `submissionTimestamp` is ingestion availability, not completion: `18.691415 s` after `eventTimestamp` in the sample.
- Pulumi sequence is monotonically increasing and orders even same-second events; the fixture sets every `sequence` to `0`.
- Terraform concurrent resources interleave; join `hook.resource.addr` before pairing. Azure ARM's `timestamp` is not documented as start or end; don't subtract `duration` to claim a start.
- Lambda suppressed init: report `3022.91 ms` versus paired timestamps `2.5 s`; AWS says report includes extra init. Lambda telemetry's nested span date is inconsistent with its enclosing example date.
