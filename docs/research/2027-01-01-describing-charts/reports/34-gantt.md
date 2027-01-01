## Sources

| Name | Link | Kind | Charts | Status |
|---|---|---|---|---|
| DHTMLX Gantt accessibility guide | [Guide](https://docs.dhtmlx.com/gantt/guides/accessibility/) | tool | timeline | seen |
| DHTMLX Gantt conformance report v10.1 | [VPAT](https://docs.dhtmlx.com/gantt/guides/accessibility-conformance-report/) | tool | timeline | seen |
| Microsoft Project desktop views | [Guide](https://support.microsoft.com/en-gb/accessibility/project/use-a-screen-reader-to-work-with-views-in-project) | tool | timeline | seen |
| Microsoft Project web timeline | [Guide](https://support.microsoft.com/en-us/accessibility/project/use-a-screen-reader-to-work-with-the-timeline-view-in-project) | tool | timeline | seen |
| Oracle Primavera P6 Gantt | [Guide](https://docs.oracle.com/cd/G18296_01/English/User_Guides/p6_pro_user/the_gantt_chart.htm) | tool | timeline | seen |
| Jira timeline view | [Guide](https://support.atlassian.com/jira-software-cloud/docs/what-is-the-timeline-and-how-do-i-use-it/) | tool | timeline | seen |
| Asana accessibility commitment | [Policy](https://asana.com/accessibility) | tool | other | seen |
| Asana Gantt help | [Help](https://help.asana.com/s/article/gantt-view?language=en_US) | tool | timeline | unverified |
| Smartsheet Gantt and dependencies | [Gantt](https://help.smartsheet.com/articles/765675-work-with-gantt-chart), [dependencies](https://help.smartsheet.com/articles/765727-enabling-dependencies-using-predecessors) | tool | timeline | seen |
| Smartsheet accessibility | [Policy](https://www.smartsheet.com/trust/compliance/accessibility) | tool | other | seen |
| Bryntum Gantt accessibility | [Guide](https://bryntum.com/products/gantt/docs-llm/guide/Gantt/advanced/a11y.md) | tool | timeline | seen |
| Highcharts Gantt project demo | [Live demo and source](https://www.highcharts.com/demo/gantt/project-management) | tool | timeline | seen |
| Highcharts Gantt threshold API | [API](https://api.highcharts.com/gantt/accessibility.series.pointDescriptionEnabledThreshold) | tool | timeline | seen |
| Telerik/Kendo Gantt accessibility | [Guide](https://www.telerik.com/design-system/docs/components/gantt/accessibility/) | tool/guideline | timeline | seen |
| Syncfusion Angular Gantt accessibility | [Guide](https://help.syncfusion.com/gantt-sdk/angular/gantt-chart/accessibility) | tool/guideline | timeline | seen |

Unless marked otherwise, claims below are **seen** in the cited sources. Asana’s Gantt help rendered only “Loading” (**unverified**). No Gantt-specific blind-reader study or independent reader account was located (**unverified**). Oracle P6 describes the chart, not screen-reader output. Examples are published labels/formatters, not measured spoken output.

## What descriptions say

**Timeline/Gantt:** DHTMLX’s default order is type/name, start, end, duration, progress: “Task: Interior office, Start date: 3 Apr, End date: 11 Apr, Duration: 7, 60% complete.” Milestones omit end/duration: “Milestone: Release, Start date: 15 Apr.” Its grid exposes predecessor/successor names, link type and lag. Highcharts’s *custom* project demo gives category, optional completion, start, end, owner and dependency; milestones use one date. Microsoft’s spreadsheet shows task mode/name/duration/start/end/predecessors; web adds a dependency editor. Oracle emphasizes relationships, progress and planned versus actual dates; Jira emphasizes start/due, status and parent roll-up; Smartsheet, hierarchy and critical paths.

## Long series and many items

Highcharts’s Gantt API defaults to `200` point descriptions per **series**; above the threshold individual points are no longer exposed, while keyboard navigation remains functional. Not a chart-wide cap or summary rule. Jira disables automatic parent roll-ups above **10,000** work items for performance, not description. DHTMLX, Bryntum and Telerik offer row/tree navigation rather than a summary. No source establishes 10 or 100.

## Length and layout

DHTMLX speaks each row/bar separately; live regions politely announce moves, resizing and progress. Bryntum offers grid cells and expandable tree nodes. Telerik exposes tasks as nested tree items; dependency lines are decorative and hidden from the accessibility tree; details are available through a tooltip/editor. Highcharts’s Gantt demo offers serialized point navigation. None prescribes a word or sentence limit.

## Numbers, dates and lengths of time

DHTMLX examples use `3 Apr`, `Duration: 7`, `60% complete`; that duration omits its unit. Highcharts’s demo uses `%Y-%m-%d` and rounds completion to one decimal where needed. Smartsheet distinguishes working duration (`2w`, `4d`, `7h`, `4h 30m`) from elapsed time (`e3d`, `e5h`). No source tests these formats in speech or supports `4 d 8 h` specifically.

## Evidence from readers

DHTMLX reports manual NVDA/Firefox and JAWS/Chrome on Windows, plus VoiceOver/Safari on macOS; no participant counts, blindness counts, comparisons or outcome figures. Telerik reports NVDA/Firefox and JAWS/Chrome/Edge; same omissions. Microsoft reports Narrator and JAWS for desktop, Narrator for web. Smartsheet reports JAWS/ZoomText/Dragon audits and partial WCAG 2.1 AA conformance; no reader counts or Gantt-specific results. Asana says it tests with screen-reader users but gives no counts or Gantt-specific findings. Syncfusion calls dependency relationships a specific accessibility limitation.

## Against the draft

- **P1/P7:** Support, moderate: named rows and hierarchy; DHTMLX’s task summary fits. No established whole-chart short label.
- **P2:** Support, moderate: vendors give facts, not interpretation; no reader comparison.
- **P5/P6:** No Gantt evidence for 10 or 100; Highcharts’s 200 is per series, not global. Not evidence that 100 is wrong.
- **P8:** Against *as a sufficient Gantt summary*, strong: dependencies, milestones, progress and hierarchy recur; state counts, totals and longest spans are not central. Does not disprove P8 for state histories.
- **P10:** Mixed: dates/durations are explicit; working versus elapsed time matters.
- **P11:** Supports avoiding color alone: Jira colors status; DHTMLX exposes dependency text, while Telerik hides decorative lines. Preserve status/relationship in words.

## Anything surprising

- DHTMLX allows editing dependency links by typing task codes in grid cells.
- Jira parent dates roll up from children’s start/due dates and progress from child statuses; the large-space exception removes roll-up.
- Highcharts’s project demo supplies its own formatter for milestones, completion and dependencies; don’t assume generic chart output handles these.
