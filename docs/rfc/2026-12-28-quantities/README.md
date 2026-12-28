# RFC: Quantities and units

**Status:** proposed

`render` draws four types of measure: plain numbers, percents, durations and
file sizes. What each means for a chart, such as which measures share a
panel, which unit its ticks use and whether it adds up, is written out for
each type across 13 files. A fifth, such as temperature, would have to be
added to all of them. And a unit `render` doesn't know is dropped, so in real
Home Assistant data a temperature in °F, a humidity in % and a power in W
share one panel.

This RFC proposes giving each measure a **quantity**, the thing it measures,
and a **unit**, held as data; then adding temperatures; then reading units
from a column that names them.

Accepting this RFC means:

1. **Values stay 64-bit floats,** in one base unit for each quantity, as
   today. `render` doesn't keep the width a value came in, such as `i16` or
   `f32`, and doesn't use big decimals.
2. **Each quantity decides, in one place,** which measures share a panel,
   how a range is given for them, which unit their ticks use, whether zero
   is on their axis, whether a log scale suits them, whether they add up
   and what messages call them. A unit is a row in a table: its names, its
   quantity, and how to convert it to the base unit.
3. **The first pull request changes nothing users see.** Charts, warnings,
   `--explain` and saved plans stay the same.
4. **Temperatures come second,** read from names such as `temp_c`, `tempF`
   and `temperature_2m (°C)`, and from `--type`. Their axis fits the data
   rather than starting at zero, they don't add up, and °C and °F in one
   chart share an axis in one unit. The same pull request reads a `%` in
   brackets at the end of a name, as in `humidity (%)`, as a percent.
5. **Units from a unit column come third,** such as Home Assistant's
   `unit_of_measurement`, including units `render` doesn't know, such as
   `W`. Units that convert to each other share a panel as they do in
   names; units that don't, such as `W` and `%`, never share one.
6. **The refactor comes after "Words from the glossary"** in the
   [backlog](../../backlog.md), so that it uses the new names and also
   covers the rule for what adds up that bar charts bring.

## Why

- **Real sensor data draws mixed units on one axis.**
  [`ha-sensors.json`](../../../tests/fixtures/derived/ha-sensors.json) is a
  week of four real Home Assistant sensors, with `state` beside
  `unit_of_measurement`. `render linechart` draws them as four lines of
  `state` in one panel that starts at 0: a battery at 42–45 %, a humidity at
  29–60 %, a power at 0 W and a temperature at 65–80 °F. `--explain` says
  `unit_of_measurement` was ignored, since it "doesn't split the lines
  further". Home Assistant's own
  [history graph](https://www.home-assistant.io/dashboards/history-graph/)
  puts entities in one graph only if they share a unit, and the
  [line chart prototype](../../research/2026-12-13-linechart-prototype/README.md#column-choice-on-real-data)
  found that a unit column "should split panels, not lines".
- **Weather data names its units.**
  [Open-Meteo](https://open-meteo.com/en/docs/historical-weather-api)'s CSV
  has the columns `temperature_2m (°C)`, `relative_humidity_2m (%)`,
  `surface_pressure (hPa)`, `wind_speed_10m (km/h)` and
  `precipitation (mm)`. `render` reads them all as plain numbers and splits
  panels by range alone, so temperature shares a panel with precipitation,
  and humidity with wind speed.
  [wttr.in](https://github.com/chubin/wttr.in)'s JSON has `tempC` beside
  `tempF`, and `FeelsLikeC` beside `FeelsLikeF`.
- **Adding a quantity means editing 13 files.** Outside the tests, the four
  types and their units are named about 175 times: in type detection,
  `--type`, picking, axes, ranges, panels, spans and drawing. Each new
  quantity would add a branch to most of them.
- **Percents are stored two ways.** Type detection gives a column the type
  percent, but a measure in a saved plan is a number with the unit `%`, and
  `Measure::kind` turns it back.
- **Units raise the question of how to store values:** in the width they
  came in, as Arrow does, in big decimals, or as today.

## What other tools do

| Tool | Values | Units | Which measures share an axis |
|---|---|---|---|
| [Kusto](https://learn.microsoft.com/en-us/kusto/query/scalar-data-types/) | `int`, `long`, `real`, a 128-bit `decimal`, `datetime` and `timespan` | None | All, unless [`ysplit`](https://learn.microsoft.com/en-us/kusto/query/render-operator) gives each its own axis or panel |
| [Grafana](https://grafana.com/docs/grafana/latest/panels-visualizations/configure-standard-options/) | Floats | A unit id for each field, from a [catalog](https://github.com/grafana/grafana/blob/main/packages/grafana-data/src/valueFormats/categories.ts) grouped by quantity: Time, Data, Temperature, Currency and more. `percent` is 0–100 and `percentunit` 0–1. Units "don't change the data, they just change how Grafana displays" it | [One axis for each unit](https://grafana.com/docs/grafana/latest/panels-visualizations/visualizations/time-series/): "Grafana assigns the left axis to the first unit and the right axis to the units that follow". Since units don't convert, °C and °F get an axis each. "By default, Grafana sets the range for the y-axis automatically based on the dataset" |
| [Vega-Lite](https://vega.github.io/vega-lite/docs/scale.html) | Floats | None; formats such as `%` | Layers share a scale unless [`resolve`](https://vega.github.io/vega-lite/docs/resolve.html) splits them. `zero` is on by default for quantitative x and y |
| [Arrow](https://arrow.apache.org/docs/format/Columnar.html) and [Polars](https://docs.pola.rs/user-guide/concepts/data-types-and-structures/) | Ints and floats of each width, decimals, and `Duration` and `Timestamp` in s, ms, µs or ns | None built in; Arrow's extension types can carry one in field metadata | Not a charting tool |
| [Prometheus](https://prometheus.io/docs/practices/naming/) | Floats | In the name, in base units: `_seconds`, `_bytes`, and `_ratio` for 0–1 | Left to the charting tool |
| [OpenTelemetry](https://opentelemetry.io/docs/specs/semconv/general/metrics/) | Ints or floats | A string, [UCUM](https://ucum.org/ucum) recommended: `s`, `By`, and `1` for a ratio | Left to the charting tool |
| [Pint](https://pint.readthedocs.io/en/stable/user/nonmult.html) and [uom](https://docs.rs/uom/latest/uom/) | Floats, or in uom any number type, converted to the base unit | Units as data, with their quantity | Not charting tools. Pint keeps `degC`, a reading, apart from `delta_degC`, a difference, and won't add two readings |
| [Home Assistant](https://developers.home-assistant.io/docs/core/entity/sensor/) | A state, with a `unit_of_measurement`, and a `device_class` that says what it measures, such as `temperature` | °C, °F or K for temperatures | One graph for each unit |

So:

- **The tools that only draw store floats.** Grafana and Vega-Lite keep
  neither widths nor decimals. Kusto, Arrow and Polars keep them because
  they compute with values.
- **Units are grouped by what they measure,** in Grafana's catalog, Pint,
  uom and Home Assistant.
- **A quantity alone isn't always enough.** A reading of 20 °C and a rise of
  20 °C are both temperatures, but only the reading has its zero at 0 °C,
  just as a datetime and a duration are both times. Pint tells them apart
  by unit, not by quantity.
- **Grafana and Home Assistant never put two units on one axis.** `render`
  already does for units that convert, such as `took_ms` beside `took_s`.

## Proposal

### How values are stored

Every value stays a 64-bit float: plain numbers and percents as written, so
45% is 45; durations in nanoseconds; sizes in bytes; datetimes in
microseconds since 1970. A float holds whole numbers exactly up to 2⁵³,
which is 104 days in nanoseconds, 9 PB in bytes, and dates up to the year
2255 in microseconds. Past that, it's off by at most one part in 10¹⁶, far
less than a pixel. Type detection already reads text exactly before
converting, and tick labels come from round numbers, not from the values.

The width a value came in, such as Nushell's `int` or an `f32`, isn't kept,
since it doesn't change the chart. Whether every value in a column was
whole is kept, as today: it tells counts, which add up, from other numbers.

### Quantities

A measure's type is a quantity, the same for every unit it may be written
in:

| Quantity | Base unit | Other units, such as |
|---|---|---|
| Number | none | none |
| Percent | `%` | none |
| Duration | ns | ms, s, min, h |
| Size | B | kB, MiB, GB |
| Temperature, from the second pull request | °C | °F, K |

Datetimes, bools, text, and the
[times with no date](../2026-12-21-data-types/README.md#outcome) that the
data types RFC adds, stay types of their own, not quantities. So a column's
type is a quantity, a datetime, a time with no date, a bool or text, and a
measure's type is always a quantity.

Each quantity says, in one place:

| Decision | Number | Percent | Duration and size | Temperature |
|---|---|---|---|---|
| Which measures share a panel | Those whose largest value is at least a tenth of the panel's largest; all of them with `--y-log`, or a `--y-max` for the quantity | Same | Same | All |
| A range, as `--y-max` takes it | `100` | `100%` | `2sec`, `10MB` | `30°C` |
| The unit on the axis | None | `%` | Chosen from the largest value; with `--y-log`, each tick in the unit that suits it, such as `100 ms` and `1 s` | The one most of the panel's measures are in, or on a tie the first measure's |
| Zero on the axis | Yes, unless a range is given | Same | Same | In a bar chart, as for numbers. In a line chart, only if a range takes it in: the axis fits the data |
| With `--y-log` | A log scale | A log scale | A log scale | Stays linear |
| Lines ordered by their totals | Only whole numbers, none negative | No | Yes | No |
| Stacked, or a pie, as the [bar chart RFC](../2026-12-21-bar-and-pie-charts/README.md#picking-columns) decides | Unless named like a rate, ratio, average, percentile, minimum or maximum | No | Same as numbers | No |
| What messages call it | numbers | percents | durations, file sizes | temperatures |

Charts ask the quantity what it allows, such as whether it adds up, rather
than listing types.

### Units

A unit is a row in one table: the names it's read by, its quantity, and the
factor and offset that convert it to the base unit, as base = value ×
factor + offset. °F has a factor of 5/9 and an offset of −160/9. `Scale`,
which `--type` and names already read units with, becomes that table, so
`ms`, `took_ms` and `--type took=ms` keep finding the same unit. Percent is
the quantity of the unit `%`, which is what a saved plan already stores. A
temperature difference can later be a unit with no offset, as Pint's
`delta_degC` is, without changing the table. The type in today's code
named `Quantity`, which holds a flag's value such as `--y-max 2sec` in its
base unit, is renamed `Amount`, so the word means one thing.

### In the plan

A saved plan keeps each measure's type and its axis's unit as today, with
its points in that unit: a percent is still `"kind": "number", "unit": "%"`,
and `took_ms` beside `wait_s` is `"kind": "duration", "unit": "s"`, with
500 ms saved as 0.5. A temperature is saved as `"kind": "temperature"`, with
its axis's unit, such as `"unit": "°F"`. The ranges a plan saves stay in the
base unit, so `--y-max 3sec` is saved as 3,000,000,000 ns, with one slot for
each quantity and one for a bare 0, under today's names. The second pull
request adds one for temperatures. New fields have defaults and are left out when empty, so
plans saved earlier still draw, as
`plans_saved_before_the_options_still_draw` in `tests/draw.rs` checks, and
the refactor saves the same plans as before. Plans saved by a newer
`render` needn't draw in an older one. The key stays `kind` unless "Words
from the glossary" renames it.

### Pull request 1: the refactor

Replaces the four types with quantities and the list of units with the
table, and moves each decision above into the quantity. It changes no
chart, warning, `--explain` line or saved plan, just as the
[picking columns RFC](../2026-12-22-picking-columns/README.md) changed
none. `tests/unchanged.rs` and the pictures check it.

### Pull request 2: temperatures

A number is a temperature if:

- **Its name ends in a temperature's unit:** `°C`, `°F`, `°K`, `degC`,
  `degF`, `degK`, `celsius`, `fahrenheit` or `kelvin`, after a separator
  or in brackets, as in `temperature_2m (°C)` or `water_degF`.
- **Or its name has a temperature word and ends in `C`, `F` or `K`:** a
  word such as `temp`, `temperature`, `dew_point`, `feels_like`,
  `heat_index` or `wind_chill`, in any case or separator, as in `temp_c`,
  `tempF`, `FeelsLikeC` and `cpu_temp_k`. After any other word, a final `C`,
  `F` or `K` means too many other things, and stays a number.
- **Or `--type` says so:** `--type temp=°C`, `=°F` or `=K`, or by name, as
  in `=degC` or `=celsius`. It reads numbers, and text such as `21.5 °C`,
  as `--type temp=number` does today.

But a name that also has a word such as `delta`, `diff`, `difference`,
`change` or `rise`, as in `temp_rise_c`, stays a number unless `--type`
says otherwise, since converting a difference with the offset would get it
wrong.

`--explain` says `temp_c: temperature (°C, from its name)`, as it does for
`took_ms`. Then, from the table above:

- **All temperatures share one panel,** whatever their range. °C and °F
  share an axis in the unit most of the panel's measures are in, or on a
  tie the unit of the measure whose column comes first, never one chosen
  from the computer's settings.
- **The axis fits the data,** ending on round ticks, so 65–80 °F is drawn
  from about 60 to 85, not from 0. `--y-min 0°F` puts zero back, and so
  does a bare `--y-min 0`, which today sets the minimum of every type that
  has no value of its own, and means 0 in the axis's unit. 0 °C is a mark on a scale, not an absence of
  temperature, so drawing from it would only flatten the line.
- **Temperatures don't add up,** so stacks and pies of them fail with the
  reason, and lines of them aren't ordered by their totals. Plain bars of
  them run from 0 in the axis's unit, so a bar chart's temperature axis
  takes in 0, unlike a line chart's, and a value below 0 is a bar below
  it. Otherwise a bar would run from wherever the fitted axis happened to
  end, and its length would mean nothing. A range such as
  `--y-min 10°C` still leaves zero out, and the bars then run from the end
  of the axis nearest zero, as the bar chart RFC has bars of any type do.
- **With `--y-log`, a temperature panel stays linear,** as a bool's does,
  since a log scale of °C would leave out every frost. A chart of only
  temperatures and bools warns that `--y-log` matches no panel, with a
  reason that names temperatures, as today's names bools.

This pull request also reads a `%` in brackets at the end of a name, such
as Open-Meteo's `relative_humidity_2m (%)`, as a percent from 0 to 100, as
`--type relative_humidity_2m=percent` reads it. Names haven't given
percents before, since a `cpu_pct` may run from 0 to 1, but `(%)` leaves no
doubt.

For example, from wttr.in:

```
time,tempC,tempF,humidity,pressure
2026-12-20T00:00,8,47,62,1001
2026-12-20T03:00,7,45,70,1002
2026-12-20T06:00,6,43,81,1002
```

Today, `render linechart` splits this by range alone into three panels,
each from 0: `pressure`; `tempF` with `humidity`; and `tempC`. After this
pull request, `tempC` and `tempF` share one panel, on a °C axis since it's
a tie and `tempC` comes first, fitting them from about 6 to 9. `humidity`
and `pressure` are still numbers, in panels of their own, since 1002 is
more than 10 times 81.

From Open-Meteo, the temperature and the humidity each get a panel. The
pressure, wind speed and precipitation, in units `render` doesn't know,
are still split by range alone.

### Pull request 3: units from a unit column

A text column named like a **unit column**, such as `unit`, `units`,
`unit_of_measurement`, `uom` or `UnitName`, or ending in `_unit`, gives
the unit of the table's one measure, such as Home Assistant's `state`, for
each series whose rows all have the same text in it. Beside more than one
measure it can't say which it belongs to, so it's ignored, as today. A
measure's quantity can then differ from one series to the next:

- **A known unit gives the series its quantity,** as a unit in the
  measure's name would: `°F` is a temperature, `%` a percent and `ms` a
  duration. Series in units that convert share panels as measures named
  with them do, so `ms` can share an axis with `s`, and `°F` with `°C`.
  A temperature axis then takes the unit most of its series are in, or on
  a tie the unit of the series whose first row comes first.
- **Any other text is a unit `render` doesn't know,** such as `W` or `hPa`.
  Its series are numbers in that unit. They share a panel, by the numbers'
  rule, only with series in the same unit, and the panel's title gives the
  unit.
- **So `ha-sensors.json` draws three panels:** the battery and humidity in
  %, the power in W, and the temperature in °F.
- **A series with more than one unit** is drawn as numbers, with a warning
  that names the series and its units. The other series still take their
  units from the column.
- **`--type` wins over a unit column,** and a unit column over a unit in
  the measure's name, with a warning if they disagree.

`--explain` lists the unit column as picked. `--unit` names one, and
`--unit none` turns it off. Each of a saved plan's `lines`, one for each
series of a measure, gains its own quantity and unit, since a measure can
now have several.

### Order

| Backlog item | Why it's here |
|---|---|
| Times with no date | Next already. It changes type detection, as the refactor does, and waits for nothing |
| Bar and column charts, #10 | Brings the rule for what adds up, which the refactor moves into the quantity |
| Words from the glossary | Renames `Kind`, for what a column holds, to a type. Both touch the same matches, so the refactor goes second and writes the new names once, rather than leaving fresh code for the rename |
| **Quantities and units** | This RFC's first pull request |
| **Temperatures** | Needs the refactor |
| **Units from a unit column** | Needs temperatures, for Home Assistant's °F |

Stacked bars, areas and pies don't wait for the refactor: they use the rule
#10 brings. If they merge before the refactor, it moves their rule into the
quantity; if after, they ask the quantity.

### Against the principles

| Principle | How this RFC fits |
|---|---|
| [Surface anything odd](../../principles.md#surface-anything-odd) | A series with more than one unit is drawn as numbers, with a warning |
| [Draw the table as it is](../../principles.md#draw-the-table-as-it-is) | °F converts to °C to share an axis, as `took_ms` and `took_s` already do. The values are the same; only the unit they're shown in changes |
| [Take a value's meaning from the data, not the computer](../../principles.md#take-a-values-meaning-from-the-data-not-the-computer) | The unit of a temperature axis comes from the data, never the locale |
| [Choose for the user](../../principles.md#choose-for-the-user) | Temperatures and unit columns are found without flags |
| [Read values however tools write them](../../principles.md#read-values-however-tools-write-them) | `temp_c`, `tempF`, `(°C)`, `(%)` and a unit column, each from a real source |
| [Pick the likeliest and say so](../../principles.md#when-a-value-or-unit-has-several-likely-meanings-pick-the-likeliest-and-say-so) | After a temperature word, a final `C` or `F` has one likely meaning, as the `ms` in `took_ms` does, so it gets no warning. A `temp_f` that's a temporary file's size is rare |
| [Show what was chosen](../../principles.md#show-what-was-chosen) | `--explain` gives each temperature's unit and where it came from, and the axis title shows the unit |
| [Say exactly what to change](../../principles.md#say-exactly-what-to-change) | `--type temp=number` undoes a temperature, and `--unit none` a unit column |
| [Cite prior art](../../principles.md#how-we-decide-cite-prior-art) | Units as data with a quantity follow Grafana, Pint and uom. Converting units to share an axis departs from Grafana and Home Assistant, as `render` already does for durations. Fitting a temperature axis to its data follows Grafana and departs from Vega-Lite's `zero` |

Only pull requests 2 and 3 change what users see, and only for
temperatures, names that end in `(%)`, and tables with a unit column.

## Room for later

- **More quantities,** each with a real example: power and energy, such as
  Home Assistant's W and kWh; mass; speed; pressure; rates such as bytes a
  second; and money, with each currency on an axis of its own. They're in
  the [ideas](../../ideas.md#inputs).
- **Temperature differences,** such as `temp_rise_c`, which the second
  pull request leaves as numbers. Later they can be a unit with no offset,
  as Pint's `delta_degC` is.
- **Ratios from 0 to 1,** such as `cpu_ratio`, or a `cpu_pct` of 0.45, as
  a percent's other unit, like Grafana's `percentunit`.
- **Temperatures written as text,** such as `21.5 °C`, read without
  `--type`, once there's a real example.
- **Units in brackets that `render` doesn't know,** such as
  `surface_pressure (hPa)`, as a unit column's are.
- **Open-Meteo's `hourly_units`,** which gives units in an object beside
  the values rather than in the table.
- **Datetimes finer than a microsecond,** stored as an origin and offsets
  from it, if a trace needs them.

## Alternatives

- **Big decimals,** with a crate such as `rust_decimal`. Exact, but slower
  and a new dependency, for precision a chart can't show. None of the tools
  above that only draw uses them.
- **The width a value came in, with its unit,** as Arrow and Polars keep
  it. They compute with values; `render` only draws them. Whether a column
  is whole numbers is the one fact about width that changes a chart, and
  it's kept.
- **Exponent vectors,** as uom and QUDT have, so that W is J/s. They tell
  apart what charts don't need to, and miss what they do: torque and energy
  share one, and so do a temperature and a temperature difference. A list of
  named quantities is shorter, and its names can go in messages.
- **One axis for each unit, as Grafana does,** even for °C beside °F. Two
  near-identical lines on two scales are harder to compare, and `render`
  already shares an axis between units that convert.
- **A fifth type, without the refactor.** Temperature alone would add
  branches to most of the 13 files, and every later quantity the same
  again.
- **UCUM strings as units,** as OpenTelemetry recommends. Parsing UCUM
  takes a grammar, and `render` needs only names to read and a factor to
  convert; it can add `By` and `1` as names if a real example needs them.

## Costs

- **The refactor touches about 175 places in 13 files,** without changing
  what's drawn. Most are matches on the four types.
- **Names that end in `C` or `F`** could be read wrongly, as in a `temp_f`
  that's a temporary file's size. That's rare, so, as with `took_ms`, it
  gets no warning: `--explain` shows the reading, and
  `--type temp_f=filesize` corrects it.
- **More panels.** `ha-sensors.json` goes from one panel to three.
- **A new column role** for units, with its flag, in picking and in the
  plan.

## Outcome

To be written when the RFC is decided.
