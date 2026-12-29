# Where real data puts its units

Research for the [Quantities and units RFC](../../rfc/2026-12-28-quantities/README.md):
how often real tables give units in a column of their own, what those
columns are called, and what a rule for finding them would get wrong.

The RFC's first draft had two open decisions:

- **Decision A:** treat a text column as a unit column only if it's named
  exactly `unit`, `units`, `unit_of_measurement` or `uom`, in any case,
  and holds units `render` knows, such as `°C`, `%` or `ms`, but only if
  real data supports that rule. Three questions would tell: how often units
  sit in a column of their own, rather than in values or names; what such
  columns are called; and what detecting them by their text alone would get
  wrong.
- **Decision B:** whether units `render` can't convert, such as `W`, get
  panels of their own in the RFC's second pull request (PR 2), which adds
  temperatures, or its third (PR 3), which reads the unit column.

## How it was done

- **50 researchers,** each a MAI Code 2.1 agent, took one slice of the
  world's data, such as Home Assistant, SDMX statistics or clinical
  records, and read real public files, APIs and docs in it. The brief and
  the slices are in [prompt.md](prompt.md), and the reports in
  [reports/](reports/).
- **A Claude Opus 5.6 agent** read all 50 reports, counted, checked ten
  claims at their sources, and wrote the findings below.
- **Four more claims were checked by hand,** all of which held: Telegraf's
  OpenBSD `unit` tag, MIMIC's `valueuom`, Tasmota's `TempUnit`, and
  lm-sensors' newer JSON, which prints a `quantity` and a `unit`. Only
  MIMIC's and Tasmota's are quoted below.

## Summary

The evidence doesn't support the exact-name rule. It finds only 34% of the real unit columns, and 17% if they must also hold time, sizes, `%` or temperatures. Among flat table columns alone, it's 31% and 11%. Match a wider set of names, and check the values against a list of *recognised* units that's longer than the list `render` can convert. Handle unknown units in PR 3.

`[14]` means report 14 in [reports/](reports/). **✓** marks claims checked at the source, by the agent that wrote the findings or by hand. Everything else rests on the report cited, and *unverified* marks claims a report couldn't confirm either. The sources were picked by topic, not at random, so the counts describe this collection, not how common something is in general.

## 1. The three questions

### Q1. Where do units sit?

We counted the location codes in the Sources tables of 43 reports, 717 rows in all. We left out 25, 26, 28, 29, 30, 49 and 50, which cover tools, vocabularies or deliberate look-alikes. A row can have several codes, so the shares add up to more than 100%. Docs, metadata and nowhere are counted together, since in all three the table itself doesn't say.

| Where | Rows | Share |
|---|---:|---:|
| In the values (`21.5 °C`) | 74 | 10% |
| In the column name (`temp_c`, `Temperature (°C)`) | 258 | 36% |
| In a separate column or field | 184 | 26% |
| Only in documentation or metadata, or nowhere | 267 | 37% |

- **The table often doesn't say,** about as often as a name does.
- **Names beat separate columns,** and the 184 overstates flat CSV columns: it includes nested JSON and XML fields, currency columns and some catalogues.
- **Separate columns cluster.** 101 of the 184 come from 11 reports on air and water, statistics, clinical, billing, ERP and agriculture data [08, 09, 12–14, 18, 33–36, 43].
- **They're rare elsewhere.** Weather services, popular Kaggle sets, earth science, sports files, surveys and teaching datasets had none [07, 15, 17, 39, 42, 48].
- **Units in values cluster too:** 30 of the 74 are in spreadsheet questions, command-line tools and network devices [27, 32, 45].
- **✓ Home Assistant's own CSV export has no unit column** ([01: source](https://github.com/home-assistant/frontend/blob/dev/src/panels/history/ha-panel-history.ts)). The RFC's example matches its API, not that file.

### Q2. What are unit columns called?

We listed every distinct unit column or field that sits beside its value: 130, from 93 systems, with 80 different names. Currency columns and catalogues are left out.

| | All 130 | 75 flat table columns |
|---|---:|---:|
| "unit" or "uom" in the name | 122 (94%) | 68 (91%) |
| One of the four exact names | 44 (34%) | 23 (31%) |
| Exact name, and a sample value is time, a size, `%` or temperature | 22 (17%) | 8 (11%) |

Counted by system, the exact names cover 43 of 93. Currency columns are the exception: 12 were found, and none has "unit" in its name (`currency`, `Ccy`) [34, 37]. The RFC leaves money for later, so these needn't match.

### Q3. How many more false positives come from text alone?

- **By exact name:** 9 look-alikes, 5 holding text and 4 numbers.
- **By text alone:** about 40 columns in 20 reports hold values that look like units. We replayed 37 of them: 30 have mostly unit-like values if single letters count, and 2 if they don't.
- **Text alone gains almost nothing,** since only 8 real unit columns lack "unit" or "uom" in the name.

## 2. Real unit-column names

"Exact" means one of the four names, whatever the values. "Wider" is the rule in section 6, including its value check, and says whether the name decided or the values did.

| Name | Source | Values | Exact | Wider |
|---|---|---|:-:|:-:|
| `unit_of_measurement` | [01: Home Assistant](https://www.home-assistant.io/integrations/sensor/#device-class) | `°C`, `%`, `kWh` | yes | yes: name |
| `units` | [08: OpenAQ](https://openaq-data-archive.s3.amazonaws.com/records/csv.gz/locationid=2178/year=2023/month=02/location-2178-20230222.csv.gz) ✓ | `µg/m³` | yes | yes: values |
| `Units of Measure` | [08: EPA](https://aqs.epa.gov/aqsweb/airdata/hourly_TEMP_2024.zip) | `Degrees Fahrenheit` | no | yes: name |
| `PM25_Unit`, `OZONE_Unit` | [08: AirNow](https://files.airnowtech.org/airnow/docs/HourlyAQObsFactSheet.pdf) | `UG/M3`, `PPB` | no | yes: values |
| `ResultMeasure/MeasureUnitCode` | [09: Water Quality Portal](https://www.waterqualitydata.us/data/Result/search?siteid=USGS-01646500&startDateLo=01-01-2021&startDateHi=01-31-2021&mimeType=csv&zip=no) ✓ | `deg C`, `mg/l` | no | yes: values |
| `unit` | [12: Eurostat](https://ec.europa.eu/eurostat/api/dissemination/sdmx/2.1/data/NAMA_10_GDP/A.CP_MEUR.B1GQ.DE?format=SDMX-CSV&startPeriod=2021&endPeriod=2022) | `CP_MEUR` | yes | no: values |
| `UNIT_MEASURE`, `Unit of measure` | [12: OECD](https://sdmx.oecd.org/public/rest/v1/data/OECD.SDD.STES,DSD_STES@DF_CLI,4.1/USA.M.LI...AA...?lastNObservations=2&format=csvfilewithlabels) | `IX`, `Index` | no | yes: name |
| `UOM` | [13: Statistics Canada](https://www150.statcan.gc.ca/n1/tbl/csv/18100004-eng.zip) | `2002=100` | yes | yes: name |
| `Unit` | [14: FAOSTAT](https://bulks-faostat.fao.org/production/Environment_Temperature_change_E_All_Data_(Normalized).zip) | `°C`, `t`, `kg/ha` | yes | yes: values |
| `measure_info` | [16: New York air quality](https://data.cityofnewyork.us/resource/c3uy-2p5r.csv) ✓ | `mcg/m3`, `ppb` | no | no: name |
| `valueuom` | [18: MIMIC-IV](https://physionet.org/files/mimic-iv-demo/2.2/hosp/labevents.csv.gz) ✓ | `mg/dL`, `%` | no | yes: name |
| `labmeasurenamesystem` | [18: eICU](https://physionet.org/files/eicu-crd-demo/2.0.1/lab.csv.gz) | `mm Hg` | no | no: name |
| `UnitName` | [22: AzureMetrics](https://learn.microsoft.com/en-us/azure/azure-monitor/reference/tables/azuremetrics) ✓ | `Percent`, `Bytes` | no | yes: values |
| `weight_unit` | [27: pandas question](https://stackoverflow.com/questions/73198556/convert-multiple-units-to-kg-in-pandas) | `pound` | no | yes: values |
| `time_unit` | [31: Google Benchmark](https://raw.githubusercontent.com/google/benchmark/main/docs/user_guide.md) | `ns` | no | yes: values |
| `time_wall_clock_unit` | [31: hyperfine, unreleased](https://raw.githubusercontent.com/sharkdp/hyperfine/master/src/export/csv.rs) ✓ | `s` | no | yes: values |
| `PricingUnit` | [33: FOCUS billing](https://raw.githubusercontent.com/FinOps-Open-Cost-and-Usage-Spec/FOCUS_Spec/v1.2/specification/columns/pricingunit.md) | `Hours`, `GB-Hours`, `1000 Requests` | no | yes: values |
| `item_weight_unit_of_measure` | 35: Amazon, from a user's upload (*unverified*) | `KG`, `LB` | no | yes: name |
| `unit_desc` | [36: USDA NASS](https://docs.ropensci.org/rnassqs/reference/nassqs.html) | `TONS / ACRE` | no | no: values |
| `Units` | [40: NIST](https://webbook.nist.gov/cgi/cbook.cgi?ID=C7732185&Units=SI&Mask=4) | `kJ/mol`, `K` | yes | yes: values |
| `OBX-6` | [43: HL7](https://www.hl7.eu/refactored/segOBX.html) | `mmol/L` | no | no: name |

## 3. Look-alikes

**"Unit" in the name, but not a unit of measure** (56 columns found):

- **Exact name, text:**
  - systemd's `unit` (`dev-cdrom.device`) ([32](https://www.freedesktop.org/software/systemd/man/latest/systemctl.html))
  - ✓ Nushell's `sys temp` `unit`, a component label beside temperatures ([source](https://raw.githubusercontent.com/nushell/nushell/main/crates/nu-command/src/system/sys/temp.rs))
  - army units ([49](https://raw.githubusercontent.com/simonhuwiler/uawardata/master/data/csv/units_current.csv))
  - Pirate Weather's `units` (`ca`) [06]
  - `perf list`'s `Unit` (`cpu_atom`) [47]
- **Exact name, numbers:** ✓ San Francisco permits' `unit` ([apartment number](https://data.sf.gov/resource/i98e-djp9.csv)) and course credits, for example [49].
- **Wider names, text:** `_SYSTEMD_UNIT`, `first_careunit`, `business_unit`, `Base Unit` (`Yes`/`No`), `aggregate_unit` (`time`, `percentage`).
- **"Unit" isn't the last word:** `unit_price`, `units_sold`, `unit_id`, `unit_type`, `UNIT_MULT`, `UNIT_NUMBER`.

**Text that looks like units:**

- **Sex** `M`/`F`: a [running database](https://raw.githubusercontent.com/National-Running-Club-Database/national_running_club_database_public_dataset/main/athlete.csv) has 12,534 `F` and 19,252 `M` [50].
- **Clothing sizes** `S`/`M`/`L`: [57.8% of 119,734 rows](https://raw.githubusercontent.com/monak12/clothing_size_predictor/main/data/sizing_data.csv) [50].
- **Grades** `B`/`C`: [20.9% of New York restaurant rows](https://data.cityofnewyork.us/resource/43nn-pn8j.csv) [50].
- **Codes:** [elements](https://pubchem.ncbi.nlm.nih.gov/rest/pug/periodictable/CSV) `C`, `K`, `F`, `W`; countries and states `GB`, `KG`, `MS`, `IN`; tickers `KB`, `C` [50].
- **Flags:** wind `N`/`S`/`W` [06, 15]; process state `S` [32]; HL7 `F` for final [43].

Even real unit vocabularies disagree: in UCUM, `C` is coulomb and `F` is farad, while Celsius is `Cel` [29].

## 4. Temperatures

- **In unit columns:** `°C`, `C`, `F`, `K`, `Celsius`, `Degrees Fahrenheit`, `deg C`, `degC`, `Cel`, `CEL`, `wmoUnit:degC`, `DEGC`. Rarer: `° C` with a space [38], and `�C` from Windows-1252 files [46].
- **Bare `C` and `F`** meant temperature in every unit column where we noted them, despite UCUM (✓ [02: Tasmota](https://tasmota.github.io/docs/DS18x20/), [06: NWS](https://api.weather.gov/gridpoints/TOP/31,80/forecast), 18: FHIR). That only holds once the column is known to hold units.
- **In names:** `temperature_2m (°C)`, `CPU Package [°C]`, `[C]`, `tempf`, `ambientTemperatureCelsius`, `Airflow_Temperature_Cel`. `Temp Disk Latency` means *temporary*.
- **Often no unit at all:** `temperature.gpu`, `temp1_input`, R's `Temp`.
- **Tenfold values:** [GHCN](https://www.ncei.noaa.gov/pub/data/ghcn/daily/readme.txt), KNMI and Android use tenths of a °C; [ecobee's API](https://www.ecobee.com/home/developer/api/introduction/core-concepts.shtml) uses tenths of a °F. Only their docs or file headers say so, so no unit rule can catch them.

**Differences are seldom marked in the unit.**

- **Marked by a few vocabularies:** ✓ [EPA codes 116 and 117](https://aqs.epa.gov/aqsweb/documents/codetables/units.csv) (`Temp Difference, Centigrade`), [Haystack's](https://project-haystack.org/download/units.txt) `Δ°C`, [CF 1.11's](https://cfconventions.org/Data/cf-conventions/cf-conventions-1.11/cf-conventions.html#temperature-units) `units_metadata`, and Home Assistant's `temperature_delta` device class.
- **Plain `°C` with a telling name:** FAOSTAT `Temperature change` [14], HWiNFO `Distance to TjMAX [°C]` [46], Oura `Temperature Deviation` [19].

So let names say "difference" (`change`, `delta`, `deviation`, `offset`, `distance`), whatever the unit column says.

## 5. Scales and multipliers

| Source | Columns | Trap |
|---|---|---|
| OECD, ECB, BIS [12] | `UNIT_MULT` = `6` (millions) | must be applied |
| IMF ✓ ([WEO](https://api.imf.org/external/sdmx/2.1/data/IMF.RES,WEO,9.0.0/USA.NGDPD+NGDP_RPCH?startPeriod=2023&endPeriod=2023)) | `SCALE` = `9` beside `27825875000000` | already applied |
| Statistics Canada [13] | `SCALAR_FACTOR` = `thousands`, `UOM` = `Persons in thousands` | stated twice |
| Green Button ([10](https://www.greenbuttonalliance.org/poweroftenmultiplier)) | `powerOfTenMultiplier`, `uom` = `72` (Wh) | the unit is a code |
| Stripe, YNAB [34] | none: `1000` is $10, or 1 in milliunits | only documented |
| [Shopify](https://help.shopify.com/cdn/shopifycloud/product-knowledge/production/csv/product_template.csv) [35] | `Weight unit for display` = `lb` | the value is always grams |

A unit column can't be trusted for magnitude when a scale column sits beside it. Never apply a multiplier silently, keep these names out of the unit rule, and mention the column in a warning or `--explain`.

## 6. Recommendation

### Decision A: a wider name rule, plus a check on the values

Split names at separators and camelCase, ignore case, and accept text columns only. An ending counts even when it's glued to the word before, as in `valueuom` and `first_careunit`.

1. **Trust the name alone** if it ends in any of these, optionally followed by `code`, `name`, `text` or `str`: `uom`; `unit` or `units` followed by `of measure` or `of measurement`; `unit measure`; or `measure unit`. This catches 27 of the 130 and none of the look-alikes in section 3.
2. **Check the values** if it ends in `unit` or `units`, optionally followed by `name`, `code`, `symbol`, `abbreviation`, `text`, `desc` or `source value`. More than half of the distinct non-blank values must be recognised units.
3. **Exclude everything else,** including names where "unit" comes first (`unit_price`, `unit_id`, `UNIT_MULT`) and numeric columns.

| Rule | Real columns (of 130) | Flat (of 75) | Text look-alikes caught |
|---|---:|---:|---:|
| Exact names, any values | 44 | 23 | 5 |
| Decision A: exact names, holding units `render` knows | 22 | 8 | 0 |
| The RFC's first draft: exact names, `UnitName` or ending in `_unit`, no check | 67 | 39 | 9 |
| Wider names, no check | 119 | 66 | 14 |
| **Wider names, values checked** | **104** | **57** | **0** |

The checked counts are optimistic: we wrote the recognised list while looking at these samples, and reports quote only a few values per column.

- **What the columns count.** Look-alikes are counted only if they hold text. The exact names catch Q3's 5 text ones, and the RFC's first draft those 5 and 4 more ending in `_unit`. Wider names without the check miss 3 of the 122 real columns named with "unit" or "uom", where another word follows it. They catch 14 of section 3's 56 look-alikes, among them glued names such as `first_careunit`. The rest hold numbers or have another word after "unit".

- **The RFC's first draft of PR 3 had no value check.** It calls any unfamiliar text an unknown unit, so `systemctl` output or `sys temp` would split into a panel per service or sensor.
- **"Recognised" must be wider than "convertible".** It needs `W`, `hPa`, `km/h`, `µg/m³`, `mg/dL`, `kWh`, words such as `Bytes`, `Hours`, `GB-Hours`, `Percent` and `MilliSeconds`, and spellings such as `UG/M3`. `PricingUnit` passes because two of its three values, `Hours` and `GB-Hours`, are recognised. Once a column passes, treat its other text as unknown units.
- **Single letters count,** such as `W`, `V`, `C` and `F`, so the name, not the values, keeps sexes, sizes and grades out. Text alone would let 30 of the 37 look-alike columns replayed in Q3 through.
- **Misses are safe.** `CP_MEUR`, `TONS / ACRE` and `GiBy.mo` [33] fail the check, so those tables draw as they do today, and `--unit` still works. Green Button's `uom` holds numeric codes such as `72`, so it isn't a text column and is missed too.
- **Allow blanks:** 13% of MIMIC lab rows and 29% of Synthea's have none [18].
- **Match prefixes to measures.** `PM25_Unit` belongs to `PM25`. 20 of the 93 systems have several unit columns, so "the table's one measure" won't always do.
- **Residual risk:** a text `unit` column of apartment letters (`A`, `B`, `C`) would pass. No report found one, though Washington DC has a `UNIT_NUMBER` like that [49]. A `unit` column of sexes, `M` and `F`, passes only if the check ignores case and reads `M` as metres; otherwise only half its values are units.

### Decision B: PR 3

- **Most unit columns need it.** Seven of the 130 had no sample quoted. Of the other 123, only 49 show a time, a size, `%` or a temperature.
- **PR 3 can't avoid it.** The RFC's `ha-sensors.json` example already needs `W` in its own panel, and the value check needs the same list of units.
- **PR 2 doesn't need it.** It reads units from names, and none of its examples has an unknown one.
- **Follow up soon with names.** `(km/h)`, `[W]` and `(kPa)` are common in weather, hardware and car logs [06, 38, 46]. Reuse the unknown-unit type there, rather than leaving it under "Room for later". Skip brackets that aren't units, such as HWiNFO's `[Yes/No]`.

## 7. Quality of the swarm

**Good overall:** mostly on brief and open about gaps, and every claim checked at its source held up.

- **Wrong:** 38 says the exact rule would miss `UNITS`, and 27 that it would miss `UOM`. Decision A ignores case. 22 and 36 hedge on the same point.
- **Weak evidence:** 05, 11, 27, 35, 38 and 40 lean on mirrors, forum posts, test fixtures or parsers. "Seen" often means source code, not exported data.
- **Unverified:** OpenAQ v2 sample values [08], SAP examples [35], several lab instruments' own CSVs [40] and TeslaFi's layout [38].
- **Little on prevalence:** 25, 26, 28, 29 and 30 cover tools and vocabularies. 49 and 50 collect look-alikes on purpose, which suits Q3 only.
- **Duplicates:** GHCN [07, 16, 17, 29, 50], Water Quality Portal [09, 36], FAOSTAT [14, 36], clinical standards [18, 43], cloud metrics [21, 22, 24], and iris and diamonds [15, 48]. We removed duplicates from the Q2 counts but not from Q1.

**Gaps:**

- No random sample of CSVs, so nothing here is true prevalence.
- Few non-English unit columns, and little output from queries people typed.
- Nothing on how often a table with a unit column has exactly one measure, which PR 3 relies on when the unit column isn't named after a measure. The 20 systems with several unit columns are a different question.
