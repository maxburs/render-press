# What Gantt and timeline charting tools take as input

## Sources

|Source|Mark|Start column and value|Code|Unit location and unit|End/length/next/pair|Other time columns|
|---|---|---|---|---|---|---|
|[Mermaid Gantt dates](https://mermaid.js.org/syntax/gantt.html)|seen|positional `startDate`: `2014-01-01`|T|values, date; `dateFormat YYYY-MM-DD`|end `2014-01-08`; length `30d`; `after a1`; `until isadded`|`active`, `done`, `milestone` are tags|
|[Mermaid Gantt clocks](https://mermaid.js.org/syntax/gantt.html)|seen|positional `17:49`|D|values; `dateFormat HH:mm`|length `2m`, `4m`|`axisFormat %H:%M`; `m1`, `m2` IDs|
|[Mermaid Gantt Unix formats](https://mermaid.js.org/syntax/gantt.html)|described|`1410715640.579` under `dateFormat X`; `1410715640579` under `x`|U|values; `X` seconds / `x` milliseconds|none seen|`dateFormat` options|
|[Plotly timeline](https://plotly.com/python/gantt/)|seen|`Start='2009-01-01'`|T|values, date; defaults to date axis|`Finish='2009-02-28'`|`Task` is not time|
|[Vega-Lite Gantt](https://github.com/vega/vega-lite/blob/main/examples/specs/bar_gantt.vl.json)|seen|`start: 1`|O|none: quantitative, no time unit stated|`end: 3`|`task: "A"`|
|[Vega-Lite temporal fields](https://vega.github.io/vega-lite/docs/type.html)|described|unnamed field: `1552199579097`|U|docs: timestamp number; [Vega dates](https://vega.github.io/vega/docs/api/time/)|none seen|`17:01` shown as a time string|
|[Google Timeline dates](https://developers.google.com/chart/interactive/docs/gallery/timeline)|seen|`Start`: `new Date(1789, 3, 30)`|T|values, JS Date; plain `number` also allowed, unit unspecified|`End`: `new Date(1797, 2, 4)`|row label `Washington`|
|[Google Timeline clocks](https://developers.google.com/chart/interactive/docs/gallery/timeline#controlling-the-colors)|seen|`Start`: `new Date(0,0,0,12,0,0)`|D|values, hours/minutes|`End`: `new Date(0,0,0,13,30,0)`|`Room`, `Name`|
|[Frappe Gantt](https://github.com/frappe/gantt#usage) / [parser](https://github.com/frappe/gantt/blob/master/src/index.js)|seen|`start: '2016-12-28'`|T|values, date|`end: '2016-12-31'`; [demo](https://github.com/frappe/gantt/blob/master/index.html) `duration: '6d'`|`progress: 20`, `dependencies`|
|[Frappe Timeline](https://github.com/frappe/gantt#timeline)|seen|`start: '2026-03-02'`|T|values, date or wall datetime|`end: '2026-03-12'`; missing `end` falls back to start|`no_end`, `point`, `progress: 40`, `depends_on`|
|[Grafana state timeline](https://grafana.com/docs/grafana/latest/panels-visualizations/visualizations/state-timeline/)|seen|`Timestamps`: `2024-02-29 8:00:00`; `Start time`: same|T|values, datetime|next row `2024-02-29 8:15:00`; explicit `End time`: same|`Server A: Up`, `Server B: Up`|
|[MS Project XML fixture](https://github.com/bardsoftware/ganttproject/blob/master/ganttproject-tester/resources/issue2659.xml)|seen|`Start`: `2025-01-30T00:00:00`|T|values, datetime; duration `PT24H0M0S`|`Finish`: `2025-01-31T00:00:00`; `Duration: PT24H0M0S`|`ManualStart`, `ManualFinish`, `RemainingDuration: PT8H0M0S`|
|[PlantUML dates](https://plantuml.com/gantt-diagram)|seen|`starts`: `2020-07-01`|T|values, date|`ends 2020-07-15`; `requires 15 days`|`Project starts 2020-07-01`|
|[PlantUML relative days](https://plantuml.com/gantt-diagram)|seen|`starts D+0`, `starts D+15`|O|values `D+` days from project start|`ends D+14`, `ends D+24`; `requires 10 days`|`starts at [Prototype design]'s end`|
|[GanttProject fixture](https://github.com/bardsoftware/ganttproject/blob/master/ganttproject-builder/HouseBuildingSample.gan)|seen|`start="2026-11-30"`|T|values, date; `duration` integer days via `25days` custom value|`duration="25"`; custom `end_date` output `2027-01-02`|`thirdDate="2022-02-24"`, `complete="85"`, `meeting`|

## Numbers with a unit in the name

None of the native start/end field names above contains a unit suffix; `start`, `end`, `Start`, `Finish`, `Timestamps`, `Start time`, `End time`, `starts`, `ends`, `begindate`, `enddate` have no explicit unit. Mermaid `X`/`x` are **Unix**, seconds/milliseconds respectively, but are `dateFormat` options, not column names. GanttProject `duration` is integer days (not a moment); MS Project `Duration` is ISO duration; Frappe `duration` is a suffix-bearing string; Mermaid suffixes are in values. Vega’s Gantt numeric columns are offsets in the example but the unit is not specified; the independent temporal timestamp is Unix. Google numeric values: none seen; its docs allow numbers but do not state their unit.

## Lengths of spans and runs

Mermaid: zero-day milestone; task examples `20h`, `48h`, `30d` (largest in the opening example); clock example `17:49`–`18:08` plus `4m` milestone. Plotly: 41–99 days, whole 149 days. Vega: 2–5 unspecified units, whole 9 (1–10). Google clocks: 1.5 hours each, whole 6 hours (12–18); date example spans multiple years. Frappe: 3 elapsed days / 4 displayed dates; Timeline examples 10–14 days, whole 25 days. Grafana: 15–30 minutes; examples cover 150 minutes. MS Project: 24 hours, remaining 8. PlantUML: examples show 1–15 days (also 2 weeks), and the two-task date sample covers 24 elapsed days. GanttProject: milestones 0; positive minimum 3, maximum 75 working days; whole 140 elapsed days.

## Unfinished or missing

Grafana: literal `null` ends a state; empty cells also show gaps; a later non-null state starts anew. Frappe Gantt: missing/falsy start or end is invalid and task filtered; zero is falsy; plain numeric dates are not parsed. Frappe Timeline: no `end` ends at start; `no_end` flags a row with no end. GanttProject: `meeting="true" duration="0"` is a milestone, not unfinished; `complete="0"` is separate. MS Project fixture: `PercentComplete=0`, `RemainingDuration=PT8H0M0S`; `ActualStart`/`ActualFinish` absent, not a sentinel. No `-1`, `0001-01-01` or `9999-12-31` seen.

## What the rules get wrong

- **1:** Vega `start: 1`, `end: 3` is explicitly quantitative, but has no unit in names; flagging is defensible, but silently calling it arbitrary would lose a genuine near-zero Gantt axis. Google allows `Start`/`End` as plain numbers; no numeric sample or unit seen.
- **1/5:** PlantUML `starts D+0`, `ends D+24` are explicitly project-relative days, not a datetime or arbitrary origin. If flattened as strings, a parser looking only for unit suffixes would miss them; label as project days, not clock dates.
- **2:** Mermaid `dateFormat X` with `1410715640.579` / `x` with `1410715640579` explicitly makes Unix times; neither token is `unix`/`epoch`/`ts`/`timestamp`. The value alone should not override the format.
- **4:** Grafana `Timestamps` is not `ts`, nor named like a start; it is the start for state transitions. The explicit `Start time`/`End time` variant is unambiguous; with just `Timestamps`, next-row behavior and state nulls matter.
- **6:** Frappe Timeline says a task without `end` ends at `start='2026-03-02'`; rule 6 would draw it to the end of the displayed run. Grafana also treats a `null` *state* as a gap, not an ongoing span.

## Surprises

- Mermaid milestones are placed at `initial date + duration/2`: `17:49, 2m` marks `17:50`; `18:08, 4m` marks `18:10`.
- Plotly’s [current implementation](https://github.com/plotly/plotly.py/blob/main/plotly/express/_core.py) attempts datetime conversion unless columns already have datetime/date dtype, subtracts starts and sends milliseconds to `x` plus starts to `base`. It is not a numeric-offset API by default.
- GanttProject has date `start` and a separate `thirdDate` (e.g. `2022-02-24` beside `2026-12-14`); the latter must not be selected as the start. Frappe’s `m` is month, `min` minute; Mermaid’s `m` is minute, `M` month.
