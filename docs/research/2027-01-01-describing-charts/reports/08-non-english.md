# 08 — Non-English guidelines

## Sources

| Name | Link | Kind | Charts covered | Evidence |
|---|---|---|---|---|
| Barrierefreies Webdesign: correct alternative text | [German](https://www.barrierefreies-webdesign.de/knowhow/textalternative/herausforderung.html) | guideline | bar; complex graphics | seen |
| TU Chemnitz: guide to graphic alternative text | [German](https://www.tu-chemnitz.de/urz/www/bf/alt.html) | guideline | line, bar | seen |
| Alternative-text design: empirical study, 2015 | [German PDF](https://www.barrierefreies-webdesign.de/knowhow/textalternative/pdf/Gestaltung-von-Alternativtexten-Kitza.pdf) | study | simple diagrams; no chart subtype stated | seen: pp. 96, 102–105, 122–124 |
| AcceDe Web: accessible images | [French](https://www.accede-web.com/notices/editoriale-modele/utiliser-les-images-de-maniere-accessible/) | guideline | project calendar/timeline; complex images | seen |
| Eniun: HTML `alt` attribute | [Spanish](https://www.eniun.com/alt-html-atributo-texto-alternativo/) | practice | generic graph/diagram; sales example | seen |
| WAIC, G74: long descriptions near content | [Japanese](https://waic.jp/translations/WCAG-TECHS/G74.html) | guideline | bar | seen: Japanese W3C translation |
| Jidaikobo: web production for disabled/older users | [Japanese](https://www.jidaikobo.com/archives/4.html) | practice | complex graphs (unspecified) | seen |
| Stichting Accessibility: making a chart accessible | [Dutch](https://www.accessibility.nl/kennis/hoe-maak-je-een-grafiek-toegankelijk) | guideline | line, bar, pie; chart generally | seen |
| eMAG 3.1, recommendation 3.6 | [Portuguese](https://emag.governoeletronico.gov.br/#r3.6) | guideline | simple charts; infographic example | seen |
| Webaccessibile: accessible bar charts, parts 1–2 | [Italian part 1](https://webaccessibile.org/approfondimenti/grafici-a-barre-accessibili/grafici-a-barre-accessibili-parte-1/), [part 2](https://webaccessibile.org/approfondimenti/grafici-a-barre-accessibili/grafici-a-barre-accessibili-parte-2/) | practice | bar | seen: text and HTML example |

## What descriptions say

- **Line:** TU Chemnitz gives chart type, then “visitor numbers rise steadily from 56,000 in 2010 to 98,000 in 2015” (translated). Dutch guidance asks for trends, rising/falling movement, extrema, relationships between lines and frequency; no chart output.
- **Bar:** German example: “Bar chart: 35 blue, 38 purple, 48 orange, 54 light blue and 46 light purple” (translated); it lists five values. WAIC’s Japanese example gives subject/month first, then October sales ranked 400, 389 and 350; 389 is called a close second. Italian HTML gives `Firefox:` followed by `28%`.
- **Timeline/other:** AcceDe’s French project calendar example labels the calendar and 2011–2020 range, then lists “2011: public consultation” (translated). It is an illustration, not an interval-wording study. No flame-chart source found.

## Long series and many items

No source tested five equal parts, slope, largest changes, weekly/monthly bins, or 10/100-item thresholds. Dutch guidance recommends summarizing complex charts, describing simple ones, or offering a table/download; German guidance offers context or a long description when values cannot fit. eMAG says simple-chart information may appear on the page and simple data can be graphical and tabular; Jidaikobo suggests a separate table for complex graphs.

## Length and layout

German guidance recommends roughly 80 characters for `alt` because of Braille display wrapping; TU Chemnitz recommends no more than 100; Spanish Eniun says under 125 and claims screen readers cut off afterward (not tested there). eMAG explicitly says there is no character limit for `alt` but recommends a short phrase/one sentence; for complex images, put the long description in context or link it immediately after the image. French guidance likewise asks for a short label, location of the detailed description, then equivalent information below or on another page. Japanese G74 explicitly says to indicate the long description’s location in the short alternative.

## Numbers, dates and lengths of time

Examples use `56.000` (German thousands separator), `2011–2020` (French), `20%` (Spanish) and `28%` (Italian). Dutch guidance asks for units. No source tested speech pronunciation of dates, abbreviations or durations; no number-format experiment was found.

## Evidence from readers

German 2015 study: **193 participants, all blind** (ages 15–76); questionnaire, not a comparison of generated descriptions. For simple diagrams, **61.14% (118)** wanted the type; **34.20% (66)** did not. Data location: **44.04% (85)** preferred alt text, **31.09% (60)** an adjacent table, **21.76% (42)** page text. Overall, **40.93% (79)** preferred sentences or keywords depending on context, **36.79% (71)** sentences, **19.69% (38)** keywords. Important words first: **35.23% (68)**; **41.45% (80)** preferred shortness and considered order unimportant; **19.17% (37)** considered order generally irrelevant. No chart subtype or automatic-description comparison. No other source supplied blind-reader counts or comparisons.

## Against the draft

- **P1:** German, French and Portuguese guidance support identifying a chart and locating longer detail; Dutch says begin with the user’s question. German survey supports naming chart type (**61.14%**) but not universally.
- **P2/P12:** Dutch explicitly recommends trends, rising/falling movement and how one line behaves relative to another: direct counterevidence to forbidding trend words and cross-series comparisons (guidance, not reader study). TU Chemnitz’s “rise steadily” is an actual example.
- **P4:** Dutch explicitly recommends extrema; not evidence for where to place them.
- **P5/P6:** German lists five bars; no threshold evidence. eMAG recommends tables for simple data; the German study shows that adjacent tables were preferred by **31.09%**, against treating a summary as universally sufficient.
- **P7:** German survey does not support mandatory keywords/one line; **36.79%** preferred sentences, **40.93%** context-dependent wording. No evidence for fixed per-series lines.
- **P10:** no support for a universal short-label cap; local recommendations disagree. No evidence for spoken date/duration formatting.

## Anything surprising

- German chart-specific and general questions differ: **44.04%** wanted simple-diagram data in alt text, but a different general question on information exclusive to an image had **54.92% (106)** prefer page text and only **15.03% (29)** alt text. Context matters; do not collapse these results.
- Dutch recommends a data download as well as a text alternative; Italian treats exact per-bar labels/values as necessary when CSS or images are unavailable.
