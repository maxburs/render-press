# Other CI services

## Sources

“Seen” includes JSON examples printed in linked public docs; live API rows are identified below. Values are quoted, not reconstructed.

|Source|Mark|Start column and value|Code|Unit: where/which|End: kind, column, value|Other time columns|
|---|---|---|---|---|---|---|
|[GitLab pipeline](https://gitlab.com/api/v4/projects/gitlab-org%2Fgitlab/pipelines/3258544439) (live)|seen|`started_at`: `2026-12-29T05:33:11.337Z`|T|values: datetime|end `finished_at`: `2026-12-29T05:36:09.175Z`; length `duration`: `176` (seconds)|`created_at`: `2026-12-29T05:33:10.955Z`; `queued_duration`: `null`|
|[GitLab job](https://gitlab.com/api/v4/projects/gitlab-org%2Fgitlab/pipelines/3258544439/jobs) (live)|seen|`started_at`: `2026-12-29T05:33:11.264Z`|T|values: datetime; docs/examples: seconds for duration|end `finished_at`: `2026-12-29T05:36:07.742Z`; length `duration`: `176.47783`|`created_at`: `2026-12-29T05:33:11.007Z`; `queued_duration`: `0.11081`|
|[CircleCI v1.1 job](https://circleci.com/api/v1.1/project/github/circleci/circleci-docs/244756) (live)|seen|`start_time`: `2026-12-29T02:38:07.128Z`|T|values: datetime; name: `millis`|end `stop_time`: `2026-12-29T02:39:23.62Z`; length `build_time_millis`: `76491`|`queued_at`: `2026-12-29T02:38:05.162Z`; `usage_queued_at`: `2026-12-29T02:38:05.027Z`|
|[CircleCI v1.1 step](https://circleci.com/api/v1.1/project/github/circleci/circleci-docs/244756) (live)|seen|`start_time`: `2026-12-29T02:38:08.803Z`|T|values: datetime; name: `millis`|end `end_time`: `2026-12-29T02:38:08.813Z`; length `run_time_millis`: `10`|none seen|
|[CircleCI v2 job](https://circleci.com/docs/api/v2/index.html#tag/Workflow/operation/listWorkflowJobs) (sample)|seen|`started_at`: `2019-08-24T14:15:22Z`|T|values: datetime|end `stopped_at`: `2019-08-24T14:15:22Z`|none seen|
|[Buildkite job](https://buildkite.com/docs/apis/rest-api/jobs#get-a-job) (sample)|seen|`started_at`: `2015-05-09T21:06:05.000Z`|T|values: datetime|end `finished_at`: `2015-05-09T21:06:20.000Z`|`created_at`: `2015-05-09T21:05:59.874Z`; `runnable_at`: `2015-05-09T21:06:00.000Z`; `concurrency_wait_time_ms`: `null`|
|[Buildkite log](https://buildkite.com/docs/apis/rest-api/jobs#get-a-jobs-log-output) (sample)|seen|`header_times[0]`: `1563337899810051000`|U|inferred: Unix nanoseconds; name gives no unit|next `header_times[1]`: `1563337899811015000` (inferred only); no end column|`size`: `28` (bytes, not time)|
|[Jenkins wfapi run](https://github.com/jenkinsci/pipeline-stage-view-plugin/blob/master/rest-api/README.md) (sample)|seen|`startTimeMillis`: `1413461275770`|U|name: milliseconds|end `endTimeMillis`: `1413461285999`; length `durationMillis`: `10229`|`queueDurationMillis`, `pauseDurationMillis` in [writer](https://github.com/jenkinsci/pipeline-stage-view-plugin/blob/master/rest-api/src/main/java/com/cloudbees/workflow/rest/external/RunExt.java); values none seen|
|[Jenkins wfapi stage](https://github.com/jenkinsci/pipeline-stage-view-plugin/blob/master/rest-api/README.md) (sample)|seen|`startTimeMillis`: `1413461285992`|U|name: milliseconds|length `durationMillis`: `7`; no end column|none seen|
|[Jenkins Blue Ocean run](https://github.com/jenkinsci/blueocean-plugin/blob/master/blueocean-rest/README.md) (sample)|seen|`startTime`: `2016-04-11T17:44:28.344+1000`|T|values: datetime; name: millis for length|end `endTime`: `2016-04-11T17:44:48.608+1000`; length `durationInMillis`: `20264`|`enQueueTime`: `2016-04-11T17:44:28.342+1000`; `estimatedDurationInMillis`: `567`|
|[Jenkins Blue Ocean steps](https://github.com/jenkinsci/blueocean-plugin/blob/master/blueocean-rest/README.md#pipeline-steps-api) (sample)|seen|`startTime`: `2016-05-13T09:37:01.230-0700`|T|values: datetime; name: millis for length|length `durationInMillis`: `1`; no end column|none seen|
|[Azure DevOps timeline](https://dev.azure.com/dnceng-public/public/_apis/build/builds/1749626/timeline?api-version=7.1) (live)|seen|`startTime`: `2026-12-29T04:18:39.1466667Z`|T|values: datetime|end `finishTime`: `2026-12-29T04:18:45.3033333Z`|`lastChangedOn`: `2026-12-29T05:33:00.317Z` (timeline); `parentId` on record|
|[Travis build](https://api.travis-ci.com/build/274693537?include=build.jobs) (live)|seen|`started_at`: `2025-03-26T17:18:49Z`|T|values: datetime; [docs](https://developer.travis-ci.com/resource/build): seconds for `duration`|end `finished_at`: `2025-03-26T17:26:48Z`; length `duration`: `536`|`updated_at`: `2025-03-26T17:26:48.866Z`|
|[Travis job](https://api.travis-ci.com/build/274693537?include=build.jobs) (live)|seen|`started_at`: `2025-03-26T17:19:12Z`|T|values: datetime|end `finished_at`: `2025-03-26T17:26:48Z`; no length field|`created_at`: `2025-03-26T17:18:00.765Z`; `updated_at`: `2025-03-26T17:26:48.866Z`|
|[TeamCity build](https://teamcity.jetbrains.com/guestAuth/app/rest/builds/id:6936879?fields=id,number,startDate,finishDate,queuedDate,statistics(property(name,value))) (live)|seen|`startDate`: `20261229T030804+0000`|T|values: basic ISO datetime|end `finishDate`: `20261229T031004+0000`|`queuedDate`: `20261229T030421+0000`; statistic `BuildDuration`: `120906` (ms)|
|[Drone build](https://docs.drone.io/api/builds/build_info/) (sample)|seen|`started`: `1564085874`|U|inferred: Unix seconds; name gives no unit|end `finished`: `1564086343`|`created`: `1564085874`; `updated`: `1564085874`|
|[Drone step](https://docs.drone.io/api/builds/build_info/) (sample)|seen|`started`: `1564085876`|U|inferred: Unix seconds; name gives no unit|end `stopped`: `1564085901`|`version`: `4` (not time)|

## Numbers with a unit in the name

Jenkins `startTimeMillis` and `endTimeMillis` are **Unix**, not offsets; `durationMillis` is a length. CircleCI `build_time_millis` and `run_time_millis`, and Blue Ocean `durationInMillis`/`estimatedDurationInMillis`, are lengths. Buildkite `concurrency_wait_time_ms` is a length; sample `null`, docs say `0` means no wait. No unit-bearing start/end was found holding an offset or arbitrary origin. TeamCity `elapsedSeconds`/`leftSeconds`/`estimatedTotalSeconds` are lengths ([docs](https://www.jetbrains.com/help/teamcity/rest/progressinfo.html)); `startDate`/`finishDate` are datetime strings.

## Lengths of spans and runs

GitLab job 176.478 s; pipeline wall 177.838 s. CircleCI actions 10–49,382 ms; jobs 76.491/103.502 s. Buildkite job 15 s. Jenkins stages 7–15,029 ms; runs 10.229/26.781 s. Blue Ocean steps 1–272 ms; run 20.264 s. Azure timeline checkpoint 0 s; maximum record 4,462.450 s (stage); build 4,467.821 s. Travis jobs 80/456 s; build wall 479 s but API `duration` 536 s. TeamCity builds 120/130 s. Drone steps 25/93 s; build 469 s. Wider minima/maxima: none seen.

## Unfinished or missing

GitLab [pipeline sample](https://docs.gitlab.com/api/pipelines/): running `finished_at:null`, `duration:null`. Azure live running build `1749633`: `finishTime:null`. Buildkite [job examples](https://buildkite.com/docs/apis/rest-api/jobs): canceling `finished_at:null`; scheduled retry `started_at:null`, `finished_at:null`. Blue Ocean skipped graph nodes: `startTime:null`, `durationInMillis:null`; no-run estimate `estimatedDurationInMillis:-1`. Jenkins wfapi’s writer explicitly sets `endTimeMillis` to current wall time while in progress/paused. Other sentinel forms: none seen.

## What the rules get wrong

- **#2:** Jenkins `startTimeMillis=1413461275770`, `endTimeMillis=1413461285999` are Unix milliseconds despite neither name saying Unix/epoch/ts/timestamp. The rule calls them offsets: axis would show 1.4 trillion, not 2014, and would misrepresent the same data across runs.
- **#1/#2:** Drone `started=1564085874`, `finished=1564086343` (Unix seconds) have no unit in their names; without flags these are plain numbers, not dates. Buildkite `header_times[0]=1563337899810051000` likewise lacks a unit and is inferred Unix ns; next header is 964,000 ns later, not a declared span end.
- **#6:** Jenkins wfapi run #16 is `PAUSED_PENDING_INPUT`, but has `endTimeMillis=1413461285999` (current wall time, not a real finish); it looks finished. Blue Ocean skipped node `startTime:null` has no start to draw, even though its `edges` retain its place.
- **#4:** CI timestamps are not interchangeable: GitLab `created_at` and `started_at` differ; Buildkite `runnable_at`, `started_at`, `finished_at` are distinct; TeamCity `queuedDate` precedes `startDate`. Auto-picking a datetime named `created` (if no explicit start) would include queue time.

## Surprises

- Travis build `duration=536` equals its two jobs’ 80+456 seconds; wall `finished_at-started_at` is 479 seconds. The [v2 docs](https://docs.travis-ci.com/api/#builds) also warn restarts can make duration differ.
- TeamCity and Blue Ocean use compact `+0000`/`-0700` zones; TeamCity also omits date separators. An RFC3339-only parser could reject `20261229T030804+0000`.
- No O/M/C/D/X starts observed in these CI sources. No native next-row or begin/end-event span seen; `header_times` is the only inferred next case.
