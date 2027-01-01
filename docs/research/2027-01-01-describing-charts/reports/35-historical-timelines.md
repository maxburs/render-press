# Historical timelines

## 1. Sources

| Name | Link | Kind | Charts covered | Evidence |
|---|---|---|---|---|
| DIAGRAM Center/Benetech, Poet: Timelines (`specific36`) | [Training page](https://poet.bornaccessible.org/how.html#specific36); [data and worked example](https://poet.bornaccessible.org/scripts/specific.js) | Guideline/tool | Timeline; historical textbook | seen |
| Poet: Image Spanning Multiple Pages (`specific32`) | [Data and worked example](https://poet.bornaccessible.org/scripts/specific.js) | Guideline/tool | Timeline; textbook spread | seen |
| TimelineJS: authoring and navigation | [Spreadsheet documentation](https://timeline.knightlab.com/docs/using-spreadsheets.html) | Tool | Timeline; historical events/eras | seen |
| TimelineJS: writing tips | [Documentation](https://timeline.knightlab.com/docs/index.html) | Tool | Timeline; storytelling | seen |
| TimelineJS: JSON format | [Reference](https://timeline.knightlab.com/docs/json-format.html) | Tool | Timeline | seen |
| TimelineJS: marker accessibility | [TimeMarker.js](https://raw.githubusercontent.com/NUKnightLab/TimelineJS3/master/src/js/timenav/TimeMarker.js) | Tool/source | Timeline | seen |
| TimelineJS: timeline navigation | [TimeNav.js](https://raw.githubusercontent.com/NUKnightLab/TimelineJS3/master/src/js/timenav/TimeNav.js) | Tool/source | Timeline | seen |
| Knight Lab: Revolutionary User Interfaces | [Published example data](https://timeline.knightlab.com/examples/user-interface/timeline3.json) | Practice | Timeline; computing history | seen |
| University of Illinois: Accessing the Future | [Timeline (Accessible View)](https://guides.library.illinois.edu/AccessibilityTimeline) | Practice | Timeline; institutional history | seen |
| University of Mary Washington: Interactive Timeline | [Digital Knowledge Center](https://dkc.umw.edu/tools/interactive-timeline/) | Guideline | Timeline; branching/linear | seen |
| GitHub Primer: Timeline accessibility | [Component guidance](https://primer.style/product/components/timeline/accessibility/) | Guideline/tool | Timeline; event history (not time-scaled) | seen |
| W3C WAI: Complex Images | [Tutorial](https://www.w3.org/WAI/tutorials/images/complex/) | Guideline | Other; no timeline example | seen |

## 2. What descriptions say

**Timeline:** Poet gives title if available, then dates/events earliest to latest (left to right); a preceding summary helps for clusters or large gaps. Its three-event Kentucky example is a paragraph: “About 3,000 years ago, native Kentuckians start growing corn and beans.” A separate multi-page history gives nine events chronologically in prose, retaining two about 10,000 years ago: crops/animals in southwestern Asia, then Archaic Indians bartering for tool materials. It describes the whole spread at the first image and calls the other panel decorative. Illinois’s explicitly accessible view has ascending year headings and bullets for multiple events; **1948** lists DRES’s founding and Delta Sigma Omicron’s founding. It leaves unlisted years blank, not labeled “gap.” TimelineJS’s published history includes 1968 twice: “Minicomputer” and “The Mouse” (December 9). Equal dates retain spreadsheet order; groups are ordered by first chronological use. Marker source combines headline/date; intervals use `from` + start + `to` + end, and active state adds “shown” or “press space to show.” No whole-chart narrative is generated.

## 3. Long series and many items

TimelineJS recommends **no more than 20 slides**: storytelling advice, not a tested cap; include buildup, not just major events. Poet switches to **bullets above three events**, not omission. It suggests summarizing clusters/gaps, but gives no algorithm or overlap rule. TimelineJS says overlapping **eras** are not well-supported; that does not establish that overlapping event spans are unsupported. No source supplies 10-event, 100-item or per-state aggregation thresholds.

## 4. Length and layout

Poet: paragraph for three, bullets for more; its nine-event multi-page example instead uses a long paragraph. Illinois uses year headings/bullets. Primer recommends chronological/logical order, manageable chunks and an ordered list exposing count/navigation; its rows are not time-scaled. UMW recommends text-only versions/summaries and clear labels. W3C recommends short identification plus nearby long description; `aria-describedby` flattens headings/tables into one paragraph for assistive technology.

## 5. Numbers, dates and lengths of time

Poet writes “About 12,000 years ago”; its longer example spells out “twelve thousand five hundred years ago.” Illinois uses years and sometimes exact dates (Oct. 28, 1966). TimelineJS supports year only, additional precision, negative BCE years and `display_date` overriding generated formatting, including for unknown actual dates. Marker source uses `from … to …`, without computing duration. No source tested spoken abbreviations or `4 d 8 h`.

## 6. Evidence from readers

No reader study or blind-person account found. Poet supplies worked examples, not participant evaluation; Illinois supplies a published accessible view, not a test; Primer supplies component guidance, not a comparison. Participant counts, blind counts and outcomes: unreported. None establishes blind-reader preference for interval formats.

## 7. Against the draft

- **P1:** moderate support: Poet/W3C identify subject/title; no required opening lane count/range established.
- **P2:** Poet allows cluster/gap summaries, observable patterns, not interpretations; weak counterpoint.
- **P5:** chronological listing supported; exact threshold not. Poet’s paragraph for three, bullets for four or more moderately counters one layout rule for 10.
- **P6:** no evidence for 100; TimelineJS’s 20 is authoring advice, not summarization.
- **P7:** name/colon format unsupported; Poet’s bullets and Illinois’s headings moderately counter universal single-line output.
- **P8:** chronology supported; state totals, longest-first order and longest single span not evidenced. Poet/Illinois argue against making chronology optional. TimelineJS documents overlapping-era limitations.
- **P10:** exact/approximate dates and overrides supported; no evidence for four-digit limits or spoken abbreviations.

## 8. Anything surprising

- Poet treats large gaps as worth announcing; Illinois leaves them implicit.
- TimelineJS breaks exact-date ties by input order; alphabetic sorting would change published order.
- TimelineJS supports arrow keys and Home/End; accessibility is per marker, not an automatic spoken summary.
