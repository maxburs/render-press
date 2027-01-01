# Speaking numbers and units

## Sources

| Name | Link | Kind | Charts covered | Status |
|---|---|---|---|---|
| NVDA user guide: speech settings, dictionaries and symbol pronunciation | [NV Access](https://download.nvaccess.org/documentation/userGuide.html#SpeechSettingsSymbolLevel) | guideline | other: screen-reader text | seen |
| NVDA English symbol dictionary | [source](https://raw.githubusercontent.com/nvaccess/nvda/master/source/locale/en/symbols.dic) | tool | other | seen |
| NVDA built-in dictionary, symbol defaults and enum | [dictionary](https://raw.githubusercontent.com/nvaccess/nvda/master/source/builtin.dic), [config](https://raw.githubusercontent.com/nvaccess/nvda/master/source/config/configSpec.py), [enum](https://raw.githubusercontent.com/nvaccess/nvda/master/source/characterProcessing.py) | tool | other | seen |
| NVDA symbol-name confusion; reports of `#`, `!`, apostrophe and underscore | [#4599](https://github.com/nvaccess/nvda/issues/4599) | forum | other | seen |
| NVDA punctuation varies by application and word navigation | [#8057](https://github.com/nvaccess/nvda/issues/8057) | forum | other | seen |
| NVDA: request to read numbers digit by digit | [#4273](https://github.com/nvaccess/nvda/issues/4273) | forum | other | seen |
| JAWS FAQ and reading keystrokes | [FAQ](https://www.freedomscientific.com/training/jaws/frequently-asked-questions/), [keystrokes](https://www.freedomscientific.com/training/jaws/hotkeys/) | guideline | other | seen |
| Apple VoiceOver: pronunciation and punctuation | [pronunciation](https://support.apple.com/guide/voiceover/change-voiceover-pronounces-text-symbols-unac049/10/mac/27), [punctuation](https://support.apple.com/guide/voiceover/customize-punctuation-vod1f1248b5e/10/mac/27) | guideline | other | seen |
| Windows Narrator: reading text and punctuation | [Microsoft](https://support.microsoft.com/en-us/accessibility/windows/narrator/chapter-4-reading-text) | guideline | other | seen |
| Orca: speech and pronunciation preferences | [speech](https://help.gnome.org/orca/preferences_speech.html), [pronunciation](https://help.gnome.org/orca/preferences_pronunciation.html) | guideline | other | seen |
| eSpeak NG: English dictionary, number rules, command options and direct phoneme tests | [dictionary](https://raw.githubusercontent.com/espeak-ng/espeak-ng/master/dictsource/en_list), [numbers](https://github.com/espeak-ng/espeak-ng/blob/master/docs/numbers.md), [options](https://github.com/espeak-ng/espeak-ng/blob/master/src/espeak-ng.1.ronn) | tool/practice | other | seen |

## What descriptions say

No source here gives chart-specific descriptions; these are speech rules and reports about ordinary text. The draft’s `842 ms` (bar), `12 min 41 s` (flame) and `4 d 8 h` (timeline) are useful test strings, not evidence that a reader heard them correctly. `5,365` (line) is another. The source-backed examples below are separate from those draft examples.

## Long series and many items

No evidence here for listing thresholds or shortening series. eSpeak’s number rules say digits are grouped in threes by default; numbers exceeding a language’s maximum digit count are spoken digit by digit. No evidence supports P10’s arbitrary “about four digits” as a listening limit.

## Length and layout

NVDA and JAWS distinguish word/character navigation; Narrator explicitly supports line, sentence and word navigation. NVDA #8057 shows punctuation can disappear or differ between apps and navigation modes. This supports making delimiters redundant, not relying on a single symbol. No source establishes a description-length limit. eSpeak’s English dictionary explicitly marks `#` and `/` for a maximum of three repetitions; that is a speech-engine rule, not a chart threshold.

## Numbers, dates and lengths of time

**Seen (direct eSpeak NG 1.52.0.1, `en-us`, `-q -x`; phoneme output, not a listening study):** `4 d 8 h` → “four dee eight aitch”; `12 min 41 s` → “twelve min forty-one ess”; `842 ms` → “eight hundred forty-two M S”; `5,365` → “five thousand three hundred sixty-five” normally, but `--punct=,` → “five comma three hundred sixty-five”. `Nov 7` → phonemes for “nov seven”, not `November 7`; `14:30` → “fourteen thirty” normally, “fourteen colon thirty” under all punctuation. `#482` → “hash four hundred eighty-two”; `/search` → “slash search”; `p95_ms` → “pee ninety-five M S” normally, with “underscore” under all punctuation. `·` gave no output normally, “middle dot” under all punctuation. `95%` → “ninety-five percent”; `%` alone → “percent”. Expanded `days`, `hours`, `minutes`, `seconds`, `milliseconds` and `November` produced distinct, full-word phonemes.

**Seen in NVDA’s English dictionary:** `#` → “number”, `%` → “percent”, `/` → “slash” (all at “some”, the default in source); `·` → “middle dot”, `_` → “line” (both at “most”); comma → “comma” only at “all”, but the actual comma is always sent to the synthesizer. NVDA `#4599` reports “hash” versus “number sign” differs by locale and user; Narrator reportedly varies by navigation and dialect (forum report, not independently tested). JAWS’s FAQ says punctuation amount is configurable; exact readings of these strings are unverified for JAWS.

## Evidence from readers

No controlled study found in this slice. NVDA #4599: at least four substantive accounts; blindness not established for all; reports disagree about symbol names and brevity, no quantified comparison. #8057: at least three substantive accounts; blindness not established; reports differing punctuation across Word, Notepad, Notepad++ and Firefox, no numerical results. #4273: at least three substantive accounts; reporter explicitly asks for digit-by-digit `20000` and says telephone numbers should not be one number; no measured comparison. JAWS and Apple documentation are manufacturer guidance, not reader studies.

## Against the draft

- **P10—strong against abbreviations as universal speech:** eSpeak directly demonstrates that `d`, `h`, `s`, `ms` and `Nov` are not reliably expanded; use full words, especially on first occurrence. No evidence for the four-digit cap.
- **P10—supports numeric separators conditionally:** eSpeak defaults to a natural thousands reading; `--punct=,` breaks it. Do not require punctuation to convey meaning. `14:30` worked as “fourteen thirty” in eSpeak, but behavior varies by punctuation mode.
- **P10—punctuation as a delimiter:** NVDA #8057 supports redundant wording; `·` is a poor sole separator. No chart-specific evidence for other draft points.

## Anything surprising

- NVDA, Narrator and Orca all offer user-controlled punctuation; VoiceOver warns ignored punctuation can still be spoken depending on language/voice. No single emitted spelling guarantees one universal utterance.
- NVDA’s built-in dictionary deliberately breaks letter-to-digit boundaries; `p95_ms` is not an opaque identifier to speech. Preserve the raw name if it matters, and spell out the unit separately when known.
