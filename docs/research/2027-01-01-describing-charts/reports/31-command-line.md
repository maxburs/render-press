# Command-line: chart descriptions for screen-reader users

## Sources

| Name | Link | Kind | Charts covered | Evidence |
|---|---|---|---|---|
| Accessibility of Command Line Interfaces (2021) | [PDF](https://storage.googleapis.com/gweb-research2023-media/pubtools/6065.pdf) | study | other: CLI tables/output/progress | seen |
| GitHub CLI Primer: Foundations | [GitHub](https://github.com/cli/cli/blob/trunk/docs/primer/foundations/README.md) | guideline | other: tables/output | seen |
| GitHub CLI: environment | [manual](https://cli.github.com/manual/gh_help_environment) | tool | other: prompts/output/color | seen |
| GitHub CLI: formatting | [manual](https://cli.github.com/manual/gh_help_formatting) | tool | other: tables/JSON/templates | seen |
| GitHub CLI: accessible prompter | [source](https://github.com/cli/cli/blob/trunk/internal/prompter/prompter.go), [tests](https://github.com/cli/cli/blob/trunk/internal/prompter/accessible_prompter_test.go) | tool | other: prompt lists | seen |
| VS Code: terminal accessibility | [accessibility](https://code.visualstudio.com/docs/configure/accessibility/accessibility), [shell](https://code.visualstudio.com/docs/terminal/shell-integration) | tool | other: terminal navigation | seen |
| Command Line Interface Guidelines | [clig.dev](https://clig.dev/) | guideline | other: output/tables/pager | seen |
| The Tools of a Blind Programmer | [account](https://www.parhamdoustdar.com/2016/04/03/tools-of-blind-programmer/) | practice | other: analytics/raw data; line graphs mentioned | seen |
| spark | [README](https://github.com/holman/spark), [source](https://raw.githubusercontent.com/holman/spark/refs/heads/master/spark) | tool | line/sparkline | seen |
| YouPlot | [README](https://github.com/red-data-tools/YouPlot) | tool | line, bar, other | seen |
| Termgraph | [README](https://github.com/mkaz/termgraph), [source](https://github.com/mkaz/termgraph/blob/main/termgraph/chart.py) | tool | bar, stacked, other | seen |

## What descriptions say

No source evaluated prose chart descriptions. The paper covers CLIs generally; the first-person account mentions line graphs but gives no description. Tool output below is not demonstrated reader preference.

- **Line/sparkline:** spark emits one block per input: `spark 0 30 55 80 33 150` → `▁▂▃▅▂▇`. Eight glyphs (two for constant data), scaled to input min/max; no axes, dates, labels or exact values.
- **Bar:** Termgraph prints optional title, then category, blocks and exact value: `Q1: ▇▇▇▇▇▇▇▇▇▇ 10K`. Source allows suppressing values/custom ticks. YouPlot shows terminal bars and lines in screenshots, not prose.
- **Timeline/flame:** no CLI source found describing either in words.

## Long series and many items

spark never summarizes: one symbol per input. YouPlot shows 101 sine values fed to a line plot; `-O` pipes data onward. GitHub’s `--json`/`--jq` select fields/rows (`.[].author.login`, `[:3]`). The paper recommends HTML/CSV export and flattened tables, not a numerical cutoff. No source validates 10/100 items, five averages, or a fixed text length.

## Length and layout

The paper’s strongest finding: terminal content lacks structure, so screen readers parse linearly; users cannot jump to headings/table cells and must memorize columns. A participant copied four or five screens into Notepad to search; another wrote long output to a file. Recommendations: document output before execution; export long output as text/HTML, tables as HTML/CSV; flattened tables were explicitly welcomed. GitHub recommends context headers and line breaks/indentation; CLI guidelines recommend a pager for lots of text, only in a terminal. VS Code provides an Accessible View of the whole buffer and command navigation. No chart-description maximum is given.

## Numbers, dates and lengths of time

GitHub Primer says period, comma and colon can cue a screen-reader pause; pipe output uses exact dates, terminal output relative dates (`about 1 day ago`). Termgraph uses configurable `10K`. The paper reports confusion over X/Y coordinates and braces; regex and jargon were hard to hear. No source tests `4 d 8 h`, `12 min 41 s`, `842 ms`, `Nov 7` or `14:30`, or validates significant-digit thresholds.

## Evidence from readers

Two studies: six interviewees (five visually impaired; one without impairment who extensively used screen readers), and six legally blind developers in a two-week cloud CLI study; one dropped out, leaving five reported. All six in study two chose JAWS/Windows; two interviewees also used braille displays. No chart-description comparison. Task 2: **129 minutes** (SD 111) versus **21** anticipated (SD 13.4), t(4)=2.34, p=.039; task 4: **132** (SD 98.6) versus **33** (SD 24.9), t(4)=−2.68, p=.02. ASCII decorators distracted; a spinner sounded like repeated dots; another memorized columns/positions. The separate account is **one blind programmer**, not a controlled study: wanted raw analytics in a simple table to compare/mix values, not hover-based charts.

## Against the draft

- **P1 — supports (strong):** context headers and documented output; no test of a one-sentence chart label.
- **P5 — weak support:** tools list each input/bar; GitHub demonstrates user-selected subsets instead.
- **P6 — counters 100 as a reader limit (moderate):** copy/export/search is recommended; no source endorses 100 or says later items must be summarized. Preserve raw access.
- **P7 — supports (moderate):** headers/line breaks and flattened tables; not exactly one physical line per series/lane.
- **P10 — supports punctuation (moderate):** GitHub explicitly endorses period/comma/colon for pauses; exact dates in pipes. No evidence for draft number/date/duration formatting.
- **P11 — supports (moderate):** GitHub says color/icons must not convey meaning alone; paper warns ASCII/non-ASCII can distract.

## Anything surprising

- Plain text is not automatically accessible; even visual tables lack semantic structure.
- GitHub’s opt-in accessible prompter (`GH_ACCESSIBLE_PROMPTER`) explicitly shows defaults and tests prompts like `Enter a number between 1 and 3:`; VS Code instead supplies an accessible output view.
- spark glyphs are relative to each input set; font fallback may alter display. Exact values cannot be recovered from the sparkline alone.
