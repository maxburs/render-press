# RFC: Quantities and units

**Status:** accepted 2026-12-28. See [Outcome](#outcome). The
[exact numbers RFC](../2027-01-01-value-formats/README.md) replaced its first
decision on 2027-01-01.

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
   today, except that temperatures keep the unit they were written in until
   an axis in another unit needs them. `render` doesn't keep the width a
   value came in, such as `i16` or `f32`, and doesn't use big decimals.
2. **Each quantity decides, in one place,** which measures share a panel,
   how a range is given for them, which unit their ticks use, whether zero
   is on their axis, whether a log scale suits them, whether they add up in
   stacks and pies, and what messages call them. A unit is a row in a
   table: its names, its quantity, and how to convert it to the base unit.
3. **The first pull request changes nothing users see.** Charts, warnings,
   `--explain` and saved plans stay the same.
4. **Temperatures come second,** read from names such as `temp_c`, `tempF`,
   `maxtempC` and `temperature_2m (°C)`, and from `--type`. A `temperature`
   with no unit stays a number. Their axis takes in zero, as numbers' does,
   they don't add up, and °C and °F in one chart share an axis in one unit.
   The same pull request reads a `%` in brackets at the end of a name, as in
   `humidity (%)`, as a percent.
5. **Units from a unit column come third,** such as Home Assistant's
   `unit_of_measurement`, MIMIC's `valueuom` or AirNow's `PM25_Unit`,
   found by its name and, for a name that ends in `unit` or `units`, by
   holding units `render` recognises. They include units `render` can't
   convert, such as `W`, which the same pull request also reads in
   brackets, as in `(hPa)`. Units that convert to each other share a panel
   as they do in names; units that don't, such as `W` and `%`, never share
   one.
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
  types and their units are named about 200 times: in type detection,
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
| [Arrow](https://arrow.apache.org/docs/format/Columnar.html) and [Polars](https://docs.pola.rs/user-guide/concepts/data-types-and-structures/) | Ints and floats of each width, decimals, and durations and datetimes in ms, µs or ns, or in Arrow also s | None built in; Arrow's extension types can carry one in field metadata | Not a charting tool |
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

*Correction, 2027-01-01:* that's far less than a pixel only on an axis that
starts near 0. On one that covers a short range far from it, such as a few
nanoseconds of Unix time, different values can be drawn at one place. The
[exact numbers RFC](../2027-01-01-value-formats/README.md) replaces the first
decision above, and what this section says about floats, and counts datetimes
in nanoseconds.

The width a value came in, such as Nushell's `int` or an `f32`, isn't kept,
since it doesn't change the chart. Whether every value in a column was
whole is kept, as today: it tells counts, which add up, from other numbers.

Temperatures are the exception to one base unit. Converting °F to °C can't
be exact in floats: 48.2 °F is 9.000000000000004 °C. So a temperature keeps
the unit it was written in, and is converted only when it shares an axis in
another unit. 70 °F on a °F axis is drawn, and saved, as 70.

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

Datetimes, bools and text stay types of their own, not quantities, and so
do the
[times with no date](../2026-12-21-data-types/README.md#outcome) that the
data types RFC adds, which are datetimes with a mark. So a measure's type is
a quantity or a bool.

Each quantity says, in one place:

| Decision | Number | Percent | Duration and size | Temperature |
|---|---|---|---|---|
| Which measures share a panel | Those whose largest absolute value is at least a tenth of the panel's largest, and any that are all zero; all of them with `--y-log`, or a `--y-max` for the quantity | Same | Same | All |
| A range, as `--y-max` takes it | `100` | `100%` | `2sec`, `10MB` | `30°C`, `30C`, `30degC`, `300kelvin` |
| The unit on the axis | None | `%` | Chosen from the largest value; with `--y-log`, each tick in the unit that suits it, such as `100 ms` and `1 s` | The one most of the panel's measures are in, or on a tie the first measure's |
| Zero on the axis | Yes, unless a range is given | Same | Same | Same, as 0 in the axis's unit |
| With `--y-log` | A log scale | A log scale | A log scale | Stays linear |
| Which lines are kept when there are more than 10 | The largest by total, if all are whole numbers and none negative; else the first 10 | The first 10 | The largest by total | The first 10 |
| Stacked, or a pie, as the [bar chart RFC](../2026-12-21-bar-and-pie-charts/README.md#picking-columns) decides | Unless named like a rate, ratio, average, percentile, minimum or maximum | No | Same as numbers | No |
| What messages call it | numbers | percents | durations, file sizes | temperatures |

Charts ask the quantity what it allows, such as whether it adds up, rather
than listing types.

### Units

A unit is a row in one table: the names it's read by, its quantity, and how
to convert it to the base unit. Units that only multiply keep today's
`Scale`, a power of ten times a whole number, which keeps 0.067 s at
exactly 67,000,000 ns, where a float factor would give
67,000,000.00000001. A temperature also has a fraction and an offset: °F is
°C × 9/5 + 32. `Scale`, which `--type` and names already read units with,
becomes that table, so `ms`, `took_ms` and `--type took=ms` keep finding the
same unit. Percent is the quantity of the unit `%`, which is what a saved
plan already stores. A temperature difference can later be a unit with no
offset, as Pint's `delta_degC` is, without changing the table. The type in
today's code named `Quantity`, which holds a flag's value such as
`--y-max 2sec` in its base unit, is renamed `Amount`, so the word means one
thing.

### In the plan

A saved plan keeps each measure's type and its axis's unit as today, with
its points in that unit: a percent is still `"kind": "number", "unit": "%"`,
and `took_ms` beside `wait_s` is `"kind": "duration", "unit": "s"`, with
500 ms saved as 0.5. A temperature is saved as `"kind": "temperature"`, with
its axis's unit, such as `"unit": "°F"`. The ranges a plan saves stay in the
base unit, so `--y-max 3sec` is saved as 3,000,000,000 ns, with one slot for
each quantity and one for a bare 0, under today's names. The second pull
request adds one for temperatures, in °C. New fields have defaults and are
left out when empty, so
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

- **Its name ends in a temperature's unit:** `°C`, `°F`, `degC`, `degF`,
  `degK`, `celsius`, `fahrenheit` or `kelvin`, after a separator or in
  brackets, as in `temperature_2m (°C)` or `water_degF`.
- **Or its name has a temperature word and ends in `C`, `F` or `K`:** a
  word such as `temp`, `temperature`, `dew_point`, `feels_like`,
  `heat_index` or `wind_chill`, or one that ends in `temp`, such as the
  `maxtemp` in wttr.in's `maxtempC`. It can be in any case, after any
  separator or in brackets, as in `temp_c`, `tempF`, `FeelsLikeC`,
  `cpu_temp_k` and `Temperature (C)`. After any other word, a final `C`,
  `F` or `K` means too many other things, and stays a number.
- **Or `--type` says so:** `--type temp=°C`, `=°F`, `=C`, `=F` or `=K`, or
  by name, as in `=degC` or `=celsius`. It reads numbers, and text such as
  `21.5 °C`, as `--type temp=number` does today. A cell that gives its own
  unit, such as `68 °F`, keeps it.

A name with a temperature word but no unit, such as `temperature`, stays a
number, since it could be in °C or °F. So does a name that also has a word
for a difference, such as `delta`, `diff`, `difference`, `change`, `rise`,
`drop`, `fall`, `anomaly`, `deviation`, `std`, `range`, `error`, `rate` or
`per`, as in `temp_rise_c` or `temp_anomaly_f`, since converting a
difference with the offset would get it wrong. And so does a name with
`color`, such as `color_temp_kelvin`, a light's color rather than its
heat. `--type` can still make any of them a temperature.

Kelvin is written `kelvin` or `degK` in cells and ranges, not `K`, which
already means thousands there: `--y-max 300K` is 300 kB, and
`--type x=number` reads `295K` as 295,000. A `K` gives kelvin only at the
end of a name, after a temperature word, and in `--type temp=K`.

`--explain` says `temp_c: temperature (°C, from its name)`, as it does for
`took_ms`. Then, from the table above:

- **All temperatures share one panel,** whatever their range. °C and °F
  share an axis in the unit most of the panel's measures are in, or on a
  tie the unit of the measure whose column comes first, never one chosen
  from the computer's settings.
- **Zero is on the axis, as for numbers,** as 0 in the axis's unit, so
  65–80 °F is drawn from 0 °F. A range in another unit, such as
  `--y-min 10°C` on a °F axis, is converted to the axis's unit, and a bare
  `--y-min 0`, which today sets the minimum of every type that has no value
  of its own, means 0 in the axis's unit: 0 °F, not 32 °F. A bare range,
  such as `--y-max 85`, no longer reaches a temperature; it warns and
  suggests `--y-max 85°F`, as `--y-max 800` on `cpu_ms` suggests `800ms`
  today. An axis that fits the data is in the [ideas](../../ideas.md#chart-types).
- **Temperatures don't add up.** Stacks of them are drawn with a warning
  that they don't add up, as the
  [bar chart RFC](../2026-12-21-bar-and-pie-charts/README.md) and the
  [area chart RFC](../2026-12-22-area-and-scatter-charts/README.md) do for
  measures that don't. Pies of them fail with the reason, and when there
  are more than 10 lines, the first 10 are kept rather than the largest.
- **With `--y-log`, a temperature panel stays linear,** as a bool's does.
  0 °C and 0 °F are marks on a scale, so ratios between temperatures mean
  nothing, and readings at or below zero couldn't be drawn. A chart of only
  temperatures and bools warns that `--y-log` matches no panel, with a
  reason that names temperatures, as today's names bools.
- **A temperature can still be x,** as a sorted `tempC` is picked today,
  and either axis of a scatter chart.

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
a tie and `tempC` comes first, drawn from 0 to about 10. `humidity`
and `pressure` are still numbers, in panels of their own, since 1002 is
more than 10 times 81.

From Open-Meteo, the temperature and the humidity each get a panel. The
pressure, wind speed and precipitation, in units `render` can't convert,
are still split by range alone, until the third pull request.

### Pull request 3: units from a unit column

A **unit column** is a text column whose name says it holds units. Real ones
go by many names: of 130 found in the
[research on units in data](../../research/2026-12-28-units-in-data/README.md),
only 44 were named `unit`, `units`, `unit_of_measurement` or `uom`, while
122 had `unit` or `uom` somewhere in the name. And some columns named
`unit` hold no units at all, such as systemd's services, or the sensor
names beside Nushell's `sys temp`. So `render` splits a column's name into
words, at separators and changes of case and in any case, and looks at how
it ends, even if the ending is glued to the word before, as in `valueuom`:

- **A name that ends in `uom` or in a phrase such as `unit of measure`** is
  a unit column, as in `uom`, MIMIC's `valueuom`, Home Assistant's
  `unit_of_measurement`, EPA's `Units of Measure` and SDMX's
  `UNIT_MEASURE`. The phrases are `unit of measure`,
  `unit of measurement`, either with `units`, `unit measure` and
  `measure unit`, and `code`, `name` or `text` can follow any of them.
- **A name that ends in `unit` or `units`** is one only if more than half
  of its different values, not counting empty cells, are units `render`
  recognises, as in `unit`, `Units`, Azure's `UnitName`, Google
  Benchmark's `time_unit` and AirNow's `PM25_Unit`. A `name`, `code`,
  `symbol`, `desc` or `text` can follow, as in the Water Quality Portal's
  `MeasureUnitCode`.
- **No other name is,** including those where `unit` comes before the last
  word, such as `unit_price`, `units_sold`, `unit_id` and SDMX's
  `UNIT_MULT`. A multiplier, such as `UNIT_MULT` or Statistics Canada's
  `SCALAR_FACTOR`, is never applied.

The units `render` recognises are more than the ones it converts. As well
as durations, sizes, percents and temperatures, in symbols or words, such as
`ms`, `Bytes`, `Percent`, `°F`, `degC`, `deg C`, `Cel` and
`Degrees Fahrenheit`, they include common units it draws as plain numbers,
such as `W`, `kWh`, `V`, `hPa`, `km/h`, `mm`, `ppm`, `µg/m³` and `mg/dL`,
in the spellings data uses for them, such as AirNow's `UG/M3`. Case
counts otherwise, since `m` and `M` differ, so a `unit` column of sexes
fails: of `M` and `F`, only `F` is a unit. In a unit column, a bare `C` or
`F` is a temperature, as in Tasmota's `TempUnit`, since every unit column
in the research that held them meant one, though elsewhere they're grades,
sexes and elements. Once a column passes, any text in it is a unit,
recognised or not.

A unit column named after a measure, such as `PM25_Unit` beside `PM25`, or
`weight_unit` beside `weight`, gives that measure's units. Any other gives
the units of the table's one measure, such as Home Assistant's `state`;
beside several measures it can't say which it belongs to, so it's ignored,
and `--explain` says why. A unit column is never used to split lines, as
`unit` is today in `time,value,unit,entity`, where it comes before
`entity` and tells the rows apart.

Units are given for each series, from its rows that have one. A measure's
quantity can then differ from one series to the next:

- **A unit `render` converts gives the series its quantity,** as a unit in
  the measure's name would: `°F` is a temperature, `%` a percent and `ms` a
  duration. Series in units that convert share panels as measures named
  with them do, so `ms` can share an axis with `s`, and `°F` with `°C`.
  A temperature axis then takes the unit most of its series are in, or on
  a tie the unit of the series whose first row comes first.
- **Any other unit is one `render` can't convert,** such as `W` or `hPa`.
  Its series are numbers in that unit. They share a panel, by the numbers'
  rule, only with series in the same unit, and the panel's title gives the
  unit.
- **A word for a difference in the series' name** keeps it a number, even
  in a temperature's unit, as in a temperature's name: FAOSTAT's
  `Temperature change` is in `°C`, but converting it with the offset would
  get it wrong.
- **So `ha-sensors.json` draws three panels:** the battery and humidity in
  %, the power in W, and the temperature in °F.
- **A series with more than one unit** is converted row by row if its units
  convert to each other, as `ms` and `s` do. If they don't, it's left out,
  with a warning that names the series and its units. The other series
  still take their units from the column.
- **`--type` wins over a unit column,** and a unit column over a unit in
  the measure's name, with a warning if they disagree.

The same pull request reads any recognised unit in round or square brackets
at the end of a name, as the second reads `(°C)` and `(%)`. So Open-Meteo's
`surface_pressure (hPa)`, `wind_speed_10m (km/h)` and `precipitation (mm)`
each get a panel of their own, and brackets that hold something else, such
as HWiNFO's `[Yes/No]`, are left alone.

Since one measure's series can now be in different panels, a panel holds
lines rather than measures. Units are read before lines are left out for
`--y-log` or cut to 10, so those rules see each line's quantity.
`--explain` lists the unit column as picked. `--unit` names one, and
`--unit none` turns it off. Each of a saved plan's `lines`, one for each
series of a measure, gains its own quantity and unit.

### Order

| Backlog item | Why it's here |
|---|---|
| Times with no date | Next in the types track, and waits for nothing. It changes type detection, as the refactor does, so the refactor builds on it |
| Bar and column charts, #10 | Brings the rule for what adds up, which the refactor moves into the quantity |
| Words from the glossary | Renames `Kind`, for what a column holds, to a type. Both touch the same matches, so the refactor goes second and writes the new names once, rather than leaving fresh code for the rename |
| Offsets and ticks | Already ahead in the types track. It changes how durations are read and ticked, so the refactor moves its rules into the duration quantity once, rather than it being written twice |
| **Quantities and units** | This RFC's first pull request. Like the glossary's words, it takes both tracks, since it changes type detection and every chart |
| **Temperatures** | Needs the refactor. Types track |
| **Units from a unit column** | Needs temperatures, for Home Assistant's °F. Types track |

Stacked bars, area charts, stacked areas, scatter charts and pies don't
wait for the refactor: they use the rule #10 brings. If they merge before
the refactor, it moves their rule into the quantity; if after, they ask the
quantity. Less common formats doesn't wait for it either: if it merges
first, the refactor covers what it adds.

### Against the principles

| Principle | How this RFC fits |
|---|---|
| [Surface anything odd](../../principles.md#surface-anything-odd) | A series in units that don't convert to each other is left out, with a warning that names them. A unit column beside several measures is ignored, and `--explain` says why |
| [Draw the table as it is](../../principles.md#draw-the-table-as-it-is) | °F converts to °C to share an axis, as `took_ms` and `took_s` already do. The values are the same; only the unit they're shown in changes |
| [Take a value's meaning from the data, not the computer](../../principles.md#take-a-values-meaning-from-the-data-not-the-computer) | The unit of a temperature axis comes from the data, never the locale |
| [Choose for the user](../../principles.md#choose-for-the-user) | Temperatures and unit columns are found without flags |
| [Read values however tools write them](../../principles.md#read-values-however-tools-write-them) | `temp_c`, `tempF`, `(°C)`, `(%)`, `(hPa)`, and unit columns named as 122 of 130 real ones were, from `uom` to `PM25_Unit`, each from a real source |
| [Pick the likeliest and say so](../../principles.md#when-a-value-or-unit-has-several-likely-meanings-pick-the-likeliest-and-say-so) | After a temperature word, a final `C`, `F` or `K` has one likely meaning, as the `ms` in `took_ms` does, so it gets no warning. A `temp_f` that's a temporary file's size is rare. A `temperature` with no unit has two likely meanings, so it stays a number. A column named `unit` must hold units, since in systemd's output it holds services, and a `C` or `F` in it is a temperature |
| [Show what was chosen](../../principles.md#show-what-was-chosen) | `--explain` gives each temperature's unit and where it came from, and the axis title shows the unit |
| [Say exactly what to change](../../principles.md#say-exactly-what-to-change) | `--type temp=number` undoes a temperature, and `--unit none` a unit column. A bare range that no longer reaches a temperature suggests the range with its unit |
| [Cite prior art](../../principles.md#how-we-decide-cite-prior-art) | Units as data with a quantity follow Grafana, Pint and uom. Converting units to share an axis departs from Grafana and Home Assistant, as `render` already does for durations. Taking in zero follows Vega-Lite's `zero` and departs from Grafana, which fits the axis to the data |

Only pull requests 2 and 3 change what users see, and only for
temperatures, names that end in a unit in brackets, such as `(%)` or `(hPa)`,
and tables with a unit column.

## Room for later

- **More quantities,** each with a real example: power and energy, such as
  Home Assistant's W and kWh; mass; speed; pressure; rates such as bytes a
  second; and money, with each currency on an axis of its own. They're in
  the [ideas](../../ideas.md#inputs).
- **Temperature differences,** such as `temp_rise_c`, which the second
  pull request leaves as numbers. Later they can be a unit with no offset,
  as Pint's `delta_degC` is. Home Assistant marks them with the
  `device_class` `temperature_delta`, in the same units as readings, so a
  unit column alone can't tell them apart; reading `device_class` could.
- **An axis that fits temperatures,** rather than taking in zero, as
  Grafana's does. It's in the [ideas](../../ideas.md#chart-types).
- **Ratios from 0 to 1,** such as `cpu_ratio`, or a `cpu_pct` of 0.45, as
  a percent's other unit, like Grafana's `percentunit`.
- **Temperatures written as text,** such as `21.5 °C`, read without
  `--type`, once there's a real example.
- **Multipliers in a column of their own,** such as SDMX's `UNIT_MULT`,
  which the [research](../../research/2026-12-28-units-in-data/README.md#5-scales-and-multipliers)
  found already applied in some sources and not in others. `--explain`
  could name the column.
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

- **The refactor touches about 200 places in 13 files,** without changing
  what's drawn. Most are matches on the four types.
- **Names that end in `C` or `F`** could be read wrongly, as in a `temp_f`
  that's a temporary file's size. That's rare, so, as with `took_ms`, it
  gets no warning: `--explain` shows the reading, and
  `--type temp_f=filesize` corrects it.
- **A bare range stops reaching temperatures.** `--y-max 85` on `temp_f`
  sets today's axis, and afterwards warns and suggests `--y-max 85°F`.
- **A difference in a unit column looks like a reading,** unless its
  series' name says it's one. Home Assistant's `temperature_delta` sensors
  give °C or °F, so a rise of 5 °F would be converted as a reading, to
  −15 °C, until `device_class` is read.
- **A list of units to recognise,** longer than the list `render` converts,
  to keep up as real examples turn up. A unit it doesn't recognise only
  stops a column named like `unit` from counting, and `--unit` can name it.
- **Codes that look like units.** A column named `unit` of apartment letters,
  such as `A`, `B` and `C`, would pass as amperes, bytes and °C. The
  research found none, though it found plenty of such codes in other
  columns.
- **More panels.** `ha-sensors.json` goes from one panel to three.
- **A new column role** for units, with its flag, in picking and in the
  plan.

## Outcome

Accepted on 2026-12-28, after a review by three models (Claude, GPT, and Grok
standing in for Gemini, which wasn't available) and
[research by 50 agents](../../research/2026-12-28-units-in-data/README.md)
on where real data puts its units. These points changed from the proposal,
and are written into the sections above:

- **A temperature axis includes zero,** as a number axis does, rather than
  fitting the data, and values below zero are still drawn. An axis that
  fits is in the [ideas](../../ideas.md).
- **A column named `temperature`, with no unit, stays a number,** since it
  could be in °C, °F or kelvin.
- **Unit columns are found by more names, and some by their values,** since
  only 44 of the 130 unit columns in the research had one of the four exact
  names. Names are split into words at underscores, spaces and changes of
  case. A name ending in `uom` or in a phrase such as `unit of measurement`
  needs no check of its values. For a name ending in `unit` or `units`,
  such as `UnitName` or `PM25_Unit`, more than half of the different values
  must be units `render` recognises, so systemd's services and the sensor
  names from Nushell's `sys temp` aren't read as units. Case counts in
  values, so `M` isn't metres, and a `unit` column of `M` and `F` fails:
  only `F` is a unit, which isn't more than half.
- **A unit column named after a measure,** such as `PM25_Unit` beside
  `PM25`, gives the units of that measure only.
- **The third pull request also reads units `render` can't convert,** such
  as `W` and `hPa`: a series in one is drawn as numbers in that unit, and
  shares a panel only with series in the same unit. It also reads
  recognised units in brackets at the end of a name, as in
  `surface_pressure (hPa)`.
- **A series whose rows have different units** is converted row by row if
  they convert to each other, as `ms` and `s` do, and is otherwise left out
  with a warning.
- **A word for a difference in a series' name,** such as the `change` in
  FAOSTAT's `Temperature change`, keeps it a number, whatever its unit. The
  second pull request lists the words.
- **Multipliers such as `UNIT_MULT` are never applied,** since the unit may
  already give the scale, as Statistics Canada's `Persons in thousands`
  does, and applying the multiplier as well would count it twice.

The review's smaller points went in too, such as reading `kelvin` and `degK`
as kelvin in cells and ranges, and `--y-log` leaving a temperature panel
linear. The rest was accepted as proposed: a quantity and a unit for each
measure, values kept as 64-bit floats, the refactor changing nothing users
see, and the three pull requests in the order above.
