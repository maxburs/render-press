# 1. Sources

| Name / link | Kind | Charts covered | Evidence |
|---|---|---|---|
| [Statistics Canada: building investment](https://www150.statcan.gc.ca/n1/daily-quotidien/241120/cg-a001-eng.htm) | practice | line | seen |
| [Statistics Canada: EI beneficiaries](https://www150.statcan.gc.ca/n1/daily-quotidien/240919/cg-a001-eng.htm) | practice | line | seen |
| [Statistics Canada: EI by province](https://www150.statcan.gc.ca/n1/daily-quotidien/240919/cg-a002-eng.htm) | practice | bar | seen |
| [Statistics Canada: EI by occupation](https://www150.statcan.gc.ca/n1/daily-quotidien/240919/cg-a003-eng.htm) | practice | bar | seen |
| [Statistics Canada: CPI line](https://www150.statcan.gc.ca/n1/daily-quotidien/261214/cg-a001-eng.htm) | practice | line | seen |
| [Statistics Canada: CPI components](https://www150.statcan.gc.ca/n1/daily-quotidien/261214/cg-a002-eng.htm) | practice | bar | seen |
| [Statistics Canada: international trade](https://www150.statcan.gc.ca/n1/daily-quotidien/210305/cg-c001-eng.htm) | practice | line | seen |
| [Eurostat: accessibility guidelines](https://ec.europa.eu/eurostat/documents/4443939/14379268/Guidelines+for+the+accessibility+of+content+produced+by+Eurostat_DM.pdf/45c8d447-75b9-b91a-19ad-2ad0748f3162?t=1684912818415) | guideline | charts generally | seen (PDF text extracted) |
| [Eurostat: renewable electricity](https://ec.europa.eu/eurostat/web/products-eurostat-news/w/ddn-20261223-3) | practice | bar, other (renewable-source graphic) | seen |
| [Stats NZ: Data Explorer guide](https://www.stats.govt.nz/tools/aotearoa-data-explorer/ade-user-guide/) | tool/guideline | line, bar (chart function); table accessibility | seen (HTML passage) |
| [Stats NZ: GDP indicator](https://www.stats.govt.nz/indicators/gross-domestic-product-gdp/) | practice | line + column | seen (HTML chart data) |
| [Statistics Sweden: CPI release](https://www.scb.se/en/finding-statistics/statistics-by-subject-area/prices-and-economic-trends/price-statistics/consumer-price-index-cpi/pong/statistical-news/consumer-price-index-cpi-november-2026/) | practice | line (inflation measures), other (tables) | seen |
| [Statistics Sweden: historical inflation](https://www.scb.se/en/finding-statistics/statistics-by-subject-area/prices-and-economic-trends/price-statistics/consumer-price-index-cpi/pong/tables-and-graphs/historical-numbers/inflation-in-sweden/) | practice | line | seen |
| [Statistics Norway: salmon](https://www.ssb.no/en/utenriksokonomi/utenrikshandel/statistikk/eksport-av-laks/artikler/salmon-price) | practice | charts (type not stated in text) | seen |
| [ABS consultation: accessibility](https://consult.abs.gov.au/accessibility_policy/) | guideline | none explicitly | seen |

# 2. What descriptions say

**Line:** Canada gives chart title (often a takeaway), skip link, “Chart description” heading, type, caption/units, table headers, and every date/value. Example: building investment, September 2024: current dollars 21,584; constant dollars (2017) 13,000; millions. CPI distinguishes CPI excluding gasoline; EI’s title says “rises for the third consecutive month,” but its table lists each month. Sweden gives a headline, tables and narrative; its historical chart has title-like alt text plus Excel. Stats NZ supplies two series, quarterly labels and a seasonally adjusted footnote.

**Bar:** Canada gives type, caption/unit, row categories and every value, with two time columns when applicable. Example: EI, July 2024 vs June 2024, New Brunswick 23.7%; Quebec −4.2%. The occupation chart lists 11 categories descending, starting manufacturing/utilities 25.8%, then natural/applied sciences 24.0%. Eurostat’s renewable electricity news compares in surrounding text; chart alt text names subject, dates and units, then says “See link to the full dataset below.” No timeline or flame examples.

# 3. Long series and many items

Canada does **not** shorten: EI has 31 months; building investment, trade and CPI each have 61 months × 2 series (122 cells), plus CSV. The 11-category bar is fully listed; no threshold stated. Sweden’s CPI release gives 25 months × 4 measures. Stats NZ warns at **8,000 table data points** (tool display/export constraint, not a description threshold); GDP supplies 15 quarters × 2 measures.

# 4. Length and layout

Canada separates interactive chart, image and CSV, with a skip link to the accessible description. HTML uses row/column headers and `headers` associations; tables are not narrated. Eurostat permits a long description below, a link elsewhere, or a table below; short alt text should locate it. It recommends chart type **at the end** because it is “purely visual.” Stats NZ says screen readers can tab through cells when accessibility support is enabled.

# 5. Numbers, dates and lengths of time

Canada uses commas for large integers, full month/year labels, decimal percentages (24.0), and explicit comparison bases (July 2023, 12-month % change). Sweden uses “Nov. 2024” and distinguishes percent from percentage points. Norway uses spaces in 15 344 tonnes and “NOK 89.85 per kilo.” Stats NZ uses “Mar 2023” and percent in labels. No source tested speech pronunciation or elapsed-time wording.

# 6. Evidence from readers

No participant study or blind-reader account located. ABS’s consultation statement mentions screen-reader testing of Delib software, but no participant count, blind count, chart comparison or outcomes. Stats NZ documents navigation, not reader testing. ABS’s main statistical release and homepage returned 503; chart descriptions unverified.

# 7. Against the draft

- **P1:** Eurostat explicitly puts chart type last, counter to chart kind first (moderate guideline evidence; not a reader test).
- **P2:** Eurostat explicitly permits trend in an alternative description; Canadian chart captions use trend/rank wording (moderate counterevidence).
- **P3/P5/P6:** Canada gives exact data beyond 10 and 100; Sweden gives a 100-cell table. This counters universal caps, but is compatible with short `--describe` plus separate full data (strong practice, not a reader preference).
- **P4:** Canadian article text identifies extremes, but the chart alternatives themselves do not separately prioritize them (weak).
- **P7:** Canadian tables organize by row/category, not by series-name colon; no comparative evidence (weak).
- **P10:** Canadian full dates and explicit units support specificity, not arbitrary rounding (weak).
- **P12:** Canadian occupation-chart caption names a ranking; Eurostat narrative explicitly compares countries and years (moderate counterevidence, not proof readers need it).

# 8. Anything surprising

- Canadian simplified text extraction omits row-header labels; raw HTML contains them. A scraper reading only numeric columns would mislead.
- Sweden’s historical chart page says 1830–2025 in its title but its actual alt label says 1830–2024; Excel is the fallback.
- Search found Canadian publications titled “Description for Chart,” including a [depression chart](https://www150.statcan.gc.ca/n1/pub/82-624-x/2013001/article/c-g/11855-c-g-01-eng.htm); it returned 403 (**unverified**). Seven Canadian chart pages above were opened directly.
