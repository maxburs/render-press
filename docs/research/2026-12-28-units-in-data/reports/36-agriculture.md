# Agriculture and environment: where units live

## Sources

Locations: 1 values; 2 column names; 3 separate column; 4 external metadata; 5 nowhere. **seen** = fetched data/sample; **docs** = fetched documentation, including published sample JSON/schema, not live data.

| Dataset/API/format | Where | Exact names and sample values | Evidence |
|---|---|---|---|
| [USDA NASS Quick Stats API](https://quickstats.nass.usda.gov/api/) / [rOpenSci field docs](https://docs.ropensci.org/rnassqs/reference/nassqs.html) | 3, 4 | `unit_desc`: `"TONS / ACRE"`, `"BU / PLANTED ACRE"`, `"OPERATIONS"`; `value` is separate | **docs**; USDA API requires key (unit-list endpoint returned 401); field docs fetched |
| [USDA ERS Vegetables/Pulses Highlights CSV](https://www.ers.usda.gov/media/29695/commodity-highlights.csv) | 3 | `Unit`: `"Million pounds"`, `"U.S. dollars per hundredweight"`, `"U.S. dollars per ton"`; `Value`: `117.5`, `42` | **seen** |
| [USDA ERS food availability, fluid milk CSV](https://www.ers.usda.gov/media/5329/dairy-fluid-milk.csv?v=14939) | 3 (mixed metric/unit), 4 | `Commodity`: `"Fluid milk: Total availability, million pounds"`; `Attribute`: `"U.S. population, July 1-Millions"`, `"Lower fat and skim milk-Buttermilk-Pounds"`; `Value`: `90.49` | **seen**; units embedded in category/attribute strings, not pure unit cells |
| [USDA ERS food availability, fats/oils CSV](https://www.ers.usda.gov/media/5335/fats-and-oils-added.csv?v=77452) | 4 | No data-column unit; preamble `"--- Millions ---"`, `"Pounds"`; `Year`: `1909`; `Butter7`: `17.9` | **seen**; legacy spreadsheet-like CSV |
| [USDA ERS price spreads, milk basket CSV](https://www.ers.usda.gov/media/5716/milk-and-dairy-basket.csv?v=41982) | 3 (mixed metric/unit) | `Attribute`: `"Retail cost (2022 = 100)"`, `"Farm-value share (percent)"`; `Value`: `83.8423668127662` | **seen** |
| [USDA ERS price spreads, cheddar CSV](https://www.ers.usda.gov/media/5720/cheddar-cheese-1-pound.csv?v=46009) | 3 (mixed metric/unit) | `Attribute`: `"Retail price (dollars/pound)"`, `"Farm share (percent)"`; `Value`: `3.82991666666667` | **seen** |
| [FAOSTAT crops/livestock CSV mirror](https://ckan.rimes.int/dataset/888d7bbc-82a9-42b5-9917-1314dbbd5994/resource/5ca4cc8d-8688-493f-b217-2615b655db14/download/faostat_data_en_5-8-2024.csv) / [FAO official bulk](https://bulks-faostat.fao.org/production/Production_Crops_Livestock_E_All_Data_%28Normalized%29.zip) | 3 | `Unit`: `"ha"`, `"100 g/ha"`, `"t"`, `"An"`; `Value`: `37000`, `17297`, `64000` | **seen**: mirror rows; official ZIP fetched, not decompressed |
| [John Deere Operations Center export explained; public sample](https://agdataanalytics.com/module09a.html) | 4, 5 | `VRYIELDVOL`: `40.40` (bu/ac); `WetMass`: `2101.1` (lb/ac); `Moisture`: `7.5` (%) | **seen**: university course's sample of Deere shapefile converted to CSV; units in explanatory table, not export rows |
| [Arable Weather and Soil API dictionary](https://learn.arable.com/hubfs/Arable%20Weather%20and%20Soil%20Data%20Dictionary%20for%20API_v1.5-1.pdf) | 4 | `maxt`, `mint`, `temp_0_max`: `°C or °F (calculated from °C)`; `moisture_0_mean`: `%`; `lfairdelta`: `°C or °F` | **docs**; public PDF decoded |
| [Davis WeatherLink v2 sensor catalog](https://weatherlink.github.io/v2-api/sensor-catalog) | 4 | `temp`: `"degrees Fahrenheit"`; `moist_soil_last_1`: `"percent"`; `temp_last_1`: `"degrees Fahrenheit"`; `depth_unit`: `"in"` | **docs**; metadata field `units` is per field, not per observation |
| [Davis WeatherLink v2 sample response](https://weatherlink.github.io/v2-api/api-response) | 2, 4 | `temp`: `73.3`, `73.6`; `temp_out`: `55.4`; `rainfall_year_in`: `1.17`; `rainfall_year_mm`: `29.718` | **docs**; published sample JSON |
| [Davis WLK-to-CSV converter](https://github.com/disaverio/Davis-Wlk-Reader/blob/master/Readme.md) | 2, 4 | `outsideTemp`, `hiOutTemp`, `lowOutTemp`; converter option `--unit`: `si`/`imperial`; output defaults to Celsius | **docs**; third-party converter, not Davis's native CSV |
| [EPA/USGS WQP water temperature, California, STORET](https://www.waterqualitydata.us/data/Result/search?countrycode=US&statecode=US:06&sampleMedia=Water&characteristicName=Temperature%2C%20water&startDateLo=01-01-2023&startDateHi=01-02-2023&mimeType=csv&zip=no&providers=STORET) | 3 | `ResultMeasure/MeasureUnitCode`: `"deg C"`; `ResultMeasureValue`: `9.5`, `0`, `-0.1`; `ActivityDepthHeightMeasure/MeasureUnitCode`: `"m"` | **seen** |
| [EPA WQP dissolved oxygen, same scope](https://www.waterqualitydata.us/data/Result/search?countrycode=US&statecode=US:06&sampleMedia=Water&characteristicName=Dissolved%20oxygen%20(DO)&startDateLo=01-01-2023&startDateHi=01-02-2023&mimeType=csv&zip=no&providers=STORET) | 3 | `ResultMeasure/MeasureUnitCode`: `"mg/L"`, `"%"`; `ResultMeasureValue`: `10.48`, `91.8` | **seen**; same characteristic, different units |
| [EPA WQP pH, same scope](https://www.waterqualitydata.us/data/Result/search?countrycode=US&statecode=US:06&sampleMedia=Water&characteristicName=pH&startDateLo=01-01-2023&startDateHi=01-02-2023&mimeType=csv&zip=no&providers=STORET) | 3 | `ResultMeasure/MeasureUnitCode`: `"None"`, `"Mole/L"`; `ResultMeasureValue`: `6.982329`, `7.54` | **seen**; source reports both assignments for pH |

## Unit columns

`unit_desc` (NASS), `Unit` (ERS and FAO), and WQP `ResultMeasure/MeasureUnitCode`, `ActivityDepthHeightMeasure/MeasureUnitCode`, `ActivityTopDepthHeightMeasure/MeasureUnitCode`, `ActivityBottomDepthHeightMeasure/MeasureUnitCode`, `ResultDepthHeightMeasure/MeasureUnitCode`, `DetectionQuantitationLimitMeasure/MeasureUnitCode`. The latter four occur in WQP headers; sample depth value `0.00` paired with `"m"`. Names and values are heterogeneous: uppercase/lowercase, slash paths, symbols, abbreviations, words and compounds. WQP `"%"` is a literal known symbol; `deg C` and `mg/L` are not exact `°C`/`mg/l` strings. `Unit` could fail an exact case-sensitive rule; `unit_desc` and WQP names fail it outright. ERS `Attribute` mixes metric identity and unit.

## False positives

- FAO `Flag`: `"A"`, `"E"`, `"I"`, `"X"`; `Element`: `"Yield"`, `"Production"`; `Area`: `"Afghanistan"` (not an area measurement).
- WQP `StatisticalBaseCode`: `"Minimum"`, `"Mean"`, `"Maximum"`; `ResultStatusIdentifier`: `"Validated"`, `"Final"`; `CharacteristicName`: `"Temperature, water"`; `ResultSampleFractionText` blank. They are not unit columns.
- Davis catalog `units` itself can hold `"none"`, `"1 = WiFi; 2 = Ethernet"`, `"1 = Dynamic; 2 = Secondary; 3 = Public"`; `depth_unit` is a genuine unit field but nested metadata, not a row unit.
- Deere `VARIETY`: `"340LL 2026"`; `SECTIONID`: `7849`; no unit column. ERS `Current dollars` is a metric label, not a unit itself.

## Temperatures

WQP spells water temperature `deg C`, with negative `-0.1`; `CharacteristicName` identifies water vs air. Arable `maxt`/`mint` are absolute daily extrema; `temp_0_max` etc. index soil depth (0 = 10 cm), not degrees; dictionary says `°C or °F (calculated from °C)`. Arable `lfairdelta` explicitly means leaf-to-air temperature **difference** but has ordinary `°C or °F`, not `delta °C`/`Δ°F`; `gdd` is `°C-days`. Davis `temp`, `temp_out`, `temp_last_1` use `degrees Fahrenheit` in metadata, no suffix; the third-party converter defaults to Celsius. No temperature differences explicitly marked by Davis or WQP samples; WQP extrema are not deltas.

## Surprising

- NASS units include objects (`TREES`, `OPERATIONS`) and denominators (`BU / PLANTED ACRE`), not just dimensions.
- WQP's pH unit inconsistency and dissolved-oxygen mixed scales require characteristic-aware parsing; don't put `mg/L` and `%` on the same axis.
- No numeric values observed in this slice carry embedded units; ERS category strings and Deere/Arable/Davis metadata are the alternatives. Counts are descriptive, not population-wide prevalence.
