# BI tools: units and formats

## Sources

Location codes: **1** in values, **2** column name, **3** separate row-level column, **4** external/field metadata, **5** nowhere. `docs` = published documentation/examples; `seen` = fetched raw public data. Formatting examples are display strings, not evidence they occur in CSV exports. No frequency estimate is possible from this product-focused slice.

| Status | Source | Where | Exact names | Sample values |
|---|---|---|---|---|
| docs | [Tableau: number formatting](https://help.tableau.com/current/pro/desktop/en-us/formatting_specific_numbers.htm) | 1,4 | `Units`, `Prefix/Suffix`, custom format (UI settings, not columns) | `20K`, `1.5M`, `4.0m` |
| docs | [Tableau: field defaults](https://help.tableau.com/current/pro/desktop/en-us/datafields_fieldproperties.htm) | 4 | `Sales`, `Discount` (example fields) | `currency`, `percentage`, `U.S. dollar sign` (documented formats) |
| docs | [Power BI: categories](https://learn.microsoft.com/en-us/power-bi/transform-model/desktop-data-categorization) | 4 | `GeoCode` | `AL` (Alabama/Albania), `AR` (Arkansas/Argentina), `CA` (California/Canada) |
| docs | [Power BI: format strings](https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-custom-format-strings) | 1,4 | model/visual/element `Format`; example format `0.0" °C"` | `23.4 °C`, `42.50 units`, `15.6%` |
| docs | [Power BI: dynamic formats](https://learn.microsoft.com/en-us/power-bi/create-reports/desktop-dynamic-format-strings) | 3,4 | lookup: `Country/Region`, `Currency`, `Format`; linked data: `Yearly Average Exchange Rate` | `Dollar`, `Krone`, `AU$#,0.00` |
| docs | [Power BI: display units](https://learn.microsoft.com/en-us/power-bi/create-reports/power-bi-display-units) | 1,4 | `Display units` (visual setting) | `1.23M`, `12 thousand`, `23K °C` |
| docs | [Looker: LookML value_format](https://cloud.google.com/looker/docs/reference/param-field-value-format) | 4 | `order_amount`, `total_order_amount`; `value_format` | `$#.00;($#.00)`, `0.000,\" K\"`, `0%` |
| docs | [Looker: format names](https://cloud.google.com/looker/docs/reference/param-field-value-format-name) | 4 | `total_order_amount`; `value_format_name` | `usd`, `gbp`, `percent_2` |
| seen | [Superset tutorial flights CSV](https://raw.githubusercontent.com/apache-superset/examples-data/master/tutorial_flights.csv) / [docs](https://superset.apache.org/user-docs/using-superset/exploring-data) | 4,5 | `Cost`, `Distance`; docs say distance kilometers | `Cost=81.52`; `Distance=595`, `584` |
| docs | [Superset: dynamic currency](https://superset.apache.org/user-docs/using-superset/creating-your-first-dashboard#dynamic-currency-formatting) | 3,4 | `Currency Code Column` (dataset setting; actual column name chosen by user) | `USD`, `EUR`, `GBP` |
| docs | [Superset: number formatting](https://superset.apache.org/user-docs/using-superset/number-formatting) | 1,4 | `D3 Format`, `Number format`; presets `DURATION`, `MEMORY_BINARY`, `LENGTH` | `1m 6s`, `1KiB`, `12.35km` |
| docs | [Metabase: semantic types](https://www.metabase.com/docs/latest/data-modeling/metadata/semantic-types) | 1,4 | `Percentage`, `Currency`, `Latitude/Longitude` (semantic types, not column names) | `0.75` → `75%`; `$134.65`; `0.00000000° N` |
| docs | [Metabase: formatting](https://www.metabase.com/docs/latest/data-modeling/metadata/formatting) | 1,4 | `Currency`, `Multiply by a number`, `Add a prefix`, `Add a suffix` (settings) | `CA$`, `CAD`, `Canadian dollars` |
| docs | [Metabase: schema sync](https://www.metabase.com/docs/latest/databases/sync-scan) | 4 | field names/data types (no specific unit field) | `URL`, `email`, `JSON` (special types detected) |
| docs | [Qlik: fields](https://help.qlik.com/en-US/cloud-services/Subsystems/Hub/Content/Sense_Hub/DataSource/fields.htm) / [Num](https://help.qlik.com/en-US/cloud-services/Subsystems/Hub/Content/Sense_Hub/Scripting/FormattingFunctions/Num.htm) | 1,4 | `UnitSales`, `UnitPrice`; `size`, `transaction_amount` | `UnitSales=4`; `size=m`; formatted `Sales=2.55M` |
| docs | [Qlik: master measures](https://help.qlik.com/en-US/cloud-services/Subsystems/Hub/Content/Sense_Hub/Measures/create-master-measure-type-expression.htm) | 4 | `Number formatting` (setting) | `Auto`, `Money`, `Duration` |
| docs | [Mode: visualizations/default field settings](https://mode.com/help/articles/visualizations#default-field-settings) / [Visual Explorer](https://mode.com/help/articles/visual-explorer#formatting-your-visualization) | 4 | `region_name`, `AVG(price)` (example fields); `Number format` (UI) | `Midwest`, `Northeast` |
| docs | [Hex: charts](https://learn.hex.tech/docs/explore-data/cells/visualization-cells/chart-cells) / [table display](https://learn.hex.tech/docs/explore-data/cells/visualization-cells/table-display-cells) | 4 | `revenue`, `profit`, `number of orders` (examples); `Format` (UI) | `Percent`, `Currency`, `Long currency` (setting labels) |

## Unit columns

- Found no standard `unit`, `units`, `unit_of_measurement`, `uom`, `UNIT_MEASURE`, `unit_desc` or `valueuom` column in this slice. The closest real design is Superset’s configurable **Currency Code Column**, whose name is arbitrary and whose values are ISO 4217 codes; it formats each row, not all rows identically.
- Power BI’s exact `Currency` column holds words (`Dollar`, `Krone`, `Yen`); `Format` holds display strings (`AU$#,0.00`, `kr#,0`, `¥ #,0`). This is a lookup table keyed by `Country/Region`; it is not a numeric measurement column or a fixed unit-column name.
- `UnitSales` and `UnitPrice` in Qlik are not units; they are counts and prices. Metabase’s `Currency`/`Percentage` are semantic types, not columns. No blanks or UCUM/SDMX unit columns were found in these sources.

## False positives

- Qlik’s actual `size` column contains `L`, `m`, `S`, `l`, `xs`, `M`, `XL`: `L`, `m`, `S` could be liter, meter or siemens, but are clothing sizes. Qlik `UnitPrice` is another name-based trap: `16`, `15` are prices.
- Power BI’s `GeoCode` has `AL`, `AR`, `CA` and explicitly distinguishes state vs country meanings; this is a category, not a physical-unit column. Tableau’s `20K`, `1.5M` and Qlik’s `12.50K` are magnitude formatting, not necessarily unit values; the same letters can mean other things.

## Temperatures

- Power BI explicitly demonstrates `0.0" °C"`: raw `23.4` displays as `23.4 °C`; its display-units docs also show `23K °C` vs `23,400 °C` when automatic scaling is disabled. No `temp_c`, `tempF`, `maxtempC`, `(°C)` field name, `degC`, `°K`, or difference marker was observed. No source in this slice establishes conventions for absolute vs difference temperatures.

## Surprises

- Looker distinguishes `0%` (raw `.01` → `1%`) from `0\%` (raw `1` → `1%`); Metabase `Percentage` maps `0.75` to `75%`; Power BI `0.0%` maps `0.156` to `15.6%`; Qlik `Num` preserves a numeric value alongside formatted text.
- Tableau’s `[scale]` adapts per value (`1.0k`, `1.5M`, `2.3G`, `4.0m`). Superset presets interpret `DURATION` as **ms** and memory as **bytes**; `MEMORY_BINARY` yields `1KiB` vs decimal `1.024kB`. `LENGTH` means meters, `LENGTH_CM_KM` centimeters. The product knows these units from explicit presets, not from values alone.
- Hex explicitly says same-axis series should share a unit (revenue/profit), and different units (revenue/orders) should use two Y-axes; this is user-directed. Hex table formatting/renaming and Mode Quick Chart display labels do not persist to underlying data/CSV exports. The Superset flight CSV itself carries no unit symbol for `Distance` or currency for `Cost`.
- Metabase auto-assigns semantic types on first sync, but says SQL models need manual column metadata; Power BI infers numeric aggregation but leaves ambiguous categories like `GeoCode` to users.
