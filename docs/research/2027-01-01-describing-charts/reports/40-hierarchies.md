# 40-hierarchies

## 1. Sources

| Name | Link | Kind | Charts covered | Status |
|---|---|---|---|---|
| WAI-ARIA APG, Tree View Pattern | https://www.w3.org/WAI/ARIA/apg/patterns/treeview/ | guideline | file trees, other hierarchy | seen |
| WAI-ARIA APG, File Directory Treeview example | https://www.w3.org/WAI/ARIA/apg/patterns/treeview/examples/treeview-1b/ | tool/practice | file tree | seen |
| WAI, Complex Images | https://www.w3.org/WAI/tutorials/images/complex/ | guideline | org charts (mentioned), other complex graphics | seen |
| WAI, An `alt` Decision Tree | https://www.w3.org/WAI/tutorials/images/decision-tree/ | guideline/practice | decision tree, other hierarchy | seen |
| WAI-ARIA Graphics Module, `graphics-object` | https://www.w3.org/TR/graphics-aria-1.0/#graphics-object | guideline | nested graphics; other | seen |
| Highcharts, Treemap | https://www.highcharts.com/docs/chart-and-series-types/treemap | tool | treemap | seen |
| Highcharts, Sunburst | https://www.highcharts.com/docs/chart-and-series-types/sunburst-series | tool | sunburst | seen |
| Highcharts, Breadcrumbs | https://www.highcharts.com/docs/advanced-chart-features/breadcrumbs | tool | treemap, sunburst | seen |
| Highcharts, Advanced accessibility configuration | https://www.highcharts.com/docs/accessibility/configure-the-accessibility-module | tool | other charts; general settings | seen |
| Plotly, Icicle Charts in Python | https://plotly.com/python/icicle-charts/ | tool | icicle | seen |
| D3, Hierarchies; Partition | https://d3js.org/d3-hierarchy/hierarchy ; https://d3js.org/d3-hierarchy/partition | tool | treemap, icicle, other hierarchy | seen |
| Maryland HCIL, Treemap history | https://www.cs.umd.edu/hcil/treemap-history/ | practice/study account | treemap | seen |

## 2. What descriptions say

- **File tree:** WAI presents root “My Documents,” then sibling folders and nested files. Real excerpt: `Projects → project-3 → project-3A.docx`; expansion, leaf status and sibling position are separate from names. **seen** (WAI pattern/example).
- **Decision tree:** WAI’s real ordered list: `Does the image contain text? → Yes → … and the text has a specific function, for example is an icon → Use the alt attribute to communicate the function of the image.` Condition precedes action. **seen** (WAI decision tree).
- **Treemap/sunburst:** Highcharts uses names, parent IDs and values; real data: `I have children` → `I am a child` (2), `I am a smaller child` (1). Not screen-reader output. The sunburst center is its root; each level is a circle. **seen** (Highcharts).
- **Icicle:** Plotly’s real tooltip template: `Sales: %{value}` then `Success rate: %{color:.2f}`, under the node label; pathbar and zoom give ancestry. **seen** (Plotly; template, not observed speech). D3: placement conveys hierarchy; size encodes quantity. **seen** (D3 Partition).
- **Org chart:** WAI includes org charts among complex images but supplies no example; short identification plus essential textual information is required. **seen** (WAI Complex Images).

## 3. Long series and many items

- **No evidence for 10 or 100.** WAI recommends type-ahead especially above **7 root nodes**; navigation, not a listing limit. **seen** (WAI). Highcharts clusters treemap sections below **20 pixels high / 10 pixels wide**; visual, not spoken. **seen** (Highcharts). Plotly offers `maxdepth=2`; click to see lower levels. **seen** (Plotly).
- Maryland reports novices did better with **20–50 nodes at 1–3 levels**; a Windows implementation displaying **5,000+ files at 7+ levels** was difficult. Participants were not identified as blind. **seen** (Maryland history).
- D3 recommends sorting treemaps/icicles by descending height, then descending value; it exposes root depth **0**, parent/child arrays, ancestors and leaves. **seen** (D3 Hierarchies).

## 4. Length and layout

WAI calls for short identification plus longer essential information; structured graphics warrant headings, text and a table, not a single flat `aria-describedby` paragraph, which loses structure. **seen** (WAI). Graphics ARIA recommends hierarchical navigation like nested lists. **seen** (Graphics Module). Highcharts can show the previous level or full path back to root; treemap/sunburst breadcrumbs are enabled by default. **seen** (Highcharts). No description word limit found. **unverified**.

## 5. Numbers, dates and lengths of time

WAI positions and levels are **one-based**; size/position apply to siblings in the same branch. **seen** (WAI example). D3 depth is zero-based; `height` is distance to the deepest leaf, not duration. **seen** (D3). Plotly’s `branchvalues="total"` includes children in the parent’s value; `"remainder"` adds the parent’s own value. Real example: Enoch is **4/6** of Awan under `"total"`, versus **4/10** under `"remainder"`. **seen** (Plotly). No dates, duration wording or speech tested. **unverified**.

## 6. Evidence from readers

No blind-reader study of these chart descriptions was found/opened. **unverified**. Maryland reports a **20-user** strip/ordered-treemap study, without giving the number blind or numerical outcomes; separately it reports **10–15 minutes** for acquaintance and about **15 minutes** training to demonstrate benefits. **seen** (Maryland history; retrospective).

## 7. Against the draft

- **P1 — supported, moderate:** chart identification plus longer structure (WAI); flame charts could add explicit levels/ancestry beyond top-span count. **seen** (WAI, D3).
- **P5/P6 — no support for 10/100:** 7 roots for type-ahead and 2 levels for icicles are not text limits. **seen** (WAI, Plotly).
- **P7 — partly opposed, moderate:** flat lines per top span cannot alone expose nesting; nested lists or parent paths preserve it. **seen** (WAI, Highcharts).
- **P9 — partly supported, weak:** D3 favors descending sibling value; Maryland identifies finding large files as a use case. Neither establishes that the longest child and its longest child suffice. **seen** (D3, Maryland; inference).

## 8. Anything surprising

- The same-looking size can mean different quantities: Plotly’s totals versus remainder change Enoch’s share from 4/6 to 4/10. **seen** (Plotly).
- WAI’s root is level **1**; D3’s root depth is **0**. Define the spoken convention explicitly. **seen** (WAI, D3).
- Highcharts suppresses individual points by default for large series; group-only descriptions or a threshold are options. No hierarchy-specific speech verified. **seen** (Highcharts accessibility).
