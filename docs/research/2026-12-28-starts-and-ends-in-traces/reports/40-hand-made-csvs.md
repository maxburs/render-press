# Hand-made and small-project CSV and JSON files

## Sources

| Source | Mark | Start column = value | Code | Unit location / unit | End (column = value) | Other time columns in row |
|---|---|---|---|---|---|---|
| [Postgres phases](https://github.com/isaactony/postgres-monitoring/blob/HEAD/results/phases.csv) | seen | `start_ms=1795795704541` | U | name: ms; [writer](https://github.com/isaactony/postgres-monitoring/blob/HEAD/scripts/scenarios.sh) uses `date +%s%3N` | end `end_ms=1795795753989` | none |
| [CTF timing](https://github.com/mar-01/securewiki-ctf/blob/HEAD/timing.csv) | seen | `start_ms=1781625770928` | U | name: ms; 13-digit value = 2026-06-16T16:02:50Z | end `end_ms=1781625822444` | `duration_ms=51516` |
| [Video ground truth](https://github.com/Tingfu-Zhou/xcup-android/blob/HEAD/bench/gt/v01.csv) | seen | `start_ms=0` | O | name: ms; [spec](https://github.com/Tingfu-Zhou/xcup-android/blob/HEAD/bench/ANNOTATION_SPEC.md) | end `end_ms=6900` | metadata `duration_ms=827137` |
| [Relief-valve events](https://github.com/wxj630/Math-Modeling-BAO/blob/HEAD/cumcm/question_artifacts/2019/A/q03/relief_valve_events.csv) | seen | `start_ms=144.0` | O | name: ms | end `end_ms=144.5` | `duration_ms=0.5` |
| [Kaggle debate transcript](https://www.kaggle.com/api/v1/datasets/download/ignacioloyola1/datadebate/transcripcion_youtube_con_speakers.csv) | seen | `start_ms=69460` | O | name: ms | end `end_ms=76340` | none |
| [Gist karaoke timing](https://gist.github.com/aimesy/7dd995c95cffd2775f2dff1db14933f4) | seen | `start_ms=0` (section); `14727` (line) | O | name and `time_base=milliseconds` | end `end_ms=14727` (section); `16860` (line) | `anchor_start_ms=13880`, `anchor_end_ms=16860`, `aligned_start_ms=14727`, `aligned_end_ms=16860`, `segment_start_ms=13280`, `segment_end_ms=16960`, `frame_ms=20.10929` |
| [SDK call CSV](https://github.com/HyeokjaeChoi/signaldock/blob/HEAD/perf/sdk-results/api24-normal/calls-normal.csv) | seen | `start_us=485` | O | name: µs; [summary](https://github.com/HyeokjaeChoi/signaldock/blob/HEAD/perf/sdk-results/api24-normal/summary.md) | length `dur_us=7078` | `sched_us=0` |
| [Neuron timeline CSV](https://github.com/OswaldHe/neuron-gpsimd-tool/blob/HEAD/figs/data/hash_decode_bs10_gpsimd.csv) | seen | `start_us=-2.300` | O | name: µs; [plot](https://github.com/OswaldHe/neuron-gpsimd-tool/blob/HEAD/figs/src/make_figs.py) | length `dur_us=0.880` | none |
| [Robot SDK clock](https://github.com/P1R4N351/vector-simulacrum/blob/HEAD/evidence/unit3-cube-accelerometer/sdk-clock-mode.csv) | seen | `start_ms=8593495` | M | name: ms; [writer](https://github.com/P1R4N351/vector-simulacrum/blob/HEAD/evidence/unit3-cube-accelerometer/sdk_clock_mode.py) takes raw `timestamp`, separate from `sec` | end `end_ms=8593648` | `interval_ms=153`, `residual_run_s_ms=0.5999999999999943`, `residual_nominal_ms=3` |
| [Toy daily schedules](https://github.com/big-ucl/caveat/blob/HEAD/examples/data/nts_toy_schedules.csv) | seen | `start=0` | O | docs: [daily minutes](https://github.com/big-ucl/caveat/blob/HEAD/caveat/data/nts.py); 1440 = day end | end `end=683` | `duration=683` |
| [Backchannel table](https://github.com/shinshoji01/Personality-Prediction-for-Conversation-Agents/blob/HEAD/sample_backchannel_tables/table1.csv) | seen | `start=3.3480000000000025` | O | none explicit; seconds inferred | end `end=3.412000000000002` | `duration=0.06399999999999961` |
| [Video labels](https://github.com/Haell39/odin_video_model/blob/HEAD/videolabel.csv) | seen | `t_start=00:00:05` | C | values: hh:mm:ss | end `t_end=00:00:10` | none |
| [Study sessions](https://github.com/AmirhosseinHonardoust/AI-Personal-Study-Tracker/blob/HEAD/data/sessions.csv) | seen | `start_time=21:00` | D | values: hh:mm | end `end_time=22:30` | `date=2025-10-01` |
| [Timeline Creator CSV](https://github.com/JuMpYggdrasil/timeline_creator/blob/HEAD/timeline_example.csv) | seen | `start_timestamp=2026-02-11T16:25:00.000Z` | T | values: ISO datetime | end `end_timestamp=""`; another row `2026-03-06T17:04:00.000Z` | separate metadata rows `start_date` / `end_date`; `height` is not time |
| [Drone command log](https://github.com/ahkWolf/DroneProjectTello/blob/HEAD/logs.csv) | seen | `Start_time=2022-01-31 15:57:43.856717` | T | values: datetime | end `End_time=2022-01-31 15:57:43.917605` | `Duration=0.060888` |
| [S2AG timings](https://github.com/romilly/s2ag-corpus/blob/HEAD/plan/timings/timing-without_key.csv) | seen | `start=2024-04-19 13:01:48.615334` | T | values: datetime | end `end=2024-04-19 13:01:52.480080` | `duration=0:00:03.864746` |

## Numbers with a unit in the name

`start_ms`/`end_ms`: Unix in Postgres and CTF; offsets in video, valve, Kaggle and Gist; robot `timestamp` is arbitrary, not Unix. `start_us`: offset in SDK and Neuron; `dur_us`: length. `duration_ms` is a length; `interval_ms` is a length; `sched_us` is an offset. Gist `anchor_*_ms`, `aligned_*_ms`, `segment_*_ms` are offsets; `frame_ms` is a frame interval, not a span start. No `start_time_ms` or `start_us,end_us` seen.

## Lengths of spans and runs

Postgres: 49,448–188,252 ms; file envelope 1,086,999 ms. CTF: 33–51,516 ms; 63,325 ms envelope. Video: 6,900–236,490 ms; run 827,137 ms. Valve: every event 0.5 ms; observed envelope 2,803 ms. Kaggle: 120–108,940 ms; envelope 7,717,150 ms (last end 7,786,610). Gist: lines 930–6,394 ms, syllables 40–6,127 ms; audio 180,927 ms. SDK: 1,376–7,078 µs; first-start-to-last-end 59,006,822 µs. Neuron: 0.004–48.343 µs; negative starts, extent 59.948 µs. Robot: 122–762 ms, across different runs, no single run total. Toy: 6–962 min; each day ends at 1,440. Backchannels: about 0.01–1.264 s. Video labels: 1–10 s. Study: 25–120 min. Drone: 0.016996–6.043633 s. S2AG: 3.378011–3.864746 s.

## Unfinished or missing

Timeline Creator: `end_timestamp=""` explicitly means a single point, not unfinished. Drone: `End_time` and `Duration` are empty on `Command=wait` (e.g. row 1); `Response` is empty too. Video ground truth: empty `note`; no empty timing seen. No `null`, `-1` or zero-date sentinels seen.

## What the rules get wrong

- **2:** Postgres `start_ms=1795795704541` is Unix, confirmed by its writer; CTF `start_ms=1781625770928` likewise corresponds to UTC. Rule 2 would classify them as offsets and could show huge meaningless labels.
- **1/4:** Toy `start=0,end=683,duration=683` has no unit in its names; rule 1 would require a flag. Backchannel's decimal `start/end` likewise have no explicit unit. `t_start=00:00:05` is a clock offset, not a datetime name under rule 4, but would need clock recognition.
- **3/4:** Study `date=2025-10-01,start_time=21:00,end_time=22:30` is a date plus same-day times; they are not separate competing datetime/offset columns. The rule might select date alone or require flags; no date-time combined in one column.
- **6:** Timeline Creator empty `end_timestamp` is a point, not still going; drone empty `End_time` is a wait command, not proof of an unfinished command.
- **5:** Robot `start_ms=8593495` is arbitrary; raw 8,593,495 labels are not elapsed run time. Neuron's `start_us=-2.300` shows an intentional pre-zero offset; a zero-clamped axis would hide it.

## Surprises

- Postgres phase names contain unquoted commas (`1,000 clients via PgBouncer`), shifting `start_ms` and `end_ms` in standard CSV parsers. Its writer is not quoting fields.
- Video annotations explicitly require adjacent `end_ms == next start_ms`, but also provide ends; `#` comments precede the header. Gist sections and lines are nested separate arrays, not one flat table.
- SDK scheduled `sched_us=0` versus actual `start_us=485` is a useful distinction. No begin/end event pairs seen in these files.
