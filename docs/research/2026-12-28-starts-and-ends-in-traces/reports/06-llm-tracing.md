# Tracing for language models and agents

## Sources

| Source | Mark | Start column and one value as written | Start code | Unit location and unit | How it ends (column and value) | Other time columns in the same row |
|---|---|---|---|---|---|---|
| [LangSmith run JSON](https://docs.langchain.com/langsmith/run-data-format) | seen | `start_time`: `2024-04-29T00:49:12.090000` | T | values: datetime (no zone shown) | end `end_time`: `2024-04-29T00:49:12.459000` | `first_token_time: null`; `last_queued_at: null`; `dotted_order` embeds UTC start |
| [Langfuse issue output](https://github.com/langfuse/langfuse/issues/4961) | seen | `startTime`: `2025-04-11T10:42:03.796100Z` | T | values: datetime | pair `span-create`/`span-update`, `endTime`: `2025-04-11T10:42:03.807530Z` | outer `timestamp`: `2025-04-11T10:42:03.802960Z` (start event), `2025-04-11T10:42:03.812706Z` (end event) |
| [Phoenix span fixture](https://github.com/Arize-ai/phoenix/blob/main/tests/unit/trace/test_span_json_decoder.py) | seen | `start_time`: `2023-09-15T14:04:07.167267` | T | values: datetime (no zone shown) | end `end_time`: `2023-09-15T14:04:07.812851` | `events: []`; [API](https://github.com/Arize-ai/phoenix/blob/main/src/phoenix/server/api/types/Span.py) also exposes `latency_ms` |
| [MLflow v2 fixture](https://github.com/mlflow/mlflow/blob/master/tests/tracing/test_fluent.py) | seen | `start_time`: `1726145091022155863` | U | docs: nanoseconds; names lack unit | end `end_time`: `1726145091022572053` | trace `timestamp_ms: 1726145090860`, `execution_time_ms: 162`; `events[].timestamp: 1726145091022287` |
| [MLflow current/OTLP fixture](https://github.com/mlflow/mlflow/blob/master/tests/entities/test_span.py) | seen | `start_time_unix_nano`: `1000000000` | U | name: nanoseconds | end `end_time_unix_nano`: `2000000000` | `events[].time_unix_nano: 1500000000` |
| [Weave call fixtures](https://github.com/wandb/weave/blob/master/tests/trace/test_client_trace.py) | seen | `started_at`: `datetime.datetime(2025, 1, 1, 12, 0, 0, tzinfo=datetime.timezone.utc)` | T | values: datetime | end `ended_at: None` before completion; `summary.weave.latency_ms` is a length | `deleted_at`; [schema](https://docs.coreweave.com/products/wandb/weave/guides/tracking/call-schema-reference) |
| [Weave metrics output](https://docs.coreweave.com/products/wandb/weave/guides/tracking/querying-calls) | seen | `timestamp`: `2026-03-03T00:00:00` | T | values: bucket datetime; `granularity: 86400` seconds | next bucket `timestamp`: `2026-03-04T00:00:00`; not a call end | `start: 2026-03-03T00:00:00Z`, `end: 2026-03-04T21:34:39.746539Z`; `min_latency_ms: 525` |
| [OpenAI Agents fixture](https://github.com/openai/openai-agents-python/blob/main/tests/tracing/test_span_ordering.py), [export](https://github.com/openai/openai-agents-python/blob/main/src/agents/tracing/spans.py) | seen | `started_at`: `2026-01-01T00:00:00.000000+00:00` | T | values: datetime | end `ended_at`: `None` before finish; same frozen clock for finish | `trace_id`, `parent_id`; no separate length |
| [Codex rollout JSONL fixture](https://github.com/openai/codex/blob/main/codex-rs/rollout/src/recorder_tests.rs) | seen | outer `timestamp`: `2026-01-27T12:34:56Z` | T | values: datetime | next event `timestamp`: `2026-01-27T12:34:57Z`; no end field | `payload.timestamp` duplicates start for `session_meta` |
| [Codex item fixture](https://github.com/openai/codex/blob/main/codex-rs/protocol/src/protocol.rs), [writer](https://github.com/openai/codex/blob/main/codex-rs/core/src/session/mod.rs) | seen | `started_at_ms`: `10` | U | name: ms; writer uses Unix | pair `ItemStarted`/`ItemCompleted`; `completed_at_ms: 20` | completed event repeats `started_at_ms: Some(10)`; `turn_id` correlates |

## Numbers with a unit in the name

- MLflow `start_time_unix_nano`, `end_time_unix_nano`, `time_unix_nano`: Unix nanoseconds. Legacy `start_time`, `end_time`: Unix nanoseconds despite no unit in their names. `timestamp_ms` is Unix milliseconds; `execution_time_ms` is a length.
- Codex `started_at_ms`, `completed_at_ms`: Unix milliseconds in production; fixture `10`/`20` are deliberately small. Phoenix `latency_ms`, Weave `latency_ms`/`min_latency_ms`/`max_latency_ms`: lengths, not starts.
- Langfuse’s [export](https://langfuse.com/docs/api-and-data-platform/features/export-to-blob-storage) names `start_time`, `end_time`, `completion_start_time` are datetimes, not Unix numbers; `latency` and `time_to_first_token` are seconds for integrations created on/after 2026-04-01, milliseconds for older ones. No offset or arbitrary origin seen in this slice.

## Lengths of spans and runs

- LangSmith example: 369 ms. Phoenix fixture: 645.584 ms. Langfuse issue span: 11.430 ms; whole run none seen.
- MLflow legacy: root 0.416190 ms; child 0.078604 ms; trace `execution_time_ms: 162` (does not equal span bounds). Separate v2 fixture: 1.492390057 s. Modern fixture: 1 s. Whole runs otherwise none seen.
- Weave metrics: shortest reported 525 ms, longest 5,551 ms; aggregate query range 45h34m39.746539s, not a single run. OpenAI frozen fixture: zero; Codex outer fixture: 1 s; item fixture: 10 ms. Whole runs none seen.

## Unfinished or missing

- Langfuse export: `end_time: null`, `completion_start_time: null`, `latency: null`; graph type has optional `endTime`.
- Phoenix decoder allows absent/falsy `end_time`; GraphQL end is optional. Weave `ended_at: None`; running summary `latency_ms` is null. OpenAI `started_at`/`ended_at` start as `None`; export includes them.
- MLflow live span `end_time_ns is None`; v2 `end_time` absent/unset behavior not separately verified. Codex old `ItemCompleted` defaults missing `completed_at_ms` to `0`; `started_at_ms` can be absent. LangSmith example has `first_token_time: null`; missing `end_time` none seen.

## What the rules get wrong

- **Rule 1/2:** MLflow `start_time=1726145091022155863`, `end_time=1726145091022572053` are Unix nanoseconds without suffix or `unix`; requiring a unit flag is necessary, but treating them as offsets or labeling 1.7e18 as elapsed would be wrong. Current `start_time_unix_nano` fixes it.
- **Rule 4:** `timestamp` is a real start in Weave metrics, but not named like a start; automatic selection would miss it. Codex rollout `timestamp` is an event time, not a span start; the next event is not inherently a span end.
- **Rule 6:** Codex `completed_at_ms: 0` explicitly means legacy missing; it is not “still going” and must not draw a 1970 point. Also Langfuse point events can have no end: `end_time: null` is not proof of an unfinished operation.

## Surprises

- Langfuse’s outer `timestamp` is distinct from operation `startTime`/`endTime`; a span’s end event timestamp is 5.176 ms later than its `endTime`. Old Langfuse ingestion used begin/end event pairs; current export uses a row.
- MLflow’s legacy event fixture has 13-digit `timestamp: 1726145091022287`, but its [event model](https://github.com/mlflow/mlflow/blob/master/mlflow/entities/span_event.py) documents nanoseconds; inconsistent fixture, not a reliable unit inference.
