# Personal health and fitness exports

## Sources

“Seen” = fetched a public schema, sample fixture, parser or documentation; it does not imply an account export was accessed. `1` values, `2` name, `3` row unit field, `4` metadata, `5` nowhere. Quoted values are fixture/parser examples only; no personal identifiers.

| Source | Where | Exact names / sample values | Evidence |
|---|---|---|---|
| [Apple Health XML sample](https://github.com/tdda/applehealthdata/blob/master/testdata/export6s3sample.xml) / [synthetic converter fixture](https://github.com/krumjahn/applehealth/blob/main/tests/test_exporter.py) | 3, 4 | `Record.unit`, `value`: `"count"`, `"mi"`; `value`: `"12"`, `"1.5"` | seen |
| [Apple Health workout/summary XML](https://github.com/tdda/applehealthdata/blob/master/testdata/export6s3sample.xml) | 3, 4 | `durationUnit="min"`, `totalDistanceUnit="km"`, `totalEnergyBurnedUnit="kcal"`, `activeEnergyBurnedUnit="kcal"` | seen |
| [Apple Health CSV converter](https://github.com/jameno/Simple-Apple-Health-XML-to-CSV/blob/master/apple_health_xml_convert.py) | 3, 5 | `type`, `value`, `unit`; output headers include `sourceName`, `startDate` | seen |
| [Google Fit Takeout daily metrics](https://github.com/DavidMetcalfe/Google-Fit-consolidate-data-export/blob/main/Parse%20Google%20Fit%20Daily%20Activity%20Metrics.py) | 2, 5 | `Calories (kcal)`, `Distance (m)`, `Average heart rate (bpm)`, `Average weight (kg)`, `Low latitude (deg)`; `Heart Points` unsuffixed | seen: parser documents input headers; no data rows |
| [Health Connect skin temperature](https://developer.android.com/health-and-fitness/health-connect/features/skin-temperature) | 4 | `baseline`, `deltas`; `Temperature.celsius(37.0)`, `celsius(0.5)`, `celsius(-0.7)` | docs |
| [Fitbit Google Takeout weight fixture](https://github.com/kev-m/FitOut/blob/development/tests/test_weight.py) / [official export](https://support.google.com/fitbit/answer/14236615?hl=en) | 5 | `weight`, `bmi`, `fat`, `source`; `"130.2"`, `"17.59"`, `"API"`; `fat` is optional | seen: synthetic fixture |
| [Fitbit Takeout heart rate](https://github.com/kev-m/FitOut/blob/development/fitout/importers/heart_rate.py) | 2, 5 | CSV: `timestamp`, `beats per minute`: `"65.0"`, `"62.0"`; HRV: `timestamp,rmssd,nremhr,entropy`: `"29.232"`, `"49.623"` | seen: parser’s quoted input examples |
| [Fitbit resting heart rate JSON](https://github.com/kev-m/FitOut/blob/development/tests/data/resting_heart_rate-2024-03-01.json) | 5 | `dateTime`, `value.value`, `value.error`; `"54.01231098175049"`, `"6.787087440490723"` | seen: fixture |
| [Garmin Connect CSV template](https://github.com/pe-st/garmin-connect-export/blob/master/csv_header_default.properties) | 2, 5 | `Distance (km)`, `Average Speed (km/h or min/km)`, `Avg. Temp (°C)`, `Min. Temp (°C)`, `Max. Temp (°C)`; `Calories` unsuffixed | seen: converter schema; not native CSV |
| [Garmin Connect API sample](https://github.com/pe-st/garmin-connect-export/blob/master/json/activities-list.json) | 3, 4, 5 | `unitOfPoolLength`, `summarizedDiveInfo.weightUnit`, `visibilityUnit`: `null`; `timeZoneUnitDTO.unitKey="Europe/Paris"` in [activity sample](https://github.com/pe-st/garmin-connect-export/blob/master/json/activity_2541953812.json) | seen: sample JSON |
| [Withings official export](https://support.withings.com/hc/en-us/articles/31647944317201-Withings-App-Exporting-your-data) / [CSV cleaner](https://github.com/Ilymfa/withings-csv-cleaner/blob/main/README.md) | 2, 4 | `Weight (kg)`, `Fat mass (kg)`; output `BodyFatPct`, `Systolic`, `Diastolic`, `HeartRate`: `"77.80"`, `"18.12"` | seen: cleaner’s output example |
| [Oura retired CSV layout/API](https://github.com/marktron/oura-sync/blob/main/docs/columns.md) / [official schema](https://cloud.ouraring.com/v2/static/json/openapi-1.44.json) | 2, 4 | `Temperature Deviation (°C)`, `Temperature Trend Deviation`; `"0.15"`, `"-0.2"` in [synthetic fixture](https://github.com/marktron/oura-sync/blob/main/test/fixtures.ts); `Activity Burn` kcal | seen: reconstructed layout + official field docs |
| [Strava bulk export](https://support.strava.com/en-us/articles/15401919-how-do-i-export-my-strava-data) / [CSV parser](https://github.com/gifederspiel/Strava-Activities-Analysis/blob/main/data_processor.py) / [API](https://developers.strava.com/docs/reference/) | 2, 4, 5 | `Distance`, `Moving Time`, `Average Heart Rate`, `Max Heart Rate`, `Elevation Gain`; `"run"`, `"virtualrun"` (parser lowercases); API: distance in meters, elapsed time in seconds | seen: parser |
| [Cronometer biometrics fixture](https://github.com/PreritO/pycronometer/blob/main/tests/fixtures/biometrics.csv) | 3 | `Day,Time,Metric,Amount,Unit`; `"Weight","175.5","lb"`; `"Body Fat","18.2","%"` | seen: synthetic fixture; [official export docs](https://support.cronometer.com/hc/en-us/articles/360018760151-Account-Settings) |
| [Cronometer servings fixture](https://github.com/PreritO/pycronometer/blob/main/tests/fixtures/servings.csv) | 1, 2 | `Amount`: `"1 cup"`, `"4 oz"`; `Energy (kcal)`, `Protein (g)`, `Sodium (mg)`; raw `"150"`, `"5.0"`, `"74"` | seen: synthetic fixture |
| [MyFitnessPal export](https://support.myfitnesspal.com/hc/en-us/articles/360032273352-Export-your-nutrition-progress-and-exercise-data) / [CSV sample](https://github.com/SuryaTanwar/myfitnesspal-csv-to-grafana/blob/main/data/demo_data.csv) | 1, 2, 5 | `Date,Entry,Item,Amount,Calories,Carbs,Fat,Protein,Cholest,Sodium,Sugars,Fiber`; `"4.8 oz"`, `"1g"`, `"59mg"`, `"--g"`; `Calories` unsuffixed | seen: demo CSV |

## Unit columns

- Apple `unit`: `"count"`, `"km"`, `"mi"` in [synthetic converter test](https://github.com/krumjahn/applehealth/blob/main/tests/test_exporter.py); the converter [recognizes](https://github.com/krumjahn/applehealth/blob/main/src/healthai/health_data.py) `"count/min"`, `"ms"`, `"lb"`, `"Cal"` vs `"cal"`. XML `unit` is optional; category records can omit it.
- Apple workout/summary: `durationUnit`, `totalDistanceUnit`, `totalEnergyBurnedUnit`, `activeEnergyBurnedUnit`; these are not the generic `unit` field.
- [Apple iOS 14 DTD](https://github.com/artxgj/apple_health/blob/master/README.md) also declares `SensitivityPoint.frequencyUnit`, `leftEarUnit`, `rightEarUnit` (no values shown).
- Cronometer biometrics `Unit` (capital U): symbols/words in fixtures, e.g. `"lb"`, `"%"`. No UCUM or coded unit columns observed.
- Garmin JSON `unitOfPoolLength`, `weightUnit`, `visibilityUnit`: all null in sample; this does not establish a nonempty separate unit column for Garmin CSV. `timeZoneUnitDTO.unitKey` is a timezone identifier, not a measurement.

## False positives

- Fitbit `source="API"` and Garmin `timeZoneUnitDTO.unitKey="Europe/Paris"`: not measurements. Garmin `unitOfPoolLength` is a genuine unit field, but null; `weightUnit`/`visibilityUnit` likewise.
- Cronometer `Amount` is a quantity for biometrics but a serving label (`"1 cup"`, `"4 oz"`) in food; MyFitnessPal `Amount` similarly contains `"4.8 oz"`, `"1 cup"`, `"1 patty 151g."`. Do not treat these as per-row unit columns.
- `Calories` is unsuffixed in Garmin/Strava/MyFitnessPal; `Fat` in Fitbit vs `Fat (g)` in Cronometer vs `Fat` in MyFitnessPal: distinguish metric meaning, not spelling alone. Oura `Temperature Score` is a 1–100 score, not a temperature.

## Temperatures

Apple [HKUnit docs](https://developer.apple.com/documentation/healthkit/hkunit.md) describe quantity/unit pairing; [temperature units](https://developer.apple.com/documentation/healthkit/hkunit/degreecelsius().md) include Celsius and [Fahrenheit](https://developer.apple.com/documentation/healthkit/hkunit/degreefahrenheit().md); sample XML here has no temperature record. Garmin converter uses `Avg. Temp (°C)`, `Min. Temp (°C)`, `Max. Temp (°C)`; Withings exports all temperature in Celsius (official docs). [Strava CSV](https://github.com/gifederspiel/Strava-Activities-Analysis/blob/main/activities.csv) has `Max Temperature`, `Average Temperature`, `Weather Temperature`, without suffixes. Oura distinguishes `Temperature Deviation (°C)` and `Temperature Trend Deviation` (also °C); these are deviations, not absolute skin temperatures. Health Connect separates `baseline` and `deltas`; both can use Celsius or Fahrenheit, with deltas in the same units as baseline. No `temp_c`, `tempF`, `maxtempC`, `degC` or `°K` observed.

## Surprises

- Separate-row units are clear in Apple and Cronometer biometrics; most food/activity exports use headers or external semantics, not separate columns. No global prevalence can be inferred.
- MyFitnessPal embeds suffixes in *values* (`1g`, `59mg`) and uses `--g` for missing; Cronometer puts units in headers and leaves values bare.
- Fitbit raw JSON has `value.value` and `value.error`; `error` is a measurement uncertainty field, not a unit. Oura’s legacy headers include `Sleep Timin Score` and trailing whitespace in `Total Bedtime `.
- Apple’s XML `unit` vs `durationUnit` means a converter that preserves only `unit` drops workout units; `Cal` vs `cal` is case-sensitive (1,000×).
