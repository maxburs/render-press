# `unit` that does not mean units of measure

## Sources

Locations: 1 values, 2 column name, 3 separate column, 4 external metadata, 5 nowhere. **Seen** = fetched; **docs** = official documentation/examples; **unverified** = not independently fetched. All rows below are seen or docs. No prevalence denominator was available: examples establish existence, not the fraction of all public CSVs.

| Dataset/API/format | URL | Where | Exact names and sample values | Status |
|---|---|---|---|---|
| systemd `list-units` | [systemctl](https://www.freedesktop.org/software/systemd/man/latest/systemctl.html) | 5 for measurement (none); 2 for type in unit names | `UNIT`: `systemd-journald.service`, `boot-efi.mount`, `systemd-tmpfiles-clean.timer` | docs |
| systemd journal | [journal fields](https://www.freedesktop.org/software/systemd/man/latest/systemd.journal-fields.html) | 5; unit is an identifier | `UNIT`, `USER_UNIT`; documented matching pattern `UNIT=name.service` / `USER_UNIT=name.service` | docs |
| Ukraine war military units | [CSV](https://raw.githubusercontent.com/simonhuwiler/uawardata/master/data/csv/units_current.csv) | 5 | `unit`: `1st Guards Tank Army`, `1st Tank Battalion`; `unitnumber`: `1`, `102?` | seen |
| American Civil War unit sizes | [CSV](https://raw.githubusercontent.com/jrnold/acw_battle_data/master/rawdata/unit_sizes/unit_sizes.csv) | 5 | `unit_type`: `infantry company`, `artillery section`; `mean`: `45.4761904761905`, `25` | seen |
| San Francisco Building Permits | [API CSV](https://data.sf.gov/resource/i98e-djp9.csv?$limit=3&$select=unit,unit_suffix&$where=unit%20%3E%200&$order=unit%20desc), [schema](https://data.sf.gov/api/views/i98e-djp9/columns.json) | 5 | `unit`: `9101.0`, `101.0`; `unit_suffix`: `A`, `B`, `C`; `existing_units`: `1.0` | seen |
| Washington DC residential addresses | [schema](https://maps2.dcgis.dc.gov/dcgis/rest/services/DCGIS_DATA/Property_and_Land_WebMercator/FeatureServer/68?f=pjson), [A](https://maps2.dcgis.dc.gov/dcgis/rest/services/DCGIS_DATA/Property_and_Land_WebMercator/FeatureServer/68/query?where=UNIT_NUMBER%3D%27A%27&outFields=UNIT_NUMBER%2CUNIT_TYPE&resultRecordCount=1&f=pjson), [B](https://maps2.dcgis.dc.gov/dcgis/rest/services/DCGIS_DATA/Property_and_Land_WebMercator/FeatureServer/68/query?where=UNIT_NUMBER%3D%27B%27&outFields=UNIT_NUMBER%2CUNIT_TYPE&resultRecordCount=1&f=pjson) | 5 | `UNIT_NUMBER`: `A`, `B`; `UNIT_TYPE`: `CONDO`; `UNIT_ID`: integer identifier | seen |
| University transcripts | [CSV](https://raw.githubusercontent.com/e-c-centric/data-science-prosit-resources/main/prosit_2_3/transcripts.csv), [dictionary](https://raw.githubusercontent.com/e-c-centric/data-science-prosit-resources/main/prosit_2_3/data_dictionary.md) | 5 (the quantity is credit/course units) | `unit`: `0.0`, `0.5`, `1.0`; `semester_units_earned`: `4.0`, `4.5` | seen |
| University of Hawaii course catalog mirror | [CSV](https://raw.githubusercontent.com/UH-CI/UH-courses/main/manoa_courses.csv), [dictionary](https://raw.githubusercontent.com/UH-CI/UH-courses/main/README.md) | 5 | `num_units`: `V`, `3`; dictionary calls it credit units but does not explain `V` | seen |
| eICU demo hospital patient CSV | [CSV preview](https://physionet.org/content/eicu-crd-demo/2.0.1/patient.csv.gz) | 5 | `unittype`: `Med-Surg ICU`, `SICU`; `unitstaytype`: `admit`, `stepdown/other`; `wardid`: `91`, `103` | seen |
| MIMIC-IV demo ICU stays | [CSV preview](https://physionet.org/content/mimic-iv-demo/2.2/icu/icustays.csv.gz) | 5 | `first_careunit`, `last_careunit`: `Neuro Stepdown`, `Trauma SICU (TSICU)` | seen |
| LDAP schema and Microsoft AD | [RFC 4519 §2.20](https://www.rfc-editor.org/rfc/rfc4519.html#section-2.20), [PowerShell example](https://learn.microsoft.com/en-us/powershell/module/activedirectory/get-adorganizationalunit?view=windowsserver2025-ps) | 5 | `ou`: `Finance`, `Human Resources`; `Name`: `Sales`, `Marketing`; `DistinguishedName`: `OU=Sales,OU=UserAccounts,DC=FABRIKAM,DC=COM` | docs |
| Battle Cats game tables | [CSV](https://raw.githubusercontent.com/ASM-21/bc-dataset/main/samples/en/units.csv), [stats CSV](https://raw.githubusercontent.com/ASM-21/bc-dataset/main/samples/en/unit_form_stats.csv), [dictionary](https://github.com/ASM-21/bc-dataset) | 2/4 for frame-based stats; 5 for entity ID | `unit_id`: `0`, `1`, `2`; `time_between_attacks_frames`: `30`, `60`; `hp`: `100`, `200` | seen |
| IBM Planning Analytics workshop | [CSV](https://raw.githubusercontent.com/IBM/pa-bob-agents/main/lab-01-bob-planning-analytics-mcp/assets/dim_department.csv) | 5 | `business_unit`: `Production`, `Engineering`, `Services`; `parent_dept`: `BU-PROD`, `BU-ENG` | seen |
| San Francisco department hierarchy | [CSV](https://data.sf.gov/api/v3/views/j2hz-23ps/export.csv?accessType=DOWNLOAD) | 5 | `Unit Code`: `232065`, `232116`; `Unit Name`: `MYR Housing & Community Dev`, `PRT Port Commission (Portwide)` | seen |
| Amazon seller data / financial sample | [Amazon CSV](https://raw.githubusercontent.com/datspy/datasets/main/amazon_seller_api_data.csv), [financial CSV](https://raw.githubusercontent.com/rohitgillela/SALES_FINANICAL_DATASET/main/Sample_financial_dataset.csv) | 5; quantities and prices, not unit labels | `unit_price`: `11.34`, `37.73`; `units_sold`: `21`, `29`; `Unit_Price`: `68.35`, `77.92`; `Units_Sold`: `581`, `802` | seen |

## Unit columns

None of the above is a physical unit-label column. The apparent exception `unit` in transcripts is a **decimal quantity** of academic credit, not a label or an adjacent unit for another column. No false-positive `uom` column was found. No `units`-exact header was seen in these examples; related spellings were `units_sold`/`Units_Sold` and `existing_units`.

## False positives and prevalence

- **Strongest exact-name false positives:** military `unit` is text; SF `unit` is numeric (149,084 populated values / 1,299,453 rows, ≈11.5%); transcript `unit` is decimal (91,398 records). Requiring a text column would avoid the latter two but not military `unit`.
- **Common by domain:** systemd is a standard Linux export/schema; LDAP OU is a standards-level organizational concept. Hospital examples use `unittype`, `first_careunit`/`last_careunit`, not exact `unit` in the fetched schemas. SF’s public hierarchy has `Unit Code`/`Unit Name`, not `unit`.
- **Suffixes are common but not matched by an exact allowlist:** `unit_id` (DC apartment ID and Battle Cats, 886 EN units); `unit_price`/`units_sold` (two public sales examples); `business_unit` (IBM workshop; SF has `Unit Name`). These are not measurement labels.
- **Dropping the name rule:** DC’s actual apartment identifiers `A`, `B` and SF suffixes `A`, `B`, `C`, `F` are plausible chemical-element/unit-letter false positives if single-letter unit recognition is permissive. `0`/`1` (game IDs and course credits) can also be mistaken if quantity/count tokens are accepted. Numeric IDs are better excluded by column type.

## Temperatures

No temperature names/values or marked temperature differences were observed in these `unit` fields; this slice did not assess temperature datasets.

## Surprising

- SF’s `unit` is typed numeric and `unit_suffix` separately carries letters; DC stores letters directly in `UNIT_NUMBER`.
- The same `unit` spelling means a military organization, a housing identifier, and a decimal course-credit quantity. The proposed known-unit-value requirement is a useful defense; a text field containing unit names alone is not.
