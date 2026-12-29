# Industrial data: units

## Sources

`seen` = fetched and read; `docs` = documentation (possibly search-indexed); `unverified` = not independently checked. Numbers are brief categories 1–5. No frequency estimate: formats and samples, not a weighted survey. Three raw CSVs: zero embedded units or unit columns.

| Source | Where | Exact names | Sample values | Evidence |
|---|---|---|---|---|
| [OPC UA Part 8: EUInformation](https://reference.opcfoundation.org/specs/OPC-10000-8/5.6.4) | 4 | `namespaceUri`, `unitId`, `displayName`, `description` | `"h"`, `"m/s"`, `"degree Fahrenheit"` | seen |
| [OPC UA additive-manufacturing unit table](https://reference.opcfoundation.org/specs/OPC-40540/6.4) | 4 | `UnitId`, `DisplayName`, `Description`, `UNECE Code` | `"°C"`, `"°F"`, `"CEL"` | seen |
| [Sparkplug B specification](https://github.com/eclipse-sparkplug/sparkplug/blob/master/specification/src/main/asciidoc/chapters/Sparkplug_6_Payloads.adoc) | 4, 5 | `properties.keys`, `properties.values`; only standardized property key: `Quality` | `"Quality"`, `192`, `500` | seen |
| [Clarify Sparkplug B example](https://docs.clarify.io/developers/tools/mqtt-broker/formats/sparkplug-b) | 4 | `engUnit`, `property-engUnit`; `properties.keys`/`values` | `"°C"`, `"%"`; values `23.52`, `64.12` | seen |
| [PI Web API calculation response](https://docs.aveva.com/bundle/pi-web-api-reference/page/help/controllers/calculation/actions/getatrecorded.html) / [indexed official example](https://context7.com/websites/aveva_bundle_pi-web-api-reference/llms.txt?tokens=10000) | 3 | `Items.Timestamp`, `Items.UnitsAbbreviation`, `Items.Value` | `"m"`, `12.3` | seen (indexed official example) |
| [PI Web API point](https://github.com/raouldke/PI-Web-API-Client-DotNet/blob/master/docs/Model/PIPoint.md), [attribute](https://github.com/raouldke/PI-Web-API-Client-DotNet/blob/master/docs/Model/PIAttribute.md), [stream](https://github.com/raouldke/PI-Web-API-Client-DotNet/blob/master/docs/Api/StreamApi.md) | 4, 5 | `EngineeringUnits`, `DefaultUnitsName`, `desiredUnits` | `"string"` (schema type), not literal values | seen; official client generated from Swagger |
| [PI AF official Attribute sample](https://docs.aveva.com/bundle/pi-web-api-reference/page/help/controllers/attribute/actions/get.html) / [indexed example](https://context7.com/websites/aveva_bundle_pi-web-api-reference/llms.txt?tokens=10000) | 4 | `DefaultUnitsName`, `DefaultUnitsNameAbbreviation` | `"liter"`, `"L"` | seen (indexed official example) |
| [PI UOM class official sample](https://docs.aveva.com/bundle/pi-web-api-reference/page/help/controllers/unitclass/actions/get.html) | 4 | `CanonicalUnitName`, `CanonicalUnitAbbreviation` | `"watt"`, `"W"` | docs (official search result) |
| [Ignition tag properties](https://www.docs.inductiveautomation.com/docs/8.3/platform/tags/tag-properties) | 4 | `engUnit` (Engineering Units); `engLow`, `engHigh` are limits | manually entered or list-selected; no literal unit example | seen |
| [Ignition historian query](https://www.docs.inductiveautomation.com/docs/8.3/appendix/scripting-functions/system-historian/system-historian-queryRawPoints) / [CSV export](https://www.docs.inductiveautomation.com/docs/8.3/platform/scripting/scripting-examples/export-tag-historian-to-csv) | 2, 5 | wide `path1_val`, `path2_val`, `timestamp`; tall `path`, `value`, `quality`, `timestamp`; `columnNames` aliases | `"MyTagAlias"`, `"OtherTagAlias"`; `"Wide"`, `"TALL"` | seen |
| [Ignition CSV historian](https://www.docs.inductiveautomation.com/docs/8.3/ignition-modules/tag-historian/tag-history-providers#csv-historian) | 2, 5 | timestamp column followed by value columns; header holds tag names | no literal data example | seen |
| [Siemens WinCC CSV structure](https://docs.tia.siemens.cloud/r/en-us/v21/displaying-tags-basic-panels-panels-comfort-panels-rt-advanced-rt-professional/displaying-tags-with-runtime-advanced-and-panels-panels-comfort-panels-rt-advanced/the-structure-of-a-.csv-file-with-tags-panels-comfort-panels-rt-advanced) | 5 | `VarName`, `TimeString`, `VarValue`, `Validity`, `Time_ms` | `1` valid, `0` error | docs (official search snippets; direct transport failed) |
| [Rockwell FactoryTalk Historian ME manual: export](https://www.manualsdir.com/manuals/579441/rockwell-automation-1756-hist2g-factorytalk-historian-me-22-1756-hist1g-factorytalk-historian-me-22.html?page=64), [columns](https://www.manualsdir.com/manuals/579441/rockwell-automation-1756-hist2g-factorytalk-historian-me-22-1756-hist1g-factorytalk-historian-me-22.html?page=63), [tag units](https://www.rockwellautomation.com/en-us/docs/studio-5000-application-code-manager/5-01/library-object-manager-help-ditamap/library-object-manager-overview/library-content/add-ft-historian-content/historian-tag-properties.html) | 4, 5 | Points: `Select`, `Name`, `Value`, `Timestamp`, `Type`; tag property `Engineering Units` | `"Boolean"`, `"String"`; `points.csv` | seen (manual mirror); docs (official tag-property snippet) |
| [SCADA normal CSV](https://raw.githubusercontent.com/davidivory/ICS-Telemetry-Dataset/main/scada/normal/scada_normal.csv) | 5 | `timestamp`, `device_id`, `protocol`, `event_type`, `tag`, `value`, `severity`, `source_ip` | `"closed"`, `"override"`, `"20.9"` | seen; synthetic |
| [Modbus normal telemetry CSV](https://raw.githubusercontent.com/davidivory/ICS-Telemetry-Dataset/main/modbus/normal/modbus_normal.csv) | 5 | `register`, `value`; also `timestamp`, `device_id`, `protocol`, `event_type`, `severity`, `source_ip` | `40049` → `65.4`; `40054` → `73.2` | seen; synthetic |
| [Modbus Studio logger](https://modbusstudio.com/manual/logger/) | 2, 5 | `Timestamp`, `HR00010_Int16`, `HR00020_Float32`; optional register Notes as headers | `1000`, `25.5`; `"Temperature Sensor"` (Notes example) | seen; documentation sample |
| [ModbusManager CSV](https://modbusmanager.com/modbus-to-csv-logging.html) | 2 | wide `timestamp;L1_V;L2_V;kW`; long `timestamp;tag;value` | `230,4`, `229,8`, `12,7`; tag `"L1_V"` | seen; documentation sample |
| [Centrifugal pump operational CSV](https://zenodo.org/records/15301820/files/A_2024-04-10.csv?download=1) / [data dictionary](https://zenodo.org/records/15301820) | 4, 5 | `A_ACR_Mot.TV`, `A_Pres.PV`, `A_Temp.PV`, `Barometer`, `Temperature` | `17.9765625`, `0.4514935612678528`, `20.47815704345703`; dictionary: `"°C"`, `"bar"`, `"mbar"` | seen; real facility data |

## Unit columns

No plain `unit`, `units`, `unit_of_measurement` or `uom` column appeared in the CSV samples. `UnitsAbbreviation` is a per-item PI field; `DefaultUnitsName`/`DefaultUnitsNameAbbreviation` are attribute metadata; `EngineeringUnits` is point metadata. `engUnit` is Ignition tag metadata and a Sparkplug/Clarify convention, not a standardized Sparkplug key. OPC `displayName`/`DisplayName` carries symbols, `description`/`Description` full names, `unitId`/`UnitId` integer IDs, and `namespaceUri` identifies the vocabulary. The OPC/PI examples include symbols, words and codes; no blank-unit behavior was established. The separate CSVs seen have no unit column.

## False positives

- Modbus Studio’s `HR00010_Int16`/`HR00020_Float32`: type suffixes, not units; `Timestamp` is not a unit. ModbusManager explicitly mentions `0012` as a **unit ID** (slave/device identifier); Excel can convert it to `12`.
- SCADA’s `value` is mixed: `"closed"`, `"override"` and numbers; `tag` is an identifier, e.g. `T104`; `severity` is `"info"`. These are not units. Modbus telemetry `register` is an address (`40049`); `protocol` is `"Modbus"`.
- ModbusManager’s `kW` is a tag/header in wide CSV and a `tag` value in long CSV, not a standalone unit field. PI `Type` `"Boolean"`/`"String"` and Sparkplug `Quality` `192`/`500` are not units. `engLow`/`engHigh` are numeric limits, not units.

## Temperatures

OPC recommends `"°C"`/`"°F"` (codes `CEL`/`FAH`, IDs `4408652`/`4604232`); Part 8 also includes `"°C"` and explicitly cites `"°F"`. Clarify demonstrates `"°C"` in `engUnit`; the pump dictionary labels `A_ACR_Mot.TV`, `A_ACR_Pmp.TV`, `A_Temp.SV` and `Temperature` as `"°C"`. The actual CSV instead spells `A_Temp.PV` and `A_Pres.PV` (dictionary says `.SV`), so suffixes do not reliably identify meaning. No temperature-difference field or notation was seen; OPC’s table separately has `"m/K"`, not a temperature-difference convention. No Kelvin degree (`°K`), `temp_c`, `tempF`, `maxtempC` or `degC` was observed in these sources.

## Surprising

- Sparkplug’s sole standardized property key is `Quality`; engineering unit names are convention. Birth can carry metric names; later alias-only data can omit them.
- PI explicitly says `desiredUnits` cannot be set when the stream is a point (points are not AF UOM-associated), though point `EngineeringUnits` exists separately. Don’t equate them.
- Ignition’s 8.3 raw historian has no unit field in either wide or tall layouts; its CSV import expects header-defined tag names, not separate units.
- Siemens’ CSV header has no unit column; `Validity` `1`/`0` is data quality. Rockwell’s 2.2 manual shows a single-point archive export named `<point>_ArchiveInfo.csv`; no archive-column layout/unit field was shown.
