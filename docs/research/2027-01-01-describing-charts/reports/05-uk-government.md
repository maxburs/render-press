# UK public bodies: chart descriptions

## Sources

| Name | Link | Kind | Charts covered | Status |
|---|---|---|---|---|
| Government Analysis Function (GAF), charts | [Guideline](https://analysisfunction.civilservice.gov.uk/policy-store/data-visualisation-charts/) | guideline | line, bar, stacked/clustered bar, pie | seen |
| GAF, accessible publications | [Guideline](https://analysisfunction.civilservice.gov.uk/policy-store/making-analytical-publications-accessible/) | guideline | line, bar, other | seen |
| GAF, chart examples | [Guideline](https://analysisfunction.civilservice.gov.uk/policy-store/data-visualisation-chart-examples/) | guideline/practice | line (before/after redesign) | seen |
| GOV.UK, images | [Guideline](https://guidance.publishing.service.gov.uk/formatting-content/images/) | guideline | line, bar, other | seen |
| GOV.UK, tables/charts | [Publication](https://www.gov.uk/government/publications/examples-of-visual-content-to-use-on-govuk/examples-of-visual-content-to-use-on-govuk) | practice | bar, stacked/clustered bar | seen |
| ONS, chart text | [Guideline](https://service-manual.ons.gov.uk/data-visualisation/guidance/chart-text) | guideline | line, bar, other | seen |
| ONS, line charts | [Guideline](https://service-manual.ons.gov.uk/data-visualisation/chart-types/line-chart) | guideline | line, stepped line, column, small multiples | seen |
| ONS, line chart component | [Documentation](https://service-manual.ons.gov.uk/design-system/components/line-chart-component), [example](https://service-manual.ons.gov.uk/design-system/components/chart/example-line-chart) | tool/practice | line | seen |
| Department for Transport, 2021 statistics | [Publication](https://www.gov.uk/government/statistics/transport-statistics-great-britain-2021/transport-statistics-great-britain-2021) | practice | line, bar, other; “timeline” is a line chart | seen |
| Welsh Government, poverty 2021–22 | [Publication](https://www.gov.wales/poverty-and-deprivation-national-survey-wales-april-2021-march-2022-html) | practice | bar, stacked column | seen |
| Welsh Government, labour November 2026 | [Publication](https://www.gov.wales/labour-market-overview-november-2026-headline-results-html) | practice | line | seen |
| Scottish Government charts | [Archive](https://github.com/scottish-government-design-system/designsystem.gov.scot/blob/master/guidance/charts/index.md); [live](https://designsystem.gov.scot/guidance/charts) | guideline | line, bar, pie, other | seen (archive); live: bot challenge |
| NHS, content accessibility | [Guideline](https://service-manual.nhs.uk/accessibility/content) | guideline | complex chart (generic guidance) | seen |
| NHS, skin symptoms | [Guideline/study](https://service-manual.nhs.uk/content/inclusive-content/skin-symptoms) | guideline/study | not charts (complex images) | seen |

## What descriptions say

**Line:** GAF starts with type, main movement and dates/values, sometimes a turning point: “The percentage stands at 86% in academic year 2020/21, up from 70% in academic year 2008/09.” Welsh labour combines trend and comparisons: “the series for Wales being more volatile.” DfT gives series-by-series accounts: rail fell 80% to 16 billion passenger kilometres in 2020; April was lowest for air and sea in 2020.

**Bar/column:** GAF gives type, highest category/exact value, then ranked groups: “A total of 4,017 boys were named Oliver”; the next four were each over 3,500. Welsh poverty gives type, groups and a comparison: 85% versus 52% for high life satisfaction. GOV.UK’s stacked-bar example names the top three and lowest organisation.

## Long series and many items

GAF says not to outline every point; give a table if users need data, or both if both purposes matter. GOV.UK prefers trends to a table for a *long* series. ONS suggests a column chart for five or fewer points and markers for irregular data; these are visual thresholds. GAF suggests four lines or four stacked/clustered categories, not a text cap. No source gave five equal-time averages, 10/100-item text limits or evidence on unequal weeks.

## Length and layout

GAF: no fixed character limit; descriptions directly below charts, optionally under figure-specific headings. Avoid duplicating alt and body (auditory clutter); hide the image when a body alternative exists. GOV.UK likewise says leave alt blank. ONS instead specifies **100–200 characters** for chart alt, ending with a full stop: “A [chart type] showing that [chart title]”. NHS suggests **one or two sentences, ideally under 125 characters**, but retain important material in alt or link to more for complex charts. Scotland recommends an HTML table and/or detailed description for complex charts, downloadable data for large sets.

## Numbers, dates and lengths of time

GAF: commas for thousands; “to” for ranges; day–month–year without ordinal suffix. ONS chart labels allow abbreviated months except June/July; main text uses full months. [ONS dates](https://service-manual.ons.gov.uk/content/numbers/dates-and-time) rejects the 24-hour clock: `10:30am`, `8:00am to 5:30pm`. ONS alt text spells out quarters, months and year. No chart-specific duration abbreviations or speech tests for `4 d 8 h`/`12 min 41 s` found.

## Evidence from readers

ONS says “Research shows” users understand and remember a trend better in the title; no sample size, blind subset or method. NHS reports 500 survey participants (100 people of colour), around 50 in card sorting (mostly not identifying as white), 14 interviews with people with brown/black skin, and 12 people with sight loss (blind subset unspecified). It reports long descriptions tested well with screen reader users but gives no chart-specific comparison or numbers for that test; evidence concerns complex skin images, not charts.

## Against the draft

- **P1:** Strong support for type/main subject; formal titles include geography/time. No source required a series/lane count.
- **P2/P12:** Strong opposition: GAF/GOV.UK request main message/trends; Welsh compares series; ONS says line charts show relative changes. These are guidelines/practice, not blind-reader experiments.
- **P3:** GAF examples favour endpoints plus a turning point; GOV.UK recommends trends for long series. Indirect opposition to five averages.
- **P4:** Moderate support: examples identify highest/lowest or a dated minimum; not a universal rule.
- **P5/P6:** No text thresholds; GAF’s ten-bar example gives names but not all exact values, weakly opposing a hard listing rule.
- **P7:** No source required a line per series/lane; prose/paragraphs are common. Weak opposition to rigidity.
- **P10:** Commas/ranges supported; ONS explicitly opposes `14:30`.

## Anything surprising

- GAF/GOV.UK differ from NHS: body text versus important material in alt or a link.
- GAF says annotation messages, broken axes and missing data must be explained. DfT’s “timeline” is a line chart; no interval/state or flame chart descriptions found.
- ONS live component: sales-related title/subtitle but CPIH description; imperfect demo, not a model to copy.
