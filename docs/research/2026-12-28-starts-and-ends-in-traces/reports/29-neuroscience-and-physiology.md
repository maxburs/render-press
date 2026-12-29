# Neuroscience, sleep and psychology

## Sources

| Source | Mark | Start column and value | Start code | Unit location and unit | End, length, next or pair (column/value) | Other time columns in same row |
|---|---|---|---|---|---|---|
| [BIDS fMRI flanker](https://raw.githubusercontent.com/OpenNeuroDatasets/ds000102/master/sub-01/func/sub-01_task-flanker_run-1_events.tsv) | seen | `onset=0.0` | O | docs: s | length `duration=2.0` | `response_time=1.095` |
| [BIDS EEG matching pennies TSV](https://raw.githubusercontent.com/bids-standard/bids-examples/master/eeg_matchingpennies/sub-05/eeg/sub-05_task-matchingpennies_events.tsv) / [sidecar](https://raw.githubusercontent.com/bids-standard/bids-examples/master/eeg_matchingpennies/task-matchingpennies_events.json) | seen | `onset=18.1556`; `countdown_onset=15.038933333332999` | O | docs/sidecar: s | length `duration=0`; countdown end `countdown_offset=18.038933333333` | `sample=90778` (1-based X); `response_time=116.666666667` (ms); `feedback_onset_approx=18.223933333333335` (s) |
| [PyNWB TimeIntervals tutorial](https://pynwb.readthedocs.io/en/stable/tutorials/general/plot_timeintervals.html) / [schema](https://raw.githubusercontent.com/NeurodataWithoutBorders/nwb-schema/dev/core/nwb.epoch.yaml) | described | `start_time=0.0` | O | docs: s | end `stop_time=2.0` | `timeseries` reference; file-level `timestamps_reference_time`, `session_start_time` |
| [EDF+ specification](https://www.edfplus.info/specs/edfplus.html) | described | `Onset=+1800.2` (positional TAL field) | O | docs: s | length `Duration=25.5`; `+180` event has no duration | header `startdate`/`starttime`; record TAL `+0` |
| [PhysioNet Sleep-EDF Expanded](https://physionet.org/files/sleep-edfx/1.0.0/sleep-cassette/SC4001EC-Hypnogram.edf) | seen | TAL `Onset=+30630` | O | docs: s | length `Duration=120`; next stage starts `+30750` | `Sleep stage 1`; `+79500`/`6900` `Sleep stage ?` |
| [PsychoPy forum CSV excerpt](https://discourse.psychopy.org/t/started-and-stopped-columns-in-output-files/20128) | seen | `Img1.started=15.68` | O | docs: s | end `Img1.stopped=21.19` | `Img2.started=21.15` |
| [E-Prime real notebook output](https://pennlinc.github.io/Reward/projects/itc_eprime/parse_eprime/) / [timing docs](https://support.pstnet.com/hc/en-us/articles/115000902428-TIMING-Timing-of-E-Objects-22852) | seen | `Choice1.OnsetTime=59045` | O | docs: ms | end `Choice1.OffsetTime=61373`, `Choice1.FinishTime=61373`; `Choice1.Duration=4000` requested | `Choice1.RTTime=61373`, `Choice1.RT=2328`; `Choice.OnsetTime=0` for unrun branch |
| [EyeLink raw ASC](https://raw.githubusercontent.com/mh-salari/syelink/main/examples/data/both_eyes/both_eyes.asc) / [clock origin](https://static.sr-research.com/support/thread-7675-post-30939.html) | seen | `SFIX L 349585`; `EFIX` position 2 `349585` | M | docs: ms; host clock starts at 0 at boot | `EFIX` position 3 `349691`; position 4 `108`; pair `SFIX`/`EFIX` | `START=349581`, `END=384894`; `EBLINK L 350599 350789 192` |
| [Tobii Pro Lab raw TSV](https://raw.githubusercontent.com/HanZhang-psych/pupeyes/main/docs/data/sample_data_video.tsv) / [export docs](https://connect.tobii.com/s/article/Tobii-Pro-Lab-Data-export-formats) | seen | `Recording timestamp [ms]=0` | O | name: ms | `Eye movement event duration [ms]=4144`; `RecordingEnd=102618`; `VideoStimulusStart=2656`/`VideoStimulusEnd=102324` as events | `Computer timestamp [ms]=3185423`; `Recording date=3/5/25`, `Recording start time=04:06.2` |

## Numbers with a unit in the name

- `Recording timestamp [ms]`: offset, resets to `0` each recording (also seen for P1 and P3). `Computer timestamp [ms]`: arbitrary, first `3185423`/`504486281`/`506170417`; not Unix. Official docs say screen-based QPC in microseconds, but this export labels it ms and the first participant’s difference is exactly `102618`.
- `Recording duration [ms]=102618` and `Eye movement event duration [ms]=4144`: lengths, not Unix. NWB `start_time`/`stop_time`, E-Prime `OnsetTime`/`OffsetTime`/`FinishTime`, and BIDS `countdown_onset`/`countdown_offset` have no unit in their names; all are offsets, in seconds or milliseconds as documented above.

## Lengths of spans and runs

- BIDS flanker: 24 × 2 s; event extent 0–276 s. EEG: 300 instantaneous button events, 18.1556–1851.494 s; countdowns exactly 3 s; full acquisition end not seen.
- NWB synthetic: trials 2 s, extent 0–17 s; custom intervals 0.2–1.7 s. EDF specification: 0.8 s limb movement, 660 s waking stage; illustrated end `+30210`.
- Sleep: shortest annotated stage 30 s, longest `30630` s (W); final `+79500`/`6900` ends `86400` s (24 h); `?` is unscored.
- EyeLink: 529 fixation rows, 76–4964 ms; four blocks total 140652 ms, overall 252914 ms. Tobii: fixations 60–94035 ms across participants; runs `102618`, `114950`, `153674` ms. PsychoPy: 5.51 s; E-Prime: `Choice1` 2328 ms, `Slide2` 11221 ms; `Goodbye` ends `564047` ms from experiment start.

## Unfinished or missing

- BIDS: `n/a` onset unknown; `n/a` duration unavailable; `0` is instantaneous, not unfinished. EDF+: omitted `Duration` means no duration specified; absent duration is not a running annotation. Sleep `?` is unscored.
- PsychoPy reports literal `None` for `image.stopped` and missing `.stopped` columns in [forum reports](https://discourse.psychopy.org/t/not-getting-end-time-some-of-the-stimuli-in-my-routine-displays-none-instead-of-a-timestamp/10986); not evidence of a running span.
- E-Prime: `Choice.OnsetTime=0` and `Choice.OffsetTime=0` for an unrun branch; `Slide2.Duration=-1` and `Slide2.TargetOffsetTime=-1`; `DurationError=-999999` when ended by response. `OnsetToOnsetTime=0` can mean [no following object/response termination](https://support.pstnet.com/hc/en-us/articles/360021559354-INFO-Ability-to-log-Onset-To-Onset-times-16765). NWB reference `idx_start=count=-1` means invalid reference, not a time.

## What the rules get wrong

- #1: `onset=18.1556`, `duration=0`, NWB `start_time=0.0`/`stop_time=2.0`, and E-Prime `OnsetTime=59045` have documented units, despite no suffix; user flags would be unnecessary.
- #2: Tobii `Recording timestamp [ms]=0` is O but matches `timestamp` + unit; `Computer timestamp [ms]=3185423` is M but matches too. Unix interpretation would yield epoch-era labels, not recording-relative time.
- #4: BIDS `onset` isn’t recognized as a start; `countdown_onset`/`countdown_offset` aren’t start/end words by the listed vocabulary. E-Prime `StartTime=58846` is an earlier execution start, not `OnsetTime=59045` (stimulus presentation); `OffsetTime=61373` is not an end word. PsychoPy `Img1.started`/`Img1.stopped` are recognized if dots split words.
- #5: raw EyeLink `349585`/`349691` would label 349585 ms onward; MNE [subtracts the first `START`](https://raw.githubusercontent.com/mne-tools/mne-python/main/mne/io/eyelink/_utils.py) to obtain offsets. #6: BIDS `n/a` and PsychoPy `None` would incorrectly imply ongoing spans; E-Prime `0` is not an empty end.

## Surprises

- EEG `response_time=116.666666667` is ms in its sidecar, although BIDS’s [standard response_time](https://bids-specification.readthedocs.io/en/stable/modality-agnostic-files/events.html) is seconds. `latency=-4.2` is ms and negative; it is a relative position, not a duration.
- Tobii repeats one `Eye movement type index` across rows; first and last samples can differ from its stated event duration. E-Prime resets at Run, not at first stimulus; [15 seconds startup means `15000`](https://support.pstnet.com/hc/en-us/articles/4414899313303-TIMING-E-Prime-clock-starting-point-34474). PsychoPy’s `Img2.started=21.15` precedes `Img1.stopped=21.19`.
