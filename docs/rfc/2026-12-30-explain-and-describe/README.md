# RFC: `--explain` for agents and `--describe` for people

**Status:** proposed, 2026-12-30.

`--explain` prints which columns a chart picked and why, as JSON. An agent also
needs to know what went wrong while drawing, which `--explain` can miss. And
someone who can't see the chart needs something else: what the data shows. This
RFC gives each its own flag, and puts the description in saved files too.

Accepting this RFC means:

1. **`--explain` reports everything `render` decided and every warning,** as
   JSON, including warnings that only come up while drawing. It works with
   `--out`. Errors are in the JSON too, unless `render` can't read the flags.
2. **`--describe` says what the chart shows, in plain sentences.** It gives
   numbers, with no colors, reasons for picking columns, or opinions. It
   doesn't describe trends either, though blind readers find that useful.
3. **When a series, lane or state has ten items or fewer, it lists each one.**
   Otherwise it summarizes them, by the first, last, lowest and highest, or by
   counts and totals.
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
  "description": "Line chart of active_users by date, Sep 1 to Nov 29, 2026, with 4 lines by platform.\ndesktop: starts at 5,809, …",
  "warnings": [],
  "info": [],
  "columns": [
    {"name": "date", "type": "datetime", "use": ["x"], "why": "a datetime named like a time"},
    {"name": "platform", "type": "string", "use": ["by"], "why": "text that splits the lines"},
    {"name": "active_users", "type": "number", "use": ["y"], "why": "from --y"},
    {"name": "release", "type": "number", "use": [], "why": "not needed"}
  ],
  "rows": 355,
  "panels": [["active_users"]],
  "spacing": "every 1 day",
  "gaps": 5,
  "drawn_as": "lines"
}
```

- **The first six fields are the same whatever the chart.** `wrote` is empty
  without `--out`. The rest depend on the chart, and are left out when they
  don't apply, such as `time_zone`, which this example doesn't have. `panels`
  has the measures drawn in each panel, `spacing` is the usual step between
  points, `gaps` is how often a line breaks, and `drawn_as` says whether
  they're lines or dots.
- **`use` names the flags that set it,** so an agent that disagrees with
  `"use": ["by"]` knows to pass `--by`. It's a list because a column can be used
  twice, as in `--name step --color step`, and is empty for a column that isn't
  used.
- **`type` includes the unit and where it came from,** as today: `duration (s,
  from its name)`. It's text, like `why`, because an agent reads it rather than
  computing with it.
- **`warnings` has all of them,** so they aren't repeated on stderr or in
  `description`. Without `--out`, `render` lays out the chart as it would for a
  file, but skips making the image. A chart drawn in a narrower terminal can
  have others.
- **`info` is what `--verbose` prints,** except for the ignored columns, which
  are in `columns`.
- **Counts that wouldn't change what an agent does are dropped,** such as each
  line's `segments` and `dots`, or a timeline's rows in each lane.

If the chart can't be made or saved, such as with `--y users` when no column has
that name, the exit code is 1, as today, and stdout has:

```json
{
  "chart": "linechart",
  "wrote": [],
  "warnings": [],
  "error": "no column named 'users'",
  "help": "columns: date (datetime), platform (string), release (number), active_users (number)"
}
```

stderr has the same text as today. In Nushell, the module raises that as an
error, also as today, so this JSON is for whoever runs the program itself. If
`render` can't read the flags, as with an unknown one, the error is only text.

### `--describe`

```sh
render linechart users.csv --y active_users --describe
```

```
Line chart of active_users by date, Sep 1 to Nov 29, 2026, with 4 lines by platform.
desktop: starts at 5,809, ends at 4,146. Lowest 3,804 on Nov 7, highest 6,454 on Nov 10. 1 gap.
mobile: starts at 7,846, ends at 10,557. Lowest 7,015 on Oct 7, highest 11,543 on Nov 28. 1 gap.
tablet: starts at 1,167, ends at 1,642. Lowest 977 on Oct 7, highest 1,654 on Nov 28. 2 gaps.
web: starts at 13,604, ends at 11,706. Lowest 9,299 on Sep 5, highest 15,044 on Nov 24. 1 gap.
```

The first sentence says what the chart is, starting with its `--title` if it
has one. Then there's a line for each thing drawn:

| Chart | A line for each | Which says |
|---|---|---|
| Line, bar, column | Series, for each measure | First and last value, lowest and highest, and how often a line breaks. Without the first and last if the categories are names, which have no order |
| Timeline | Lane | How many spans it has and how long they add up to, for each state if there are any, and the longest span |
| Flame chart | Top span, or if there's only one, that and the spans directly inside it | How long it took and its state, then the longest span inside it, the longest inside that, and so on. Lines at the end give the spans in each state |

**If a series, lane or state has ten items or fewer, each one is listed.** A bar
chart of eight endpoints gives all eight values, not only the lowest and
highest. A lane of three spans gives each: "off from Jan 4 16:00 to Jan 9 06:34;
unavailable from Jan 9 06:34 to Jan 9 07:21; off from Jan 9 07:21, still going".
A flame chart gives at most ten spans a line of their own, the longest ones, and
follows each at most ten levels down. If it reaches either limit, it says how
many more spans there are. The other charts already limit what they draw, to 10
lines or 24 rows of lanes, so every line and lane drawn gets a mention, and a
warning names those that weren't, as in "left out 2 lines: host-c, host-g".

A timeline of 1,479 bridge openings in Seattle, with two of its seven lanes:

```
Timeline, Jul 1 00:31 to Jul 31 23:39, 2025, with 7 lanes by entityname.
Fremont: 481 spans, 1 d 9 h in all. Longest: 11 min, from Jul 21 11:02.
University: 284 spans, 1 d 8 h in all. Longest: 12 h 25 min, from Jul 14 20:50.
…
```

And a flame chart of a pipeline run:

```
Flame chart of 33 spans on 4 levels, Nov 16, 2026, 01:00:00 to 01:24:35.
release #482: 24 min 35 s, failed.
Build: 12 min 41 s, from 01:00:15, succeeded. Longest inside: Windows, 11 min 31 s; in that, build, 5 min 30 s.
Test: 7 min 3 s, from 01:13:06, succeeded. Longest inside: Integration, 6 min 55 s; in that, integration tests, 6 min.
Deploy: 4 min 11 s, from 01:20:19, failed. Longest inside: Staging, 4 min 5 s; in that, deploy, 2 min 30 s.
failed: release #482, Deploy, Staging, smoke tests.
succeeded: 29 spans.
Warning: left out 3 spans with no started_at: Docs, build, publish.
```

- **It's made from the plan, before anything is laid out,** so it describes the
  data, not the picture. It's the same at any size and however the chart is
  saved. It covers categories that a narrow picture has no room for, and values
  that `--y-max` cuts off, and says how many were cut off.
- **It ends with the warnings known by then,** such as rows left out. Those that
  come up while drawing, such as shortened names, are about the picture, so with
  `--out` they go to stderr. Without it nothing is drawn, so there are none.
- **A span still going when the data ends counts up to there.** Spans are
  counted as drawn, so readings that repeat a state are one span. Where spans in
  a lane overlap, each counts in full, so they can add up to more than the time
  that passed.
- **Values are written as in a web page's
  [headings](../2026-12-28-html-charts/README.md#the-details),** in the chart's
  units and time zone, and dates as on its axis: `Nov 7`.

### In saved files

The first sentence is a short label, and the rest is a longer description, as
[the W3C advises](https://www.w3.org/WAI/tutorials/images/complex/) for charts:

| File | First sentence | The rest, with any warnings |
|---|---|---|
| SVG | Its `aria-label`, with `role="img"` | Its `<desc>` |
| Markdown | The image's alt text, replacing today's | A list under the image, collapsed under "Description" |
| Web page | The chart's `aria-label` | As in Markdown |

- **A PNG gets nothing,** as few programs would read it. `--describe` prints
  text to paste as its alt text.
- **An SVG's label helps when it's opened by itself or pasted into a page.** In
  an `<img>`, Chrome ignores it, so the `<img>` still needs alt text.
- **Chrome still lists the chart's own labels after the description,** one by
  one, as it does today.
- **It isn't a `<title>`,** because browsers show a title as a tooltip wherever
  the pointer rests, over a web page's own details.
- **In Nushell, a chart kept in a variable and saved later gets it too,** as
  it's made from the plan.
- **Sharing a file shares its description,** which has exact values, and can
  have some that the picture cuts off. `--help` says so.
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
  image.

## What others do

- **Most blind readers want the data, not the author's view.** A
  [study of 30 blind and 90 sighted readers](https://vis.csail.mit.edu/pubs/vis-text-model/)
  sorted what descriptions say into four levels: how the chart is built, its
  statistics, its trends, and what it means in context. Blind readers ranked
  statistics and trends as the most useful, and 19 of the 30 said a description
  shouldn't hold the author's interpretation. We give the first two levels.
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
- **Describing trends in words,** such as "rises steadily". Leaving these out is
  the main compromise here, since the first, last, lowest and highest values
  often can't show a trend. But words need rules for what counts as steady or a
  spike, the rules will sometimes be wrong, and someone who can't see the chart
  can't catch the mistake.
- **Another name.** Nushell's `describe` gives a value's type, and pandas'
  gives statistics. As a flag on a chart, `--describe` isn't confused with
  either.

## Costs

- **Every test that reads `--explain` changes,** along with 46 snapshots,
  so a mistake in the new JSON could hide among the expected changes. Nothing
  else in the repo reads it. As today, we don't promise to keep its shape.
- **SVGs grow.** The descriptions of the 13 charts we tried were 187 to 1,467
  characters long.
- **Markdown files gain a line** that everyone sees: the collapsed
  "Description".

## Not known yet

- **How it sounds.** We've checked what Chrome passes to a screen reader, but
  haven't listened to one. The second pull request tries VoiceOver on an SVG
  and a Markdown file on GitHub. If it skips an SVG's `<desc>`, the whole
  description goes in the label instead. If the chart's own labels are a
  nuisance after it, we'll hide them from screen readers.
- **Whether agents do better with it.** We'll have one chart real data with
  `--explain`, and read its session for where it was misled.

## Delivery

1. **The new `--explain`:** its JSON, every warning, errors, and `--out`. It
   fixes the missing warning. It has no `description` yet.
2. **`--describe`,** for all five charts, with the `description` field and the
   text in SVG and Markdown files. The web page gets it from whichever of this
   and the [web pages](../2026-12-28-html-charts/README.md) pull request comes
   second.

Later, if people ask: an environment variable that always prints descriptions
instead of drawing, and descriptions inside PNGs. Reading a web page's points
one by one with a screen reader belongs to the web pages pull request.
