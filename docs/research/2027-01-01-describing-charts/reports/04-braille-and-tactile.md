# Sources

| Name | Link | Kind | Charts covered | Status |
|---|---|---|---|---|
| BANA, Guidelines and Standards for Tactile Graphics (2022), especially §§1, 3.2, 5.4–5.7, 6.6 | [PDF](https://www.brailleauthority.org/sites/default/files/tg/Tactile%20Graphics%20Standards%20and%20Guidelines%202022_a11y.pdf) | guideline | line, bar, other | seen |
| BANA, Braille Formats (2016), §6 Illustrative Materials | [HTML](https://www.brailleauthority.org/formats/2016manual-web/section06.html) | guideline/practice | bar, timeline, other | seen |
| BANA, Braille Formats (2016), §11 Tables and Related Columns | [HTML](https://www.brailleauthority.org/formats/2016manual-web/section11.html) | guideline/practice | bar converted to table | seen |
| UKAAF, Text To Speech Transcription Guidance (v4, 2024) | [PDF](https://www.ukaaf.org/wp-content/uploads/2024/08/G032-UKAAF-Text-To-Speech-Transcription-Guidance-version-4.0.pdf) | guideline | other: tables; numbers, dates, units | seen |
| UKAAF, Audio Reading Skills (2020) | [PDF](https://www.ukaaf.org/wp-content/uploads/2021/02/G012-UKAAF-Audio-Reading-Skills-September-2020.pdf) | guideline | other: spoken text generally | seen |
| RNIB, How can I write alt text? | [HTML](https://www.rnib.org.uk/campaign-with-us/alt-text-campaign/how-can-i-write-alt-text/) | guideline | other: cat example, not charts | seen |
| Library of Congress NLS, Guidelines for Image Descriptions, QA202501 (2025) | [HTML](https://www.loc.gov/nls/who-we-are/guidelines-and-specifications/contract-specifications/guidelines-for-image-descriptions/) | guideline | charts generically; no chart example | seen |
| Library of Congress NLS, Narration, 1201 (2025) | [HTML](https://www.loc.gov/nls/who-we-are/guidelines-and-specifications/contract-specifications/narration/) | guideline | charts generically; no chart example | seen |
| DAISY, Structure Guidelines: Elements, Images | [HTML](https://daisy.org/guidance/info-help/guidance-training/standards/daisy-structure-guidelines-elements-images/) | guideline/tool markup | other: cartoon and astronomy images | seen |
| Round Table (Australia), Guidelines for Producing Accessible Graphics | [Landing page](https://printdisability.org/guidelines/guidelines-for-producing-accessible-graphics/) | guideline | not verified; landing page says graphics generally | unverified |

# What descriptions say

- **Line:** BANA tactile §6.6.4 names axes and puts a key before the graph, ordered top-to-bottom/left-to-right, not alphabetically. §1.7 says tactile graphs give clearer comparisons than lists of numbers; this concerns touch, not speech. Real example: the line-graph key follows appearance from top to bottom. **seen**
- **Bar:** BANA Formats §6.13 offers a list grouped by year or a table with years as columns; it labels the original format and identifies percentages. Real example: 1870: Miscellaneous 10.4%, Trade 6.8%; 1920: 11.4%, 7.3%. §11.11 allows conversion when bar values are identified. **seen**
- **Timeline:** BANA Formats §6.10 says date first, event second, chronological order irrespective of print; include first/last dates without events, omit other eventless dates; spans get year ranges and approximate dates are marked; same-year events nest under the date. Real example: 1438: Pachacuti becomes ruler; Incan empire begins. **seen**
- **Flame:** no flame-chart example or rule found in the opened sources. **unverified**

# Long series and many items

BANA tactile §6.6.1.4 allows omitting horizontal axis values (every other or fifth), but §6.6.1.3 says never omit bar labels. §3.2.2 limits graphics to five textures, five line styles and five point-symbol types: tactile discrimination, not a spoken threshold. No source supplies a ten-item, 100-item, or five-part-average rule. **seen** for rules; **unverified** for thresholds/averages.

# Length and layout

BANA Formats §6.3.2: brevity, data, clarity in one reading, drill-down from brief to specific; nested lists for processes, tables when suitable. BANA tactile §5.6.2 uses inline formatting for notes of seven words or fewer, not a general limit. RNIB recommends a sentence or two for alt text; DAISY requires short `alt` and permits optional producer notes for different media. NLS permits relocating charts consistently if clarity permits, with an announcement; descriptions use “Reader’s note” and “End of reader’s note.” **seen**

# Numbers, dates and lengths of time

UKAAF TTS says ordinary numbers may be spoken as words; dates should be unambiguous, days ordinal, no punctuation inside dates; years in pairs except 2000–2009. Units should be full (fifteen centimetres); related numbers separated by a dash use spaced “to.” Spoken tables: row-by-row, restating column headers before cells; commas/semicolons/full stops; the first-column header can be omitted when context allows. UKAAF Audio Reading Skills recommends clear names, places and dates, slightly slower-than-natural pace; no fixed rate. **seen**

# Evidence from readers

No opened source reports a blind-reader chart comparison, participant counts, accuracy or timing. BANA §11.1.3 says wrapped table entries impede finding columns, and large blank spaces make comparisons hard; no participant count. RNIB and UKAAF offer practice guidance, not reader-study results. **seen**; reader outcomes **unverified**.

# Against the draft

- **P1:** BANA supports brief then detail; RNIB supports concise alt text. Neither specifies chart type, range and count together. Moderate support for layering. **seen**
- **P2:** BANA tactile §5.6.5 says describe, not interpret. Strong support for facts only in transcription, not a comparison with trend words. **seen**
- **P3/P5/P6:** BANA omits selected axis labels, not data averages; it never omits bar labels. No evidence for draft thresholds or equal-part averaging. **seen**
- **P7:** BANA §11.16 repeats column headers for entries; §6.10 puts timeline dates before events. Supports labels, not a universal name-colon line. **seen**
- **P8:** BANA’s timeline spans specify ranges and approximations; no state counts/totals/longest rule. **seen** for ranges; **unverified** for the rest.
- **P10:** UKAAF supports full units and “to” in ranges; it recommends ordinal date days, not merely `Nov 7`. **seen**
- **P11:** BANA §5.6.1 recommends explaining changes/omissions; disclosure when removing information, not routine construction explanations. **seen**
- **P12:** BANA says tactile comparisons are clearer than comparing only numbers; it does not suggest comparative prose. Indirect counterevidence. **seen**

# Anything surprising

- BANA prefers tactile graphs to lists for comparison, but permits bar-to-table conversion when values are identified and requested. **seen**
- Round Table’s landing page links only to SharePoint; the linked folder returned 403, so its actual graphics guidance remains unread. **unverified**
