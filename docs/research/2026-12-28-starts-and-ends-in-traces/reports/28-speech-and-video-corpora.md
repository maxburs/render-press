# Annotated speech and video corpora

## Sources

| Source | Mark | Start column and value | Code | Unit location and unit | End, length, next or pair; column and value | Other time columns in same row |
|---|---|---|---|---|---|---|
| [TIMIT PHN](https://github.com/QuocHieu59/dataTIMIT/blob/main/TEST/DR1/FAKS0/SA1.PHN) | seen | unnamed field 1 `0` (`BEGIN_SAMPLE` in [docs](https://github.com/philipperemy/timit#file-types)) | X | docs: samples; [16 kHz](https://github.com/kaldi-asr/kaldi/blob/master/egs/timit/README.txt) | end, field 2 `9640` (`END_SAMPLE`) | none |
| [TIMIT WRD](https://github.com/QuocHieu59/dataTIMIT/blob/main/TEST/DR1/FAKS0/SA1.WRD) | seen | unnamed field 1 `9640` (`BEGIN_SAMPLE`) | X | docs: samples; 16 kHz | end, field 2 `12783` (`END_SAMPLE`) | none |
| [CTM scoring fixture](https://github.com/ngaht/docker-sclite-scoring/blob/master/test-data/test1.ctm) | seen | field 3 `2.40` (`start_time` in [MFA parser](https://github.com/MontrealCorpusTools/Montreal-Forced-Aligner/blob/main/montreal_forced_aligner/textgrid.py#L223)) | O | docs: seconds | length, field 4 `0.09` (`phone_dur`) | none |
| [NIST RTTM](https://github.com/usnistgov/SCTK/blob/master/src/asclite/core/rttm_inputparser.cpp) / [pyannote fixture](https://github.com/pyannote/pyannote-audio/blob/develop/src/pyannote/audio/sample/sample.rttm) | seen | field 4 `6.690` (`start`) | O | docs: seconds | length, field 5 `0.430` (`duration`) | none |
| [Praat TextGrid / MFA fixture](https://github.com/MontrealCorpusTools/Montreal-Forced-Aligner/blob/main/tests/data/textgrid/short_segments.TextGrid) | seen | `xmin = 0.43007610442209065` | O | docs: seconds; [Praat manual](https://www.fon.hum.uva.nl/praat/manual/TextGrid_file_formats.html) | end `xmax = 0.4389681605071427` | tier/file `xmin=0`, `xmax=1` |
| [ELAN EAF corpus](https://github.com/lalsnivts/ket_corpus/blob/master/Kel05_BaldinGM_mordushka.eaf) | seen | `TIME_SLOT_REF1="ts1"` → `TIME_VALUE="404"` | O | values/header: `TIME_UNITS="milliseconds"` | end `TIME_SLOT_REF2="ts2"` → `6357` | none in annotation |
| [ActivityNet](https://github.com/activitynet/ActivityNet/blob/master/Evaluation/data/activity_net.v1-3.min.json) | seen | `segment[0]=0.01` | O | docs: seconds; [evaluator](https://github.com/activitynet/ActivityNet/blob/master/Evaluation/eval_detection.py#L83) | end `segment[1]=123.42336739937599` | `duration=139.042` |
| [AVA Actions v2.2](https://research.google.com/ava/download/ava_train_v2.2.csv.zip) | seen | `middle_frame_timestamp=0902` | O | docs: seconds from YouTube start; [schema](https://research.google.com/ava/download.html) | next sampling point, 1 s; no explicit end | `person_id=1`; not a time |
| [AVA-Speech](https://s3.amazonaws.com/ava-dataset/annotations/ava_speech_labels_v1.csv) | seen | `label_start_timestamp_seconds=900` | O | name: seconds | end `label_end_timestamp_seconds=905.67` | none |
| [EPIC-KITCHENS-100](https://github.com/epic-kitchens/epic-kitchens-100-annotations/blob/master/EPIC_100_train.csv) | seen | `start_timestamp=00:00:00.14` | C | values: `HH:mm:ss.SS`; [schema](https://github.com/epic-kitchens/epic-kitchens-100-annotations#epic_100_traincsv) | end `stop_timestamp=00:00:03.37` | `narration_timestamp=00:00:01.089`; `start_frame=8`, `stop_frame=202` |
| [AudioSet strong](https://storage.googleapis.com/us_audioset/youtube_corpus/strong/audioset_eval_strong.tsv) | seen | `start_time_seconds=2.627` | O | name: seconds | end `end_time_seconds=7.237` | `segment_id=s9d-2nhuJCQ_30000`: parent offset 30 s |
| [AudioSet original](https://storage.googleapis.com/us_audioset/youtube_corpus/v1/csv/eval_segments.csv) | seen | `start_seconds=20.000` | O | name: seconds | end `end_seconds=30.000` | none |
| [DESED / DCASE](https://github.com/turpaultn/DESED/blob/master/data/real/metadata/validation/validation.tsv) | seen | `onset=0.467` | O | [docs](https://dcase.community/challenge2024/task-sound-event-detection-with-heterogeneous-training-dataset-and-potentially-missing-labels): seconds | end `offset=0.717` | filename `Y0eh_N-cmcuI_350.000_360.000.wav` |

## Numbers with a unit in the name

`start_seconds`, `end_seconds`, `start_time_seconds`, `end_time_seconds` (AudioSet), and `label_start_timestamp_seconds`, `label_end_timestamp_seconds` (AVA-Speech): offsets, not Unix. Their first values can be large: AudioSet `20.000`, AVA `900`. `TIME_UNITS` and `TIME_VALUE` are ELAN’s separate unit/value fields; `TIME_VALUE=404` is an offset in milliseconds. No `unix`/`epoch` starts were seen. `start_frame`/`stop_frame` are X, not time; `narration_timestamp` and `start_timestamp` have no unit in their names.

## Lengths of spans and runs

- TIMIT sample: PHN 223–9640 samples (including silence), end `63440`; WRD 1657–6688, end `60600`; TXT end `63488`. CTM fixture: 0.03–0.90 s, 748 rows, last end 269.48 s; paired TextGrid ends at 270.43 s. RTTM fixture: 0.430–6.720 s, starts 6.690, last end 30 s.
- TextGrid fixture: 0.00889206–0.219876 s including blanks, 1 s total. ELAN file: 381–9980 ms, slots 404–150681 ms. ActivityNet: 0–448.390544 s spans; video `duration` 1.579–975.099 s.
- AVA Actions: 1 s sampling, 902–1798 inclusive; AVA-Speech: 0–251.38 s spans, first video 900–1800 s. EPIC: 0.2–297.15 s spans; video durations 10.477133–3708.04 s. AudioSet strong: 0.001–10 s, 10 s excerpts. DESED: 0.25–10 s, 10 s clips.

## Unfinished or missing

DESED: a real row has filename and three empty tab-separated fields (onset/offset/label); not `0`. EPIC: `narration_timestamp` empty on `P01_09_660`, while action endpoints remain `00:45:55.02`, `00:45:55.89`; [docs say NaN](https://github.com/epic-kitchens/epic-kitchens-100-annotations#missing-narration-timestamps). RTTM has `<NA>` in unrelated fields, not in start/duration. AVA-Speech has `1140,1140,NO_SPEECH`, an explicit zero-length row, not missing. No unfinished endpoint sentinel seen elsewhere; `0` is valid in TIMIT, AudioSet and TextGrid.

## What the rules get wrong

- Rule 1: TIMIT `0`/`9640` are samples, not seconds; EPIC `8`/`202` are frames, not times. Rule 2: `label_start_timestamp_seconds=900` qualifies as Unix by `timestamp` plus unit but is an offset (and `label_end_timestamp_seconds=905.67` too); `start_seconds=20.000` is also an offset but does not trigger that rule.
- Rule 3: EPIC `start_timestamp=00:00:00.14` and `stop_timestamp=00:00:03.37` are C, but would be rejected as D if classified by clock shape alone. Rule 4: `onset=0.467`/`offset=0.717` (DESED), `xmin`/`xmax` (TextGrid), and `segment[0]`/`segment[1]` (ActivityNet) are not recognized start/end names; `offset` is an end here, not an origin.
- Rule 4: `narration_timestamp=00:00:01.089` is a point, not a competing span start; the action is `00:00:00.14`–`00:00:03.37`. Rule 5: AVA-Speech’s first `900` is 15 minutes into its video; AudioSet `20.000` is 20 s into its parent, not an arbitrary origin. Labels should not be recentered as if these were monotonic.

## Surprises

- TIMIT documentation says word alignments can overlap (e.g. `11362 16000` then `15420 17503`); consecutive rows are not a reliable end rule. Praat can explicitly encode blank intervals as spans.
- [AVA-Speech docs](https://research.google.com/ava/download.html) say end is “from the end of the video,” but rows `900,905.67` and `905.67,907.4` demonstrate a forward, video-start-referenced timeline.
- AudioSet strong `segment_id` embeds the parent offset in milliseconds, while its named columns are seconds within that excerpt; `s9d-2nhuJCQ_30000` starts at parent second 30.
- No T, U, M or D start was seen; O dominates, with X samples/frames and C in EPIC.
