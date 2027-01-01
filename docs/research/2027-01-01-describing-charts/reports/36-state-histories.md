## Sources

| Name | Link | Kind | Charts covered | Evidence |
|---|---|---|---|---|
| Grafana: State timeline | [Documentation](https://grafana.com/docs/grafana/latest/visualizations/panels-visualizations/visualizations/state-timeline/) | tool | timeline | seen |
| Grafana: Status history | [Documentation](https://grafana.com/docs/grafana/latest/visualizations/panels-visualizations/visualizations/status-history/) | tool | timeline/periodic state | seen |
| Atlassian: Display historical uptime | [Documentation](https://support.atlassian.com/statuspage/docs/display-historical-uptime-of-components/) | tool | timeline/uptime | seen |
| GitHub status | [Live page](https://www.githubstatus.com/) and [incident JSON](https://www.githubstatus.com/api/v2/incidents.json) | practice/tool | timeline/component states | seen |
| GitHub: Actions runner group incident | [Actual incident](https://www.githubstatus.com/incidents/2cybvqg9d47d) | practice | timeline/incident | seen |
| Uptime.com: Status Page Incidents | [Documentation](https://support.uptime.com/hc/en-us/articles/23510009217052-Status-Page-Incidents) | tool | timeline/incident | seen |
| Uptime.com: Reporting | [Documentation](https://support.uptime.com/hc/en-us/articles/360006291539-Uptime-com-Reporting) | tool | timeline/uptime, line | seen |
| Uptime.com: SLA Report | [Documentation](https://support.uptime.com/hc/en-us/articles/360017118860-Creating-an-Uptime-com-SLA-Report) | tool | timeline/uptime | seen |
| Monity: Uptime reports | [Documentation](https://monity.ai/docs/uptime-reports/) | tool | timeline/uptime | seen |
| Monity: Uptime alerts and incidents | [Documentation](https://monity.ai/docs/uptime-alerts-incidents/) | tool | timeline/incident | seen |
| Hyperping: Uptime reports | [Documentation](https://hyperping.com/docs/monitoring/reports) | tool | timeline/uptime | seen |
| Google Cloud: Service Health | [Actual product history](https://status.cloud.google.com/products/fPovtKbaWN9UTepMm3kJ/history) and [personalized incident documentation](https://docs.cloud.google.com/service-health/docs/view-events) | practice/tool | timeline/incident | seen |

## What descriptions say

- **Timeline:** Grafana gives entity, timestamps and state; a state ends at the next state or null. Example: `Server A: Up, 8:00; null, 8:15; Down, 8:30` (abridged). Gaps differ from states; `Status history` does not merge consecutive equal values, unlike `State timeline`.
- **Status/uptime:** GitHub leads with overall status, then components, then dated incidents, newest first. Real output: `Actions Operational`; `Resolved — Dec 30, 16:21 UTC`, `Monitoring — Dec 30, 16:09 UTC`, `Investigating — Dec 30, 12:13 UTC` (same incident, abridged).
- **SLA reports:** Monity lists uptime, SLA met/missed, downtime, incident count, longest outage, mean recovery and response time. Hyperping lists outage count, total downtime and longest outage; API example: `2` outages, `1hr 10min 31s` total, `35min 16s` mean recovery. Uptime.com shows current state/time in it, uptime, downtime, latest downtime and alert count; example: `Oct 10, 2025 at 8:03:37am -03`, `6 minutes and 23 seconds`.

## Long series and many items

Atlassian displays 90 days and monthly uptime; it can roll up components and show the number impacted. Uptime.com uses 28 bars for 7/14 days and 30 for 30 days. Monity’s email lists 25 monitors maximum, worst first; incidents cover 30 days, newest first. Hyperping keeps filterable outage history behind aggregates. Uptime.com’s 100-check threshold changes *response-time* data from hourly to daily, not timeline listing. No source supplies a 10-item state threshold or 100-item timeline cap. **Seen**.

## Length and layout

GitHub separates headline, component rows, incident titles and timestamped updates; newest first. Uptime.com puts a summary bar above graphs and an alert log; that log differs from alerts focused on causes and an audit log. Monity provides “down for” plus a drill-in timeline; Hyperping, summary plus complete history. No source specifies a word limit or one line per lane. **Seen**.

## Numbers, dates and lengths of time

GitHub uses `Dec 30, 16:21 UTC`; Google Cloud’s public history uses `1 day, 3 hours`, `6 hours, 8 minutes` and says `All times are US/Pacific`. Uptime.com shows `<1 minute` for 15/35-second incidents and rounds 9:59 to `10 minutes`; its reporting example uses seconds too. Hyperping spells `1hr 10min 31s`. Monity reports in the user’s timezone. No source tests screen-reader pronunciation or memory. **Seen**.

## Evidence from readers

No study or blind-reader account found: no participant count, blind-participant count or controlled comparison. Vendor documentation/public output does not establish what blind readers use or skip. **Unverified** for reader preference.

## Against the draft

- **P1 — supports, moderate:** component/monitor names, current state and range appear; status pages put overall state first. No source says to announce chart type. **Seen**.
- **P5/P6 — no support:** pagination, history and aggregation occur, but not ten per state or 100 per chart; Uptime.com’s 100 is unrelated. **Seen**.
- **P7 — partly supports:** names as rows, but timelines have multiple updates and drill-ins; one line per lane is not established. **Seen**.
- **P8 — strongly supports count/total/longest, not sorting:** Monity and Hyperping offer all three; Monity adds average recovery. No source establishes sorting states by longest total. **Seen**.
- **P10 — supports explicit units/timezone, moderate:** varied formats; Uptime.com’s rounding is a caution against silently dropping seconds for short incidents. **Seen**.
- **P11 — colors:** sources use colors, but also explicitly name states; no evidence favors speaking color names, or that causes are required. **Seen**.
- **P12 — weak counterpoint:** Uptime.com can sort checks by lowest uptime; Monity’s email lists worst first. This supports prioritization, not prose comparisons. **Seen**.

## Anything surprising

- `still going` is not equivalent to “unresolved”: Uptime.com leaves end blank for ongoing incidents; Monity explicitly says `Down for 3 minutes` / `HTTP 503 … since 23:08` (documentation screenshot description). A state can also end through pause or maintenance without recovery. **Seen**.
- GitHub’s incident JSON distinguishes incident `status` from affected-component `old_status`/`new_status`; a resolved incident may outlast component recovery. Google likewise distinguishes active/closed overall state from per-product/location recovery. **Seen**.
- Atlassian weights partial outage at 30% of major outage and excludes degraded performance and scheduled maintenance from its uptime showcase; Uptime.com excludes pauses/maintenance and ignored alerts. Totals depend on definitions, not merely on colored spans. **Seen**.
