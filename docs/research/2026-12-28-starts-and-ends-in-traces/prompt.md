# Prompt

Each of 45 researchers, all MAI Code 2.1 agents, was given the brief below
and one slice of the world's data, and wrote one report. At most 32 ran at
once. The last five looked for counterexamples. Claude Opus 5.6 then read the
reports and wrote the [findings](README.md).

## Slices

| # | Report |
|---|---|
| 01 | [Chrome's Trace Event Format and the tools that write it](reports/01-chrome-trace-events.md) |
| 02 | [Perfetto](reports/02-perfetto.md) |
| 03 | [OpenTelemetry](reports/03-opentelemetry.md) |
| 04 | [Open tracing backends' JSON](reports/04-open-tracing-backends.md) |
| 05 | [Commercial APM and error tracking](reports/05-commercial-apm.md) |
| 06 | [Tracing for language models and agents](reports/06-llm-tracing.md) |
| 07 | [Browser timing](reports/07-browser-timing.md) |
| 08 | [JavaScript build and bundling tools](reports/08-frontend-builds.md) |
| 09 | [C and C++ builds](reports/09-native-builds.md) |
| 10 | [Builds in other languages](reports/10-language-builds.md) |
| 11 | [Build systems and task runners for monorepos and images](reports/11-monorepo-builds.md) |
| 12 | [GitHub Actions](reports/12-github-actions.md) |
| 13 | [Other CI services](reports/13-other-ci.md) |
| 14 | [Test runners' reports](reports/14-test-runners.md) |
| 15 | [Workflow orchestrators](reports/15-workflow-orchestrators.md) |
| 16 | [Data processing engines](reports/16-data-engines.md) |
| 17 | [Databases](reports/17-databases.md) |
| 18 | [Batch schedulers and published cluster traces](reports/18-hpc-and-cluster-traces.md) |
| 19 | [Kubernetes and containers](reports/19-kubernetes-and-containers.md) |
| 20 | [Linux tracing](reports/20-linux-tracing.md) |
| 21 | [Windows and Apple tracing](reports/21-windows-and-apple-tracing.md) |
| 22 | [GPU and machine learning profilers](reports/22-gpu-and-ml-profilers.md) |
| 23 | [Profilers for languages](reports/23-language-profilers.md) |
| 24 | [Games and graphics](reports/24-games-and-frames.md) |
| 25 | [Networks](reports/25-network-captures.md) |
| 26 | [Subtitles and transcripts](reports/26-subtitles.md) |
| 27 | [Audio and video](reports/27-audio-video-editing.md) |
| 28 | [Annotated speech and video corpora](reports/28-speech-and-video-corpora.md) |
| 29 | [Neuroscience, sleep and psychology](reports/29-neuroscience-and-physiology.md) |
| 30 | [Sports and fitness](reports/30-sports-events.md) |
| 31 | [Transport](reports/31-transport.md) |
| 32 | [Time tracking, calendars and schedules](reports/32-time-tracking-and-schedules.md) |
| 33 | [What Gantt and timeline charting tools take as input](reports/33-gantt-tools.md) |
| 34 | [Machine states and home automation](reports/34-machines-and-iot.md) |
| 35 | [Astronomy, space and earth science](reports/35-earth-and-space.md) |
| 36 | [Clinical and lab data](reports/36-clinical.md) |
| 37 | [Load tests and benchmarks](reports/37-load-tests-and-benchmarks.md) |
| 38 | [Applications' own logs](reports/38-app-logs.md) |
| 39 | [Cloud operations](reports/39-cloud-operations.md) |
| 40 | [Hand-made and small-project CSV and JSON files](reports/40-hand-made-csvs.md) |
| 41 | [Counterexamples: names like starts and ends that aren't times](reports/41-counter-not-times.md) |
| 42 | [Counterexamples: lengths named like starts and ends](reports/42-counter-lengths-named-start.md) |
| 43 | [Counterexamples: Unix times with a unit but no marker](reports/43-counter-unix-with-unit.md) |
| 44 | [Counterexamples: `offset`, `ts`, `t`, `time` and `onset`](reports/44-counter-offset-and-t.md) |
| 45 | [Counterexamples: arbitrary origins and values that mean none](reports/45-counter-origins-and-sentinels.md) |

## The brief

You're one of 45 researchers, each given one slice of the world's data. Cover
your slice well and stay inside it; others cover the rest. Don't rename the
chat. Don't edit any repository. The only file you write is your report.

### Background

`render` is a command-line tool that draws charts from tables (CSV, JSON, JSON
Lines). It picks columns by itself. Two of its charts draw **spans**, which
have a start and an end: a **timeline** (Gantt-like bars, such as CI jobs) and
a **flame chart** (nested bars, such as a trace). Today a start must be a
datetime. The next change lets a start be an **offset**: time since the run,
recording or trace began, such as `start_ms` = 1250.

A tool that only sees the table has to tell these apart:

| Code | What the start holds | Example |
|---|---|---|
| **T** | Datetime text | `2026-03-02T10:30:00Z` |
| **U** | A Unix time, as a number | `1772447400000` |
| **O** | An offset: a number counted from the start of the run, file or recording, so the first is at or near 0 | `1250` |
| **M** | A number counted from an arbitrary moment, such as boot or a monotonic clock, so the first is large and means nothing | `83412377120` |
| **C** | An offset written as a clock | `00:01:30` into a video |
| **D** | A time of day with no date | `09:30` |
| **X** | Something else: frames, samples, ticks, days, bytes | |

#### The rules so far, which this research tests

1. **The name gives the unit.** `start_ms`, `end_ms`, `durationSeconds` and
   `Start (s)` have a unit, so they're lengths of time. `start`, `ts` and `dur`
   have none, so they're plain numbers, and the user has to say what they are
   with a flag. That includes Chrome traces' `ts` and `dur`, in microseconds.
2. **A number is a Unix time only if its name says so:** a name with `unix`,
   `epoch` and a unit, or `ts`, `timestamp`, `date` or `at` directly before a
   unit, as in `startTimeUnixNano`, `epoch_ms`, `ts_ms`, `timestamp_ms` and
   `created_at_ms`. `start_time_ms`, `startTimeMillis` and `start_ms` are
   offsets by that rule, even if they hold 1772447400000. The size of the
   numbers doesn't decide it, though it can add a warning.
3. **Start and end are both datetimes or both offsets.** A mix is an error. A
   length, such as `duration_ms`, can go with either.
4. **Picking columns** when the user gives no flags:
   - a datetime named like a start (`started_at`) wins;
   - otherwise an offset named like a start **and** one named like an end
     (`start_ms` and `end_ms`) win, even over another datetime such as
     `logged_at`;
   - with no datetime in the table, an offset named like a start is enough,
     and its end is a length;
   - otherwise the times are datetimes, so `cold_start_ms` beside a
     `timestamp` isn't a start.
   - Named like a start means one of the name's words is `start`, `starts`,
     `started`, `starting`, `begin`, `began`, `begins`, `from`, `since`,
     `created` or `opened`. Named like an end: `end`, `ended`, `finish`,
     `finished`, `stop`, `stopped`, `until`, `complete` or `completed`.
     `offset_ms`, `t0` and `ts` aren't named like a start.
5. **The axis runs from the earliest start to the latest end,** labeled with
   the offsets as they are. So numbers with an arbitrary origin (M) get large,
   meaningless labels. Counting from the first start instead has been put off.
6. **An empty end** means the span is still going.

### Questions

1. How do the sources in your slice write a span's start: T, U, O, M, C, D or
   X? How do they give its end: an **end** column, a **length**, the **next**
   row's start, or a **pair** of begin and end events?
2. What are those columns called, exactly, with their case and punctuation?
3. Where is the unit: in the **name**, in the **values**, or only in the
   **docs**?
4. For numbers with a unit in the name but no `unix`, `epoch`, `ts` or
   `timestamp` (such as `start_time_ms`, `startTimeMillis`, `start_ms`,
   `beginMs`): are they Unix times, offsets or arbitrary?
5. Does one row have more than one of these at once, such as a datetime and an
   offset? What does each mean?
6. How long are the spans, shortest and longest, and the whole run?
7. What do unfinished or missing starts and ends hold: empty, `null`, `0`,
   `-1`, `0001-01-01T00:00:00Z`, `9999-12-31`, or something else?
8. What would the rules above get wrong here? Look hard for this, since a
   source that breaks a rule is worth more than five that follow it.

### How to look

Look at **real, public** data, export formats, APIs and docs in your slice.
Fetch them, read sample rows, and read issues, forum threads, papers and old
blog posts about them. Look for the niche and the old as well as the popular.
Prefer a file with real rows: sample files in repositories, test fixtures,
output pasted into issues, datasets. Skip anything behind a login. Don't copy
personal data; quote column names and a few values only.

Mark each source:

- **seen:** you fetched actual data with values, such as a file, an API
  response, or output pasted into docs or an issue, and you quote the values.
- **described:** you fetched its docs, its schema or the code that writes it.
- **unverified:** from memory or from someone else's account of it.

Code that only reads the data doesn't count as seen. Never invent a value: if
you didn't see one, write "none seen".

### What to write

Write your report in Markdown to the path in your prompt, at most 900 words,
with exactly these headings:

1. `## Sources`: a table with one row per source, 8–20 rows if the slice has
   them, and these columns: source with a link; mark; start column and one
   value as written; start code (T, U, O, M, C, D or X); where the unit is
   (name, values or docs), and which unit; how it ends (end, length, next or
   pair), with the column and a value; other time columns in the same row.
2. `## Numbers with a unit in the name`: every such start or end you found,
   and whether it's a Unix time, an offset or arbitrary.
3. `## Lengths of spans and runs`: shortest, longest and total, with units.
4. `## Unfinished or missing`: what they hold.
5. `## What the rules get wrong`: each case with the rule's number, the exact
   column names and values, and what the chart would show.
6. `## Surprises`: anything else that matters, in a few bullets.

Then reply with two lines only: the file path, and your single most useful
finding.
