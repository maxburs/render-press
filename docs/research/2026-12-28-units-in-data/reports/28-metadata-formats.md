# Table formats and unit metadata

Scope: public standards, actual public files, and clearly labeled examples. Location numbers follow the brief; `4` here means field/schema metadata, not a separate data column. `docs` = documentation/example, not evidence of dataset adoption; `seen` = fetched schema/data.

## Sources

| Name / URL | Location | Exact names / two or three values | Status |
|---|---|---|---|
| Frictionless [Table Schema](https://specs.frictionlessdata.io/table-schema/); [#216](https://github.com/frictionlessdata/datapackage/issues/216), [#537](https://github.com/frictionlessdata/datapackage/issues/537), [#607](https://github.com/frictionlessdata/datapackage/pull/607) | 4 | Field `unit`; proposal `unitSemantic`, `currency`, `factor`; `m/s`, `MW`, `MWh` (issue examples) | docs |
| [ENRAM descriptor](https://raw.githubusercontent.com/enram/data-challenge/master/data/bird-migration-altitude-profiles/datapackage.json) / [CSV](https://raw.githubusercontent.com/enram/data-challenge/master/data/bird-migration-altitude-profiles/bird-migration-altitude-profiles.csv) | 4 | `altitude`: `0.1`, `0.3`; `ground_speed`: `1.064074902348984`, `0.35834655765055146`; descriptor units `km`, `m/s` | seen |
| [Planet Microbe HOT descriptor](https://raw.githubusercontent.com/hurwitzlab/planet-microbe-datapackages/master/HOT-Chisholm/datapackage.json) / [TSV](https://raw.githubusercontent.com/hurwitzlab/planet-microbe-datapackages/master/HOT-Chisholm/CTD_profiles.tsv) | 4 | `CTDTMP`: `24.7401`, `24.7415`; `CTDPRS`: `0`, `2`; field property `pm:unitRdfType` | seen |
| [Camtrap schema](https://raw.githubusercontent.com/tdwg/camtrap-dp/main/deployments-table-schema.json) / [CSV](https://raw.githubusercontent.com/tdwg/camtrap-dp/main/example/deployments.csv) | 4 | `cameraHeight`: `1.30`, `0.70`; `cameraTilt`: `-15`, `-15`; descriptor `unit`: `m`, `°` | seen |
| W3C [CSVW metadata](https://www.w3.org/TR/tabular-metadata/); [implementation report](https://www.w3.org/2013/csvw/tests/reports/index.html) | 2, 4 | `Payscale Minimum (£)`: `17426`, `19546`; `Number of Posts in FTE`: `2`, `1`; namespaced column common properties supported | docs |
| [BAM TEM CSV](https://raw.githubusercontent.com/BAMresearch/DF-TEM-PAW/main/detection_runs.csv) / [CSVW sidecar](https://raw.githubusercontent.com/BAMresearch/DF-TEM-PAW/main/detection_runs-metadata.json) | 2, 4 | `Aging Temp [°C]`: `190.0`, `190.0`; `Aging Time [h]`: `1000.0`, `25000.0`; field property `qudt:unit` | seen |
| Apache [Arrow format](https://arrow.apache.org/docs/format/Columnar.html#extension-types) / [PyArrow field](https://arrow.apache.org/docs/python/generated/pyarrow.Field.html) | 4 | `key`, metadata `{"key":"Something important"}`; `ARROW:extension:name`, `ARROW:extension:metadata`; timestamp `MILLISECOND`, `MICROSECOND` | docs |
| Apache [Parquet metadata](https://parquet.apache.org/docs/file-format/metadata/) / [Thrift](https://raw.githubusercontent.com/apache/parquet-format/master/src/main/thrift/parquet.thrift) / [PyArrow writer](https://arrow.apache.org/docs/python/generated/pyarrow.parquet.write_table.html) | 4 | `key_value_metadata`, `ARROW:schema`; `MILLIS`, `MICROS` are temporal precision | docs |
| [GeoArrow extensions](https://geoarrow.org/extension-types.html) | 4 | `geoarrow.point`, `geoarrow.linestring`; CRS axes `Longitude`, `Latitude`, each `unit: "degree"` | docs |
| [pint-pandas reading](https://pint-pandas.readthedocs.io/en/latest/user/reading.html) | 1, 2, 4 | `ShaftSpeed`: `1200`, `1600`; `FlowRate`: `8.72`, `9.28`; second header `rpm`, `m^3 h^-1`; `mass`: `1 kg`, `1 lb`; output row `unit` | docs |
| Apache [Avro specification](https://avro.apache.org/docs/1.12.0/specification/) | 4 | Field `doc`; file `avro.schema`; arbitrary field attributes and file metadata permitted | docs |
| Rail Stream [SensorData](https://raw.githubusercontent.com/martourez21/railstream-schema-library/main/src/main/java/com/railstream/libraries/avro/SensorData.avsc) / [SensorOutput](https://raw.githubusercontent.com/martourez21/railstream-schema-library/main/src/main/java/com/railstream/libraries/avro/SensorOutput.avsc) / [README](https://github.com/martourez21/railstream-schema-library) | 3 | `unit`: `Celsius`, `Fahrenheit`, `PSI`; `temperature`: `75.5` in README example | seen schema; docs values |
| [JSON Schema annotations](https://json-schema.org/understanding-json-schema/reference/annotations); echemdb [schema](https://raw.githubusercontent.com/echemdb/metadata-schema/main/schemas/source_data.json) / [example](https://raw.githubusercontent.com/echemdb/metadata-schema/main/examples/file_schemas/source_data.yaml) | 2, 4 | `fieldUnits[].unit`: `V`, `mA cm-2`; `fieldMapping`: `E / V vs. RHE` → `E`, `j / mA cm\+(-2)` → `j` | seen |
| W3C [DCAT 3](https://www.w3.org/TR/vocab-dcat-3/) | 4 | `dcat:spatialResolutionInMeters`: `30.0`, `50000.0` (profile examples); `dcat:temporalResolution`: `P1M` | docs |
| Queensland [QDCAT profile](https://raw.githubusercontent.com/qg-qesd/metadata-schema/main/QDCAT-Profile.md) | 4 | `parameter / observed-property / unit-of-measure`: `unitless`, `milligrams per litre`; mapped to `qudt:unit` | docs |
| DDI [Codebook 2.6 variable](https://docs.ddialliance.org/DDI-Codebook/2.6/xmlschema/schemas/codebook_xsd/complexTypes/varType.html) / [analysis unit](https://docs.ddialliance.org/DDI-Codebook/2.6/xmlschema/schemas/codebook_xsd/elements/anlysUnit.html) | 4 | `measUnit`: `km`, `miles`; `anlysUnit`: `Household`, `constituency level` | docs |
| Croissant [spec 1.1](https://docs.mlcommons.org/croissant/docs/croissant-spec-1.1.html#using-external-vocabularies) / [integrations](https://raw.githubusercontent.com/mlcommons/croissant/main/README.md) | 4 | `cr:Field`; external `prov:wasDerivedFrom`; rating field `rating_scale`: `1-5 stars` (spec example) | docs |
| MLCommons [credit-g metadata](https://raw.githubusercontent.com/mlcommons/croissant/main/datasets/1.0/credit-g/metadata.json) | 4 | `duration`, `age` have generic field descriptions; dataset prose says `Duration in months`, `Age in years`; `checking_status`: `0<=X<200`, `<0` | seen |

## Unit columns

Rail Stream’s `unit` fields are row data: a string `Celsius`, `Fahrenheit`, or `PSI` (schema documentation); `SensorOutput.unit` is also a string but has no enumerated values. Pint-pandas generates a header/index row named `unit`, not a column, with `No Unit`, `rpm`, `kW`, `dimensionless` (and `percent` when explicitly changed). echemdb’s `fieldUnits` is an array of objects, each with `name` and `unit`: `E`/`V`, `j`/`mA cm-2`, `I`/`mA`. ENRAM and Camtrap use field-level `unit`, not row values.

## False positives

DDI `anlysUnit` means whom/what is analyzed (`Household`), not physical measurement; `measUnit` is separate. Rail Stream `unit` can describe temperature or pressure, so it does not unambiguously identify either column’s unit. Croissant `checking_status` holds ranges `0<=X<200`, `<0`; these are categories, not physical quantities. Pint-pandas `pump` contains `A`, `B`, `C`, and `No Unit` is a sentinel. CSVW `DiskRadiusValue [px]` and `Dilation Kernel Size [px]` in the BAM file have no QUDT unit in its sidecar; `px` is present only in the title.

## Temperatures

BAM `Aging Temp [°C]` → `DEG_C`; real values `190.0`. Planet `CTDTMP` → Unit Ontology [degree Celsius](https://www.ebi.ac.uk/ols4/api/ontologies/uo/terms?iri=http%3A%2F%2Fpurl.obolibrary.org%2Fobo%2FUO_0000027), `24.7401`, `24.7415`. Rail Stream documents `Celsius`, `Fahrenheit`. No explicit temperature-difference marker found in these examples. DDI offers an `origin` attribute for anchored scales, separate from `measUnit`.

## Anything surprising

- Frictionless permits arbitrary field properties but does not standardize `unit`; proposals are closed, yet real ENRAM, Planet Microbe and Camtrap publish custom field metadata.
- CSVW, Avro and JSON Schema permit extensions; the W3C/Apache/JSON Schema specs do not prescribe a general native field-unit property. CSVW has real QUDT use (BAM), while Croissant explicitly permits external vocabularies but its credit-g field metadata omits units present in prose.
- Arrow field metadata exists; no generic physical-unit extension was found in the [canonical list](https://arrow.apache.org/docs/format/CanonicalExtensions.html). GeoArrow is geospatial; Pint is an in-memory dtype, not evidence of an Arrow extension. Parquet has file-level key/value metadata but no native arbitrary field metadata; PyArrow stores its serialized schema under `ARROW:schema`.
- Croissant’s README names Kaggle, Hugging Face, OpenML and Google Dataset Search integrations: evidence of format adoption, not unit-field prevalence. QDCAT is a government profile, not native DCAT. The exact-name heuristic would miss field-level metadata and Pint’s header row.
