# Bugs

What's wrong with `render` today, as far as we know, including problems that
come from a terminal. Add a bug here if you find one and don't fix it right
away, with an example and the cause if you know it. Take it out in the change
that fixes it. Features we might build are in the [ideas](./ideas.md).

## Can mislead

These come up in ordinary data. Most important first.

- **Numbered devices can share one lane,** as if they were one device. In a
  table of `time`, `device` and `state` where `device` is 1, 2 or 3, each device
  gets its own lane only if all three have a row at some time, as when they're
  all read at once. If only two ever do, one has two rows at once, or each stays
  in a state of its own, a warning counts the rows left out, and usually
  suggests `--by device`. If none do, or they're always in the same state when
  they do, there's no warning. `--by device` always gives each its own lane.
- **States less than a pixel apart can hide each other,** with no warning. Where
  several are too short to have a pixel each, a timeline shows a failure if
  there is one, or else the latest. In
  [ha-states.json](../tests/fixtures/derived/ha-states.json), which covers a
  week, `binary_sensor.problem_1` switches between `on` and `unavailable` so
  often that over 50 of its `on` states don't show at the default width. A
  shorter time range shows more of them.
- **A number with few values, such as a 0/1 flag, can split one device's
  timeline into lanes,** with no warning, as if 0 and 1 were two devices. It can
  also be picked instead of a `device` that comes after it in the table. It
  happens when rows that share a time always differ in that column, even if only
  two rows do. To fix it, give `--by` the right column or, for a single lane,
  one with the same value in every row.
- **Monthly and yearly dates are drawn as steps,** with no warning. A line
  chart of `2024-01-01`, `2024-02-01` and so on should have sloped lines, as a
  daily one does, but months and years differ in length, so `grid_step` finds
  the dates irregular. `--explain` says so, in `spacing` and `drawn_as`.
- **Months, such as `2026-01`, are read as text,** so a line chart of monthly
  totals is drawn by row number, with no warning.
- **Emoji, Japanese and Arabic are drawn as empty boxes** in the terminal and in
  PNGs, with no warning. So is any other character that `render`'s built-in
  font, Inter, doesn't have, as `select_fallback` in `src/kit/scene/font.rs`
  never offers another font. `東京都` becomes three identical boxes, so it
  looks the same as `大阪府`. SVG files use the reader's fonts, so they can show
  these characters, but `render` leaves only a box's width for each. Japanese
  is about 1.5 times as wide, so labels may overlap or be cut off. An
  [RFC](./rfc/2027-01-02-missing-characters/README.md) proposes a fix.

## Rare or minor

- `--explain` misses warnings that only come up while drawing, as it doesn't
  lay out the chart. A column chart of 70 steps with long names warns "some
  category labels repeat after shortening" with `--out`, but not with
  `--explain`.
- **`24:00` isn't read as a time,** though timetables use it for an end at
  midnight. A timeline with one in `end` fails, unless another column has the
  lengths. With `--type end=datetime`, `render` leaves out that row. One
  `24:00:00` makes the starts and ends durations, as `25:00:00` does, so a
  timeline draws them as hours from 0, with no warning.
- **Some offsets into a recording are drawn as times of day,** with no warning:
  those with only one colon, as in `01:30`; those in a column named `time` or
  `timestamp`; and those of a clip that starts an hour or more into a recording,
  as in `01:10:00`. A `--type` for each column fixes it, such as
  `--type start=duration,end=duration`. Of 38 public CSVs of recordings, 5 write
  their `start` and `end` with one colon.
- **One Unix time among offsets stretches the axis to decades,** with no
  warning, as in a `start_ms` of 0, 7, 8 and 1767225600000. Most of the numbers
  say they're offsets, so the last one is read as 56 years.
- An axis longer than a day shows only clock times if the times have no date.
  A job that starts at `09:00` and takes `10d` gets an axis labeled `00:00`
  throughout.
- When `render` picks among several columns of dates, it doesn't prefer
  `createdAt` or `Start Time`, as it does `created_at` and `start_time`, so it
  may draw from another column. `10:30` in them is read as a time of day.
- With an end and a length but no start, as in `job,ended_at,took`, a timeline
  starts its spans at the end, with no warning. If the ends have no date,
  that's an error.
- **A timeline can warn that it left out states when nothing's missing.** If a
  log writes the old and the new state of each change, as two rows with one
  time, the old states are counted, though each is drawn up to that time.
- **A row that isn't drawn can decide a timeline's colors.** If no column is
  named like a state, the first column of text or bools that differs within a
  lane colors the bars, even if it only differs in a row with no time. A later
  column with the real states is then ignored.
- **Flags that take several columns can't name one with a comma in its name,**
  such as `cpu, user`, though `render` can pick it by itself. If two columns
  have the same name, flags only find the first. So a `--y` or `--by` that a
  warning suggests can fail.
- **A flame chart can nest by names instead of IDs.** In a table with both
  `parent_name` and `parent_id`, it uses whichever comes first. If that's
  `parent_name`, and two spans share a name, as when two `test` steps each have a
  `setup`, children can go under the wrong one. A warning says that names
  repeat. `--id id --parent parent_id` fixes it.
- **A flame chart doesn't recognize `span_id` with `parent_id`** as a pair, or
  `trace.span_id` with `trace.parent_id`, which Honeycomb uses. It fails with
  "nothing to nest the spans by", and needs `--id` and `--parent`.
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
- Text in an SVG file can be cut off if the reader's default sans-serif font is
  wide, such as DejaVu Sans on some Linux systems. `render` places text by the
  widths of Inter, its built-in font, but the file asks for `sans-serif`. In
  Chrome with DejaVu Sans, 11 of 31 test charts had a problem at 300 pixels
  wide, 13 at 400, and 1 at 600, 800 (the default) and 1,200. Nearly always,
  the end of a warning was cut off. Helvetica, Roboto, Noto Sans and a font with Arial's widths
  caused none. Setting each text's `textLength` to its width in Inter, with
  `lengthAdjust="spacingAndGlyphs"`, fixed every chart in Chrome, but librsvg,
  which some Linux programs use to show SVGs, ignores both. Don't set them on
  text with characters Inter doesn't have, or it would be squeezed or stretched
  to the width of its boxes.
