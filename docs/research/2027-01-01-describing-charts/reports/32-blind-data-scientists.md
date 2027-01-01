# Sources

| Name | Link | Kind | Charts covered | Evidence |
|---|---|---|---|---|
| Statistical Software from a Blind Person’s Perspective (Godfrey, 2013) | https://journal.r-project.org/articles/RJ-2013-007/ | study / practitioner account | other: histogram, scatter plot | seen |
| History of the BrailleR package (Godfrey, 2016) | https://ajrgodfrey.github.io/BrailleR/articles/BrailleRHistory.html | practice / first-person account | other: histogram | seen |
| Exploring Graphs (BrailleR, Thompson, 2023) | https://ajrgodfrey.github.io/BrailleR/articles/ExploringGraphs.html | tool documentation / real output | line, bar, other: scatter, box, smooth, ribbon | seen |
| Accessible Data Science for the Blind Using R (Seo, 2021) | https://jooyoungseo.com/post/ds4blind/ | practice / first-person blog | line, other: histogram, box, scatter | seen |
| Teaching Visual Accessibility in Introductory Data Science Classes (Seo & Dogucu, 2023) | https://arxiv.org/html/2208.02565 | study / teaching practice | bar, other: scatter, box | seen |
| Designing Born-Accessible Courses in Data Science and Visualization (Seo et al., 2024) | https://arxiv.org/html/2403.02568 | study | bar, other: box, scatter, heatmap | seen |
| MAIDR: Making Statistical Visualizations Accessible (Seo et al., 2024) | https://arxiv.org/html/2403.00717 | study / tool / real output | bar, other: heatmap, box, scatter with smooth line | seen |
| Notably Inaccessible: Data Science Notebook (In)Accessibility (Potluri et al., 2023) | https://arxiv.org/html/2308.03241 | study | line, other: histogram, box, scatter, area | seen |

# What descriptions say

- **Line:** BrailleR’s `VI` gives title/subtitle/caption, axes/ticks, then line count and points per line: “Line 1 connects 32 points.” A six-point example lists coordinates; Seo’s 16-line example lists legend/color mapping, then “The chart is a set of 16 lines,” but no values/trend. MAIDR’s smooth line reports the current point: “Engine Displacement 1.9051, Highway Mileage 31.3885.”
- **Bar:** BrailleR lists axes and each category/value when available: “Bar 1 is centered horizontally at Adelie, and spans vertically from 0 to 152.” MAIDR’s terse equivalent: “Fair, 1610”; verbose adds labels. Its highest-bar task asks which continent has the highest population.
- **Other:** Godfrey’s histogram gives total, bin midpoints/counts, leaving shape to the reader. Seo’s boxplot gives 50 values, outlier 120, whiskers 2/93, quartile endpoints 26/56, median 36. MAIDR treats outliers as navigation targets.
- **Timeline/flame:** no primary account or example found in these sources.

# Long series and many items

BrailleR’s SVG summarizes **more than five** lines/points; at five or fewer, individual lines give start/finish and points get summaries. It caps geom children at five, always splits smooth curves into five sections, and never summarizes bars. These navigation rules do not establish five equal-time averages, 10-item enumeration, or a global 100-item cap. Console `VI` lists six points but only a count for 32. [seen]

# Length and layout

Godfrey prioritizes brevity: screen-reader speech seldom surpasses 500 words/minute. His histogram prints all 12 bin/count pairs. BrailleR distinguishes quick `VI`, explanatory `Describe`, interactive SVG; hierarchy: title → x axis → y axis → layers. MAIDR offers terse/verbose point text; P04 wanted title/axes first. P08 found stable review easier than spoken digits; P04 found fast speech difficult for numbers. [seen]

# Numbers, dates and lengths of time

BrailleR rounds/filters SVG plot numbers. Godfrey uses integers. MAIDR prints `1610` ungrouped, `20448.04`, `23.599`, and `1.9051`/`31.3885`; verbose repeats labels. No evidence for dates, elapsed-time units or a four-digit rule. [seen]

# Evidence from readers

- Godfrey: **1 blind statistician**, own account, no controlled comparison. He favors facts without opinions; users determine distribution shape. [seen]
- Seo et al., course: **9 blind participants**, two blind instructors; pre/post confidence, not controlled. Median: bar creation 2→5 (p=.016), box creation 1→4 (p=.016), scatter creation 2→4 (p=.017), box interpretation 3→5 (p=.017); bar interpretation stayed 5, scatter 4. P08 valued reaching underlying data independently. [seen]
- MAIDR: **11 blind completers** (18 contacted from 176 applicants); system exploration, no baseline. SUS means: bar 81.36, heatmap 75.5, box 74, scatter 70.25. Majority preferred whole-to-part; P04 preferred text/axes first; P02 preferred text/braille due to high-pitch hearing loss. [seen]
- Potluri et al.: **100,000 notebooks** sampled, **10** manually tested; no count of blind test participants is stated. 99.81% of 342,102 programmatically generated images lacked alt text; only 1.23% of figure-bearing cells had neighboring markdown and a table. [seen]

# Against the draft

- **P1:** strong support: BrailleR gives structure/axes first; P04 explicitly wants title/axes.
- **P2/P12:** Godfrey strongly supports facts and user interpretation; MAIDR avoids pre-interpreted summaries. Seo & Dogucu teach manual alt text conveying meaning, including “moderate positive relationship” and cross-species comparisons; this moderates P2/P12. MAIDR asks comparison questions, not that automation must provide them.
- **P3:** no direct evidence for equal-part averages.
- **P4:** support, moderate: MAIDR asks for highest bars and boxplot outliers; a participant found sonification useful to locate the highest bar quickly.
- **P5/P6:** BrailleR explicitly uses five, unlike draft’s ten; no evidence for 100.
- **P7:** concise point text and separate detail supported, not universal one line; Godfrey lists 12 histogram pairs and MAIDR offers verbose/terse alternatives.
- **P10:** no support for a fixed four-digit limit; real MAIDR output has five digits plus decimals. BrailleR explicitly rounds; users reported difficulty with fast spoken digits.

# Anything surprising

- Godfrey wanted histogram shape left to readers, not an expert system. [seen]
- MAIDR’s text is deliberately **point-specific**; users switch modalities and derive insights. [seen]
