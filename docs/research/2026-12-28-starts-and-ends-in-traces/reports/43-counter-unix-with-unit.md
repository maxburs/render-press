# Counterexamples: Unix times with a unit but no marker

## Sources

| Source | Mark | Start column and value | Code | Unit location/unit | End: mode, column, value | Other times |
|---|---|---|---|---|---|---|
| [Jenkins Pipeline](https://github.com/jenkinsci/pipeline-stage-view-plugin/blob/master/rest-api/README.md) | seen | `startTimeMillis`: `1413461275770` | U | name/ms | end `endTimeMillis`: `1413461285999`; stages have `durationMillis`: `5228` | `durationMillis`: `10229` |
| [Appian RPA](https://docs.appian.com/suite/help/26.9/rpa-9.25/api-cancel-executions.html) | seen | `starttimeMillis`: `1542281894653`; JSON `startTimeMillis`: `0` | U | name+docs/ms | end `endTimeMillis`: `1542281901183`; JSON `0` | `duration`: `3334`; `lastUpdated`: `1671033366520` |
| [Google Fit](https://developers.google.com/fit/rest/v1/reference/users/dataset/aggregate) | described | `startTimeMillis`: none seen | U | name+docs/ms since epoch | end `endTimeMillis`: none seen | `modifiedTimeMillis`, `activeTimeMillis`, `durationMillis` |
| [Gridspace metadata](https://github.com/cricketclub/gridspace-stanford-harper-valley/blob/master/README.md#metadata-files) | seen | `start_time_ms`: `1591056058046` | U | name+docs/ms | end `end_time_ms`: `1591056112109` | `agent.arrival_time_ms`, `caller.hangup_time_ms` |
| [Gridspace transcript](https://github.com/cricketclub/gridspace-stanford-harper-valley/blob/master/README.md#transcript-files) | seen | `start_ms`: `3990` | O | name+docs/ms | length `duration_ms`: `2280` | `offset_ms`: `5990`; `start_timestamp_ms`: `1591056064136` (U) |
| [FireRedASR2S](https://github.com/FireRedTeam/FireRedASR2S/blob/main/README.md) | seen | `start_ms`: `490` | O | name/ms | end `end_ms`: `690` | `dur_s`: `2.32`; `vad_segments_ms`: `[[310,1840]]` |
| [BMO archive](https://github.com/DanielAlmazan/bmo-assistant/blob/main/src/archive.rs) | described | `start_ms`: none seen; fixture filename `1795130644-500-7-2000000.ts` | U | name+code/ms | end method `end_ms()`: none seen; length `duration_us`: `2000000` | filename Unix seconds; `duration_us` |
| [Hitoshizuku scheduler](https://github.com/redstone6835/hitoshizuku/blob/main/libs/sched/src/task.rs) | described | `start_time_ns`: none seen; system monotonic clock | M | name+code/ns | none seen | `cpu_runtime_ns` |
| [Kafka Trogdor](https://github.com/AutoMQ/automq/blob/main/trogdor/README.md) | described | `startMs`: `1000` (example) | U | name+docs/ms since Unix epoch | length `durationMs`: `30000`; computed `endMs`: `31000` | none |
| [YouTube summarizer](https://github.com/DevRico003/youtube_summarizer/blob/main/docs/api.md) | seen | `startMs`: `0` | O | name/ms | end `endMs`: `30000` | `customStartMs`: `0`; `customEndMs`: `35000` |
| [Chromium history](https://github.com/chromium/chromium/blob/main/chrome/browser/history/java/src/org/chromium/chrome/browser/history/QueryOptions.java) | described | `beginTimeMs`: `0` (sentinel) | U | name+code/ms since Unix epoch | end `endTimeMs`: `0` (sentinel) | none |
| [Qwen Paraformer](https://docs.qwencloud.com/api-reference/speech-recognition/paraformer-realtime/php-sdk) | described | `beginTimeMs`: none seen | O | name+docs/ms from audio start | end `endTimeMs`: none seen; nullable | none |
| [Elasticsearch snapshot](https://www.elastic.co/docs/api/elasticsearch/operation/operation-snapshot-get) / [SDK](https://github.com/elastic/elasticsearch-java/blob/main/java-client/src/main/java/co/elastic/clients/elasticsearch/snapshot/SnapshotInfo.java) | seen | `start_time_in_millis` / SDK `startTimeInMillis`: `1593093628849` | U | name+schema/ms | end `end_time_in_millis` / SDK `endTimeInMillis`: `1593093628850` | `start_time`: `2020-07-06T21:55:18.128Z`; `duration_in_millis`: `1` |
| [Falcon MDF3](https://github.com/mohammad-albarham/falcon_mdf/blob/main/src/mdf3/mod.rs) | seen | `start_time_ns`: `1700000000000000000` (test) | U | name+code/ns since epoch | none seen | `tz_offset_minutes`: `60` |
| [MLflow](https://github.com/mlflow/mlflow/blob/master/mlflow/tracing/fluent.py) | described | `start_time_ms`: none seen; example `int(time.time() * 1000)` | U | name+docs/ms since Unix epoch | length `execution_time_ms`: `5129` in example | `start_time_ns` internal |
| [Playwright trace viewer](https://github.com/microsoft/playwright/blob/main/packages/trace-viewer/src/ui/callTab.tsx) | described | local `startTimeMillis`: none seen; `action.startTime - startTimeOffset` | O | name+code/ms relative to test runner | none seen | `action.startTime`; `startTimeOffset` |
| [Hasty video](https://github.com/cloudfactory/hasty-python/blob/master/hasty/video.py) | described | `start_time_ms`: none seen | O | name/ms; video activity range | end `end_time_ms`: none seen | none |
| [Video semantic search](https://github.com/nekoscratch01/Video-Semantic-Search-With-NL/blob/main/src/core/evidence.py) | described | `start_time_seconds`: `0.03` (docstring example) | O | name+code/seconds from frame 0 | end `end_time_seconds`: `30.0` (example) | `start_frame`, `end_frame`, `fps` |
| [TensorBoard](https://github.com/tensorflow/tensorboard/blob/master/tensorboard/manager.py) | described | local `start_time_seconds`: none seen; `time.time()` | U | name+code/Unix seconds | local `end_time_seconds`: none seen; start + timeout | none |
| [pyrock](https://github.com/kzs0/pyrock/blob/main/src/pyrock/trace/__init__.py) | described | `start_time_ns`: none seen; `time.time_ns()` | U | name+docs/ns since Unix epoch | end `end_time_ns`: none seen; `None` while running | `duration` (seconds) |

## Numbers with a unit in the name

Observed ambiguities: `start_ms` U and O; `startTimeMillis` U and O (Playwright local); `startMs` U and O; `start_time_ms` U and O; `start_time_seconds` U and O; `beginTimeMs` U and O; `start_time_ns` U and M (no O observed); `end_ms` U and O; `endTimeMillis` U; `endTimeInMillis` U (SDK; wire `end_time_in_millis`); `end_time_ms` U and O; `end_time_seconds` U and O; `endTimeMs` U and O; `end_time_ns` U. No global frequency claim: for `start_ms` I saw more O examples, for `startTimeMillis` more U examples; other names were evenly represented or unmeasured.

## Lengths of spans and runs

Jenkins: stages 7–6754 ms, runs 10229–26781 ms. Gridspace: 54063 ms metadata; transcript 2280 ms. FireRed: word 200–646 ms; sentences 1530–1720 ms; files 2240–2320 ms. Kafka: 30000 ms; Appian: 6530 ms from its endpoints (not its `3334` duration); Elasticsearch: 0, 1, 4 ms; YouTube: 30000 ms. Others: no run lengths seen.

## Unfinished or missing

Chromium `0` means unbounded, not epoch or unfinished. Appian `0` for queued/running start/end; Qwen `null`/omitted for not-yet-stable end; pyrock `None` while running. Hasty initializes fields to `None`; that is not proof of an unfinished span.

## What the rules get wrong

- **2:** `start_time_ms=1591056058046`, `end_time_ms=1591056112109`; `start_ms` U in BMO; `startMs=1000`; `startTimeMillis=1413461275770`; `beginTimeMs` U in Chromium; `start_time_ns=1700000000000000000`; Elasticsearch `endTimeInMillis=1593093628850`: offsets by rule, actually Unix. Kafka’s `1000` is tiny yet epoch; code rebases past dates to now.
- **2/5:** Gridspace `start_ms=3990` and `start_timestamp_ms=1591056064136` coexist. Recognizing the latter alone still leaves the former offset; using its Unix value as an offset would give ~1.59 trillion ms axis labels.
- **4:** Elastic has `start_time` alongside `start_time_in_millis`; a textual datetime wins even though its displayed date does not match the numeric timestamp (numeric is 2020-06-25, not July 6).
- **6:** Qwen `endTimeMs=null` means intermediate result, not necessarily a span still going; Chromium `endTimeMs=0` means unbounded, not a legitimate end.

## Surprises

- `start_ms` is offset in speech data but Unix in archive/worker data; `startTimeMillis` is Unix in public APIs but a relative *local variable* in Playwright.
- Appian’s field list says `starttimeMillis` (lowercase `t`), but JSON says `startTimeMillis`; table and JSON duration also disagree.
