## 1. Sources

|Name|Link|Kind|Charts covered|Status|
|---|---|---|---|---|
|W3C WAI, Complex Images|https://www.w3.org/WAI/tutorials/images/complex/|guideline|bar; other complex graphics|seen|
|W3C WAI, Long Description Example|https://www.w3.org/WAI/tutorials/images/examples/long-description/|practice|bar|seen|
|W3C WCAG, G92|https://www.w3.org/WAI/WCAG22/Techniques/general/G92|guideline|bar, line (illustrative)|seen|
|W3C WCAG, G73|https://www.w3.org/WAI/WCAG22/Techniques/general/G73|guideline|bar (illustrative)|seen|
|W3C WCAG, H45|https://www.w3.org/WAI/WCAG22/Techniques/html/H45|guideline|line (illustrative)|seen|
|W3C WAI, Providing Accessible Names and Descriptions|https://www.w3.org/WAI/ARIA/apg/practices/names-and-descriptions/|guideline|other (not chart-specific)|seen|
|W3C, Accessible Name and Description Computation 1.1|https://www.w3.org/TR/accname-1.1/#mapping_additional_nd_description|guideline|other (applies to charts)|seen|
|W3C, SVG Accessibility API Mappings 1.0|https://www.w3.org/TR/svg-aam-1.0/#mapping_additional_nd|guideline (draft)|other (SVG)|seen|
|W3C WAI, Disclosure for Image Description|https://www.w3.org/WAI/ARIA/apg/patterns/disclosure/examples/disclosure-image-description/|practice|other (Minard flow map, data table)|seen|
|Vispero/TPGi, Using ARIA to enhance SVG accessibility|https://vispero.com/resources/using-aria-enhance-svg-accessibility/|browser tests|other (SVG circle)|seen|
|Accessible Description Exposure|https://adrianroselli.com/2022/04/accessible-description-exposure.html|screen-reader tests|other (button/link)|seen|
|Dynamic accessible descriptions reference|https://www.darins.page/articles/dynamic-accessible-descriptions-reference|screen-reader tests|other (button/text input)|seen|
|Brief Note on Figure and Figcaption Support|https://adrianroselli.com/2025/01/brief-note-on-figure-and-figcaption-support.html|screen-reader tests|other (figure with image/table)|seen|
|The details and summary elements, again|https://www.scottohara.me/blog/2022/09/12/details-summary.html|screen-reader tests|other (disclosure)|seen|
|NV Access, NVDA 2026.3.3 User Guide|https://download.nvaccess.org/documentation/userGuide.html|tool documentation|other (navigation/speech)|seen|

## 2. What descriptions say

- **Bar:** WAI’s published example gives identification, overview, values, then presentation; actual example: “Site 1 has more visitors than either of the other sites”. G92’s illustrative ranking says “Maria is highest with 349 units.” Leaders come first when that is the purpose.
- **Line:** G92 proposes a date-range label, then a table for a 10-year temperature line; illustrative, not published output. No timeline or flame-chart delivery evidence found.

## 3. Long series and many items

No source establishes 10, 100, five parts, or another cutoff. WAI moves information that cannot fit a short phrase/sentence to a long description; G92 suggests a table, not truncation. A structured alternative can be a separate page or adjacent text/table. WAI’s disclosure example provides a data table alongside Minard’s map.

## 4. Length and layout

WAI: short identifier plus longer essential description; most important information first. `aria-label` names an element; WAI’s 1–3 words are for UI names, not a universal chart/alt limit. `aria-describedby` is a flat string: headings, tables and navigation are lost; W3C explicitly collapses line breaks to spaces. For navigable series, use real HTML headings/lists/tables. G73 recommends an adjacent link and a back link or end marker when needed. WAI says all browsers/AT support a text link; it is not semantically tied to the image. Some readers prompt for descriptions rather than reading automatically (WAI APG).

NVDA documents stopping speech, pausing/resuming, repeating the last utterance, and jumping by heading, list, list item or paragraph. Continuous reading advances by sentence, paragraph or line; sentence is default where supported. Real HTML matters. WAI demonstrates optional data; native `<details>` works in browser reader mode, but heading/role/state behavior varies. Do not rely on SVG `<desc>` as a navigable list.

## 5. Numbers, dates and lengths of time

The bar example prints 135, 117 and 96 in a table and calls the scale thousands; G92 uses “349 units” and “1996-2006”. NVDA exposes punctuation/symbol verbosity and natural punctuation pauses, but these sources do not establish how `4 d 8 h`, `12 min 41 s`, `842 ms`, `5,365`, `Nov 7`, `14:30` or `#482` are heard. No evidence for P10’s exact format.

## 6. Evidence from readers

No participant study: no blind participant count or comprehension/accuracy comparison reported. The 2022 description test covers 8 screen-reader/platform combinations (6 desktop, 2 mobile), button/link, tab versus virtual cursor, read-all, quick navigation and lists. JAWS and NVDA omitted descriptions in read-all/virtual cursor for these controls; JAWS omitted them for links in more modes; TalkBack exposed them most. The 2025 figure tests cover 6 combinations: NVDA announces boundaries; desktop VoiceOver read-all repeats captions; JAWS, Narrator, TalkBack and iPad VoiceOver omit boundaries. The 2026 dynamic-description update covers 6 combinations, four desktop/two mobile; JAWS and NVDA struggled with `aria-describedby` in virtual-cursor navigation, but tab read it in all four desktop combinations. Tester reports, not blind-user outcomes.

## 7. Against the draft

- **P1:** Strong support for short identification plus a longer description; WAI’s 1–3-word guidance is not a fixed chart limit. Essential detail need not fit the short label.
- **P6:** No support or contradiction for 100; WAI recommends completeness, not a fixed cap.
- **P7:** Qualified: one line per series is fine for terminal prose; it does not preserve list/heading navigation in SVG/ARIA.
- **P2/P12:** WAI supplies trends and inter-site comparison; G92 ranks leaders when that is the purpose. This goes against a blanket ban, but does not establish reader preference.

## 8. Anything surprising

- W3C explicitly calls HTML `longdesc` obsolete and never widely supported; use an adjacent link. SVG’s separate `<desc>` is not that HTML attribute.
- SVG-AAM gives native `<title>` name priority and `<desc>` description priority; `aria-describedby` overrides `<desc>`. The spec is a working draft. Vispero’s 2013 SVG test found title/desc reversal in Firefox 25 and duplication in NVDA/IE; historical, not current support evidence.
- WAI’s APG and the figure tests disagree about `<figcaption>` naming; the latter found no tested reader treating it as name/description. Keep explicit image identification.
