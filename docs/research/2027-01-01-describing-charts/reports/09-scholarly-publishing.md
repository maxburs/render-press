# Sources

| Name | Link | Kind | Charts covered | Evidence |
|---|---|---|---|---|
| ACM, Describing Figures | [guideline](https://authors.acm.org/proceedings/production-information/describing-figures) | guideline | line, bar, other | seen |
| SIGACCESS, Describing Figures | [guideline](https://www.sigaccess.org/welcome-to-sigaccess/resources/describing-figures/) | guideline | line, bar, boxplot; other | seen |
| SIGCHI, Accessibility Guide | [guideline](https://sigchi.org/resources/guides-for-authors/accessibility/) | guideline | unspecified charts | seen |
| ACM DIS 2023, Accessible Figures and Tables | [guideline/examples](https://dis.acm.org/2023/creating-accessible-figures-and-tables/) | guideline, practice | stacked bar, line | seen |
| arXiv, LaTeX Markup Best Practices | [guideline](https://info.arxiv.org/help/submit_latex_best_practices.html) | guideline | unspecified figures | seen |
| Elsevier, Journal Author Guide to Alt Text | [PDF](https://assets.ctfassets.net/o78em1y1w4i4/6VSIapBSxP53gt6DsK9MhP/7a42a8787fad5102afd50643013beec0/Journal_Author_Guide_Alt_Text.pdf) | guideline | other (flowchart) | seen |
| Elsevier, Making charts accessible | [article](https://www.elsevier.com/connect/making-charts-accessible-for-people-with-visual-impairments) | practice, account | line, unspecified charts | seen |
| Taylor & Francis, Author’s guide to alt text | [guideline](https://authorservices.taylorandfrancis.com/publishing-your-research/writing-your-paper/how-to-make-your-research-accessible/an-authors-guide-to-writing-good-alt-text/) | guideline, practice | line, multi-panel line/other | seen |
| Taylor & Francis, A picture is worth a thousand words | [account](https://authorservices.taylorandfrancis.com/blog/support/a-picture-is-worth-a-thousand-words-the-importance-of-alt-text/) | practice, account | unspecified charts | seen |
| STM, Alt Text Writing Guide for Scientific and Scholarly Images, v1.0 | [guide page](https://stm-assoc.org/document/alt-text-writing-guide-for-scientific-and-scholarly-images/) / [PDF](https://s3.eu-west-2.amazonaws.com/stm.offloadmedia/wp-content/uploads/2026/11/04231634/STM_Alt_Text_Writing_Guide_v1-0-1_with_cover_accessible_11.4.26.pdf) | guideline, practice | line, bar, Gantt; other | seen |
| Key Issues Affecting the Inclusion of Alt Text in Scholarly PDF Publications | [full manuscript](https://ndownloader.figshare.com/files/48183055) | study | bar, timeline | seen |
| Toward supporting quality alt text in computing publications | [abstract](https://dl.acm.org/doi/10.1145/3493612.3520449) | study | data visualizations | described: abstract only; PDF blocked |

# What descriptions say

- **Line:** SIGACCESS: chart type; axes, scales, series count; trends, ranking and important changes. Example: seniors jump from 175 at 95% to 298 at 100%. Taylor & Francis: “Three lines show similar trends from 1971 to 2011”; then all five dates for Female, Total and Male. STM: axes, overall trend, peaks/shifts; example: upper line starts near 30, peaks near 290 mid-1960s, ends near 200.
- **Bar:** STM: categories, values/differences, patterns; example: most bars are between 5 and 17, peaks near 19/20, lows around 2–4. DIS contrasts a generic stacked-bar summary with a category-by-category numerical description.
- **Timeline/Gantt:** STM: tasks/phases, timelines/durations, overlaps, dependencies, milestones. Example: A runs weeks 1–3, B weeks 4–5; C weeks 2–4, solid through week 3; dependencies A→B→D→F→G. No flame-chart descriptions found.

# Long series and many items

SIGACCESS: simple charts get actual points; complex charts ideally get a data table/list, linked externally if necessary. Its 80-point line example retains a representative subset: values discussed in the text plus the final jump. DIS: supplementary tables can reduce point detail, not main takeaways. Taylor & Francis lists 15 values across three series. No threshold or test of five equal averages, 10-item or 100-item cutoffs found.

# Length and layout

ACM: first sentence/short description under 125 characters; over 2,000 including spaces is not captured in PDF; plain text, no lists/LaTeX; appendix for structured alternatives. STM: 400-character examples; long description when inadequate. Elsevier: short alt text up to 200 characters; long descriptions can span paragraphs. Taylor & Francis: generally 25–30 words, under 100; extended descriptions any length; no bullets in short alt text. DIS: longer research descriptions, summary then details. The scholarly-PDF study reports 125/250-character guidance from other sources, not tested here.

# Numbers, dates and lengths of time

STM: expand units (kilograms, micrometers); space initialisms (I M F), retain pronounceable acronyms, do not split letter-number combinations (Q1). Elsevier similarly spaces S A R S C o V 2. Taylor & Francis: spell out nonstandard characters/symbols; its line example uses years and decimals. No tests of spoken duration abbreviations, thousands separators, or “Nov 7.”

# Evidence from readers

Taylor & Francis: one blind mathematics graduate says descriptions of every image, graph and equation were essential; no comparison/outcome measure. Elsevier: one blind-from-birth tester says interactive relationships allowed independent interpretation; another tester’s disability status is unstated. No accuracy/timing reported. Scholarly-PDF study: 81 PDFs; 12 had partial computer-generated alt text, none meaningful; a timeline was called “A picture containing light, night sky,” a two-column bar chart “A screenshot of a cell phone.” Five publishing staff in a focus group; no blind-reader comparison. ACM study: 300 CHI figures, 10 HCI-related researchers interviewed; blind-participant count/reader comparison unstated.

# Against the draft

- **P1/P7:** ACM/SIGACCESS support short orientation and general-to-specific order; ACM disallows inline lists, favoring an appendix. No source prescribes one line per series.
- **P2/P12:** Strong counterevidence: SIGACCESS/STM/Taylor & Francis give trends; SIGACCESS ranks series, STM requests comparisons/differences. Elsevier distinguishes trends from unsupported interpretation.
- **P3/P4:** No five-average evidence. SIGACCESS/STM select peaks, shifts and endpoints; weak P4 support, no support for replacing endpoints.
- **P5/P6:** Taylor & Francis/SIGACCESS show complexity/context govern listing; no numerical threshold. ACM/SIGACCESS support external tables.
- **P8:** STM supports intervals and adds overlaps/dependencies/milestones omitted by the draft; no evidence for state totals/longest-first.
- **P10/P11:** STM/Elsevier expand ambiguous abbreviations/units; SIGACCESS: color only when meaningful. No four-digit rounding evidence.

# Anything surprising

- DIS permits repeating key results for graphic-by-graphic skimming; SIGACCESS/ACM advise against repeating body text.
- Elsevier says separate tables lack visual comparison; its blind tester valued independent interpretation.
- No chart-specific guidance opened for IEEE, Springer Nature or APA; no flame-chart guidance found.
