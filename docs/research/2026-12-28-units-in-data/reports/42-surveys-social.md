# Surveys, social data and sports: unit evidence

## Sources

`seen` = fetched and read; `docs` = documentation only; `1–5` are the brief’s locations. Counts below are observations, not population estimates.

| Dataset/API/format | Units | Exact columns and sample values | Evidence |
|---|---|---|---|
| [Census ACS PUMS 2023 dictionary](https://www2.census.gov/programs-surveys/acs/tech_docs/pums/data_dict/PUMS_Data_Dictionary_2023.csv) | 4 | `SEX`: `1`=Male, `2`=Female; `JWMNP`: `1`–`200` minutes; `WKHP`: `1`–`98` hours, `99`=99+; `ELEP`: `$3`–`$9999` monthly | seen |
| [GSS 2024 official codebook R3a](https://gss.norc.org/content/dam/gss/get-documentation/pdf/codebook/GSS%202024%20Codebook%20R3a.pdf) | 2/4 | `SEX`: `1`=MALE, `2`=FEMALE, `D`=DON'T KNOW; `POLVIEWS`: `1`=EXTREMELY LIBERAL, `7`=EXTREMELY CONSERVATIVE; `TVHOURS`: `0`=0 HOURS, `1`, `2` | seen |
| [GSS 2002 Likert percentages, Plotly mirror](https://raw.githubusercontent.com/plotly/datasets/master/gss_2002_5_pt_likert.csv) | 5 (numeric percentages; headers are response labels) | `Strongly Agree`: `41.93786982`; `Agree`: `47.18934911`; `Neither Agree nor Disagree`: `9.097633136`; not percent-suffixed | seen; secondary derived CSV |
| [Pew ATP Wave 139 public topline](https://www.pewresearch.org/politics/wp-content/uploads/sites/4/2023/12/PP_2023.12.14_GOP-primaries_TOPLINE.pdf) | 1/5 (percent signs in report prose; topline grid numeric) | `SATIS`: `Satisfied`=`22`, `Dissatisfied`=`77`; `PRICANDSAT_R`: `Very satisfied`, `Somewhat satisfied`, `Somewhat dissatisfied`, `Very dissatisfied` | seen |
| [Pew data-access documentation](https://www.pewresearch.org/short-reads/2021/10/22/how-to-access-pew-research-center-survey-data/) | 4 | Original export: SPSS `.sav`; older ASCII; `.csv` via conversion; questionnaire serves as codebook; `readme` describes constructed variables; no actual microdata columns verified | docs |
| [ESS10 gender (public GraphQL metadata)](https://ess.sikt.no/en/datafile/f37d014a-6958-42d4-b03b-17c29e481d3d/262?tab=1) | 4 | `gndr`: `1`=Male, `2`=Female, `9`=No answer; question says `CODE SEX, respondent` | seen; API `https://api.nsd.no/graphql` |
| [ESS10 scales/time (same public API)](https://ess.sikt.no/en/datafile/f37d014a-6958-42d4-b03b-17c29e481d3d/262?tab=1) | 4 | `ppltrst`: `0`=You can't be too careful, `10`=Most people can be trusted; `happy`: `0`=Extremely unhappy, `10`=Extremely happy; `netustm`: minutes in label, `6666`=Not applicable | seen |
| [OpenPsychometrics PWE CSV](https://raw.githubusercontent.com/haghish/openpsychometrics/main/PWE_data/data.csv) and [codebook](https://raw.githubusercontent.com/haghish/openpsychometrics/main/PWE_data/codebook.txt) | 4 | `Q1A`: `4`, `1`, `5`; `gender`: `1`=Male, `2`=Female, `3`=Other; `Q1E`: `4225`, `5552` milliseconds; `introelapse`: `5`, `21` seconds | seen; public mirror |
| [Apparel size data](https://raw.githubusercontent.com/Abhay-Shankur/apparel-size-prediction/main/cleaned_size_chart_data.csv) | 2 | `Size Purchased`: `S`, `L`, `M`; `Size Exchanged`: `XL`, `S`, `M`; `Height (cm)`: `188`, `164`; `Weight (kg)`: `74`, `67` | seen |
| [SmartFit size data](https://raw.githubusercontent.com/drishtidwivedi2005/SmartFit-Body-Size-Prediction/main/smartfit_dataset.csv) | 2 | `Size`: `M`, `L`, `S`, `XS`, `XL`; `Gender`: `Male`, `Female`; `Height_cm`: `170`, `182`; `Weight_kg`: `65`, `85` | seen |
| [Student grades CSV (public download)](https://www.kaggle.com/api/v1/datasets/download/deepshikha0105/student-grades) | 5 | `PH-121`: `B-`, `A`; `HS-101`: `D+`, `D`; `CGPA`: `2.205`, `2.008`; other grades include `C`, `F`, `WU` | seen |
| [NRCD collegiate running: athletes](https://raw.githubusercontent.com/National-Running-Club-Database/national_running_club_database_public_dataset/main/athlete.csv) | 5 (codes) | `gender`: `M`, `F` | seen |
| [NRCD running event definitions](https://raw.githubusercontent.com/National-Running-Club-Database/national_running_club_database_public_dataset/main/running_event.csv) | 1/5 | `event_name`: `55m`, `100m`, `4x220yd`, `Mile` | seen |
| [NRCD course/weather CSV](https://raw.githubusercontent.com/National-Running-Club-Database/national_running_club_database_public_dataset/main/course_details.csv) | 2/4/5 | `gender`: `F`, `M`; `temperature`: `55.63`, `58.5`; `real_feel`: `52.77`, `57.61`; `rain_mm`: blank, `0.19`; `visibility_m`: `10000.0` | seen |
| [Jakarta 5K/10K result CSVs](https://github.com/gbudidarma/jrf2026-results-api) and [events JSON](https://raw.githubusercontent.com/gbudidarma/jrf2026-results-api/main/events.json) | 1/2/4 | `event_name`: `Samsung Galaxy 5K`, `Le Minerale 10K`; `distance_km`: `5`, `10`; `Gender`: `Male`, `Female`; `KM 3.4`: `9:39`; `KM 3.9`: `12:02`; `Time`: `00:14:47` | seen; public scraped mirror |

## Unit columns

No true separate unit column found: not `unit`, `units`, `unit_of_measurement`, `uom`, or an alternative. `TYPEHUGQ` in Census means type of *housing unit*, not measurement: `1`=Housing unit, `2`=Institutional group quarters, `3`=Noninstitutional group quarters. `ELEFP`/`GASFP` are cost-status flags, not unit columns. `distance_km` is a measurement column, not a unit column; Jakarta event names encode the distance twice (name and numeric field).

## False positives and frequency

- NRCD has 12,534 `F` and 19,252 `M` athlete rows (public CSV counts); a subset containing only women would be `F` only. `F` could be mistaken for bare Fahrenheit, but official `°F` is distinct; `M` could be a prefix or molarity, not a standalone SI base unit.
- Apparel purchased: `S` 2,070, `M` 1,971, `L` 1,970, `XS` 1,968, `XL` 2,021; exchanged: `S` 2,529, `M` 1,979, `L` 2,949, `XL` 2,543. All `S`/`M`/`L` could collide with siemens, molarity/mega prefix, and litre if bare symbols are accepted; `s`/`m` case is distinct.
- Grades: `A` 3,480, `B` 2,680, `C` 1,606, `F` 121; plus `A+`/`A-` etc. `A` is ampere, `C` could be Celsius without degree or coulomb, `F` farad. Do not treat a single known token as proof.
- `5K`/`10K` are race distances, not kelvin, especially if only K-bearing text is accepted. In Jakarta these event names coexist with explicit `distance_km`; in NRCD `event_name` also contains `55m`, `100m`, `4x220yd`, `Mile`, so distance is categorical event identity, not a column’s unit. Census/GSS/ESS sex are usually `1`/`2`, not M/F, in the examined formats.

## Temperatures

NRCD: `temperature`, `real_feel`, `dew_point`, all unsuffixed; `55.63`, `52.77`, `31.75` in one row. The [README](https://raw.githubusercontent.com/National-Running-Club-Database/national_running_club_database_public_dataset/main/README.md) cites OpenWeatherMap but does not say Fahrenheit/Celsius in the CSV documentation; I found no explicit difference/Δ field. GSS `TEMPGEN`/`TEMPGEN1` ask about a rise in the world’s temperature, not a physical measurement or marked difference. No other survey temperature measurements found.

## Surprises

- Census codebook explicitly defines `JWMNP` in minutes and `WKHP` in hours/week; `SEX` and categorical `TYPEHUGQ` are numeric, not letter codes. No separate units there.
- ESS/PWE numeric Likert scales are not physical units; textual labels live in metadata. GSS reserved `D` and `S` are not units either.
- Pew microdata is login-gated (not fetched); formats and public topline were checked. ESS download is login-gated; public metadata was fetched. No claim about prevalence across all surveys: these are targeted examples.
