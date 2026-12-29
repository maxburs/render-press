# Audio and video

## Sources

| Source with link | Mark | Start column and value | Code | Unit location and unit | End/length/next/pair and value | Other time columns |
|---|---|---|---|---|---|---|
| [Audacity labels](https://manual.audacityteam.org/man/importing_and_exporting_labels.html) | seen | column 1 (no header) `3.400000` | O | docs: seconds | end: column 2 `6.100000` | column 3 label text; optional frequency columns |
| [ffprobe packets/frames](https://raw.githubusercontent.com/FFmpeg/FFmpeg/master/tests/ref/fate/ffprobe_json) | seen | `pts_time="0.023220"` | O | docs/stream `time_base=1/44100`: seconds | length `duration_time="0.023220"` | `pts=1024`, `dts_time="0.023220"`, `duration=1024`, `pkt_dts_time` |
| [ffprobe streams/format](https://raw.githubusercontent.com/FFmpeg/FFmpeg/master/tests/ref/fate/ffprobe_compact) | seen | `start_time=0.000000` | O | docs/`time_base=1/44100`: seconds | length: format `duration=0.120000`; stream `duration=N/A` | `start_pts=0`, `duration_ts=N/A` |
| [ffprobe chapters](https://raw.githubusercontent.com/FFmpeg/FFmpeg/master/tests/ref/fate/webm-dash-chapters) | seen | `start_time=5.000000` | O | docs/`time_base=1/1000000000`: seconds | end `end_time=10.500000` | `start=5000000000`, `end=10500000000` |
| [CMX 3600 EDL](https://raw.githubusercontent.com/OpenTimelineIO/otio-cmx3600-adapter/main/tests/sample_data/screening_example.edl) ([adapter](https://github.com/OpenTimelineIO/otio-cmx3600-adapter)) | seen | source-in positional `01:00:04:05`; record-in `00:59:53:11` | C | values: `HH:MM:SS:FF`; docs: 24 fps for this fixture | end: source-out `01:00:05:12`, record-out `00:59:54:18` | `FCM: NON-DROP FRAME`; `* LOC` marker |
| [MPlayer EDL seconds](https://en.wikipedia.org/wiki/Edit_decision_list) | seen | first positional field `5.3` | O | docs: seconds | end: second field `7.1` | action `0` (cut); `720.1 2` is a marker |
| [MPlayer EDL frames](https://en.wikipedia.org/wiki/Edit_decision_list) | seen | `#127` (first field) | X | values `#`; docs: frames | end `#170` (second field) | action `0`; single marker `#17282 2` |
| [CUE sheet](https://en.wikipedia.org/wiki/Cue_sheet_(computing)) | seen | `INDEX 01 06:42:00` | C | values `MM:SS:FF`; docs: 75 frames/sec | next: `INDEX 01 10:54:00` | optional `INDEX 00`, `PREGAP`, `POSTGAP` |
| [Podcast JSON chapters](https://raw.githubusercontent.com/Podcastindex-org/podcast-namespace/main/docs/examples/chapters/example.json) ([spec](https://github.com/Podcastindex-org/podcast-namespace/blob/main/docs/examples/chapters/jsonChapters.md)) | seen | `startTime=168` | O | docs: seconds | next `startTime=260`; optional `endTime`, none seen | `title`, `img`, `url` |
| [Podcast soundbite](https://github.com/Podcastindex-org/podcast-namespace/blob/main/docs/tags/soundbite.md) | described | `startTime="73.0"` | O | docs: recommended 15–120 seconds for duration | length `duration="60.0"` | title node; no end |
| [MIDI/Mido](https://mido.readthedocs.io/en/latest/files/midi.html) | described | `time=32` on `note_on` (delta, not absolute) | X | docs: ticks in tracks; seconds in playback | pair: `note_off` `time=32` delta | `ticks_per_beat`, `set_tempo`; default `500000` µs/quarter |
| [ID3 CHAP](https://id3.org/id3v2-chapters-1.0?action=raw) ([fixture](https://github.com/quodlibet/mutagen/blob/master/tests/test__id3frames.py#L308-L312)) | seen | `start_time=286331153` | O | docs: milliseconds | end `end_time=572662306` | `start_offset=858993459`, `end_offset=1145324612` (bytes) |

## Numbers with a unit in the name

No explicit unit suffix was found on a start/end in this slice. `start_time`, `end_time`, `startTime`, `endTime`, `pts_time`, `dts_time`, `pkt_dts_time`, `duration_time` do not say seconds or milliseconds in their names. ffprobe's `start_time`, `pts_time` and chapter `end_time` are offsets in seconds; ID3's `start_time`/`end_time` are offsets in milliseconds. Podcast `startTime`/`endTime` are offsets in seconds. No Unix value seen. Raw ffprobe `pts`, `start`, `end`, `duration` and MIDI `time` are ticks; `time_base`/`ticks_per_beat` supplies context.

## Lengths of spans and runs

- Audacity: point 0 s; region 2.7 s; recording total none seen.
- ffprobe packet fixture: 0.008912–0.040000 s; format reports 0.120000 s, but last video `pts_time=0.120000` plus `duration_time=0.040000` reaches 0.160000 s. Chapters: 4.5–5.5 s; 19.849 s total.
- CMX: 1:04–10:17 at 24 fps (1.1667–10.7083 s); record extent 43.7083 s, from `00:59:53:11` to `01:00:37:04`.
- MPlayer: 1.7–402 s; no run total. Frame EDL: 40–9648 frames; no run total. CUE: 251–520 s between observed starts; last `42:35:00`; no track-8 end. Podcast JSON: 92–3580 s between starts; last 6089 s, no episode total. MIDI: note lasts 32 ticks; total none seen. ID3 fixture: 286331153 ms; synthetic, not a run total.

## Unfinished or missing

- Audacity: equal start/end is a point, not unfinished; `-1.000000` means undefined frequency, not time.
- ffprobe compact: stream `duration=N/A`; JSON omits that field. No missing PTS seen.
- Podcast: absent `endTime` is not an unfinished flag; chapters are sequential, and final chapter end is unknown. CUE's last track has no end.
- ID3: `0xffffffff` means ignore byte offsets and use times; `start_time=0/end_time=0` are valid/default values, not unfinished flags. MIDI auto-adds `end_of_track`; `time=0` means simultaneous.

## What the rules get wrong

- **1/4:** `pts_time="0.023220"` and `start_time=0.000000` are seconds but have no unit suffix; `pts_time` is not a start-like name. Default chart misses packet/frame spans. ID3 `start_time=286331153` and podcast `startTime=168` likewise need external unit knowledge; treating ID3 as Unix would be wrong.
- **1:** ffprobe frame `duration=1024` is ticks but format `duration=0.120000` is seconds; identical names cannot be treated alike.
- **4/5:** CMX source `01:00:04:05` and record `00:59:53:11` are two timelines; using source in/out as the chart axis would show tape positions, not the edited sequence. CUE `INDEX 01 00:00:00` is `MM:SS:FF`, not `HH:MM:SS`; 75 frames/sec, not 60.
- **4:** MIDI `time=32` is a delta, not an absolute start; charting successive rows directly would show repeated 32s, not a note from tick 32 to 64. **6:** podcast `startTime=6089` has no `endTime`; that is not evidence of a span still going, just an unknown chapter length.

## Surprises

- ffprobe chapters carry seconds and nanosecond timebase integers together; `start=5000000000` is not Unix.
- [EDL transition fixture](https://raw.githubusercontent.com/OpenTimelineIO/otio-cmx3600-adapter/main/tests/sample_data/transition_duration.edl) has equal source and record in/out `01:00:14:09` / `01:00:56:08`; zero duration is not an unfinished span.
- ID3 has parallel byte offsets; `start_offset=858993459` is not a time. No wall-clock T/D or Unix U was seen.
