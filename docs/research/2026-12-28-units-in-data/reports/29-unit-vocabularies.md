# Unit vocabularies and spellings

## Sources

| Dataset/API/format | URL | Where | Exact names / sample values | Evidence |
|---|---|---|---|---|
| UCUM specification and essence XML | [spec](https://ucum.org/ucum), [XML](https://raw.githubusercontent.com/ucum-org/ucum/master/ucum-essence.xml) | 4 | `Code`, `CODE`, `printSymbol`: `Cel` / `CEL` / `°C`; `[degF]` / `[DEGF]` / `°F`; `K` / `K` / `K` | seen |
| UN/CEFACT Rec 20 rev. 17 (2021), public mirror of committed official workbook | [CSV](https://raw.githubusercontent.com/datasets/unece-units-of-measure/master/data/units-of-measure.csv), [provenance](https://raw.githubusercontent.com/datasets/unece-units-of-measure/master/README.md) | 3, 4 | `CommonCode`, `Name`, `Symbol`: `CEL` / `degree Celsius` / `°C`; `FAH` / `degree Fahrenheit` / `°F`; `KWH` / `kilowatt hour` / `kW·h` | seen |
| QUDT Units | [Celsius](https://qudt.org/vocab/unit/DEG_C), [Fahrenheit](https://qudt.org/vocab/unit/DEG_F), [kelvin](https://qudt.org/vocab/unit/K), [energy](https://qudt.org/vocab/unit/KiloW-HR) | 4 | `qudt:symbol`: `°C`, `°F`, `K`, `kW·h`; `qudt:ucumCode`: `Cel`, `[degF]`, `kW.h`; `qudt:uneceCommonCode`: `CEL`, `FAH`, `KWH` | seen |
| OM 2 ontology and UCUM crosswalk | [ontology](https://raw.githubusercontent.com/HajoRijgersberg/OM/master/om-2.0.rdf), [crosswalk](https://raw.githubusercontent.com/HajoRijgersberg/OM/master/om-2-ucum.ttl) | 4 | `om:symbol`: `°C`, `°F`, `K`; `om:alternativeLabel`: `centigrade`; `om:alternativeSymbol`: `kW·h`, `kWh`; `skos:notation`: `Cel`, `[degF]`, `kW.h` | seen |
| schema.org | [unitCode](https://schema.org/unitCode), [unitText](https://schema.org/unitText), [examples](https://raw.githubusercontent.com/schemaorg/schemaorg/main/data/examples.txt) | 3, 4 | `unitCode`: `G21` (cup); `unitText`: `calories`; values `3/4`, `100` are separate | seen |
| Wikidata unit records | [Celsius](https://www.wikidata.org/wiki/Special:EntityData/Q25267.json), [Fahrenheit](https://www.wikidata.org/wiki/Special:EntityData/Q42289.json), [kelvin](https://www.wikidata.org/wiki/Special:EntityData/Q11579.json), [energy](https://www.wikidata.org/wiki/Special:EntityData/Q182098.json), [P5061](https://www.wikidata.org/wiki/Property:P5061) | 4 | `unit symbol` (P5061): Celsius `℃`, `°C`; Fahrenheit `°F`, `℉`; kelvin `K`; energy `kWh`, `кВт⋅ч` | seen |
| BIPM SI Brochure / base units | [brochure](https://www.bipm.org/en/publications/si-brochure), [base units](https://www.bipm.org/en/measurement-units/si-base-units) | 4 | `kelvin` / `K`; `ampere` / `A`; brochure section “Writing unit symbols and names” | seen |
| NIST SI guide / temperature | [symbols](https://www.nist.gov/pml/special-publication-811/nist-guide-si-chapter-6-rules-and-style-conventions-printing-and-using), [values](https://www.nist.gov/pml/special-publication-811/nist-guide-si-chapter-7-rules-and-style-conventions-expressing-values), [temperature](https://www.nist.gov/pml/owm/si-units-temperature) | 4 | `30.2 °C` (not `30.2°C` or `30.2° C`); `K`; `°F` | seen |
| Pint default unit definitions | [source](https://raw.githubusercontent.com/hgrecco/pint/master/pint/default_en.txt) | 4 | `degC`, `degreeC`, `celsius`; `degF`, `degreeF`; `degK`, `°K`, `degree_Kelvin` | seen |
| NOAA GHCN-Daily documentation | [readme](https://www.ncei.noaa.gov/pub/data/ghcn/daily/readme.txt) | 4 | `TMAX` / `TMIN`: `tenths of degrees C`; `MDTX`: `tenths of degress C` (as published) | seen |
| SUEWS issue, public model output table | [issue](https://github.com/UMEP-dev/SUEWS/issues/3225) | 2 | `Surface temperature of grass (deg C)`: `16.7 -> 26.0`; `T2 (deg C)`: `20.86 -> 20.92` | seen |
| Matter bridge issue | [issue](https://github.com/athombv/com.athom.matter-bridge/issues/13) | 5 | Title: `Fahrenheit is interpreted as Celcius`; `Fahrenheit` versus `Celcius` | seen |

## Unit columns and false positives

The vocabulary-table columns actually holding units are `CommonCode`, `Name`, `Symbol` (Rec 20); `Code`, `CODE`, `printSymbol` (UCUM XML); `qudt:symbol`, `qudt:ucumCode`, `qudt:uneceCommonCode`, `rdfs:label` (QUDT); `om:symbol`, `om:alternativeSymbol`, `rdfs:label` (OM); `unitCode`, `unitText` (schema examples); and Wikidata’s `unit symbol` (P5061). Most are metadata, not a companion column in an observation table. The Rec 20 table is a dictionary, not evidence that ordinary tables put units in `CommonCode`; its `Symbol` can be blank, e.g. `10` / `group`. No non-unit `unit`-named column was observed in these sources.

UCUM explicitly defines `C` = coulomb and `F` = farad, not Celsius/Fahrenheit; `K` = kelvin. Thus blindly matching any text column is hazardous: `F`/`M` sex codes, `S`/`M`/`L` sizes, and element/country abbreviations can collide. This is an inferred risk; these sources did not provide those categorical datasets. The SUEWS `W m-2` is explicitly a different unit, not a temperature.

## Temperatures and differences

UCUM case-sensitive `Cel` / `[degF]` versus case-insensitive `CEL` / `[DEGF]`; the variants are incompatible, and the spec discourages case-insensitive forms unless necessary. `CEL` also happens to be the Rec 20 code; `FAH` is Rec 20, not UCUM; `KWH` is Rec 20, while QUDT/OM map energy to UCUM `kW.h`. Do not lowercase indiscriminately.

NIST: `°C` and `°F` require the degree sign; kelvin is `K`, not `°K`. Symbols are upright, unchanged in plural, and not followed by a period except at sentence end. Pint explicitly lists `°K` and `degK` as older aliases supported for compatibility; QUDT says kelvin was previously called degree Kelvin. `deg C` occurs in public SUEWS output; `Celcius` occurs in the public Matter issue title; neither is a standard spelling. Wikidata separately defines [degree Celsius difference](https://www.wikidata.org/wiki/Special:EntityData/Q69362731.json) (`°C`) and [degree Fahrenheit difference](https://www.wikidata.org/wiki/Special:EntityData/Q69364146.json) (`℉`). NIST states 1 Celsius interval = 1 K = 1.8 Fahrenheit degrees. SUEWS uses `->` to show two settings, not a dedicated difference field.

## Surprises

- Schema.org `unitCode` accepts a three-character UN/CEFACT code or a URL; other codes need a prefix plus colon. `unitText` is fallback human text, not another coded vocabulary.
- OM lists `kWh` as an alternative, `kW h` as primary, and `kW·h` as another alternative; QUDT uses `kW·h`. Unicode `℃` / `℉` are distinct from `°C` / `°F` in Wikidata, which stores symbols per language.
- UCUM `C` is not an alias for `Cel`: a case-sensitive parser can distinguish them, but a generic case-folded unit detector cannot.
