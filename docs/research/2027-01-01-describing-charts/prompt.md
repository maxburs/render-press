# Prompt

Each of 48 researchers, all MAI Code 2.1 agents, was given the brief below
and one slice of the subject, and wrote one report. At most 32 ran at once.
Claude Opus 5.6 then read the reports and wrote the synthesis that the
[findings](README.md) are built on. The [test](spikes/README.md) that came
after has its own prompt.

## Slices

| # | Report |
|---|---|
| 01 | [W3C and WAI](reports/01-w3c.md) |
| 02 | [Image description guidelines: DIAGRAM Center, NCAM and Poet](reports/02-diagram-center.md) |
| 03 | [Exams and tests](reports/03-exams.md) |
| 04 | [Braille and tactile graphics](reports/04-braille-and-tactile.md) |
| 05 | [UK public bodies](reports/05-uk-government.md) |
| 06 | [US federal and state government](reports/06-us-government.md) |
| 07 | [Other governments and international bodies](reports/07-other-governments.md) |
| 08 | [Guidelines not in English](reports/08-non-english.md) |
| 09 | [Scholarly publishing](reports/09-scholarly-publishing.md) |
| 10 | [Universities and libraries](reports/10-universities-and-libraries.md) |
| 11 | [Newsrooms and data journalists](reports/11-newsrooms.md) |
| 12 | [Chartability](reports/12-chartability.md) |
| 13 | [The four levels of description](reports/13-four-levels.md) |
| 14 | [Studies of alt text for charts](reports/14-jung-and-alt-text-studies.md) |
| 15 | [Screen reader users and charts: Sharif and colleagues](reports/15-screen-reader-users-charts.md) |
| 16 | [Olli and Umwelt](reports/16-olli-and-umwelt.md) |
| 17 | [Older research systems](reports/17-older-research-systems.md) |
| 18 | [Recent research systems](reports/18-recent-systems.md) |
| 19 | [Hearing and remembering numbers](reports/19-hearing-numbers.md) |
| 20 | [Charts as sound, with speech](reports/20-sonification-and-speech.md) |
| 21 | [COVID-19 dashboards](reports/21-covid-dashboards.md) |
| 22 | [Highcharts](reports/22-highcharts.md) |
| 23 | [Vega, Observable and Plotly](reports/23-vega-observable-plotly.md) |
| 24 | [Commercial JavaScript chart libraries](reports/24-commercial-js-charts.md) |
| 25 | [Microsoft](reports/25-microsoft.md) |
| 26 | [Apple and Google](reports/26-apple-and-google.md) |
| 27 | [R and Python](reports/27-r-and-python.md) |
| 28 | [BI and statistical packages](reports/28-bi-and-stat-packages.md) |
| 29 | [Data-to-text for time series](reports/29-data-to-text.md) |
| 30 | [Chart captioning datasets and models](reports/30-chart-captioning.md) |
| 31 | [The command line](reports/31-command-line.md) |
| 32 | [Blind data scientists](reports/32-blind-data-scientists.md) |
| 33 | [Forums](reports/33-forums.md) |
| 34 | [Gantt charts](reports/34-gantt.md) |
| 35 | [Historical timelines](reports/35-historical-timelines.md) |
| 36 | [State histories](reports/36-state-histories.md) |
| 37 | [Smart home and sensor histories](reports/37-smart-home-and-sensors.md) |
| 38 | [Clinical summaries](reports/38-clinical-summaries.md) |
| 39 | [Traces and profiles](reports/39-traces-and-profiles.md) |
| 40 | [Hierarchies](reports/40-hierarchies.md) |
| 41 | [Bars and stacks](reports/41-bars-and-stacks.md) |
| 42 | [Speaking numbers and units](reports/42-speaking-numbers-and-units.md) |
| 43 | [Long descriptions in practice](reports/43-long-descriptions-in-practice.md) |
| 44 | [Shortening a series](reports/44-shortening-series.md) |
| 45 | [Official wording for trends](reports/45-official-trend-wording.md) |
| 46 | [Counterevidence: trend words](reports/46-counter-trend-words.md) |
| 47 | [Counterevidence: descriptions that fail or go unread](reports/47-counter-descriptions.md) |
| 48 | [Voice assistants](reports/48-voice-first.md) |

## The brief

You're one of 48 researchers, each given one slice of the same subject: how to
describe a chart in words to someone who can't see it. Cover your slice well and
stay inside it; others cover the rest. Don't rename the chat. Don't edit any
repository. The only file you write is your report.

### Background

`render` is a command-line tool that draws charts from tables (CSV, JSON) in a
terminal or to a file. It's getting a flag, `--describe`, that prints a text
description of the chart instead, worked out from the data by fixed rules, with
no AI. Blind people will hear it through a screen reader, in a terminal or from
a saved SVG, Markdown file or web page. We need to settle which facts it gives,
in which order and wording.

It draws five kinds of chart:

- **Line charts,** mostly over time, with up to 10 lines and often hundreds of
  points each.
- **Bar charts and column charts** by category or by time, with one or more
  series.
- **Timelines:** rows ("lanes") of bars along a time axis, as in a Gantt chart,
  a history of CI runs, or a device's states (on, off, unavailable) over a week.
- **Flame charts:** nested spans along a time axis, as in a trace or a browser's
  performance panel: a pipeline run, the jobs inside it, the steps inside those.

### Our draft

Made by a prototype, from real tables:

```
Line chart of active_users by date, Sep 1 to Nov 29, 2026, with 4 lines by platform.
Averages are for five equal parts of that time, in order.
desktop: averages 5,365, 5,272, 5,356, 5,378 and 5,253. Lowest 3,804 on Nov 7, highest 6,454 on Nov 10. 1 gap.
mobile: averages 8,305, 8,823, 8,981, 9,628 and 10,208. Lowest 7,015 on Oct 7, highest 11,543 on Nov 28. 1 gap.
(and a line like these for tablet and web)

Bar chart of p95_ms by endpoint, 8 categories.
842 ms for /search, 610 ms for /checkout, 188 ms for /login, 240 ms for /cart, 95 ms for /home, 431 ms for /orders, 152 ms for /profile, 12 ms for /health.

Timeline, Jan 4 16:00 to Jan 11 11:11, 2026, America/Los_Angeles time, with 3 lanes by entity_id, showing state.
battery_1: off from Jan 4 16:00 to Jan 9 06:34; unavailable from Jan 9 06:34 to Jan 9 07:21; off from Jan 9 07:21, still going.
light_1: off 21 times, 4 d 8 h in all; on 20 times, 2 d 11 h in all; unavailable once, 5 min 40 s. Longest: off, 8 h, from Jan 5 15:00.
light_2: unavailable from Jan 4 16:00, still going.

Flame chart of 33 spans on 4 levels, Nov 16, 2026, 01:00:00 to 01:24:35, America/Los_Angeles time.
release #482: 24 min 35 s, failed.
Build: 12 min 41 s, from 01:00:15, succeeded. Longest inside: Windows, 11 min 31 s; in that, build, 5 min 30 s.
Test: 7 min 3 s, from 01:13:06, succeeded. Longest inside: Integration, 6 min 55 s; in that, integration tests, 6 min.
Deploy: 4 min 11 s, from 01:20:19, failed. Longest inside: Staging, 4 min 5 s; in that, deploy, 2 min 30 s.
failed: release #482, Deploy, Staging, smoke tests.
succeeded: 29 spans.
```

The choices behind it, numbered so that you can say which your evidence
supports or goes against:

- **P1. Structure first.** One sentence says the kind of chart, what's measured,
  over what range, and how many lines or lanes. It's also the short label of a
  saved file; the rest is its longer description.
- **P2. Facts only.** It gives numbers, with no interpretation, and no words
  such as "rising", "steady" or "spike", because fixed rules will sometimes
  choose them wrongly and the listener can't check.
- **P3. Trend as averages.** A series of more than ten values gets averages over
  five equal parts of the x axis, in place of its first and last values.
- **P4. Lowest and highest,** each with where it is.
- **P5. Ten or fewer are listed.** A series, lane or state with at most ten
  items has every one listed, in the data's order.
- **P6. No more than 100 items listed in a whole chart.** Past that, everything
  is summarized.
- **P7. One line of text for each series, lane or top span,** starting with its
  name and a colon, in short phrases, not full sentences.
- **P8. Timelines:** for each state, how many times and how long in all, longest
  total first, and the longest single span.
- **P9. Flame charts:** the top spans with their length, start and state, each
  followed by the longest span inside it, and the longest inside that; then which
  spans failed.
- **P10. Numbers** with thousands separators and at most about four digits;
  lengths as `12 min 41 s` or `4 d 8 h`; dates as `Nov 7` and times as `14:30`.
- **P11. No colors, no advice, and no reasons** for how the chart was made.
- **P12. Nothing compares the series with each other.** The listener compares
  the numbers.

### What we need to know

For each question, what the answer could change is in brackets.

1. **Which facts** do descriptions give for each kind of chart, and in what
   order? Which do blind readers use, ask for or skip? (P1, P4, P8, P9, P12)
2. **How is a long series shortened?** First and last, averages over parts,
   extremes, slope, the largest changes, by month or week? Does any way mislead,
   for example when the parts cut weeks unevenly? (P3)
3. **When are values listed rather than summarized?** Any threshold, and the
   reason for it. (P5, P6)
4. **Do words for trends help or mislead,** compared with numbers alone? (P2)
5. **How long** should a description be, and how should it be split into lines,
   sentences, lists or parts? (P1, P6, P7)
6. **How should numbers, dates, lengths of time and units be written** so that
   they're heard correctly and can be remembered? (P10)
7. **Timelines and flame charts are the least covered.** How does anyone describe
   intervals, states over time, or nested spans in words? (P8, P9)

Look for what goes against the draft as hard as for what supports it.

### Your slice

Given in your prompt. Look for **primary sources**: the guideline itself, the
full paper, the tool's documentation or source code, a description it really
produced, what blind people themselves wrote. Look for the niche and the old as
well as the popular. Skip anything behind a login or paywall, unless there's a
free copy. Don't rely on search summaries: open the page. Don't copy personal
data, and quote at most 40 words from any one source.

Mark each claim:

- **seen:** you opened the source and read the passage, the code, or the real
  output yourself;
- **described:** another source, or only the abstract, says so;
- **unverified:** from memory, or you couldn't open it.

If your slice turns out to hold little, say so plainly in a shorter report.
That's useful too. Don't fill it with general advice.

### What to write

Write your report to the file path in your prompt, in Markdown, at most 900
words, under these headings:

1. **Sources:** a table with one row each: name, link, kind (guideline, tool,
   study, forum, practice), charts covered (line, bar, timeline, flame, other),
   and seen, described or unverified. Aim for 6–15 rows.
2. **What descriptions say:** for each kind of chart your sources cover, the
   facts given, in order, with one short real example.
3. **Long series and many items:** how they're shortened, with any thresholds.
4. **Length and layout:** limits, order, lines, lists, short and long parts.
5. **Numbers, dates and lengths of time:** how they're written, and how they're
   heard.
6. **Evidence from readers:** for each study or account, how many people, how
   many of them blind, what was compared, and what was found, with numbers.
7. **Against the draft:** each point, by its number, that a source supports or
   goes against, and how strongly. Leave out points you found nothing on.
8. **Anything surprising,** in a few bullets.

Then reply with two lines only: the file path, and your single most useful
finding.
