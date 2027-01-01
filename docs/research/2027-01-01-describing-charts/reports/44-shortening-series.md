# 1. Sources

| Name / link | Kind | Charts covered | Evidence |
|---|---|---|---|
| [Keogh et al., PAA (2001)](https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/time_series_indexing.pdf) | study | line / time series | seen: §3.1 |
| [Lin et al., SAX (2003)](https://www.cs.ucr.edu/~eamonn/SAX.pdf) | study | line / time series | seen: §§2.2, 3.1–3.2 |
| [jMotif PAA](https://jmotif.github.io/sax-vsm_site/algorithm/paa/) and [SAX](https://jmotif.github.io/sax-vsm_site/algorithm/sax/) | tool / practice | line / time series | seen: formulas, R code and worked output |
| [NIST Mean Plot](https://www.itl.nist.gov/div898/handbook/eda/section3/eda33k.htm) | guideline | line / grouped means | seen |
| [NIST Measures of Location](https://www.itl.nist.gov/div898/handbook/eda/section3/eda351.htm) and [Box Plot](https://www.itl.nist.gov/div898/handbook/eda/section3/boxplot.htm) | guideline | other: distributions / box plots | seen |
| [R `fivenum`](https://stat.ethz.ch/R-manual/R-patched/library/stats/html/fivenum.html), [`boxplot.stats`](https://stat.ethz.ch/R-manual/R-patched/library/grDevices/html/boxplot.stats.html), and [`quantile`](https://stat.ethz.ch/R-manual/R-patched/library/stats/html/quantile.html) | tool | other: summaries / box plots | seen: definitions and examples |
| [NIST Seasonality](https://www.itl.nist.gov/div898/handbook/pmc/section4/pmc443.htm) and [Seasonal Subseries](https://www.itl.nist.gov/div898/handbook/pmc/section4/pmc4431.htm) | guideline | line / time series | seen |
| [U.S. Census X-13ARIMA-SEATS manual](https://www2.census.gov/software/x-13arima-seats/x13as/unix-linux/documentation/docx13ashtml.pdf) | tool / guideline | line / economic time series | seen: §§3.3, 4.3, 7.13 (via PDF text) |
| [Killick et al., PELT (2012)](https://arxiv.org/html/1101.1438v3) | study | line / time series | seen: §§2, 4.1–4.2 |
| [R `changepoint::cpt.mean`](https://www.rdocumentation.org/packages/changepoint/versions/2.2.4/topics/cpt.mean) | tool | line / time series | seen: examples |
| [NIST Linear Slope](https://www.itl.nist.gov/div898/handbook/eda/section3/lineslop.htm) and [Residual SD](https://www.itl.nist.gov/div898/handbook/eda/section3/linressd.htm) | guideline | other: diagnostic plots | seen |
| [Van Der Donckt et al., MinMaxLTTB (2023)](https://arxiv.org/html/2305.00332) | study | line / time series | seen: §§2–4 |
| [Flot LTTB](https://github.com/sveinn-steinarsson/flot-downsample) and [source](https://raw.githubusercontent.com/sveinn-steinarsson/flot-downsample/master/jquery.flot.downsample.js) | tool | line / time series | seen: README and algorithm |

# 2. What descriptions say

These sources give algorithms or analytical guidance, not spoken descriptions. **Line/time series:** PAA’s example gives two frame means `(-1, 1)` from eight values; jMotif gives seven means `(2.23, 5.62, 8.67, 6.36, 4.58, 3.33, 1.45)` from 15. NIST distinguishes location shifts and outliers from scale; R reports changepoints `50,100,150` for three simulated mean changes. **Other:** NIST’s box plot gives median, quartiles, extrema and optional outliers; machine 3 had highest energy response (about 72.5), while machine 4 had about 50% of readings within 1 energy unit. No bar, timeline or flame evidence.

# 3. Long series and many items

PAA divides into `w` equal frames and reports their means; `w` is arbitrary, `w=n` returns all points, `w=1` the global mean. Five is not prescribed. jMotif splits a boundary point fractionally when `n/w` is not integral; PAA’s original example assumes divisibility for notation only. For irregular timestamps, that is not automatically equal-duration weighting; NIST’s [univariate model guidance](https://www.itl.nist.gov/div898/handbook/pmc/section4/pmc44.htm) assumes equally spaced observations. SAX normalizes values then discretizes to letters.

NIST suggests arbitrary equal-sized groups (400 points → ten groups of 40); it allows medians/trimmed means when outliers matter. NIST uses 12 monthly subseries for annual seasonality; Census adjusts for month length/leap year and distinguishes daily flow from stock data. For real-time data, label incomplete calendar periods; do not silently compare their sums to complete periods (inferred from Census). Change points are an alternative: R demonstrates 0, 1, 2, 3, 4, 5 or 7 changes under different penalties on identical data. NIST recommends checking residual SD alongside slope. LTTB always preserves endpoints and selects a point per bucket; MinMax selects each bucket’s extrema, M4 also its first/last. LTTB can miss a larger extremum nearer the middle/right of a bucket.

# 4. Length and layout

No accessibility length or spoken-layout test found. PAA’s `w` is a representation parameter, not a listening limit. NIST separates means, spread and seasonality; this supports distinguishable facts, not a specific format.

# 5. Numbers, dates and lengths of time

No speech evidence. R documents 0%/100% as minimum/maximum and nine sample-quantile algorithms; `fivenum`’s hinges are not necessarily default quartiles. State which convention is used. Census gives average month length 30.4375 days and February 28.25; this is a calendar warning, not a spoken format.

# 6. Evidence from readers

None tested blind readers or spoken comprehension. PELT uses 1,000 repetitions per scenario, marks a change correct within 10 time points and identifies more than binary segmentation as data length increases. MinMaxLTTB compares image metrics, not blind people; it reports similar visual representativeness to LTTB at preselection ratios 4 or 6 and over 10× computation improvement. Neither supports a speech threshold.

# 7. Against the draft

- **P3:** Moderately supported: equal-frame means are standard (PAA, NIST), but five is arbitrary and unvalidated for listening. Strong counterevidence: calendar length/trading-day effects exist; label boundaries/partial periods or align known weekly cycles. A synthetic spike at the end of ten points gives means `0, 0, 0, 0, 50`; adding one zero per frame gives `0, 0, 0, 0, 33.3` (same spike). Seven days `0,0,0,0,0,0,100` average 14.29; splitting 3/4 days gives `0,25`. These are calculations, not reader evidence.
- **P4:** Moderately supported: extrema are emphasized by NIST, MinMax and M4; global extrema do not preserve local spikes. Preserve endpoints separately if important (LTTB).
- **P5/P6:** No threshold evidence here; PAA’s arbitrary `w` does not validate 10/100.

# 8. Anything surprising

- Five means are not a five-number summary: Tukey’s five are ordered statistics; reversed data have identical summaries. R documents that.
- PAA’s lower-bound guarantee concerns search distances, not spoken fidelity. SAX’s Gaussian breakpoints add loss; its paper normalizes each series, discarding absolute levels.
