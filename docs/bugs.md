# Bugs

What's wrong with `render` today, as far as we know, including problems that
come from a terminal. Add a bug here if you find one and don't fix it right
away, with an example and the cause if you know it. Take it out in the change
that fixes it. Features we might build are in the [ideas](./ideas.md).

## Can mislead

These come up in ordinary data. Most important first.

- **A timeline of state changes can drop rows with no warning.** If several
  rows in a lane have the same time, only the last is drawn. This is likely
  when no column is picked for the lanes, as every row then shares one. For
  example, if `device` is a number in a table of `time`, `device` and `state`,
  devices that report at the same time overwrite each other. `--by device`
  gives each its own lane.
- **A state shorter than a pixel can vanish from a timeline.** Its bar is
  widened to a pixel, but the next bar starts where the state really ended, and
  is painted over it. In a timeline of
  [ha-sensors.json](../tests/fixtures/derived/ha-sensors.json), which covers a
  week, `sensor.power_1` looks like one long `(none)`, though it reads `0.0`
  three times, for up to 15 seconds. A brief outage would vanish the same way.
- **Numbers that aren't Unix times are drawn in 1970,** with no warning, if
  their column is named like one. A `ts_ms` that counts from when a device
  started, such as 3932, is drawn on 1 January 1970. `--type ts_ms=ms` draws it
  as a duration. In a
  [survey](./research/2026-12-28-starts-and-ends-in-traces/README.md#1-unix-times-without-a-marker)
  of public CSV files, 150 of the 205 GitHub accounts with columns like this had
  something other than Unix times in them.
- **Placeholder dates are drawn as real ones.** Docker writes
  `0001-01-01T00:00:00Z` as the end of a container that's still running, so a
  timeline leaves out its row, with a warning that it ends before it starts. If
  the start is that too, the axis runs from year 1, with no warning, and the
  other bars are too thin to see. An end of `9999-12-31` stretches the axis to
  that year, also with no warning.
- **`completionTime` isn't read as an end,** nor is `endtime` as one word. In a
  table of `startTime`, `completionTime` and `status`, as Kubernetes jobs have, a
  timeline draws each status until it changes, not each job until it ended, with
  no warning. `--end completionTime` fixes it.
- **Months, such as `2026-01`, are read as text,** so a line chart of monthly
  totals is drawn by row number, with no warning.
- **Offsets into a recording are drawn as times of day.** A video chapter with
  a `start` of `00:01:30` is drawn just after midnight on a clock axis. Nothing
  warns that it may be a duration, because a timeline can't start a span at one
  yet. Of 38 public CSVs of recordings, 31 draw this way.

## Rare or minor

- `--explain` misses warnings that only come up while drawing, as it doesn't
  lay out the chart. A column chart of 70 steps with long names warns "some
  category labels repeat after shortening" with `--out`, but not with
  `--explain`.
- **`24:00` isn't read as a time,** though timetables use it for an end at
  midnight. A timeline with one in `end` fails, unless another column has the
  lengths. With `--type end=datetime`, it leaves out the row. One `24:00:00`
  makes the whole column durations, as `25:00:00` does.
- An axis longer than a day shows only clock times if the times have no date.
  A job that starts at `09:00` and takes `10d` gets an axis labeled `00:00`
  throughout.
- When `render` picks among several columns of dates, it doesn't prefer
  `createdAt` or `Start Time`, as it does `created_at` and `start_time`, so it
  may draw from another column. `10:30` in them is read as a time of day.
- With an end and a length but no start, as in `job,ended_at,took`, a timeline
  starts its spans at the end, with no warning. If the ends have no date,
  that's an error.
- **File sizes can't be a line chart's x.** In a benchmark table such as
  `bs,iops`, with block sizes from `4K` to `1M`, `bs` is drawn by row as a
  second measure, in its own panel, and `--x bs` fails: `--x bs is a filesize
  column, not a datetime, number, percent or duration`. `--type bs=number`
  draws `iops` against `bs`.
- A line chart with series tells measures that share a panel apart by their
  dashes, but has only 4, so a fifth measure looks like the first, and lone
  points, drawn as dots, have no dash at all. `--y-log`, or a `--y-max`, puts
  every measure of a kind in one panel, which makes this more likely.
- Numbers too far apart for a 64-bit float, such as −1e308 and 1e308 in one
  column, overflow their axis's scale: a line chart draws the line, but no
  ticks on that axis.
- **Different values can be drawn as one,** if they're too close for a 64-bit
  float, or for the whole microseconds that times are kept in. Three rows at
  `2026-12-20T10:00:00.000000100Z`, `…300Z` and `…900Z` are drawn at one
  place, with a warning that they "have the same time". 9007199254740992 and
  …993 are drawn as equal, with no warning. The
  [exact numbers RFC](./rfc/2027-01-01-value-formats/README.md) will fix both.
- A tiny duration such as `--y-min 1e-323ns` becomes 0 in a panel in seconds,
  as a float can't hold it once converted.
- An option's value that starts with a dash, as in `--title '-5%'`, fails with
  a tip that doesn't work. `--title='-5%'` works.
- A SIGTERM while `render` asks the terminal for its colors leaves the
  terminal in raw mode. Ctrl-C is fine: it arrives as a key, and is handled.
- In iTerm2 on AC power, a chart's colors look a little different from the
  same palette colors in text: iTerm2 converts images from sRGB to the
  display's colors, but draws text and backgrounds without converting them.
  On a MacBook's P3 screen, a red, `#be5c5d`, showed as `#b16160` in a chart.
  On battery they matched, probably because iTerm2 turns its GPU renderer off
  there unless set otherwise.
- A line chart with series starts its dashes again in each panel, so its legend
  can show measures from two panels with the same dash. For
  [drawbridges.csv](../tests/fixtures/seattle/drawbridges.csv), `entityid` and
  `minutesopen` both get a solid line.
- A line chart plots an ID column as a measure if it doesn't recognize the
  name, such as `entityid` or `row_guid`. It knows names like `id`,
  `entity_id` and `entityId`. Matching every name that ends in `id` would also
  match `paid` and `humid`.
- When a timeline lane has more spans at once than rows, some share a row, as
  the chart warns. If those start close together, the states written in them
  are drawn over each other. Only the top one's should show.
- Long names can look the same in the legend of a narrow chart, as each is
  shortened in the middle without checking the others. In a bar chart 240 CSS
  pixels wide, two series whose long names differed only in the middle were
  shortened to the same text.
- A long legend squashes the plot in a narrow chart. With 10 lines named like
  `test · feature/export · succeeded · pull_request`, a chart 420 CSS pixels
  wide has a legend about 160 high and a plot 60 high.
- In 8 of [1,327 terminal themes](./research/2026-12-27-more-colors-from-the-palette/README.md),
  a chart can use a color that isn't the hue it should be. If a normal color has
  under 3:1 contrast, `pick` takes the bright one, but some themes keep other
  colors there. In iTerm2's Solarized Light, yellow and green both turn gray, so
  a good state looks gray, and a chart with five lines switches to Tableau 10
  because the two grays are too close. Changing the normal color's lightness
  instead would keep its hue.
- White labels on green bars are hard to read in VS Code's dark theme. On its
  green, `#0dbc79`, white has a contrast of 2.5:1, where WCAG asks for 4.5:1,
  and dark text would have 6.7:1. `text_on` picks white for any color below a
  set brightness, instead of comparing the two contrasts.
