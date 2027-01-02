---
name: render-press
description: Plot data as an image with the `render` command, which picks the columns by itself. Use it for trends over time, amounts by category (such as runs by result), spans on a timeline, and where the time went in a run or trace. It draws line, bar, column, timeline and flame charts from CSV, JSON or JSON Lines. Don't use it for pie, scatter or histogram charts, flame graphs of sampled stacks without timestamps, diagrams such as Mermaid, or chart code in an app.
---

# Drawing charts with render

`render <chart>` reads a table, picks the columns to plot, and draws the chart.
`render <chart> --help` says how it picks them, and lists its flags, which
differ by chart, with examples.

| Chart | Draws | Such as |
|---|---|---|
| `render linechart` | Numbers over time, or over any sorted number, with one line per series | Daily users by platform, or latency by service |
| `render barchart` | Horizontal bars with room for category names | Runs by pipeline and result |
| `render columnchart` | Vertical bars for dates or short names | Daily run counts by result |
| `render timeline` | Spans of time in lanes: intervals with an end or a duration, or state changes that each last until the lane's next change. Not point events. | When each device was unavailable, or CI runs by pipeline, colored by result |
| `render flamechart` | Nested spans with a start and an end or a duration, each on the row below its parent | A pipeline run's stages, jobs and tasks, or a trace's spans |

## Steps

1. Put the data in CSV, a JSON array of records, or JSON Lines, in a file or
   on stdin, filtered to what the user asked about. A wide table, with a
   column for each series, works as it is; drop columns that aren't series,
   such as a total. Fix only what `render` can't: flatten nested records, and
   count raw events per hour or day for a line chart. For bars and columns,
   count events or sum measures by category and series first. Each combination
   needs one row; `render` won't summarize it for you. To count runs, use
   `select pipeline result | uniq --count | flatten` in Nushell, or
   `jq 'group_by(.pipeline, .result) | map({pipeline: .[0].pipeline, result: .[0].result, count: length})'`.
   Count by category alone when you don't need a breakdown. For example,
   count sensor readings by `entity_id` without grouping by each reading's `state`.
   `render` reads durations (`150ms`, `PT5M`, `00:01:30`), sizes (`12 MB`,
   `128Mi`), percents (`45%`) and comma-grouped numbers (`1,234`). It reads
   units and Unix times from names such as `took_ms`, `size_mb` and
   `created_at_ms`; don't convert them. If a reading is wrong, use `--type`,
   as in `--type at=unix,ping=duration,took=ms`.
   `render --help` lists the types. Timelines and flame charts also draw times
   counted from the start of a run, such as `start_ms` and `end_ms`, on an axis
   of durations, so don't add them to a date.
2. To give the user a chart, always write a file with `--out`, in a scratch
   folder such as `/tmp` unless the user asks to keep it. You can't see the
   terminal, so don't draw inline. To read stdin, leave out the file name; `-`
   doesn't mean stdin.

   ```sh
   render linechart --out /tmp/users.png users.csv
   # wrote /tmp/users.png (linechart: x=date, y=active_users, by=platform, 355 rows)
   jq '.runs' runs.json | render timeline --out /tmp/runs.png
   ```

   `--out` also writes `.svg`, or `.md` with a `.png` beside it, for reports.
3. Check the columns in the summary it prints. Make sure `y`
   has no unrelated numbers, such as codes or ports. If a pick looks wrong, or
   you can't look at the image, add `--explain` to the same command: it still
   writes the file, but prints JSON with why it picked each column, what it
   drew and left out, and its warnings. To fix a pick, drop
   or rename columns, or name them with the flags in `render <chart> --help`;
   don't pass flags for the columns it already picks. Once the columns are
   right, `--title` can say what the chart shows; `--out` then
   prints the title in place of the summary. `--x-title` renames the x axis,
   or leaves its title out with `--x-title ''`, and `--legend none` leaves
   out the legend. For lines, bars and columns, `--y-title` names the value
   axis, and `--y-min` and `--y-max` set its range, such as `--y-max 100%`
   for a percent column, and
   `--y-log` draws it on a log scale, for values that span powers of 10, such
   as latencies. In a line chart only, `--x-log` does the same for an x of
   numbers or durations. `--x` always names the categories of bars and columns.
4. If a warning or an error suggests a fix, such as a `--type`, check it
   against the data and rerun. Then look at the image if you can, give the
   user its path, and pass on the warnings that are left: they say what the
   chart left out, and what in the data could mislead.
5. Only if it helps, such as when you give the user a command to rerun: the
   same command without `--out` draws the chart inline in iTerm2, kitty or VS
   Code's terminal. In Nushell, with the module set up, the commands take a
   table from the pipeline instead of a file: `open users.csv | render linechart`.
   To write Nushell commands or scripts that return charts, read
   `render init --help`.

## Limits

- Only these five charts. For a pie, scatter or histogram chart, use
  another tool if you have one, or say that `render` can't draw it.
- Times can be ISO 8601 text, such as `2026-01-02T10:00:00Z` or `2026-01-02`,
  Nushell datetimes, or Unix times named like `ts_ms`. If most of the
  numbers are too small for dates after 2001, they're durations, with a warning.
  For Unix times with
  other names, give `--type at=unix` for seconds or `at=unix-ms` for
  milliseconds. A month alone, such as `2026-01`, is read as text, with no
  warning. That's fine as a category in input order; add a day (`2026-01-01`)
  to use a time axis.
- Times of day, such as `10:30`, are drawn on a clock axis with no date, so
  several days are drawn over each other, and a span from `23:50` to `00:10` is
  left out. If another column has the date, combine the two into one column
  first, as in `2026-01-02T10:30`. In a column not named like a time, such as
  `at`, `10:30` is text unless you give `--type at=datetime`. For durations,
  give `--type time=duration`. In a timeline or flame chart, if the table's
  first `start` has seconds and is under `01:00:00`, as in `00:01:30`, `start`
  and `end` are durations from the start of a recording, with a warning that
  gives a `--type` for either reading. An `end` of `24:00:00` or later makes them
  durations too, with no warning. Otherwise, as in `01:30` or `09:00:00`, they're
  times of day; for durations, give `--type start=duration,end=duration`.
- Times without an offset are drawn as written, so spans across a daylight
  saving change come out wrong. Keep offsets such as `Z` or `-07:00`: `render`
  draws those in the local time zone, the one `TZ` names or else the system's,
  so `TZ=UTC` gives UTC.
- Numbers named with a unit, such as `took_ms`, are durations or file sizes,
  so their range needs a unit too: `--y-max 2sec`. A bare `--y-max 2000` is
  for plain numbers.
- If the end of a name only looks like a unit, as in `bbox_h` for a height, give
  `--type bbox_h=number`.
- Bare size suffixes such as `1.5G` are decimal; GNU `du -h` uses binary units.
  Use bytes from `du -b` or `df -B1`, or typed sizes from Nushell's `ls` or `du`.
- If a value doesn't fit its column, such as `error` among numbers, `render`
  doesn't pick the column, and using it for numbers or times, as in
  `--y load`, is an error. Give the column's type, as in `--type load=number`,
  to leave out just those values. Empty cells, and words such as
  `unavailable`, are gaps.
- It draws at most 10 lines, 24 rows of timeline lanes and 64 rows of flame
  chart, and warns about what it left out. Filter or aggregate to show the
  rest.
- Bar and column charts draw at most 10 bars per category, counting measures
  and series. A bar chart keeps at most 24 categories; a column chart draws
  at most 100 bars total, fewer when they don't fit at two pixels per bar.
  Both keep the first categories in input order when they run out of room,
  then sort dates and numbers for display. Stacks aren't supported yet.
- Charts are still images: no hover, zoom or live updates.
- If `render` isn't installed, tell the user. It installs with
  `nix profile add github:maxburs/render-press`.
