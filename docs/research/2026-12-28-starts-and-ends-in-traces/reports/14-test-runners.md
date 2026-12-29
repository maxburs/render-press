# Test runners' reports

## Sources

| Source | Mark | Start column and value | Code | Unit location / unit | End: kind, column, value | Other time columns |
|---|---|---|---|---|---|---|
| [JUnit / jest-junit snapshot](https://raw.githubusercontent.com/jest-community/jest-junit/master/__tests__/__snapshots__/buildJsonResults.test.js.snap); [schema](https://raw.githubusercontent.com/windyroad/JUnit-Schema/master/JUnit.xsd) | seen | suite `timestamp="2018-02-10T14:52:31"` | T | values: ISO datetime; docs: `time` seconds | length `time="0.003"` (test), `time="0.163"` (suite) | root `time=1.234`; no case timestamp in snapshot |
| [pytest JUnit docs](https://docs.pytest.org/en/stable/how-to/output.html#creating-junitxml-format-files) | seen | suite `timestamp`: none seen; case: absent | T (suite) | values: datetime; docs: seconds | length `time="0.0009"` | `junit_duration_report`: total default; `call` optional |
| [Jest raw fixture](https://raw.githubusercontent.com/jest-community/jest-junit/master/__mocks__/multi-project-no-failing-tests.json); [formatter](https://raw.githubusercontent.com/jestjs/jest/main/packages/jest-test-result/src/formatTestResults.ts) | seen | `startTime:1518274350624` (run); `perfStats.start:1518274351100` (file) | U | docs: ms | end `perfStats.end:1518274351263`; length `duration:3` | formatted file `startTime`/`endTime`; `perfStats.runtime` |
| [Vitest 3.2.4 real-run payload](https://gaffer.sh/blog/vitest-json-reporter-output-format/); [writer](https://raw.githubusercontent.com/vitest-dev/vitest/v3.2.4/packages/vitest/src/node/reporters/json.ts) | seen | file `startTime:1787574088877`; run `startTime:1787574088656` | U | docs: epoch ms | end `endTime:1787574088881.4148`; length `duration:4.414874999999995` | per-assertion `duration`; no total duration |
| [Playwright native writer](https://raw.githubusercontent.com/microsoft/playwright/main/packages/playwright/src/reporters/json.ts); [public synthetic fixture](https://www.testaroo.com/files/testing/runners/playwright-report.json) | seen | `startTime:"2026-08-07T09:14:22.031Z"` | T | values: ISO datetime; docs: `duration` ms | length `duration:643`; no `endTime` | `stats.startTime` same; `stats.duration:7450`; `retry`, `workerIndex` |
| [pytest-json-report sample](https://raw.githubusercontent.com/numirias/pytest-json-report/master/sample_report.json); [docs](https://raw.githubusercontent.com/numirias/pytest-json-report/master/README.md) | seen | test/stage start: none seen | X (none) | docs: seconds | length `call.duration:0.00010704994201660156` | `created:1548185151.2609472` (U, report creation); `duration:0.04589128494262695` |
| [pytest-reportlog sample](https://raw.githubusercontent.com/pytest-dev/pytest-reportlog/main/README.rst); [pytest core](https://raw.githubusercontent.com/pytest-dev/pytest/main/src/_pytest/reports.py) | seen | old sample: no start; core `start`/`stop` are Unix seconds | X (sample) | docs: seconds | length `duration:0.00099945068359375` | `when:"teardown"`; `SessionStart`/`SessionFinish` have no timestamp in sample |
| [cargo nextest JUnit fixture](https://raw.githubusercontent.com/nextest-rs/nextest/main/fixtures/fixture-project-junit.xml) | seen | `timestamp="2024-01-09T07:50:12.665+00:00"` | T | values: datetime; docs: `time` seconds | length `time="0.004"` | `rerunFailure timestamp="2024-01-09T07:50:12.670+00:00"`, `time="0.004"` |
| [go test -json sample](https://commareports.com/glossary/go-test-json); [Go golden fixture](https://raw.githubusercontent.com/golang/go/master/src/cmd/internal/test2json/testdata/timeout.json); [spec](https://pkg.go.dev/cmd/test2json) | seen | `Time:"2026-11-07T10:00:00.12Z"`, `Action:"run"` | T | values: RFC3339; docs: `Elapsed` seconds | pair `Action:"fail"`, `Time:"2026-11-07T10:00:00.14Z"`; `Elapsed:0.02` | `Package`, `Test`; package `Elapsed:0.41` |
| [node-tap TAP format](https://node-tap.org/tap-format/) | seen | none seen; `# Subtest: child test` is not a timestamp | X (none) | values: `# time=12ms` | length `# time=12ms` on `ok 3 - child test` | `1..3`; `# SKIP`, `# todo` |
| [Node TAP golden output](https://raw.githubusercontent.com/nodejs/node/main/test/fixtures/test-runner/output/eval_tap.snapshot); [pasted output](https://stackoverflow.com/questions/74986365/how-to-customize-the-format-of-the-test-output-in-node-js-native-testing-module) | seen | none seen | X (none) | name: `duration_ms` milliseconds | length `duration_ms: *` (snapshot placeholder); pasted `duration_ms: 415.054557` | `# duration_ms 417.190938` (pasted); `# Subtest` |
| [Allure fixture](https://raw.githubusercontent.com/allure-framework/allure2/master/allure-generator/src/test/resources/allure2data/7f0aea93-a14c-4e5b-8936-ee5ead7be819-result.json); [format](https://allurereport.org/docs/how-it-works-test-result-file/) | seen | `start:1480450640409` | U | docs: Unix; values imply ms | end `stop:1480450640412` | nested step `start:1480450640410`, `stop:1480450640411`; `stage` |

## Numbers with a unit in the name

No `start_ms`, `end_ms`, `start_time_ms`, `startTimeMillis` or other explicit-unit start/end was seen. Node TAP’s `duration_ms` is a **length**, not a moment. `# time=12ms` carries the unit in the value. Jest/Vitest `startTime`/`endTime`, Allure `start`/`stop`, and pytest core `start`/`stop` carry no unit in the name; they are Unix, not offsets or arbitrary. No O or M start seen.

## Lengths of spans and runs

- Jest fixture: files 73–163 ms; run-start to last file end 723 ms. Vitest real payload: assertions 0.081083–4.414875 ms; files overlap, spanning 4.4148 ms; top-level start to last end 225.4148 ms.
- nextest: 0.004–0.005 s per attempt; run 0.023 s. JUnit snapshot: cases 0.001–0.003 s; root 1.234 s. pytest-json: stages 0.000092983–0.000498295 s; session 0.045891285 s. Go sample: test 0.02 s, package 0.41 s.
- Allure: steps 0–1 ms; fixture test 3 ms. Playwright synthetic: case 643 ms, run 7450 ms. Node-tap: 12 ms; Node native golden numbers are masked. Other extrema: none seen.

## Unfinished or missing

Jest native skipped assertion `duration:null`; formatter sets skipped or execution-error file `startTime=endTime=Date.now()`. Vitest omits skipped `duration`; no-test file falls back to run start for both times. Playwright documents `workerIndex:-1` when not run; `status:"skipped"/"interrupted"`. nextest skips are omitted by default; when emitted, time is zero and timestamp absent. pytest core documents unmeasured `start=stop=duration=0`; pytest-json omits stages that never ran. Go cached `Time` can be omitted; timeout golden has a test `run` and package `fail` but no test terminal event. Allure documents `stage:"running"/"interrupted"`; no sentinel seen. TAP uses `# SKIP`/`Bail out!`.

## What the rules get wrong

- **1–2:** Jest/Vitest `startTime:1518274350624`/`1787574088877` and Allure `start:1480450640409` are Unix, but names lack a unit and required Unix marker. Rule 1 would require explicit flags; rule 2 would reject inference, even though timestamps are unambiguous in these exporters. pytest’s `start`/`stop` are Unix seconds, not offsets.
- **1:** `duration:3` Jest and `duration:4.414874999999995` Vitest are milliseconds; pytest `duration:0.00099945068359375` and Go `Elapsed:0.02` are seconds; JUnit `time="0.004"` seconds. Names alone cannot tell them apart.
- **4:** pytest JUnit’s case `time="0.0009"` has no case timestamp; suite timestamp is on the parent. A flattened case-only table lacks a start. Go `Time`/`Action:"run"` is a paired event, not a start/end column pair. These need event grouping; `next` would falsely pair different tests.
- **3/6:** Playwright explicitly says `startTime + duration` can precede the actual end, because `beforeAll`/worker-scoped fixtures are excluded; [issue](https://github.com/microsoft/playwright/issues/39686). Rule 6 would show a span ending too early; retry `results[]` are separate attempts, not empty ends.

## Surprises

- nextest’s testcase represents the last attempt for flaky-passing tests, with earlier attempts nested as `flakyFailure`; failed retries are nested too.
- Vitest’s file end is derived from the latest test start plus duration; `duration` may be fractional. JUnit suite `timestamp` can omit timezone; pytest’s `time` defaults to setup+call+teardown.
