# Bugs

What's wrong with `render` today, as far as we know, including problems that
come from a terminal. Add a bug here if you find one and don't fix it right
away, with an example and the cause if you know it. Take it out in the change
that fixes it. Features we might build are in the [ideas](./ideas.md).

## Can mislead

These come up in ordinary data. Most important first.

- **A line chart doesn't warn when rows in one series share an x.** It draws
  those rows as dots and breaks the line around them, so in hourly data, two
  rows for 04:00 leave a break from 03:00 to 05:00 that looks like missing
  data. If every x repeats, as when a table mixes two sensors, there are only
  dots. The dots are intended, and the
  [area charts RFC](./rfc/2026-12-22-area-and-scatter-charts/README.md) keeps
  them, but
  [odd data should be pointed out](./principles.md#surface-anything-odd): a
  warning could count the rows and suggest combining them or, if a column
  tells them apart, passing it to `--by`. The dots come from `split_line` in
  `src/plan/xy.rs`.
- **A time axis that crosses midnight doesn't say which day is which.** When
  it covers 2 days or less, its ticks show only clock times, unless every time
  is a date with no time of day. So two days of jobs are labeled 00:00, 06:00,
  12:00, 18:00, 00:00, 06:00 and so on, with no dates. The first tick of each
  day could show the date. Every chart with a time axis does this:
  `time_format` in `src/plan/times.rs` picks one format for all the ticks.
- **The automatic `--by` can pick a column of numbers with a few words in
  it,** such as a sensor's `state` with `unavailable`, splitting the chart
  into many lines. It warns, but shouldn't pick that column at all. "Malformed
  data and names" in the [backlog](./backlog.md) should fix this, by reading
  such a column as numbers with gaps.

## Rare or minor

- A line chart with series tells measures that share a panel apart by their
  dashes, but has only 4, so a fifth measure looks like the first, and lone
  points, drawn as dots, have no dash at all. `--y-log`, or `--y-max` with a
  plain number, puts every column of numbers in one panel, which makes this
  more likely.
- Numbers too far apart for a 64-bit float, such as −1e308 and 1e308 in one
  column, overflow their axis's scale: a line chart draws the line, but no
  ticks on that axis.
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
