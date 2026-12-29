# Clinical and lab data

## Sources

| Source | Mark | Start column and value | Code | Unit location/unit | End: mode, column and value | Other times in row |
|---|---|---|---|---|---|---|
| [MIMIC-IV ICU stays](https://physionet.org/content/mimic-iv-demo/1.0/icu/icustays.csv.gz) | seen | `intime` `2154-04-24 23:03:44` | T | values: datetime | end `outtime` `2154-05-02 15:55:21`; length `los` `7.7025115740740739` | — |
| [MIMIC-III ICU stays](https://physionet.org/content/mimiciii-demo/1.4/ICUSTAYS.csv) | seen | `intime` `2164-10-23 21:10:15` | T | values: datetime | end `outtime` `2164-10-25 12:21:07`; length `los` `1.6325` | — |
| [MIMIC-IV input events](https://physionet.org/content/mimic-iv-demo/1.0/icu/inputevents.csv.gz) | seen | `starttime` `2132-12-15 20:15:00` | T | values: datetime | end `endtime` `2132-12-15 20:16:00` | `storetime` `2132-12-15 20:11:00` |
| [MIMIC-IV admissions](https://physionet.org/content/mimic-iv-demo/1.0/core/admissions.csv.gz) | seen | `admittime` `2196-02-24 14:38:00` | T | values: datetime | end `dischtime` `2196-03-04 14:02:00` | `deathtime` blank; `edregtime` `2196-02-24 12:15:00`; `edouttime` `2196-02-24 17:07:00` |
| [eICU patient](https://physionet.org/content/eicu-crd-demo/2.0.1/patient.csv.gz) | seen | `hospitaladmitoffset` `-2258`; ICU start implicit `0` | O | docs: minutes | end `hospitaldischargeoffset` `366`; `unitdischargeoffset` `344` | `hospitaladmittime24` `23:36:00`; `unitadmittime24` `13:14:00` (D); discharge clocks `19:20:00`, `18:58:00` |
| [eICU medication](https://physionet.org/content/eicu-crd-demo/2.0.1/medication.csv.gz) | seen | `drugstartoffset` `1396` | O | docs: minutes | end `drugstopoffset` `2739` | `drugorderoffset` `134`; `drugordercancelled` `No` |
| [eICU infusion](https://physionet.org/content/eicu-crd-demo/2.0.1/infusiondrug.csv.gz) | seen | `infusionoffset` `5043` | O | docs: minutes | none; next same-drug row could be inferred, not provided | `drugrate` `0.5`; a later row `6991` has `drugrate` `0` |
| [eICU lab](https://physionet.org/content/eicu-crd-demo/2.0.1/lab.csv.gz) | seen | `labresultoffset` `-647` (draw) | O | docs: minutes | none; `labresultrevisedoffset` `-631` is entry, not end | — |
| [eICU treatment](https://physionet.org/content/eicu-crd-demo/2.0.1/treatment.csv.gz) | seen | `treatmentoffset` `838` (entry) | O | docs: minutes | none | `activeupondischarge` `False`; another row `True` |
| [VitalDB clinical](https://physionet.org/content/vitaldb/1.0.0/clinical_data.csv) | seen | `casestart` `0`; `opstart` `1668` | O | docs: seconds | end `caseend` `11542`; `opend` `10368`; `aneend` `10848` | `anestart` `-552`; `adm` `-236220`; `dis` `627780`; `icu_days` `0` |
| [VitalDB lab](https://physionet.org/content/vitaldb/1.0.0/lab_data.csv) | seen | `dt` `-154782` | O | docs: seconds | none | `name` `cl`; `result` `100` |
| [OMOP observation period](https://physionet.org/content/mimic-iv-demo-omop/0.9/1_omop_data_csv/observation_period.csv) | seen | `observation_period_start_date` `2110-11-30` | T | values: date | end `observation_period_end_date` `2110-12-10` | — |
| [OMOP visit occurrence](https://physionet.org/content/mimic-iv-demo-omop/0.9/1_omop_data_csv/visit_occurrence.csv) | seen | `visit_start_datetime` `2112-11-06 11:05:00` | T | values: datetime | end `visit_end_datetime` `2112-11-06 11:05:00` | `visit_start_date` `2112-11-06`; `visit_end_date` `2112-11-06` |
| [OMOP drug exposure](https://physionet.org/content/mimic-iv-demo-omop/0.9/1_omop_data_csv/drug_exposure.csv) | seen | `drug_exposure_start_datetime` `2177-07-16 22:00:00` | T | values: datetime | end `drug_exposure_end_datetime` `2177-07-17 21:00:00` | `drug_exposure_start_date` `2177-07-16`; `drug_exposure_end_date` `2177-07-17`; `days_supply` blank |
| [CDISC SDTM AE examples](https://github.com/hakupao/sdtm-pedia/blob/main/knowledge_base/domains/AE/examples.md) | seen | `AESTDY` `1`; `AESTDTC` `2005-10-13T13:05` | O; T | `DY`: study day; values: datetime | end `AEENDY` `1`; `AEENDTC` `2005-10-13T19:00` | `AEENRF` `AFTER` in another row; `AEENDTC` blank |

## Numbers with a unit in the name

`AESTDY`/`AEENDY`: `DY` denotes study day; offsets with day 1 as reference, not Unix/arbitrary. `icu_days`: length, not start/end. eICU `hospitaladmitoffset`, `hospitaldischargeoffset`, `unitdischargeoffset`, `drugstartoffset`, `drugstopoffset`, `drugorderoffset`, `infusionoffset`, `labresultoffset`, `labresultrevisedoffset`, `treatmentoffset` have no unit in their names: docs say minutes. VitalDB `casestart`, `caseend`, `anestart`, `aneend`, `opstart`, `opend`, `adm`, `dis`, `dt` have no unit in their names: docs say seconds. No numeric Unix start/end seen; `Time24` is a 24-hour clock, not a numeric offset.

## Lengths of spans and runs

MIMIC-IV ICU: `0.023726852`–`20.528680556` days (140); inputs: `60`–`538800` seconds (20,404); admissions: `4020`–`3881760` seconds (275). eICU unit stays: `0`–`66499` minutes (2,520). VitalDB recording: `1640`–`62494` seconds (6,388); case 1 surgery `8700` seconds, anesthesia `11400`. OMOP observation-period calendar: `2110-01-04`–`2202-08-26`, not one run. CDISC example: `13:05`–`19:00` = 5h55m, both study days `1`.

## Unfinished or missing

MIMIC-IV ICU/input starts and ends and admissions discharge had no blanks in these demos. eICU medication `drugstopoffset`: `NULL` allowed; `-1` occurs 86 times, `0` 3,072, and negatives include `-19`. eICU treatment `activeupondischarge=True` flags discharge-active treatment. CDISC `AEENDTC`/`AEENDY` blank and `AEENRF=AFTER` means continuing past study reference. OMOP visit end is required; if still inpatient use data-pull date/time, or infer it; optional datetime is NULL when time unavailable. VitalDB case `4476`: `aneend=-3691470416`; case `1563`: `adm=dis=-3685366320`—undocumented extreme negatives, not blanks.

## What the rules get wrong

- **1/4:** eICU `drugstartoffset=1396` and `drugstopoffset=2739` are true minute offsets but have no unit or `start`/`stop` words; rule 1 would require a flag and rule 4 would not pick them. VitalDB `opstart=1668`/`opend=10368` and MIMIC `intime`/`outtime` also lack recognized words/units; `casestart=0` has a start word but no unit.
- **3/4:** CDISC `AESTDY=1`, `AEENDY=1` and `AESTDTC=2005-10-13T13:05` coexist: same event, not conflicting start/end. Mixing datetime and relative day as endpoints would be wrong; study days alone show zero width and miss 5h55m.
- **5:** eICU `hospitaladmitoffset=-2258` is before ICU origin; `unitdischargeoffset=344` is ICU discharge, not hospital discharge `366`. Rule 5 would display negative offsets if asked; it would also conflate separate patient origins without grouping.
- **6:** eICU `drugstopoffset=-1` and `0` are observed; docs specify NULL, not either value, for missing. Treating negatives as empty would misrepresent spans. VitalDB `aneend=-3691470416` would yield an implausible negative span.

## Surprises

- eICU [patient](https://eicu.mit.edu/eicutables/patient/), [medication](https://eicu.mit.edu/eicutables/medication/), [infusion](https://eicu.mit.edu/eicutables/infusiondrug/), [lab](https://eicu.mit.edu/eicutables/lab/) and [treatment](https://eicu.mit.edu/eicutables/treatment/) docs define origins; `unitAdmitOffset` does not exist, always `0`. Medication is orders, not proof of administration.
- VitalDB [documentation](https://physionet.org/content/vitaldb/1.0.0/) explains recording origin; lab tests can predate it. MIMIC [ICU](https://mimic.mit.edu/docs/iv/modules/icu/icustays.html) `los` is fractional days; [input](https://mimic.mit.edu/docs/iv/modules/icu/inputevents.html) boluses end one minute later.
- [OMOP schema](https://raw.githubusercontent.com/OHDSI/CommonDataModel/main/inst/csv/OMOP_CDMv5.4_Field_Level.csv) allows inferred ends. [SDTM](https://raw.githubusercontent.com/hakupao/sdtm-pedia/main/knowledge_base/chapters/ch04_general_assumptions.md) forbids day 0 and subtracting study days for duration; AE rows are illustrative, not trial data.
