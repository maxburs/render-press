# Subtitles and transcripts

## Sources

| Source | Mark | Start column and value | Code | Unit location / unit | End method and value | Other time columns |
|---|---|---|---|---|---|---|
| [SubRip/FFmpeg fixture](https://raw.githubusercontent.com/FFmpeg/FFmpeg/master/tests/ref/fate/sub-srt-empty-events) | seen | timing-line left: `00:00:51,940` | C | values; h:m:s,ms | end, right: `00:00:53,320` | cue index |
| [WebVTT/W3C](https://www.w3.org/TR/webvtt1/#introduction-caption) | seen | timing-line left: `00:11.000` | C | values; m:s.ms or h:m:s.ms | end, right: `00:13.000` | cue ID/settings; [inline word timestamp](https://github.com/echogarden-project/echogarden/issues/33) |
| [ASS/Aegisub fixture](https://raw.githubusercontent.com/Aegisub/Aegisub/master/docs/specs/ass-format-tests.ass) | seen | `Start`: `0:00:07.50` | C | values; h:mm:ss.cc (centiseconds) | end `End`: `0:00:09.00` | `Text`: `\k10` (10cs); `\t(1000,2000,…)` (ms) |
| [TTML/IMSC begin+end](https://raw.githubusercontent.com/w3c/imsc-tests/main/imsc1/ttml/timing/BeginEnd001.ttml) | seen | `begin`: `6s` | O | values; seconds | end `end`: `7s` | no other time |
| [TTML/IMSC duration](https://raw.githubusercontent.com/w3c/imsc-tests/main/imsc1/ttml/timing/BeginDur001.ttml) | seen | `begin`: `20s` | O | values; seconds | length `dur`: `5s` | no other time |
| [TTML/IMSC expressions](https://raw.githubusercontent.com/w3c/imsc-tests/main/imsc1/ttml/timing/TimeExpressions001.ttml) | seen | `begin`: `0s` | O | values; s/m/h, clock, frames/ticks | end `end`: `24f`, `120t`, `01:02:03.235` | `ttp:frameRate=24`, `ttp:frameRateMultiplier=1000 1001`, `ttp:tickRate=60`; `seq` |
| [YouTube XML fixture](https://raw.githubusercontent.com/jdepoix/youtube-transcript-api/master/youtube_transcript_api/test/assets/transcript.xml.static) | seen | `start`: `1.54` | O | docs; seconds | length `dur`: `4.16` | no other time |
| [YouTube JSON3, pasted real output](https://github.com/echogarden-project/echogarden/issues/33) | seen | `tStartMs`: `120` | O | name; ms | length `dDurationMs`: `7239` | `segs[].tOffsetMs`: `400`; event `tStartMs=0`, `dDurationMs=502120` has no text |
| [Whisper native JSON, real output](https://github.com/openai/whisper/discussions/2875) | seen | `start`: `2.96` | O | docs; seconds | end `end`: `3.6` | `segments[].words[]`; `seek` in native segment JSON |
| [Whisper native TSV](https://raw.githubusercontent.com/openai/whisper/main/whisper/utils.py) | described | `start`: none seen | O | docs/code; ms | end `end`: none seen | header `start`, `end`, `text` |
| [Whisper.cpp CSV, real output](https://github.com/ggml-org/whisper.cpp/issues/437) | seen | `start`: `8630` | O | docs/code; ms | end `end`: `9070` | `text`; optional `speaker` |
| [AWS Transcribe](https://docs.aws.amazon.com/transcribe/latest/dg/how-input.html#how-it-works-output) | seen | `start_time`: `"0.64"` | O | docs; seconds, strings | end `end_time`: `"1.09"` | `audio_segments[]` repeats fields; punctuation lacks both |
| [Azure Speech batch](https://learn.microsoft.com/en-us/azure/ai-services/speech-service/batch-transcription-get#transcription-result-file) | seen | `offset`: `"PT0.76S"` | O | values; ISO duration | length `duration`: `"PT1.32S"` | `offsetInTicks=7600000.0`, `durationInTicks=13200000.0`; top `timestamp="2025-05-24T13:37:05Z"`, `durationMilliseconds=2580` |
| [Google Speech-to-Text](https://docs.cloud.google.com/speech-to-text/docs/v1/async-time-offsets) | seen | `startTime`: `"1.400s"` | O | values; seconds | end `endTime`: `"1.800s"` | `resultEndTime` per result; operation metadata `startTime`/`lastUpdateTime` are datetimes |
| [AssemblyAI](https://www.assemblyai.com/docs/pre-recorded-audio/label-speakers#reading-the-response) | seen | `start`: `250` | O | docs; ms | end `end`: `28840` | `words[].start=250`, `end=650`; `speaker` |
| [Deepgram](https://developers.deepgram.com/docs/pre-recorded-audio#analyze-the-response) | seen | `start`: `0.08` | O | docs; seconds | end `end`: `0.32` | `metadata.duration=25.933313`, `created="2024-02-06T19:56:16.180Z"` |
| [Rev AI](https://docs.rev.ai/api/asynchronous/get-started) | seen | `ts`: `0.27` | O | [docs](https://docs.rev.ai/api/asynchronous/reference/transcripts/gettranscriptbyid.md); seconds | end `end_ts`: `0.32` | punctuation omits timing; `created_on` on job |
| [OpenAI hosted Whisper API](https://developers.openai.com/api/reference/resources/audio) | seen | `start`: `0.0` | O | docs; seconds | end `end`: `3.319999933242798` | `duration=3.32`, `seek=0`; separate words array |

## Numbers with a unit in the name

- YouTube `tStartMs=120` and `tOffsetMs=400` are offsets; `dDurationMs=7239` is a length, not an end. No `unix`, `epoch`, `ts`, or `timestamp`; `t` is not `ts`.
- Azure `offsetInTicks=7600000.0`/`durationInTicks=13200000.0`: media offset/length in 100ns ticks (X if literal); `durationMilliseconds=2580`: length. No Unix starts/ends seen.
- Whisper `start`/`end`, AWS `start_time`/`end_time`, Google `startTime`/`endTime`, Rev `end_ts` carry no unit. Rev `ts` is an offset.

## Lengths of spans and runs

SRT excerpt: 1.38s–3.5s; extent 51.940s–2:11:37.850. W3C VTT: 1s–3.5s; extent 11s–38s. ASS: 1.5s–5s. TTML: 1s–6s; extent 0s–25s. YouTube XML: 0.5s–4.16s; extent 0s–8.939s. AWS: words 0.12s–0.82s, segment 1.92s. Azure: words 0.56s–0.76s, phrase 1.32s, audio 2.58s. Google: zero–0.5s shown. Deepgram: words 0.24s/0.48s; paragraph 25.44s; file 25.933313s. AssemblyAI: word 0.4s, utterance 28.59s. Rev: words 0.05s–0.12s. YouTube JSON3 window: 502.12s, not necessarily file duration. Others: none seen.

## Unfinished or missing

AWS punctuation omits `start_time`/`end_time`; Rev punctuation omits `ts`/`end_ts`. Google explicitly shows `"startTime":"2.600s","endTime":"2.600s"`; zero duration is real output. No SRT/WebVTT “still going” marker seen; [WebVTT](https://www.w3.org/TR/webvtt1/#webvtt-cue-timings) requires end greater than start. Whisper’s [writer issue](https://github.com/openai/whisper/discussions/2948): `1500 → 2500 µs` exports as `00:00:00,002 --> 00:00:00,002`. TTML permits `dur="0s"`; omitted `begin` defaults to `0s`. No `null`, `-1`, `0001-01-01` or `9999-12-31` seen.

## What the rules get wrong

- **1:** `start`/`end` mean seconds in Whisper JSON, Deepgram and OpenAI; milliseconds in Whisper TSV, Whisper.cpp CSV and AssemblyAI. A single default changes spans 1,000×. TTML `begin=6s,end=7s` instead embeds units in values.
- **2:** Rev `ts=0.27`, `end_ts=0.32` are offsets, not Unix; `ts` alone must not imply Unix. Rule 2’s unit requirement correctly prevents that, but rule 1 still requires a flag.
- **3/4:** Azure’s top `timestamp` is a job datetime; `offset="PT0.76S"` plus `duration="PT1.32S"` is the phrase span. Flattening can select job creation rather than speech. Google reuses `startTime` for datetime operation metadata.
- **4:** YouTube JSON3 `tOffsetMs=400` is relative to `tStartMs=120`; charting alone gives 400ms instead of 520ms. `dDurationMs` is screen lifetime, not speech duration.
- **6 boundary:** Google’s `2.600s` at both ends is not unfinished. Whisper’s equal exported endpoints are a rounding artifact, not a live span; empty and equal must stay distinct.

## Surprises

- TTML `seq` advances after previous children; `begin="0s"` in the [frame/tick fixture](https://raw.githubusercontent.com/w3c/imsc-tests/main/imsc1/ttml/timing/TimeExpressions001.ttml) does not mean video zero for every row. TTML also defines `ttp:timeBase="clock"`/`"smpte"`.
- YouTube XML `start=5,dur=0.5` has empty text; `start=1.54,dur=4.16` overlaps `start=5.7`. Its [formatter](https://raw.githubusercontent.com/jdepoix/youtube-transcript-api/master/youtube_transcript_api/formatters.py) clips at the next start when exporting SRT/VTT; native JSON retains overlaps.
- Whisper [switched proposed CSV to TSV](https://github.com/openai/whisper/pull/228) because CSV quoting varied; historical CSV (seen): `3171020 | 3172820`.
