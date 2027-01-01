# Sources

| Name | Link | Kind | Charts covered | Evidence |
|---|---|---|---|---|
| ONS, Chart text | [service manual](https://service-manual.ons.gov.uk/data-visualisation/guidance/chart-text) | guideline | line and general charts | seen |
| ONS, Writing effective main points and analysis | [service manual](https://service-manual.ons.gov.uk/content/writing-for-users/writing-main-points-and-analysis) | guideline | line/bar referenced generally | seen |
| ONS, Uncertainty and how we measure it | [methodology](https://www.ons.gov.uk/methodology/methodologytopicsandstatisticalconcepts/uncertaintyandhowwemeasureit) | guideline | line, survey estimates | seen |
| ONS, Seasonal adjustment | [methodology](https://www.ons.gov.uk/methodology/methodologytopicsandstatisticalconcepts/seasonaladjustment) | guideline | line/time series | seen |
| ONS, Real-time indicators: seasonal adjustment | [methodology](https://www.ons.gov.uk/economy/economicoutputandproductivity/output/articles/economicactivityandsocialchangeintheukrealtimeindicatorsseasonaladjustment/2025-06-25) | guideline | line/time series | seen |
| ONS, Percentages and percentage points | [service manual](https://service-manual.ons.gov.uk/content/numbers/percentages) | guideline | general | seen |
| ONS, GDP monthly estimate: September 2024 | [bulletin](https://www.ons.gov.uk/economy/grossdomesticproductgdp/bulletins/gdpmonthlyestimateuk/september2024) | practice | line, bar/contributions | seen |
| ONS, Real-time indicators: 17 December 2026 | [bulletin](https://www.ons.gov.uk/economy/economicoutputandproductivity/output/bulletins/economicactivityandsocialchangeintheukrealtimeindicators/17december2026) | practice | line, bar | seen |
| Statistics Canada, Manufacturing, September 2024 | [release](https://www150.statcan.gc.ca/n1/daily-quotidien/241115/dq241115a-eng.htm), [chart 1](https://www150.statcan.gc.ca/n1/daily-quotidien/241115/cg-a001-eng.htm), [chart 2](https://www150.statcan.gc.ca/n1/daily-quotidien/241115/cg-a002-eng.htm) | practice | line | seen |
| Bank of England, MPC, December 2023/September 2025 | [2023](https://www.bankofengland.co.uk/monetary-policy-summary-and-minutes/2023/december-2023), [2025](https://www.bankofengland.co.uk/monetary-policy-summary-and-minutes/2025/september-2025) | practice | economic series | seen |
| ECB, Economic Bulletin, December 2024 | [bulletin](https://www.ecb.europa.eu/press/economic-bulletin/html/eb202408.en.html) | practice | line referenced | seen |
| Federal Reserve, FOMC, December 2024 | [minutes](https://www.federalreserve.gov/monetarypolicy/fomcminutes20241218.htm) | practice | economic series; chart not necessary | seen |
| BEA, GDP third estimate, Q3 2026 | [release](https://www.bea.gov/news/2026/gdp-third-estimate-industries-corporate-profits-state-gdp-and-state-personal-income-3rd) | practice | bar/contributions, line | seen |

# What descriptions say

**Line:** ONS explicitly requires chart type plus main trend in alt text: “A [chart type] showing that [chart title].” Its example says annual CPI/CPIH inflation “remained the same.” ONS GDP contrasts a September fall of 0.1% with a 0.1% increase over three months. Canada’s chart title says “Inventory levels edge down in September”; its release gives -0.4% and $120.2 billion. Its chart 1 distinguishes current dollars, constant dollars and smoothed trend-cycle series. **Bar:** ONS GDP identifies production falling 0.5% as the main contributor to September’s GDP fall. BEA gives positive and offsetting negative contributions, latest and preceding quarter first. No timeline/flame wording found.

# Long series and many items

No universal shortening threshold or five-part-average rule found. ONS can highlight the latest quarter even if a line spans years; longer detail goes in analysis, unnoteworthy changes are omitted. Canada publishes a smoothed trend-cycle separately: current and preceding three months have higher variability; revisions can reverse movement, especially at the end or in disruptions. ONS real-time indicators use seven-day rolling averages for flights and warn against month-on-month interpretation of unadjusted data affected by calendar variation. ONS says seasonal adjustment removes systematic seasonal/calendar effects, not irregular fluctuations; it tests and rechecks adjustment (annual review; ideally five years of unaffected data).

# Length and layout

ONS: chart title ≤15 words; alt text 100–200 characters, ending in a full stop; subtitle order: statistical measure, geography, time. Main points: ≤6 bullets, <25 words each, one trend per bullet, most important first; detail in analysis, not repetition. These are editorial rules, not blind-reader thresholds.

# Numbers, dates and lengths of time

ONS: dates in full in chart metadata; quarters expanded in alt text. `%` is read by screen readers; use equal decimal places in a sequence. Distinguish percentage change from percentage-point difference: 10% minus 1 point = 9%; minus 1% = 9.9%. ONS uses “no growth” for 0%; Canada calls 0.00 points “unchanged.” BEA specifies “at an annual rate” and seasonally adjusted annual rates (SAAR), distinct from unannualized quarterly change. No spoken time-length evidence found.

# Evidence from readers

ONS says chart-title trends are better understood and remembered, but gives no study link, participant/blind counts, comparison or effect size; **described**. It reports 80% read only main points; sample size and blindness unspecified (**described**). Other sources are practice, not reader tests; none reports blind participants or comparisons.

# Against the draft

- **P1/P2:** ONS explicitly supports chart type plus main trend, **strongly against** banning trend words. ONS and Canada pair direction with values and comparators; no evidence that adjectives must always be suppressed.
- **P3:** No direct validation of five equal parts. Canada’s separate smoothed trend-cycle and ONS’s seven-day averages **moderately caution** against presenting arbitrary averages as trend. Averages could still be useful if labeled; no universal threshold found.
- **P4:** Real-time ONS warns spikes can be artifacts when housing associations lodge multiple expired certificates at once. **Moderately supports** extrema with context, not labeling all spikes substantive.
- **P10:** ONS dates/quarters and percentages **moderately conflict** with bare short dates in metadata; explicit units and comparison basis supported.
- **P11:** ONS adds caveats to charts; Canada marks trend uncertainty and seasonal adjustment. **Moderately conflicts** with blanket omission of qualifications.
- **P12:** ONS and BEA name main contributors and offsets; **moderately against** banning cross-series comparisons explaining a measured total.

# Anything surprising

- BoE says GDP was “flat” in Q3, “fell by 0.3%” in October, and expected “broadly flat” in Q4. It also calls services inflation “broadly flat” while describing monthly movement elsewhere. No numerical threshold found.
- ONS real-time says Direct Debit failure rates “rose slightly” month-on-month; no numerical threshold is stated.
- ONS uses “statistically significant” for survey changes at the 5% standard; it avoids bare “significant” in commentary. This is not a universal trend threshold: it concerns sampling variation. ECB says “edged down” for 2.9%→2.8%; FOMC says unemployment “ticked up” to 4.2%. No published threshold for either term found.
