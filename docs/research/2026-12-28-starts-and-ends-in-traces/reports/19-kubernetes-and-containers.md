# Kubernetes and containers

## Sources

| Source | Mark | Start column and value | Code | Unit location/unit | End (column, value) | Other time columns |
|---|---|---|---|---|---|---|
| [Kubernetes Pod](https://kubernetes.io/docs/tasks/debug/debug-application/debug-running-pod/) | seen | `status.startTime: "2022-02-17T21:51:01Z"` | T | values; RFC3339, seconds | no pod end; `lastTransitionTime: "2022-02-17T21:51:06Z"` for Ready | `metadata.creationTimestamp: "2022-02-17T21:51:01Z"`; `lastProbeTime: null` |
| [Kubernetes container](https://github.com/kubernetes/kubernetes/issues/125602) | seen | `startedAt: "2024-06-19T21:43:36Z"` | T | values; RFC3339, seconds | end `finishedAt: "2024-06-19T21:43:38Z"` | init `startedAt`/`finishedAt: "2024-06-19T21:43:37Z"`; Pod `startTime: "2024-06-19T19:44:39Z"` |
| [Kubernetes Job](https://kubernetes.io/docs/concepts/workloads/controllers/job/) | seen | `startTime: "2022-11-10T17:53:57Z"` | T | values; RFC3339, seconds | end `completionTime`; none seen in that JSON; separate output `Completed At: Mon, 02 Dec 2019 15:21:16 +0200` | `creationTimestamp: "2022-11-10T17:53:53Z"`; `Duration: 65s` |
| [Kubernetes core Event](https://support.huaweicloud.com/intl/zh-cn/api-cci/readCoreV1NamespacedEvent.html) | seen | `firstTimestamp: "2018-09-03T12:58:07Z"` | T | values; RFC3339, seconds | end `lastTimestamp: "2018-09-03T12:58:07Z"` | `eventTime: null`; `count: 1`; `metadata.creationTimestamp: "2018-09-03T12:58:07Z"` |
| [Kubernetes events.k8s.io Event](https://kubernetes.io/docs/reference/kubernetes-api/events/event-v1/) | described | `eventTime`: none seen | T | docs; `MicroTime`, microseconds | end `series.lastObservedTime`: none seen | `deprecatedFirstTimestamp`, `deprecatedLastTimestamp`; `series.count` |
| [Docker inspect](https://github.com/moby/moby/issues/51578) | seen | `StartedAt: "2025-11-24T07:55:22.227036237Z"` | T | values; RFC3339, nanoseconds | end `FinishedAt: "0001-01-01T00:00:00Z"` | `Created: "2025-11-24T07:55:21.313537521Z"`; `Running: true` |
| [Docker events](https://github.com/moby/moby/issues/48536) | seen | `timeNano: 1726768739739040445` (`Action: "start"`) | U | name `Nano`; docs seconds/nanoseconds | pair `Action: "die"` / `"stop"`; no end seen in this capture | `time: 1726768739`; `Action`, `Actor.ID`; [CLI start/stop](https://docs.docker.com/reference/cli/docker/system/events/) |
| [Docker health log](https://docs.docker.com/reference/api/engine/version/v1.47.yaml) | seen | `Start: "2019-12-22T10:59:05.6385933Z"` | T | values; RFC3339, nanoseconds | end `End: "2019-12-22T10:59:05.8078452Z"` | `ExitCode: 0`; same inspect response has `StartedAt`, `FinishedAt` |
| [containerd native events](https://github.com/containerd/containerd/issues/9719) | seen | envelope `2024-01-31 08:36:37.082622552 +0000 UTC`, `/tasks/start` | T | values; nanoseconds | pair `/tasks/exit`, `exited_at: "2024-01-31T08:36:37.151180595Z"` | envelope `2024-01-31 08:36:37.151223505 +0000 UTC`; `pid`, `id`, `container_id`; [JSON log](https://github.com/containerd/containerd/issues/13484) `exited_at: {"seconds":1779869493,"nanos":259876867}` |
| [CRI / crictl inspect](https://github.com/containerd/containerd/issues/10589) | seen | `startedAt: "2024-08-05T20:29:52.441284768+02:00"` | T | CLI values; [raw API](https://raw.githubusercontent.com/kubernetes/cri-api/master/pkg/apis/runtime/v1/api.proto) `started_at`: Unix ns | end `finishedAt: "0001-01-01T00:00:00Z"` | `createdAt: "2024-08-05T20:29:52.3390638+02:00"`; `state: "CONTAINER_RUNNING"` |
| [Kueue Workload](https://kueue.sigs.k8s.io/docs/tasks/run/jobs/) | seen | `lastTransitionTime: 2022-03-28T19:43:03Z`, `Admitted: False` | T | values; RFC3339, seconds | `lastTransitionTime: 2022-03-28T19:43:37Z`, `Finished: True` (separate snapshots) | `lastProbeTime`; `Age: 1s`; Job `Duration: 32s` |
| [Kueue admission check](https://kueue.sigs.k8s.io/docs/concepts/admission_check/) | seen | `lastTransitionTime: "2026-11-01T10:00:00Z"` | T | values; RFC3339, seconds | length `requeueAfterSeconds: 240`, not end; derived `requeueAt: 2026-11-01T10:04:00Z` | `state: Retry`; `retryCount` |
| [Tekton TaskRun](https://tekton.dev/docs/pipelines/taskruns/#monitoring-execution-status) | seen | `startTime: "2019-08-12T18:22:51Z"` | T | values; RFC3339, seconds | end `completionTime: "2019-08-12T18:22:57Z"` | step `startedAt: "2019-08-12T18:22:54Z"`; `finishedAt: "2019-08-12T18:22:56Z"`; condition `lastTransitionTime` |
| [Tekton PipelineRun](https://tekton.dev/docs/pipelines/pipelineruns/#monitoring-execution-status) | seen | `startTime: "2020-05-04T02:00:11Z"` | T | values; RFC3339, seconds | end `completionTime: "2020-05-04T02:19:14Z"` | `lastTransitionTime: "2020-05-04T02:19:14Z"`; child task references |

## Numbers with a unit in the name

Docker `timeNano` is Unix nanoseconds, not an offset; `time` is Unix seconds (no unit in name). CRI `started_at`/`finished_at` are Unix nanoseconds, unit only in docs, and `created_at` too. Kueue `requeueAfterSeconds` is a length (240 seconds), not a start; Kubernetes `activeDeadlineSeconds`, `terminationGracePeriodSeconds` and Tekton `timeout` are lengths, not starts. No unit-bearing offset starts/ends were seen.

## Lengths of spans and runs

Shortest: containerd exec 1.010877 ms; Kubernetes init 0 s at one-second precision. Docker health 169.2519 ms; native containerd task 68.558043 ms; Docker CLI start→stop 5.095182444 s; Kubernetes Job 65 s; Kueue Job 32 s; Tekton step 2 s, TaskRun 6 s, PipelineRun 19 min 3 s. Kubernetes issue: main 2 s, wait 1 h 58 min 57 s, Pod 1 h 59 min to terminal conditions. Other whole-run bounds: none seen.

## Unfinished or missing

Docker inspect and crictl print literal `0001-01-01T00:00:00Z` for unfinished `FinishedAt`/`finishedAt`. Kubernetes running container omits `finishedAt`; Pod `lastProbeTime` is `null`. Kubernetes Job `completionTime` is set only on success; use `Failed` condition `lastTransitionTime` for failure. CRI raw defaults for `started_at`/`finished_at` are `0`; [containerd issue](https://github.com/containerd/containerd/issues/4931) shows `FinishedAt: -6795364578871345152` rendered as `1754-08-31T06:43:41.128654848+08:00` (Go zero-time `UnixNano`), not a real end. Tekton pending TaskRun omits `startTime`.

## What the rules get wrong

- Rule 1/2: Docker `timeNano: 1726768739739040445` is Unix, but lacks `unix`/`epoch`/`ts`/`timestamp`; a strict reading would call it an offset and chart huge labels. Rule 1 also asks a flag for CRI `started_at: 1610357344017956703` (seen in raw debug output), although its unit is documented.
- Rule 4: `completionTime` in Tekton/Kubernetes and `lastTransitionTime` in Kueue are not named like an end; only explicit flags or flattening/pair logic can end them. Docker `Action` is a start/end discriminator, not a column named start/end; native containerd also requires pairing topics and process IDs.
- Rule 4/6: Docker `Created` and `StartedAt` both look like starts; `Created` is earlier. Treating Docker’s nonempty zero `FinishedAt` as an end gives a bar ending in year 1 (or invalid duration); Kubernetes failed Jobs likewise look still-going without condition logic.

## Surprises

- Native containerd emits envelope `timestamp` on publication and process `exited_at` separately; they can differ, and exec exits can be emitted after init exits.
- Docker inspect’s `State.Running: true` coexists with a nonempty `FinishedAt` in its [API example](https://docs.docker.com/reference/api/engine/version/v1.47.yaml); `StartedAt`/`FinishedAt` are last-start/last-exit, not necessarily this attempt.
- Kubernetes Pod `startTime` is kubelet acknowledgment before image pull, not process start; `startedAt` is a separate value. Tekton `startTime`/`completionTime` are outer spans, not their step spans.
