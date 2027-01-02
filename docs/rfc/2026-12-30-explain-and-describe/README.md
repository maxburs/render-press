# RFC: `--explain` for agents and `--describe` for people

**Status:** accepted, 2026-12-30, and changed on 2027-01-01 after research on
the sentences. See [Outcome](#outcome).

`--explain` prints which columns a chart picked and why, as JSON. An agent also
needs to know what went wrong while drawing, which `--explain` can miss. And
someone who can't see the chart needs something else: what the data shows. This
RFC gives each its own flag, and puts the description in saved files too.

What it decides:

1. **`--explain` reports what `render` chose, why it picked each column, and
   every warning,** as JSON, including warnings that only come up while drawing.
   It works with `--out`. Errors are in the JSON too, unless `render` can't
   read the flags.
2. **`--describe` says what the chart shows, in plain sentences.** It gives
   numbers, with no colors, reasons for picking columns, or opinions. For a
   series of more than ten values, averages over calendar steps, such as months,
   show the trend, without a word such as "rising".
3. **When a series or lane has ten items or fewer, it lists each one,** unless
   the chart would list more than 40. Otherwise it summarizes them, by
   averages, the lowest and the highest, or by counts and totals.
4. **Every saved SVG, Markdown file and web page carries the description,**
   with no flag. In Markdown and web pages, everyone sees a collapsed
   "Description" under the chart. PNGs carry nothing.
5. **The shape of `--explain`'s JSON changes,** so anything that reads today's
   breaks.

The descriptions below come from a
[prototype](../../research/2027-01-01-describing-charts/spikes/README.md) that
writes them from the plans of our fixtures, with small edits.

## Why

- **`--explain` can miss a warning.** It stops before the chart is laid out. A
  column chart of 70 steps with long names warns "some category labels repeat
  after shortening; use render barchart to read them" with `--out`, but
  `--explain` lists no warnings.
- **An agent has to run `render` twice,** as `--explain` can't be used with
  `--out`: once to get the file, and once to see why it looks as it does.
- **The JSON is hard to use.** Columns are joined into sentences, such as
  `"date (a datetime named like a time), platform (text that splits the
  lines)"`, and nothing says what the data shows.
- **A saved chart says nothing to a screen reader.** Chrome reads our SVG as an
  image with no name, followed by its labels one by one: "desktop", "mobile",
  and so on. A Markdown file's image is described as `linechart: x=date,
  y=active_users, by=platform, 355 rows`, which is about the command, not the
  data.
- **A chart in a terminal can't carry a description,** because the ways
  terminals show images have no place for one. Someone who can't see it needs a
  command that prints it.

## Proposal

### One rule for both flags

`--explain` and `--describe` change what `render` prints, not what it writes.

| | Without `--out` | With `--out users.png` |
|---|---|---|
| Neither | Draws the chart in the terminal | Writes the file, prints `wrote users.png (…)` |
| `--explain` | Prints JSON, draws nothing | Writes the file, prints JSON |
| `--describe` | Prints the description, draws nothing | Writes the file, prints the description |

Using both is an error, as the JSON already has the description.

### `--explain`

```sh
render linechart users.csv --y active_users --out users.png --explain
```

```json
{
  "chart": "linechart",
  "wrote": ["users.png"],
  "description": "Line chart of active_users by date, September 1 to November 29, 2026, with 4 lines by platform.\nLines go from the highest average to the lowest.\nweb: average 12,600; …",
  "warnings": [],
  "info": [],
  "columns": [
    {"name": "date", "type": "datetime", "use": {"x": "a datetime named like a time"}},
    {"name": "platform", "type": "string", "use": {"by": "text that splits the lines"}},
    {"name": "active_users", "type": "number", "use": {"y": "from --y"}},
    {"name": "release", "type": "number", "use": {}, "unused": "not needed"}
  ],
  "rows": 355,
  "panels": [{"y": ["active_users"]}],
  "spacing": "every 1 day",
  "drawn_as": "lines",
  "lines": [
    {"name": "desktop", "y": "active_users", "points": 89, "gaps": 1},
    {"name": "mobile", "y": "active_users", "points": 89, "gaps": 1},
    {"name": "tablet", "y": "active_users", "points": 88, "gaps": 2},
    {"name": "web", "y": "active_users", "points": 89, "gaps": 1}
  ]
}
```

- **The first six fields are the same whatever the chart.** `wrote` lists the
  files written, and is empty without `--out`. The rest depend on the chart, and
  are left out when they don't apply:

  | Chart | Fields |
  |---|---|
  | All | `rows`; `time_zone`; `options`, such as a title, if set by a flag; `left_out`, the names of the lines, measures, categories, lanes or spans that weren't drawn |
  | Line | `x`, its unit, or that it's the row number; `panels`, with the measures and unit of each; `spacing`, the usual step between points; `drawn_as`, which is lines, steps or dots; `lines`, with how many points, gaps and dots each has |
  | Bar, column | `categories` and `series`, by name; `panels`; `summarized`, how it knew the rows were already summarized |
  | Timeline | `end`, only when it isn't a column, as in "the lane's next change"; `drawn_as`, which is intervals or state changes; `lanes`, with how many spans each has, and how many of those are still going; `colors`, with what each state means, such as `bad`, and how many spans have it |
  | Flame chart | `spans` and `levels`, how many there are; `split_on`, what separates the names in a path; `added`, the parents `render` made up; `colors` |

- **`use` maps each flag a column fills to why it was picked,** so an agent that
  disagrees with `{"by": "text that splits the lines"}` knows to pass `--by`. A
  column can be used twice, as a flame chart's `name` and `color`, with a reason
  for each.
- **`type` says how the column was read,** as today: `duration (ms, from its
  name)`. The unit it's drawn in, which can differ, is in `panels`:
  `{"y": ["took_ms"], "unit": "min"}`. `type` is text, because an agent reads it
  rather than computing with it.
- **A gap is where a line breaks** because a step is missing or a value is
  empty. Today's `gaps` counts only missing steps, so a line broken by empty
  values says 0. Points that share an x also break a line, but they're drawn as
  dots, so they count in `dots` instead.
- **`left_out` and `colors` stop at 100,** and say how many more there are.
- **`warnings` has all of them,** so once the chart is made they aren't repeated
  on stderr. Nor are they in `description`, which is what `--describe` prints
  without the warnings at its end. Without `--out`, `render` lays out the chart
  as it would for a file, but skips making the image. A chart drawn in a
  narrower terminal can have others.
- **`info` is what `--verbose` prints,** except for the ignored columns, which
  are in `columns`.
- **What wouldn't change what an agent does is dropped,** such as the format of
  the time labels, or which spans run in parallel.

If the chart can't be made or saved, such as with `--y users` when no column has
that name, the exit code is 1, as today, and stdout has these fields instead:

```json
{
  "chart": "linechart",
  "wrote": [],
  "warnings": [],
  "error": "no column named 'users'",
  "help": "columns: date (datetime), platform (string), release (number), active_users (number)"
}
```

`warnings` has those found before it failed, including any that are only in the
error's text today. `wrote` has any file already written: a Markdown file's PNG
is written first, so it's there even if the `.md` can't be.

stderr has the same text as today. In Nushell, the module raises that as an
error, also as today, with the warnings in it, so this JSON is for whoever runs
the program itself. If `render` can't read the flags, as with an unknown one,
the error is only text.

### `--describe`

```sh
render linechart users.csv --y active_users --describe
```

```
Line chart of active_users by date, September 1 to November 29, 2026, with 4 lines by platform.
Lines go from the highest average to the lowest.
web: average 12,600; 12,100 in September, 12,700 in October and 13,100 in November. Lowest 9,299 on September 5, highest 15,044 on November 24. 1 gap.
mobile: average 9,190; 8,460 in September, 9,120 in October and 10,000 in November. Lowest 7,015 on October 7, highest 11,543 on November 28. 1 gap.
desktop: average 5,320; 5,340 in September, 5,320 in October and 5,320 in November. Lowest 3,804 on November 7, highest 6,454 on November 10. 1 gap.
tablet: average 1,300; 1,250 in September, 1,290 in October and 1,360 in November. Lowest 977 on October 7, highest 1,654 on November 28. 2 gaps.
```

The first sentence says what the chart is, starting with its `--title` if it
has one, and names the time zone if its times have one. Then there's a line for
each thing drawn:

| Chart | A line for each | Which says |
|---|---|---|
| Line, bar, column | Series, for each measure | Its average, and averages over parts of the x axis, in order; the lowest and highest; and how many gaps a line has. No averages if the categories are names, as those have no order to show a trend in, and an average over them often means little |
| Timeline | Lane | How many spans it has and how long they add up to, for each state if there are any; the longest span; and the last state |
| Flame chart | Top span, or if there's only one, that and the spans directly inside it | How long it took and its state, then the longest span inside it, the longest inside that, and so on. Before these, a line for each state lists or counts its spans. If there's only one top span, they come right after it |

**Averages show a trend that single values can hide.** Web's first and last
values are 13,604 and 11,706, a fall of 14%, but the first is a Tuesday and the
last a Sunday. Its averages rise by 8%, from 12,100 in September to 13,100 in
November. Each average is of the points in that part, and a part with none says
"none".

**Time is cut at calendar steps,** where the time axis would put its labels if
it aimed for four. That's at months for the chart above, at Mondays for a month,
and every two days for a week. Dated columns are cut the same way, whatever
their own labels. If no step falls inside the range, there's only the average.

- **Months are named,** as above. For other steps, the second line also says when
  each part starts, and each series gives its averages in that order:

  ```
  Lines go from the highest average to the lowest. The parts of that time start on July 1, July 7, July 14, July 21 and July 28.
  web: average 3,120; in parts 2,980, 3,050, 3,110, 3,190 and 3,260. …
  ```

- **A part at either end that's shorter than half a step joins the one beside
  it,** unless that would leave only one part. If they're months, it's named for
  both: "in October and November".
- **An x axis of numbers is cut into five parts of equal width on the chart,**
  so they're equal on the log scale with `--x-log`, and hold about as many
  columns each in a column chart. The second line then says "The averages in
  parts are for five equal parts of that range, in order", adding "on a log
  scale" if it's one.

**The series of each measure go from the highest average to the lowest,** and
the second line says so. That includes series short enough to list, which then
start with their average too. If every series in the chart is listed, or the
categories are names, there are no averages and the series keep the chart's
order.

**If a series or lane has ten items or fewer, each one is listed.** The same
goes for a flame chart's spans in each state, and a state with more only gets a
count. A bar chart of eight endpoints gives all eight values, in the chart's
order. After more than five values come the lowest and highest, which are hard
to pick out by ear. A lane of three spans gives each: "off from January 4 16:00
to January 9 06:34; unavailable from January 9 06:34 to January 9 07:21; off
from January 9 07:21, still going".

**A summarized lane ends with its last state,** if it has states, as the totals
can't show it. That's the state of the span that starts last:

```
light.light_1: off 21 times, 4 days 8 hours in all; on 20 times, 2 days 11 hours in all; unavailable once, 5 minutes 40 seconds. Longest: off, 8 hours, from January 5 15:00. Last: on, from January 11 09:00, still going.
```

**There are limits for the whole chart too,** as a screen reader may read a
file's description from start to end, with no way to skip ahead:

- If a chart would list more than 40 items, everything in it is summarized, and a
  flame chart's states only get counts. Forty bars take about a minute and a half
  to hear.
- A lane or flame chart names at most ten states, those that take the longest,
  and gives a count and total for the rest.
- A flame chart gives at most ten spans a line of their own, the longest ones,
  and follows each at most three levels down.

Whenever it stops short, it says how much is left. The other charts already
limit what they draw, to 10 lines or 24 rows of lanes, so every line and lane
drawn gets a mention, and a warning counts those that weren't.

A timeline of 1,479 bridge openings in Seattle, with two of its seven lanes:

```
Timeline, July 1 00:31 to July 31 23:39, 2025, with 7 lanes by entityname.
Fremont: 481 spans, 1 day 9 hours in all. Longest: 11 minutes, from July 21 11:02.
University: 284 spans, 1 day 8 hours in all. Longest: 12 hours 25 minutes, from July 14 20:50.
…
```

And a flame chart of a pipeline run:

```
Flame chart of 33 spans on 4 levels, November 16, 2026, 01:00:00 to 01:24:35, America/Los_Angeles time.
release #482: 24 minutes 35 seconds, failed.
failed: release #482, Deploy, Staging, smoke tests.
succeeded: 29 spans.
Build: 12 minutes 41 seconds, from 01:00:15, succeeded. Longest inside: Windows, 11 minutes 31 seconds; in that, build, 5 minutes 30 seconds.
Test: 7 minutes 3 seconds, from 01:13:06, succeeded. Longest inside: Integration, 6 minutes 55 seconds; in that, integration tests, 6 minutes.
Deploy: 4 minutes 11 seconds, from 01:20:19, failed. Longest inside: Staging, 4 minutes 5 seconds; in that, deploy, 2 minutes 30 seconds.
Warning: left out 3 spans with no started_at: Docs, build, publish.
```

- **It's made from the plan, before anything is laid out,** so it describes the
  data, not the picture, and can't show that the picture is right. `--help` and
  the skill say so. It's the same at any size and however the chart is saved. It
  covers categories that a narrow picture has no room for. It also covers values
  that `--y-max` cuts off, and counts them.
- **It ends with the warnings known by then,** such as rows left out. Those that
  come up while drawing, such as shortened names, are about the picture, so with
  `--out` they go to stderr. Without it nothing is drawn, so there are none.
- **A span still going when the data ends counts up to there.** Spans are
  counted as drawn, so readings that repeat a state are one span. Where spans in
  a lane overlap, each counts in full, so they can add up to more than the time
  that passed.
- **Values are written as in a web page's
  [headings](../2026-12-28-html-charts/README.md#the-details),** in the chart's
  units and time zone, but with units in full, as a common screen reader voice
  says `4 d 8 h` as "four dee eight aitch". Lengths of time are rounded for
  reading, so `1 day 9 hours` may be up to half an hour off. Averages are
  rounded to three digits, such as 12,600.
- **Dates have a time if the data does,** to the minute, or to the second if the
  chart covers less than an hour: `November 7` or `November 7 14:30`, even where
  the axis's labels stop at the month. They have the year if the data covers
  more than one, and an offset in the hour that repeats when the clocks go back.

### In saved files

The first sentence is a short label, and the rest is a longer description, as
[the W3C advises](https://www.w3.org/WAI/tutorials/images/complex/) for charts:

| File | First sentence | The rest, ending with the same warnings |
|---|---|---|
| SVG | Its `aria-label`, with `role="img"` | Its `<desc>` |
| Markdown | The image's alt text, replacing today's | A list under the image, collapsed under "Description" |
| Web page | The chart's `aria-label` | As in Markdown |

- **A PNG gets nothing,** as few programs would read it. For a PNG in a report
  or a pull request, `--describe` prints text to put beside it, and its first
  sentence works as the alt text.
- **An SVG's label helps when it's opened by itself or pasted into a page.** In
  an `<img>`, Chrome ignores it, so the `<img>` still needs alt text.
- **An SVG hides the chart's own labels from screen readers.** Otherwise Chrome
  lists them after the description, one by one.
- **The label stays one sentence.** If a screen reader skips the `<desc>`, its
  listener still hears what the chart is, but not its values.
- **It isn't a `<title>`,** because browsers show a title as a tooltip wherever
  the pointer rests, over a web page's own details.
- **In Nushell, a chart kept in a variable and saved later gets it too,** as
  it's made from the plan.
- **Sharing a file shares its description,** which has values from the data, and
  can have some that the picture cuts off. `--help` says so.
- **Text from the data is escaped for each format,** so a name with quotes, tags
  or line breaks can't break the file.

### Elsewhere

- **In Nushell,** `--explain` returns a record, as today, and `--describe`
  returns text. Both work with `--out`.
- **When the terminal can't show images,** the error also suggests `--describe`.
- **The `wrote` line always lists the columns.** Today `--title` replaces them,
  because the line is also the Markdown file's alt text. That now comes from the
  description.
- **The agent skill** keeps `--out` alone as the normal way to make a chart,
  since it already prints the columns and the warnings. It suggests adding
  `--explain` when a pick looks wrong, or when the agent can't look at the
  image, and adding `--describe` when the chart is a PNG that others will read.

## What others do

- **Most blind readers want the data, not the author's view.** A
  [study of 30 blind and 90 sighted readers](https://vis.csail.mit.edu/pubs/vis-text-model/)
  sorted what descriptions say into four levels: how the chart is built, its
  statistics, its trends, and what it means in context. Blind readers ranked
  statistics and trends as the most useful, and 19 of the 30 said a description
  shouldn't hold the author's interpretation. We give the first two levels, and
  the third as numbers.
- **[Vega](https://vega.github.io/vega/docs/config/)** labels its SVGs for screen
  readers by default, as we would, but leaves describing the data to the author.
- **[BrailleR](https://search.r-project.org/CRAN/refmans/BrailleR/html/VI.html)**,
  an R package for blind users, prints a description of a ggplot2 chart
  in the console. It lists values only up to a threshold, which is 10 by
  default, like ours.

## Alternatives

- **One flag for both.** Agents need the warnings, types and reasons as fields.
  A person listening to the chart would have to sit through them.
- **Three flags,** with one for warnings alone. `--out` already prints warnings
  by themselves.
- **`--describe` with levels of detail.** The rule of ten decides that instead.
  We can add a flag if people ask for more or less.
- **Describing trends in words,** such as "rises steadily". Words need rules for
  what counts as steady or a spike, the rules will sometimes be wrong, and
  someone who can't see the chart can't catch the mistake. The averages give the
  trend as numbers instead. Nor do we add a percentage, such as "up 8%": in the
  [research's
  test](../../research/2027-01-01-describing-charts/README.md#trend-words),
  every agent got the trend right from the averages alone, though a listener,
  who can't look back at them, might still want one.
- **Another name.** Nushell's `describe` gives a value's type, and pandas'
  gives statistics. As a flag on a chart, `--describe` isn't confused with
  either.

## Costs

- **Every test that reads `--explain` changes,** along with 46 snapshots,
  so a mistake in the new JSON could hide among the expected changes. Nothing
  else in the repo reads it. As today, we don't promise to keep its shape.
- **SVGs grow.** For the 24 charts our fixtures draw without flags, the
  prototype's descriptions are 115 to 2,953 characters long, and half are under
  800.
- **Markdown files gain a line** that everyone sees: the collapsed
  "Description".

## Not known yet

- **Whether blind readers find it useful.** The
  [research](../../research/2027-01-01-describing-charts/README.md#summary) took
  their views from published studies, and tested the sentences on AI agents.
  Nobody has tried them with blind readers.
- **Whether other steps work as well as months.** The line charts tested cover two
  or three months. Joining short parts wasn't tested either.
- **How it sounds.** We've checked what Chrome passes to a screen reader, but
  haven't listened to one. The second pull request tries VoiceOver on an SVG
  and a Markdown file on GitHub.
- **Whether agents do better with it.** We'll have one chart real data with
  `--explain`, and read its session for where it was misled.

## Delivery

1. **The new `--explain`:** its JSON, every warning, errors, and `--out`. It
   fixes the missing warning. It has no `description` yet.
2. **`--describe`,** for all five charts, with the `description` field and the
   text in SVG and Markdown files. The web page gets it from whichever of this and
   the [web pages](../2026-12-28-html-charts/README.md) pull request comes second.

Later, if people ask: an environment variable that always prints descriptions
instead of drawing, and descriptions inside PNGs. Reading a web page's points
one by one with a screen reader belongs to the web pages pull request.

## Outcome

Accepted on 2026-12-30, after a review by three models that all advised keeping
two flags. These changes from the draft are now part of the text above:

- **Long lines get averages** in place of their first and last values.
- **Research comes before `--describe`,** to settle its sentences. It doesn't
  hold up the new `--explain`.
- **`--explain` keeps more:** a reason for each use of a column, the unit it's
  drawn in, every gap in a line, the names of what was left out, and, when it
  fails, the warnings and any file already written.
- **Descriptions have limits** for a whole chart, for states and for a flame
  chart's levels.
- **An SVG's own labels are hidden from screen readers.**

Changed on 2027-01-01, after
[the research](../../research/2027-01-01-describing-charts/README.md#summary), and
also part of the text above:

- **Averages are for about four calendar steps,** such as months, instead of five
  equal parts. A reader had to work out which days an equal part covered, and one
  could reverse a small change. The costs are that two months give only two
  numbers, and that uneven weekends can still hide a small change.
- **Each series starts with its average, and the highest comes first,** unless
  every series is listed. Nothing compared them before. They no longer follow
  the legend's order.
- **Units and months are in full.** They take up to 23% longer to hear.
- **At most 40 items are listed in a chart,** not 100, which took four minutes to
  hear.
- **Smaller choices:** averages to three digits; a lane's last state; a flame
  chart's states near the start; the lowest and highest after more than five
  listed values; and a short part at either end joining the one beside it.

The research also tried a percentage, such as "up 8%", and it wasn't added. Trend
words stay out.
