# RFC: `--explain` for agents and `--describe` for people

**Status:** accepted, 2026-12-30. See [Outcome](#outcome).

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
   series of more than ten values, averages over five equal parts show the
   trend, without a word such as "rising".
3. **When a series, lane or state has ten items or fewer, it lists each one,**
   unless the chart would list more than 100. Otherwise it summarizes them, by
   averages, the lowest and the highest, or by counts and totals.
   [Research](#not-known-yet) will settle the exact sentences before
   `--describe` is built.
4. **Every saved SVG, Markdown file and web page carries the description,**
   with no flag. In Markdown and web pages, everyone sees a collapsed
   "Description" under the chart. PNGs carry nothing.
5. **The shape of `--explain`'s JSON changes,** so anything that reads today's
   breaks.

It was tried with a throwaway script that wrote descriptions from the plans of
our fixtures. The descriptions below are its output.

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
  "description": "Line chart of active_users by date, Sep 1 to Nov 29, 2026, with 4 lines by platform.\nAverages are for five equal parts of that time, in order.\ndesktop: averages 5,365, …",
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
Line chart of active_users by date, Sep 1 to Nov 29, 2026, with 4 lines by platform.
Averages are for five equal parts of that time, in order.
desktop: averages 5,365, 5,272, 5,356, 5,378 and 5,253. Lowest 3,804 on Nov 7, highest 6,454 on Nov 10. 1 gap.
mobile: averages 8,305, 8,823, 8,981, 9,628 and 10,208. Lowest 7,015 on Oct 7, highest 11,543 on Nov 28. 1 gap.
tablet: averages 1,252, 1,276, 1,276, 1,324 and 1,378. Lowest 977 on Oct 7, highest 1,654 on Nov 28. 2 gaps.
web: averages 12,112, 12,248, 12,782, 12,927 and 13,114. Lowest 9,299 on Sep 5, highest 15,044 on Nov 24. 1 gap.
```

The first sentence says what the chart is, starting with its `--title` if it
has one, and names the time zone if its times have one. Then there's a line for
each thing drawn:

| Chart | A line for each | Which says |
|---|---|---|
| Line, bar, column | Series, for each measure | Averages over five equal parts of the x axis as drawn, so on a log scale with `--x-log`, in order; the lowest and highest; and how many gaps a line has. No averages if the categories are names, which have no order |
| Timeline | Lane | How many spans it has and how long they add up to, for each state if there are any, and the longest span |
| Flame chart | Top span, or if there's only one, that and the spans directly inside it | How long it took and its state, then the longest span inside it, the longest inside that, and so on. Lines at the end give the spans in each state |

**Averages show a trend that single values can hide.** The first draft gave the
first and last values. Web's are 13,604 and 11,706, a fall of 14%, but the first
is a Tuesday and the last a Sunday. Its averages rise by 8%, from 12,112 to
13,114. Each average is of the points in that part, and a part with none says
"none".

**If a series, lane or state has ten items or fewer, each one is listed.** A bar
chart of eight endpoints gives all eight values, not only the lowest and
highest. A lane of three spans gives each: "off from Jan 4 16:00 to Jan 9 06:34;
unavailable from Jan 9 06:34 to Jan 9 07:21; off from Jan 9 07:21, still going".

**There are limits for the whole chart too,** as a screen reader may read a
file's description from start to end, with no way to skip ahead:

- If a chart would list more than 100 items, everything in it is summarized.
- A lane or flame chart names at most ten states, those that take the longest,
  and gives a count and total for the rest.
- A flame chart gives at most ten spans a line of their own, the longest ones,
  and follows each at most three levels down.

Whenever it stops short, it says how much is left. The other charts already
limit what they draw, to 10 lines or 24 rows of lanes, so every line and lane
drawn gets a mention, and a warning counts those that weren't.

A timeline of 1,479 bridge openings in Seattle, with two of its seven lanes:

```
Timeline, Jul 1 00:31 to Jul 31 23:39, 2025, with 7 lanes by entityname.
Fremont: 481 spans, 1 d 9 h in all. Longest: 11 min, from Jul 21 11:02.
University: 284 spans, 1 d 8 h in all. Longest: 12 h 25 min, from Jul 14 20:50.
…
```

And a flame chart of a pipeline run:

```
Flame chart of 33 spans on 4 levels, Nov 16, 2026, 01:00:00 to 01:24:35, America/Los_Angeles time.
release #482: 24 min 35 s, failed.
Build: 12 min 41 s, from 01:00:15, succeeded. Longest inside: Windows, 11 min 31 s; in that, build, 5 min 30 s.
Test: 7 min 3 s, from 01:13:06, succeeded. Longest inside: Integration, 6 min 55 s; in that, integration tests, 6 min.
Deploy: 4 min 11 s, from 01:20:19, failed. Longest inside: Staging, 4 min 5 s; in that, deploy, 2 min 30 s.
failed: release #482, Deploy, Staging, smoke tests.
succeeded: 29 spans.
Warning: left out 3 spans with no started_at: Docs, build, publish.
```

- **It's made from the plan, before anything is laid out,** so it describes the
  data, not the picture, and can't show that the picture is right. `--help` and
  the skill say so. It's the same at any size and however the chart is saved. It
  covers categories that a narrow picture has no room for, and values that
  `--y-max` cuts off, and says how many were cut off.
- **It ends with the warnings known by then,** such as rows left out. Those that
  come up while drawing, such as shortened names, are about the picture, so with
  `--out` they go to stderr. Without it nothing is drawn, so there are none.
- **A span still going when the data ends counts up to there.** Spans are
  counted as drawn, so readings that repeat a state are one span. Where spans in
  a lane overlap, each counts in full, so they can add up to more than the time
  that passed.
- **Values are written as in a web page's
  [headings](../2026-12-28-html-charts/README.md#the-details),** in the chart's
  units and time zone. They're rounded for reading, so `1 d 9 h` may be up to
  half an hour off.
- **Dates are as precise as the data,** such as `Nov 7` or `Nov 7 14:30`, even
  where the axis's labels stop at the month. They have the year if the data
  covers more than one, and an offset in the hour that repeats when the clocks
  go back.

### In saved files

The first sentence is a short label, and the rest is a longer description, as
[the W3C advises](https://www.w3.org/WAI/tutorials/images/complex/) for charts:

| File | First sentence | The rest, with any warnings |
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
  trend as numbers instead.
- **Another name.** Nushell's `describe` gives a value's type, and pandas'
  gives statistics. As a flag on a chart, `--describe` isn't confused with
  either.

## Costs

- **Every test that reads `--explain` changes,** along with 46 snapshots,
  so a mistake in the new JSON could hide among the expected changes. Nothing
  else in the repo reads it. As today, we don't promise to keep its shape.
- **SVGs grow.** For the 24 charts our fixtures draw without flags, the
  descriptions were 98 to 2,090 characters long, and half were under 650.
- **Markdown files gain a line** that everyone sees: the collapsed
  "Description".

## Not known yet

- **Which sentences work best.** Averages over five parts are where we start,
  not a tested answer. Before `--describe` is built, research will look at how
  other tools and guidelines describe each kind of chart, and try a few
  versions: each is given, without the chart, to agents that answer questions
  about the data, to see which leads to the most right answers. It will also
  check whether parts that split weeks unevenly mislead: web's are 18 days each.
  Agents can't stand in for blind readers, whose views the research takes from
  published studies.
- **How it sounds.** We've checked what Chrome passes to a screen reader, but
  haven't listened to one. The second pull request tries VoiceOver on an SVG
  and a Markdown file on GitHub.
- **Whether agents do better with it.** We'll have one chart real data with
  `--explain`, and read its session for where it was misled.

## Delivery

1. **The new `--explain`:** its JSON, every warning, errors, and `--out`. It
   fixes the missing warning. It has no `description` yet.
2. **`--describe`,** after the research, for all five charts, with the
   `description` field and the text in SVG and Markdown files. The web page gets
   it from whichever of this and the
   [web pages](../2026-12-28-html-charts/README.md) pull request comes second.

Later, if people ask: an environment variable that always prints descriptions
instead of drawing, and descriptions inside PNGs. Reading a web page's points
one by one with a screen reader belongs to the web pages pull request.

## Outcome

Accepted on 2026-12-30, after a review by three models that all advised keeping
two flags. These changes from the draft are now part of the text above:

- **Long lines get averages** in place of their first and last values.
- **Research comes before `--describe`,** to settle its sentences. It doesn't
  hold up the new `--explain`. If it disagrees with something decided here, that
  comes back for a decision.
- **`--explain` keeps more:** a reason for each use of a column, the unit it's
  drawn in, every gap in a line, the names of what was left out, and, when it
  fails, the warnings and any file already written.
- **Descriptions have limits** for a whole chart, for states and for a flame
  chart's levels.
- **An SVG's own labels are hidden from screen readers.**
