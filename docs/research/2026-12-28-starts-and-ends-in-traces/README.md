# How traces and logs write starts and ends

Research for the [offsets and ticks](../../rfc/2026-12-21-data-types/README.md#offsets-in-timelines-and-flame-charts)
part of the data types RFC, which lets a span's start and end be **offsets**:
time since the run or recording began, such as `start_ms` = 1250. It tests
eight of that RFC's rules against real traces, logs and recordings before
they're built:

1. **Unix times.** A column's name says what its numbers count from. With a
   **marker**, which is `unix`, `epoch` before a unit, or `ts`, `timestamp`,
   `date` or `at` before a unit, they're Unix times. So `ts_ms` is a Unix time
   and `start_ms` an offset, whatever they hold.
2. **Arbitrary origins.** The axis shows offsets as they are. Some count from
   when the computer or process started, called an **uptime clock** here, so a
   run of 3 ms may be labeled at 2.26 hours.
3. **No unit in the name.** `ts` = 1200 is a plain number, which needs a flag to
   be a time.
4. **Picking columns.** After any flags, a datetime named like a start comes
   first, then an offset named like a start with one named like an end. With no
   datetimes, an offset named like a start is enough, and another duration is
   its length.
5. **Unfinished spans.** An empty end means the span is still going.
6. **Mixed kinds.** A start and an end are both datetimes or both offsets. One
   of each is an error.
7. **Times with no date.** In a column named like a start or an end, `00:03:15`
   is a time of day, not three minutes in.
8. **Smallest tick.** 1 ns for offsets, and 1 ms for datetimes.

## Summary

Three rules should change, one needs more words, and the rest hold. These are
recommendations. The RFC's [Outcome](../../rfc/2026-12-21-data-types/README.md#outcome)
says what was decided.

| # | Question | Recommendation | Confidence |
|---|---|---|---|
| 1 | Unix times | **Change.** If a name has a unit and either a marker or a start or end word, its numbers are Unix times when most that aren't 0 are from 10^9 up to 10^10 seconds (2001 to 2286), and offsets otherwise. An end is read the same way as its start. `unix` or `epoch` still always means Unix. Warn when the size overrides the name | High that the name can't settle it, medium-high in the range |
| 2 | Arbitrary origins | **Change.** If the first start is further from 0 than 100 times the run's length, count from it and say so in the axis title. Do the same in line charts | Medium |
| 3 | No unit in the name | **Keep the flag.** No default is safe, but the error can suggest a flag that fits the digits | High |
| 4 | Picking columns | **Keep the order,** and add the words `completion`, `starttime` and `endtime` | High |
| 5 | Unfinished spans | **Change.** Read placeholder dates as empty, with a warning: year 1, Unix 0 and −1, `9999-12-31` and infinity | High for the dates and Unix 0, medium for Unix −1 |
| 6 | Mixed kinds | **Keep the error** | High |
| 7 | Times with no date | **Keep them as times of day** | High that columns named `start_time` hold both, medium that this is the better default |
| 8 | Smallest tick | **Keep both** | High for offsets, medium for datetimes |

**Why change rule 1.** In a survey of public CSV files, 29 of 204 owners had
Unix times in a column like `start_ms`, and 150 of 205 had something else in one
like `ts_ms`. Today `render` draws those 150 in early 1970, with no warning.
About half of them look like samples or synthetic data.

**What it costs.** Unix times before September 2001 in a column like
`timestamp_s` would read as offsets, with a warning. Two decisions in the RFC's
[Outcome](../../rfc/2026-12-21-data-types/README.md#outcome) would change: that a
very large `start_ms` stays a duration, and that `ts_ms` gets no check. The unit
would still come from the name. Size would only settle what the numbers count
from. And an unsorted `ts_ms` column read as an offset would no longer be picked
for a line chart's x, which takes offsets only when they're sorted.

In four places this summary asks for less than the sections below, to keep the
rules few:

- **No rule for pairing offsets by name** (question 4). Without one, a timeline
  of a table of measurements could take `cold_start_ms` as a start and
  `end_to_end_ms` as its end. But few recorded files had such columns, and
  `--start` and `--end` fix it.
- **A length of −1 still leaves its row out,** with a warning (question 5).
  Which numbers mean "missing" in a length is research of its own.
- **No test for `00:03:15` near the start of a recording** (question 7). Times
  with no date will be drawn on
  [an axis with no date](../../rfc/2026-12-21-data-types/README.md#outcome), so
  the bars will be in the right place, though their labels will read as times
  of day.
- **No microseconds on datetime axes** (question 8). Traces shorter than 1 ms
  would get at most one tick, but the few found were mostly fixtures.

**Test `completion` on columns that hold lengths.** `completionTime` is a datetime
in Kubernetes and Tekton, but a `completion_time_ms` could also be how long a job
took. As an end, it would give the wrong end wherever it's larger than the
start, with no warning. None turned up in the reports.

## How it was done

- **45 AI agents,** all MAI Code 2.1, took one slice each, such as Perfetto,
  GitHub Actions or subtitles. Five looked only for counterexamples. The brief
  and slices are in [prompt.md](prompt.md), and the reports in
  [reports/](reports/).
- **A Claude Opus 5.6 agent** read all 45, recounted, checked the claims that
  matter at their sources, and wrote the numbered sections below.
- **The survey** is that agent's own search of GitHub for CSV files by column
  name, since the reports have few real tables. It took up to about 100 matches
  a name, one file per owner, and the first 60 KB of each, so the longest runs
  look shorter than they are. Questions 1 and 2 rest mostly on it. Question 7
  used a separate search, for times such as `00:03:15`.
- **A second, smaller sample** was drawn separately, to check the most
  surprising result: that most columns like `ts_ms` don't hold Unix times. It
  [agreed](#1-unix-times-without-a-marker). Thirteen of the sources behind the
  recommendations were also fetched again, and all held. Claims that failed a
  check are under [Weak reports](#weak-reports).

`(16)` means report 16. **✓** means the source was fetched and the value seen.
*Seen* means a real value, *described* means only docs or code give it, and a
*fixture* is a made-up value in a test or docs example. *Tested* means it was
run through `render` as it was on 28 December 2026. The slices were chosen, not
sampled, and many CSV files on GitHub are samples or coursework, so counts show
what exists, not how common it is.

## 1. Unix times without a marker

**Names with a unit and no marker, from the reports,** each source once:

| Holds | Seen | Described |
|---|---|---|
| Unix time | **10.** Recorded: [Postgres phases](https://github.com/isaactony/postgres-monitoring/blob/HEAD/results/phases.csv) ✓ `start_ms` 1795795704541; [CTF timing](https://github.com/mar-01/securewiki-ctf/blob/HEAD/timing.csv) ✓ `start_ms` 1781625770928; [Gridspace](https://github.com/cricketclub/gridspace-stanford-harper-valley/blob/master/README.md) metadata ✓ `start_time_ms` 1591056058046; [GoFlow2](https://github.com/netsampler/goflow2) ✓ `time_flow_start_ns` 1681583295157626000. Docs or fixtures: [BigQuery](https://github.com/googleapis/python-bigquery/blob/main/tests/unit/job/test_query.py) ✓ `startMs` 1522540800000; [Jenkins](https://github.com/jenkinsci/pipeline-stage-view-plugin/blob/master/rest-api/README.md) ✓ `startTimeMillis` 1413461275770; [Kafka Trogdor](https://github.com/AutoMQ/automq/blob/main/trogdor/README.md) ✓ `startMs` 1000; [Appian](https://docs.appian.com/suite/help/26.9/rpa-9.25/api-cancel-executions.html) ✓ (only 0); [Elasticsearch](https://www.elastic.co/docs/api/elasticsearch/operation/operation-snapshot-get) ✓ `start_time_in_millis` 1593093628849; [Falcon](https://github.com/mohammad-albarham/falcon_mdf/blob/main/src/mdf3/mod.rs) ✓ `start_time_ns` 1700000000000000000 | **11.** [Ray](https://github.com/ray-project/ray/blob/master/src/ray/protobuf/gcs.proto) ✓ `start_time_ms`, "The unix ms timestamp"; [Bazel](https://github.com/bazelbuild/bazel/blob/master/src/main/java/com/google/devtools/build/lib/buildeventstream/proto/build_event_stream.proto) ✓ `last_action_start_time_in_ms`, "Epoch unix time"; Pants (11), IPFIX (25), Curvine (42), Google Fit, BMO, Chromium, MLflow, TensorBoard, pyrock (43) |
| Offset | **11.** Recorded: Gridspace transcript ✓ `start_ms` 3990; [YouTube captions](https://github.com/echogarden-project/echogarden/issues/33) ✓ `tStartMs` 3149; [debate transcript](https://www.kaggle.com/api/v1/datasets/download/ignacioloyola1/datadebate/transcripcion_youtube_con_speakers.csv) ✓ `start_ms` 69460; [karaoke timings](https://gist.github.com/aimesy/7dd995c95cffd2775f2dff1db14933f4) ✓ `end_ms` 14727; [video labels](https://github.com/Tingfu-Zhou/xcup-android/blob/HEAD/bench/gt/v01.csv) ✓; [Neuron trace](https://github.com/OswaldHe/neuron-gpsimd-tool/blob/HEAD/figs/data/hash_decode_bs10_gpsimd.csv) ✓ `start_us` −2.300; [relief valve](https://github.com/wxj630/Math-Modeling-BAO/blob/HEAD/cumcm/question_artifacts/2019/A/q03/relief_valve_events.csv) ✓; [SDK calls](https://github.com/HyeokjaeChoi/signaldock/blob/HEAD/perf/sdk-results/api24-normal/calls-normal.csv) ✓ `start_us` 485. Docs or fixtures: [FireRedASR2S](https://github.com/FireRedTeam/FireRedASR2S/blob/main/README.md) ✓ `start_ms` 490, [YouTube summarizer](https://github.com/DevRico003/youtube_summarizer/blob/main/docs/api.md) ✓ `startMs` 0, Pinpoint (4) | **7.** Qwen, Playwright, Hasty, video search (43), Tracy, CapFrameX (24), Lighthouse (7) |
| Arbitrary clock | **2.** [rocprof](https://rocm.docs.amd.com/projects/rocprofiler/en/latest/how-to/using-rocprof.html) ✓ `BeginNs` 87851334047658; [robot log](https://github.com/P1R4N351/vector-simulacrum/blob/HEAD/evidence/unit3-cube-accelerometer/sdk-clock-mode.csv) ✓ `start_ms` 8593495 | **6.** Unity, CapFrameX QPC, sbt, Hitoshizuku, MabuTrace, Firefox |

`start_ms`, `startMs` and `start_time_ms` each hold both kinds: `start_time_ms`
is a Unix time in Gridspace's metadata and an offset in a
[GPU scheduler test](https://github.com/eunomia-bpf/gpu_ext/blob/50a51ad4e8584d295df7c1942fe7e736cdd101ba/docs/eval/multi-tenant-scheduler/kfunc_preempt_results/kfunc_only_run0_be_0.csv)
✓. So the name can't settle it.

**The CSV survey** covered 11 such start names, from `start_ms` to
`start_seconds`, in 204 owners' files:

| Unit | Unix times | Others |
|---|---|---|
| ms | 14 | about 48 |
| ns | 9 | about 20 |
| µs | 4 | about 12 |
| s | 2 | about 95 |
| **All** | **29** | **175** |

**The reverse is worse.** Of 205 owners with a marker and a unit (`ts_ms`,
`timestamp_ns`, `timestamp_s` and so on), **only 56 hold Unix times**. 107
start near 0, and 43 start far from it but aren't Unix. That adds up to 206, as
one owner has a Unix column and another near 0. Judging by file paths, about
half of the 150 are samples or synthetic, but not all:
a [watermaker](https://github.com/tikson-elektronic/beso-watermaker/blob/HEAD/logs/command_writes_capture.csv)
✓ `ts_ms` 333360; a [radio log](https://github.com/worrajak/nRF52840/blob/HEAD/rssi_log.csv)
✓ `ts_ms` 3932; a [GPU monitor](https://github.com/o3bvv/nvidia-gpu-monitoring/blob/HEAD/docs/monitor.csv)
✓ `timestamp_ms` 38944219; a [push-up sensor](https://github.com/KenW28/Push-Up-Analyzer/blob/HEAD/data/session2.events.csv)
✓ `device_ts_ms` 167862, beside a real datetime. The reports have two:
[Tobii](https://raw.githubusercontent.com/HanZhang-psych/pupeyes/main/docs/data/sample_data_video.tsv)
✓ `Recording timestamp [ms]` 0 and `Computer timestamp [ms]` 3185423, and a
[traffic dataset](https://github.com/UUuUUuUUo/Video-traffic-dataset/blob/main/Dataset/Youtube/1080/1080_merged_001.csv)
✓ `rel_ts_us` 0. The accepted rules draw all of these in January 1970 **with
no warning**, because "we found no tool that writes them". The survey found
files that hold them, and Tobii's eye tracker is a tool that writes them.

**A second sample,** drawn separately with fewer names, agrees. One file per
owner for each name:

| Names | Files | Unix times | Others |
|---|---|---|---|
| `start_ms`, `start_ns`, `start_time_ms`, `start_us`, `start_s` | 54 | 14 | 40 |
| `ts_ms`, `ts_ns`, `timestamp_ms`, `timestamp_ns`, `timestamp_us`, `timestamp_s` | 169 | 41 | 128 |

Its Unix times run from March 2020 to November 2026, and no file has some
values inside the range below and some outside. One file was sorted wrongly: a
made-up [market data sample](https://github.com/csj-quant/mktdata-replay/blob/700ca23d802a8c1de4e200dbcb967bf614283629/data/sample.csv)
with `timestamp_ns` 170000000012345678, which its README calls Unix time but
is a digit short, so it means 1975. The largest of the others was 13.5 days.

**What range separates them.** From 10^9 up to 10^10 seconds in the name's
unit: 9 September 2001 to 2286.

- In the survey, every start in that range was a date from 2017 to 2026.
  Arbitrary clocks would be scattered, not bunched in ten years.
- **No offset or arbitrary clock fell inside it.** The largest other start
  was 51 days. The largest offset in any report was Alibaba's, 149 days (18).
  An uptime clock would need 31 years.
- What could fall inside: GPS and fitness-device seconds, which count from
  1980 and 1989. None turned up with a unit in the name.
- Starting at 10^8 would let in clocks that count from 2001, such as Fermi's
  mission time (35).

**The three choices:**

| Choice | 204 owners, start names | 205 owners, marker names |
|---|---|---|
| Keep the rule | 29 wrong, with the warning already accepted for large durations | 150 drawn in 1970, silently |
| Keep it, and warn | 29 need a flag | 150 need a flag |
| **Use the size, and warn** | None known wrong | None known wrong |

"None known wrong" isn't proof, since the files were sorted by this same range.
In the second sample, it reads one wrongly: the one meant as 1975.

**Recommendation: change it,** to one rule for both directions:

> If a name has a unit and is named like a time (a marker before the unit, or
> a start or end word), its numbers are Unix times when most that aren't 0 are
> from 10^9 up to 10^10 seconds, and offsets otherwise. `unix` or `epoch`
> before the unit always means Unix. An end takes its start's reading.

- Warn when the size overrides the name (Unix in `start_ms`, an offset in
  `ts_ms`), giving both flags: `--type start_ms=unix-ms` and `start_ms=ms`.
- **The unit still comes from the name.** Size settles only what the number is
  counted from. That fits "take a value's meaning from the data", and bare
  integers still aren't guessed at.
- **Cost:** little code, as the 10^9-second limit is already accepted, for the
  warning. It moves from a message into the reading. Two accepted decisions
  change: that a very large `start_ms` stays a duration, and that `ts_ms` gets
  no check.
- **What gets worse:** Unix times before September 2001 in `timestamp_s` read
  as offsets of up to 31 years, with a warning. Kafka's `startMs` 1000 stays
  an offset. Prometheus's `process_start_time_seconds` becomes a datetime,
  which is right, but is no longer a measure. A line chart picks a datetime for
  x in any order, but an offset only if its values are sorted, so an unsorted
  `ts_ms` column read as an offset would no longer be picked.

**Confidence:** high that a name can't settle it, medium-high in the range.

## 2. Arbitrary origins

This compares the first start with the run's length, in the 175 files from the
survey that aren't Unix times:

| First start ÷ run's length | Owners | What they are |
|---|---|---|
| Under 1 | 140 | Recordings, tests, traces from 0 |
| 1–10 | 16 | Parts of recordings |
| 10–100 | 3 | A lab table on an uptime clock (score 80), F1 laps (score 70), a simulation (score 19) |
| 100 or more | 16 | 5 uptime clocks, 10 columns with one value repeated, such as the parameter `reference_start_s`, and a GPU trace |

Here the run's length is from the first start to the last start. Counting to the
last end, as the rule below does, would lower the scores, most of all where spans
last much longer than the time between the first and last start: the TCP
benchmark below would fall from about 12 million to 1,600 or less.

In the second sample, measured the same way, 5 of the 40 start columns that
aren't Unix times scored 100 or more. So did 19 of the 127 like `ts_ms`, leaving
out the one meant as 1975; two of the 19 repeat one value. Uptime clocks on short
runs score the highest, up to 35 million:

- [a TCP benchmark](https://github.com/glavin12/CN_PROJECT/blob/HEAD/Results/raw/part2/server/case1_p0_r3.csv)
  ✓ `start_ns` 8134299452639, beside `start_wall_ns` in Unix time;
- [training batches](https://github.com/ZJUWalker/FlexUSFL/blob/HEAD/batch_times_rank0.csv)
  ✓ 1,229 hours for a run of 0.1 s;
- [GPU calls](https://github.com/lifrankfan/hwwm-characterization/blob/HEAD/docs/results/evidence/tdmpc2-cheetah/captures/2026-11-18-cheetah-run/candidate-scaling/a40/n512/clean_1/calls.csv)
  ✓ `clock_domain` `perf_counter_ns`.

From the reports: rocprof ✓, [rocprofv3](https://rocm.docs.amd.com/projects/rocprofiler-sdk/en/latest/how-to/using-rocprofv3.html)
✓, and, once flags give the unit, [Chrome 116](https://github.com/jlfwong/speedscope/blob/main/sample/profiles/Chrome/116/Trace-20230603T221323.json)
✓ (30,600) and Perfetto ✓.

**Always counting from the first start would do harm** where 0 means
something: AVA's clips from 900 s into a film (28), the debate transcript ✓
(69 s of 7,717), timecode that starts at `01:00:00:00` (27), sleep recordings
(29), Neuron's −2.3 µs ✓, and [eICU](https://physionet.org/content/eicu-crd-demo/2.0.1/medication.csv.gz)
✓, where 10,270 of 75,604 drug stops are minutes *before* admission. All of
these score far below 100.

**Recommendation: change it.** Take the run's length from the first start to the
last end. If the first start is further from 0 than 100 times that length, count
from the first start and name it in the title, as in "from 2h 15m 34s". If the
length is 0, keep the labels. The same rule suits a line chart whose x is an
offset, taking the length from its first x to its last. Matplotlib does much the same by default: if an offset saves at
least four digits, its tick labels count from it and the axis [says what it is](https://matplotlib.org/stable/users/explain/customizing.html).
The title keeps the real start, to the second, so a wrong guess is cheap: labels
for a half-second clip from a minute into a video would count from 0, under
"from 1m". Perfetto's UI (2), ninjatracing (9), blkparse,
`perf --reltime` and `trace-cmd --align-ts` (20) all count from the first event.

**Cost:** one threshold, one title, no new flag. Some uptime clocks aren't
caught, and keep today's labels: the lab table, and the robot log ✓ (2.4 hours
in, 7.7 hours long), which reads fine.

**Confidence: medium.** The scores here leave out ends, so the rule would catch
the same files or fewer. How many fewer wasn't measured. And 100 is a judgment,
not a natural edge. Uptime clocks
score on both sides of it: 80 for the lab table, and 131 for another TCP test,
which ran for 2.2 hours, 12 days into its clock. Some columns were judged to be uptime clocks
only from the size of their values.

## 3. Names with no unit

| Name | Units and origins found |
|---|---|
| `ts` | Chrome µs, arbitrary ✓; Perfetto ns, arbitrary ✓; Zeek s, Unix (25); JMeter XML ms, Unix (37); Rev AI s, offset (26); zap s, Unix (38) |
| `dur` | Chrome µs; Perfetto ns; seconds elsewhere |
| `start`, `end` | s offset (transcripts, 26 and 28); s Unix (GBFS, 31); ms; ns; minutes; days; ticks; genome positions (41) |
| `startTime` | ms Unix ([Hadoop](https://hadoop.apache.org/docs/stable/hadoop-mapreduce-client/hadoop-mapreduce-client-core/MapredAppMasterRest.html) ✓); µs Unix (Jaeger, 4); ms offset (browsers, 7); s offset; µs arbitrary |
| `start_time` | Every unit. [RotaCloud](https://rotacloud-api-docs.netlify.app/openapi.json) ✓ uses `03:15` for availability and 1401789600 for shifts |
| `time` | Pino ms Unix (44); zerolog s Unix (38). In k6 it's the *end* (37) |

**Recommendation: keep the flag.** For Unix times, size does suggest a unit, so
the error can offer the flag that fits the digits. It must not act on it:
rocprofv3's 1550151853029637 ✓ has 16 digits, like microseconds in 2019, but
is nanoseconds of uptime.

**Cost:** none to the rule. **Confidence: high.**

## 4. Picking columns

**Missing words:**

| Word | Sources | Today | Add? |
|---|---|---|---|
| `completion` | Kubernetes Job (19, described), [Tekton](https://tekton.dev/docs/pipelines/taskruns/) ✓ `completionTime`, Spark `Completion Time` (16) | Tested: with a `status` column, **draws the wrong ends silently** | **Yes** |
| `starttime`, `endtime` as one word | [MIMIC-IV](https://physionet.org/files/mimic-iv-demo/2.2/icu/inputevents.csv.gz) ✓; described: Meson (9), Snakemake (15), Azure (18), ApacheBench (37) | Tested: "nothing to draw" | **Yes** |
| `intime`/`outtime`, `admittime`/`dischtime` | MIMIC only (36) | Needs flags | No |
| `arrival`, `departure` | GTFS, UK rail (31) | Needs flags | No: a stop goes from arrival to departure, a trip the other way |
| `submit`, `launch` | Spark, job logs (15, 16, 18) | Needs flags | No: often a third time, before the start |
| `onset` | BIDS, E-Prime (29) | Needs flags | No: has no unit, so it needs a flag anyway |

**Names on the lists that aren't starts or ends:**

- Not times: `start_price`, `start_byte`, `start_page`, genome `start` (41).
  Harmless, as they have no time unit. `start_year`, when tested, is a plain
  number.
- Lengths: `cold_start_ms`, `startup_time_ms` (9 in a Cloudflare benchmark),
  `start_latency_ms`, `since_last_s` and [`end_to_end_ms`](https://github.com/Ansygroup/nexus/issues/235)
  ✓ 1094 (42).
- Parameters, from the survey: `outage_start_s`, `reference_start_s`,
  `rmse_start_time_s`.

**Recommendation: keep the order, and add one pairing rule for offsets**
([not recommended in the summary](#summary)). An
offset start needs an end whose name matches but for the start or end word
(`fwd_start_ns` and `fwd_end_ns`). A length is enough only when the start's
name has no other words, apart from `time` and the unit (`start_ms`). That
stops `cold_start_ms` being paired with `end_to_end_ms`, or drawn as a start
because the table has no datetime.

The order's one miss is [Harvest](https://help.getharvest.com/api-v2/timesheets-api/timesheets/time-entries/)
✓, where `created_at` beats the real start, `spent_date` plus `started_time`.
That needs two columns joined, so leave it.

**Cost:** three words and one rule. **Confidence:** high for the words, medium
for the pairing, which rests on few recorded files.

## 5. Unfinished spans

| Value | Sources | `render` today | Should be |
|---|---|---|---|
| Empty, `null` or no field | GitHub (12), GitLab (13), Airflow (15), Toggl ✓, X-Ray (4), Alibaba (18) and most others | Still going | The same |
| `-`, `n/a`, `Unknown` | Several | Still going, with a warning | The same |
| `0001-01-01` | [Docker](https://github.com/moby/moby/issues/51578) ✓, [Kubernetes](https://github.com/kubernetes/kubernetes/issues/125050) ✓, [containerd](https://github.com/containerd/containerd/issues/10589) ✓, all running | End: row left out as "ends before it starts". **Both: drawn silently, with an axis from year 1** | Empty, with a warning |
| `1970-01-01`, or Unix 0 | [Docker service](https://github.com/moby/moby/issues/31115) ✓; Hadoop ✓ `finishTime` 0 while RUNNING; [Spark](https://github.com/apache/spark/blob/master/core/src/test/resources/spark-events/app-20161116163331-0000) ✓ `Finish Time` 0; Appian ✓; [Codex](https://github.com/openai/codex/blob/main/codex-rs/protocol/src/protocol.rs) ✓ `completed_at_ms` defaults to 0 | The same as above | Empty, with a warning |
| `9999-12-31`, `infinity` | ClickHouse, PostgreSQL (45) | 9999: **drawn silently, with an axis to 9999**. `infinity` isn't read as a date | Empty, with a warning |
| Length −1 | [Perfetto](https://github.com/google/perfetto/blob/main/test/trace_processor/diff_tests/parser/parsing/sched_slices_sched_switch_original.out) ✓ `dur` −1; [Toggl](https://engineering.toggl.com/docs/track/tracking/) ✓ `duration` −1 | Left out | Still going, with a warning |
| End before the start | Perfetto ✓ `ts_end` = `ts` − 1; a skipped GitHub check (12); rows over midnight (31, 35) | Left out, with a warning | The same |
| No start yet | Docker, a task not yet started (45); Kubernetes and others leave it empty | Empty: left out, "no started_at" | The same for the dates above |

**Recommendation: change it.** In a datetime or Unix start or end, treat year
1, exactly midnight UTC on 1 January 1970, Unix −1 (described for
[Flink](https://frego-dev.github.io/flink-rest-client/usage_examples.html)'s
running jobs), 31 December 9999 and
±infinity as empty. A missing end is then still going, and a missing start is
left out, both with a warning. Treat a length of exactly −1, in its raw unit,
as no length ([not recommended in the summary](#summary)).

- **Not in offsets.** In eICU ✓, 0 (3,072 rows) and −1 (86) are real minutes.
- **A length of 0 is a real instant,** never missing (1).
- **Not 1900 or 1754.** 1754 appeared once (19), and real history is that old.
- For SWF (18) and HAR (7), −1 means unknown or "didn't happen", not running.
  The warning covers that.

An empty end isn't always "still going". It's a point in time in a
[timeline tool](https://github.com/JuMpYggdrasil/timeline_creator/blob/HEAD/timeline_example.csv)
✓ and iCalendar (32), and `finishedAt` is `null` on finished Argo nodes (15).
Keep the default, as it's right for every other job runner in the reports.

**Cost:** one list of values, one warning. **Confidence:** high for the dates,
since two cases today give a useless axis and no warning; medium for Unix −1 and
a length of −1.

## 6. Mixed starts and ends

**No source mixes a datetime with an offset.** The nearest is a [soda line](https://github.com/safiramadania/Manufacture-KPI-Dashboard/blob/main/data_raw/line-productivity.csv)
✓ whose rows can have a `Start Time` of 22:55:00 and an `End Time` of
`1900-01-01 01:05:00`, which is how a spreadsheet writes a time past midnight.
RotaCloud has both times of day and Unix times, but in different record types.

Common pairings: start and end (most); start and length (Chrome, Datadog,
Zipkin, Jaeger, BIDS, JMeter); begin and end events on separate rows; a start
that lasts until the next row; and **an end and a length** (k6, pino-http, Rust
logs).

**Recommendation: keep the error.** **Confidence: high.**

## 7. Clocks: time from a start, or time of day?

**The question.** A start such as `00:03:15` can be an offset, three minutes
into a recording (**C**), or a time of day (**D**). The accepted rule reads
clock text in a column named like a time as D, with a warning that gives the
flag for C. A value of 24 hours or more settles it as C.

**Counts by name.** "Files" are from a GitHub search for CSVs with clocks in a
start column. It looked for `00:00:00` as well as `09:00`, so the split
between C and D shows only that both exist.

| Column | C | D |
|---|---|---|
| `start` | About 13 files: subtitles, cut lists, video labels | 1 file; a [conference schedule](https://github.com/rnestler/sps-speaker-notes/blob/main/2024/schedule.json) ✓ `09:00` |
| `start_time`, `Start Time` | About 24 files: transcripts, video and sound labels | About 67 files: timetables, shifts, exams, events |
| `start_timestamp` | [EPIC-Kitchens](https://github.com/epic-kitchens/epic-kitchens-100-annotations/blob/master/EPIC_100_train.csv) ✓ `00:00:00.14` | None seen |
| `t_start` | [Video labels](https://github.com/Haell39/odin_video_model/blob/HEAD/videolabel.csv) ✓ `00:00:05` | None seen |
| `end`, `end_time` | Always the same kind as its start | The same |
| `time`, `timestamp` | [StatsBomb](https://raw.githubusercontent.com/statsbomb/open-data/master/data/events/8658.json) ✓ `00:00:00.000` | [execsnoop](https://github.com/iovisor/bcc/blob/master/tools/execsnoop_example.txt) ✓ `14:08:23`; most logs (20, 38) |

A separate count for [#15](https://github.com/maxburs/render-press/pull/15),
which builds the accepted rule, found the opposite of the table above: of 142
files with columns named just `start` or `end`, 104 held times of day. It
searched for times such as `09:00`, so neither count says which is more common.

So **the name can't settle `start`, `end` or `start_time`**. C examples:
[MELD](https://github.com/declare-lab/MELD/blob/HEAD/data/emorynlp/emorynlp_dev_final.csv)
✓ `Start_Time` 00:00:03.795, and [another debate transcript](https://github.com/srianumakonda/DebateZero/blob/HEAD/src/jan6.csv)
✓ `start_time` `00:00:00,440`.

**What in the values tells them apart:**

| Sign | Does it work? |
|---|---|
| `HH:MM`, or AM/PM | Nearly always D. One transcript has `00:00` to `05:36` as minutes and seconds, and game clocks do the same (30) |
| First value `00:00:00` | No. D files have it too: [bus frequencies](https://github.com/oeg-upm/kgc-tutorial-iswc2020/blob/HEAD/mapeathor/data/FREQUENCIES.csv) ✓ and tables of the 24 hours |
| Fractions of a second | Weak. Mostly C, but `strace` and `execsnoop` have D with fractions |
| Hours over 23 | Not proof. [BART](https://www.bart.gov/dev/schedules/google_transit.zip) ✓ has 1,121 of 37,825 arrivals from `24:00:00` to `25:52:00`, meaning after midnight. Bars land in the right place, with odd labels |
| A date column beside it | Mostly D, but a set list has one beside C |
| **Starts near zero, with odd seconds, and ends by noon** | **Yes** |

That last sign was tested on 48 datasets with `HH:MM:SS` starts, 34 C and 14 D:
the smallest value is under a minute, some value has seconds that aren't 0, and
none is past `12:00:00`. **All 34 C passed and no D did.** Without the noon
limit, one D passed: a [humidity log](https://github.com/ganesh070723/MoldGuard-AI-Intelligent-Humidity-Management/blob/HEAD/Log_File/MoldGuard_2026-03-06_Friday.csv)
✓ from 00:00:05 to 23:26:10. A [sleep log](https://github.com/mushfiq-stat/OSA_VDFR/blob/HEAD/data/epoch/ID0013.csv)
✓ from 23:43:00 past midnight to 05:42:30 stays D, as it should.

**Recommendation: keep D as the default, with one exception**
([not recommended in the summary](#summary)). In a column
named like a start or end, `HH:MM:SS` clocks that pass that test are offsets,
with a warning that gives both flags, `--type start_time=duration` and
`start_time=datetime`. If a start passes, its end follows. Leave `time` and
`timestamp` as D even when they pass, since daily logs often begin just after
midnight.

**Cost:** one test with three parts, for one kind of column.
**What still goes wrong, with a warning:** a log named `start_time` that begins
just after midnight and stops before noon; and a clip cut from the middle of a
recording, which stays D as today.

**Confidence:** high that the names overlap, medium in the test. It was chosen
after seeing these files, 14 D is few, and the searches included values such as
`00:00:05`, which favor C tables that start near zero. A C table that fails is
no worse off than today, though. Try the test on new files when it's built.

Several D sources have rows that cross midnight: the sleep log ✓, a [soda line](https://github.com/safiramadania/Manufacture-KPI-Dashboard/blob/main/data_raw/line-productivity.csv)
✓, UK rail (31) and solar flares (35). The accepted rule leaves those rows out,
with a warning to add dates. That's safe, but expect to see it often.

## 8. Lengths of spans

| | Seen |
|---|---|
| Shortest, as offsets | 2 ns in [Catapult's fixture](https://raw.githubusercontent.com/catapult-project/catapult/main/tracing/test_data/nanoseconds.json) ✓, 4 ns in the Neuron trace ✓, 18 ns VizTracer (23), 33 ns PyTorch (22) |
| Shortest, as datetimes | [dbt](https://docs.getdbt.com/reference/artifacts/run-results-json) ✓ 8 µs; OpenTelemetry Rust 156 µs (3); [MLflow](https://github.com/mlflow/mlflow/blob/master/tests/tracing/test_fluent.py) ✓ 416 µs for a whole span |
| Longest span | [Alibaba 2023](https://raw.githubusercontent.com/alibaba/clusterdata/master/cluster-trace-gpu-v2023/csv/openb_pod_list_default.csv) ✓ 145 days |
| Longest run | [NASA's job log](https://www.cs.huji.ac.il/labs/parallel/workload/l_nasa_ipsc/NASA-iPSC-1993-3.swf.gz) ✓ 92 days; Alibaba ✓ 149 days; Kepler 4 years, as dates (35) |

Zero-length spans are common and real: 991 in one Chrome capture (1).

**Recommendation:** offset axes need nanoseconds to days, as accepted. For
datetimes, 1 ms is enough for most, but a trace that lasts 416 µs would get at
most one tick. Add microseconds, showing the shared date and second once in the
title ([not recommended in the summary](#summary)). **Cost:** a few tick steps.
**Confidence:** high for offsets, medium for
datetimes, as such short traces are mostly fixtures.

## Weak reports

**Claims that failed a check, and aren't counted:**

- **AVA-Speech's `label_start_timestamp_seconds`** (28): the published file has
  no header row, so the name is only in the docs. It can't break a rule.
- **AudioSet's names** (28) are in a `#` comment, not a header.
- **MetricKit's `bucketStart` of 1,000 ms** (21): not in the source.
- **Flink's −1 end** (16): the linked file has real ends; −1 is only in docs
  and code.
- **A value for Kubernetes Job's `completionTime`** (19): the docs page shows
  only `startTime`.

**Mistakes corrected in the counts:**

- **Rules 1 and 2 mixed up:** 21 reports (1, 3, 4, 5, 7, 8, 10, 14, 15, 16, 18,
  19, 23, 31, 32, 34, 35, 37, 38, 39, 44) say a name with no unit, such as
  `startTime`, would be read as an offset. It's a plain number that needs a
  flag. They were recounted.
- 11 and 12 say `start_offset` and `start_date` aren't named like a start. They
  are.
- 36 says the rules treat eICU's −1 and 0 as empty. They're offsets, left out
  only when they end before they start.
- 7 reads microseconds as milliseconds once, and 30's ESPN name doesn't end in
  a unit.

**Thin:** 24 has few seen values, 38 few spans. 9, 10, 11, 39 and 43 are mostly
fixtures, docs or code; 33 and 45 mostly docs; 27 leans on Wikipedia for some
formats. **Strong:** 31 and 41, on names that aren't times.

**What all the reports undercounted,** and the survey found: uptime clocks with
a unit in the name, `ts_ms` that isn't a Unix time, and `start_time` as a clock
from 0.

## Gaps

- **How common anything is.** Neither the slices nor code search can say.
- **Private and exported data:** company logs, spreadsheets (including Excel's
  serial numbers for dates) and CSV exports of the APIs here.
- **Recorded values for Ray and Bazel,** whose schemas only say "Unix".
  Question 1 doesn't rest on them.
- **Unix times before 2001,** and GPS or fitness-device seconds with a unit in
  the name: the two things that would weaken question 1.
- **Logs that start just after midnight,** the case that would weaken question
  7.
- **Totals of time named like a start,** which the range in question 1 could
  misread once they pass 31 years.
- **How well "100 times" works on whole files.** The survey read only the first
  60 KB of each, which makes runs look shorter and their scores higher.
