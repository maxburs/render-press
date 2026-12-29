# Spreadsheets and hand-made CSVs

## Sources

`seen` = fetched source, including forum question bodies; `docs` = official documentation/tutorial. Forum samples are quoted as posted, not independently verified datasets. Locations: 1 values, 2 names, 3 separate column, 4 external metadata, 5 nowhere.

| Source | Location | Exact column names | Sample values | Evidence |
|---|---|---|---|---|
| [Excel number formats](https://support.microsoft.com/en-us/excel/number-format-codes-in-excel-for-mac) | 4 (cell format) | none; cell examples | `125.74 Surplus`, `.08` → `8%`, `2.8` → `280%` | docs |
| [Excel text-file formats](https://support.microsoft.com/en-us/excel/file-formats-that-are-supported-in-excel) | 1/4/5; formatting lost | none | `CSV (comma delimited)`, `CSV (Macintosh)` | docs |
| [Excel CSV percentage export](https://stackoverflow.com/questions/76316827/percentage-value-get-rounded-when-exporting-from-excel-to-csv) | 1/4 | unnamed (column 3) | `4.55914%` → `4.56%`; `0.000000%` | seen |
| [Google Sheets formats](https://developers.google.com/workspace/sheets/api/guides/formats) | 4 (cell format) | none; cell examples | `0.25` → `25%`; `12,200,000` → `12.2` | docs |
| [Google Sheets API rendering](https://developers.google.com/workspace/sheets/api/reference/rest/v4/ValueRenderOption) | 1/4 | `A1`, `A2` (cell coordinates) | `1.23` → `"$1.23"` formatted; `1.23` unformatted | docs |
| [Google Sheets public occupancy CSV](https://docs.google.com/spreadsheets/d/1-PQ1GXRmsXrd7u9SHBT-gZkSYE6oLKkMttndmULEomY/gviz/tq?tqx=out:csv&sheet=data), [question](https://stackoverflow.com/questions/43191814/transpose-columns-into-diagonals) | 1 | `Mar 30`, `Mar 31`, `Apr 1` (dates); first column blank | `7.50%`, `28.30%`, `95.70%` | seen |
| [Google Sheets public default export](https://docs.google.com/spreadsheets/d/1-PQ1GXRmsXrd7u9SHBT-gZkSYE6oLKkMttndmULEomY/export?format=csv) | 1/5 | `Day`, `Date`, `1`–`28` | `10000.00%`, blank cells | seen |
| [Broman/Woo: one thing per cell](https://kbroman.org/dataorg/pages/one_thing_per_cell.html), [dictionary](https://kbroman.org/dataorg/pages/dictionary.html) | 1/2/4 | `body_weight_g`, `body_weight` | `45 g` discouraged; `45` preferred | docs |
| [Pandas CSV with bracketed header units](https://stackoverflow.com/questions/79046408/remove-special-character-and-units-form-pandas-column-name-with-python) | 2 | `app1_sum [Ml]`, `app1_q [l/s]`, `app1_h [m]`, `app1_a [m²]`, `app1_v [m/s]`, `app1_t_water [°C]` | `57293.336`, `620.78`, `18.2` | seen |
| [Pandas mixed units in values](https://stackoverflow.com/questions/79309886/parsing-units-out-of-column) | 1 | `what`, `length` | `5.3 m`, `72 cm` | seen |
| [Pandas removing compound units](https://stackoverflow.com/questions/71381092/removing-units-of-measurement-from-a-database-python) | 1 | unnamed in pasted table | `390 kg/m3`, `1081 J/kgK`, `0.1 W/mK` | seen |
| [Pandas mixed numeric notation](https://stackoverflow.com/questions/76453108/converting-column-with-various-types-of-numerical-units) | 1 | `rawNo`, `ConvNo`, `actual`, `CNactual` | `-4.35%`, `246.6K`, `$12.76B`, `¥-459.5B` | seen |
| [R removing units](https://stackoverflow.com/questions/39931025/r-remove-unit-from-dataframe) | 1 | unnamed in pasted table | `1 mm`, `4 cm`, `11 mm` | seen |
| [R mixed height units](https://stackoverflow.com/questions/74627754/how-do-you-clean-a-column-with-mixed-height-units-in-r), [readr parser](https://readr.tidyverse.org/reference/parse_number.html) | 1 | `v1` in forum; none in parser docs | `100 cm`, `6 foot 10`, `200 cm`; `"$1,000"` → `1000` | seen/docs |
| [Excel removing KG from machine CSV](https://stackoverflow.com/questions/79031486/excel-filter-data-and-remove-units-of-measurement) | 1 | `C`, `E` (Excel column letters) | `KG` in each data cell; `2621` is a machine ID | seen |
| [Google Sheets text extraction](https://stackoverflow.com/questions/70020090/google-sheets-extract-numbers-with-their-units-of-measurment-seperated-by-a-bl) | 1 | `H42` (input cell), `I42` (output cell) | `12 kg`, `1 L`, `50gr` | seen |
| [Pandas weight/unit columns](https://stackoverflow.com/questions/73198556/convert-multiple-units-to-kg-in-pandas) | 3 | `weight`, `weight_unit` | `pound`, `metric ton`, `Kilograms` | seen |
| [Pandas GHG spreadsheet table](https://stackoverflow.com/questions/74638617/convert-multiple-same-rows-as-column-headers) | 3 | `UOM`, `Unit`, `GHG`, `GHG Conversion Factor 2022` | `tonnes`, `litres`, `kWh` in `UOM`; `kg` in `Unit`; `CO2`, `CH4`, `N2O` in `GHG` | seen |
| [Pew/tidyr income CSV](https://raw.githubusercontent.com/tidyverse/tidyr/main/data-raw/relig_income.csv) | 2 | `religion`, `<$10k`, `$10-20k`, `>150k` | `Agnostic`, `27`, `34`; headers are income bands | seen |

## Unit columns and false positives

- Found: `weight_unit` (words: `pound`, `metric ton`, `long ton`, `measurement ton`, `short ton`, `Kilograms`); `UOM` (`tonnes`, `litres`, `kWh`) and `Unit` (`kg`). The first two names would miss the exact-name proposal; `Unit` needs case-insensitive matching. The GHG example has **two different unit columns**: `UOM` qualifies the activity, `Unit` the conversion factor; blindly assigning the nearest unit can mislabel it.
- `GHG` contains chemical formulas, not measurement units; `CO2`, `CH4`, `N2O` are gas identities. `UNIT` in [this R example](https://stackoverflow.com/questions/15489185/removing-duplicate-units-from-data-frame) is an observation identifier (`1`, `2`, `3`); `unit` in [this pandas order example](https://stackoverflow.com/questions/77574533/delete-the-units-from-an-order-from-customers-based-on-another-table) is a real list (`cc`, `lit`, `gr`, `kg`). The same pandas example’s `order` includes `8 sodium 2 gr`, so a word or quantity in text is not automatically a numeric cell.
- The exact-name rule avoids ambiguous one-letter text, but drops `weight_unit`/`UOM`. No lowercase `unit_of_measurement`, `units` or `uom` was seen in these spreadsheet examples. Do not infer prevalence from this selection.

## Temperatures

`app1_t_water [°C]` explicitly gives Celsius, value `18.2`. The same CSV includes `app1_h [m]`, `app1_a [m²]`, `app1_v [m/s]`. No temperature differences were marked in this evidence; `[°C]` alone does not distinguish absolute temperature from a difference. The [tidy-data weather example](https://tidyr.tidyverse.org/articles/tidy-data.html) calls minimum/maximum `tmin`/`tmax` and `element`, with `27.3` and `14.4`; no temperature unit is printed there. The public occupancy percentages above demonstrate `%` is sometimes literal CSV text, not a separate column.

## Surprising

- Excel says all text-file formatting is lost, yet the percentage CSV question reports a rounded displayed percent surviving export; Excel’s accepted answer changes the **number format** to `0.000000%`. Styles do not survive, but displayed numeric strings can. Google’s public CSV also visibly contains `%`. Do not assume CSV always contains underlying raw numbers.
- Google’s public export has `10000.00%` in a diagonal template but `7.50%`/`28.30%` in the data tab; one CSV export can miss data tabs and preserve an accidental display scaling. Google’s API explicitly distinguishes `FORMATTED_VALUE` from `UNFORMATTED_VALUE`.
- `readr::parse_number()` drops everything after the first number; the R forum says it turns `6 foot 10` into `6`. Pandas’s `4.56 cm` must be `45.6` mm, not `4.56`. Converting/stripping can silently discard magnitude or semantics.
- The Broman/Woo tutorial explicitly prefers a data dictionary for units over putting them in values or even headers. The real Pew file instead uses dollar bands as headers; tidy data moves those to `income` values, not a dedicated `unit` column.
