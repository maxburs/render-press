# Chemistry, materials and lab instruments

Locations: 1 values; 2 names; 3 separate column; 4 external metadata; 5 nowhere. `seen` = fetched; `docs` = documentation; `unverified` = secondary, native unverified. Multiple locations allowed.

## Sources

| Dataset/API/format | URL | Location | Exact names and sample values | Status |
|---|---|---|---|---|
| PubChem compound property CSV | [CSV](https://pubchem.ncbi.nlm.nih.gov/rest/pug/compound/cid/2244,702,962/property/MolecularFormula,MolecularWeight,ExactMass,TPSA/CSV), [schema](https://pubchem.ncbi.nlm.nih.gov/pcfe/docs/markdown/pug-rest.md) | 4 | `MolecularFormula`, `MolecularWeight`, `ExactMass`, `TPSA`: `C9H8O4`, `180.16`, `180.04225873`; `C2H6O`, `46.07`. Docs give molecular weight `g/mol`, not an output column. | seen/docs |
| PubChem assay summary CSV | [CSV](https://pubchem.ncbi.nlm.nih.gov/rest/pug/compound/cid/1000,1001/assaysummary/CSV) | 2 | `Activity Value [uM]`: `870.0000000000`, `14.1254000000`, blank; `Activity Name`: `IC50`, `Potency`. | seen |
| PubChem detailed assay CSV | [CSV](https://pubchem.ncbi.nlm.nih.gov/rest/pug/assay/aid/1000/CSV?sid=26736081,26736082,26736083) | 4 (row) | `PUBCHEM_RESULT_TAG`, `IC50`, `IC50 StdDev`, `Inhibition 1`: row `RESULT_UNIT` has `NONE`, `PERCENT`; `RESULT_ATTR_CONC_MICROMOL` has `100`, `40`; values `95.5`, `98.28`. | seen |
| PubChem periodic table CSV | [CSV](https://pubchem.ncbi.nlm.nih.gov/rest/pug/periodictable/CSV) | 5 (property units not in CSV), 4 (not sourced here) | `Symbol`, `Name`, `MeltingPoint`: `C`/`Carbon`/`3823`; `K`/`Potassium`/`336.53`; `Pa`/`Protactinium`/`1845`. | seen |
| NIST WebBook water, gas thermochemistry | [table](https://webbook.nist.gov/cgi/cbook.cgi?ID=C7732185&Units=SI&Mask=1) | 2,3 | `Quantity`, `Value`, `Units`, `Temperature (K)`: `-241.826 ± 0.040` / `kJ/mol`; `188.835 ± 0.010` / `J/mol*K`. | seen |
| NIST WebBook water, condensed thermochemistry | [table](https://webbook.nist.gov/cgi/cbook.cgi?ID=C7732185&Units=SI&Mask=2) | 2,3 | `Quantity`, `Value`, `Units`, `Temperature (K)`: `-285.830 ± 0.040` / `kJ/mol`; `69.95 ± 0.03` / `J/mol*K`. | seen |
| NIST WebBook water, phase change | [table](https://webbook.nist.gov/cgi/cbook.cgi?ID=C7732185&Units=SI&Mask=4) | 2,3 | `Quantity`, `Value`, `Units`: `Tboil` / `373.17 ± 0.04` / `K`; `Ptriple` / `0.0061` / `bar`; `ρc` / `17.9` / `mol/l`. | seen |
| Materials Project API schema | [OpenAPI](https://api.materialsproject.org/openapi.json), [examples](https://docs.materialsproject.org/downloading-data/using-the-api/examples.md) | 4 | `band_gap`: `eV`; `formation_energy_per_atom`: `eV/atom`; `volume`: `Å³`; `density`: `g/cm³`; `temperatures`: `K`; `free_energy`: `kJ/mol`; docs example `mp-149`, `Si-O`. | seen (schema)/docs |
| Materials Project public OPTIMADE | [API](https://optimade.materialsproject.org/v1/structures?filter=id=%22mp-149%22) | 4,5 | `elements`, `chemical_formula_reduced`, `lattice_vectors`: `["Si"]`, `Si`, `3.333573`; no unit in response. | seen |
| Onset HOBOware export | [manual PDF](https://www.hobodataloggers.com/content/files/resources-documents/12730-AE%20HOBOware%20User%27s%20Guide.pdf) | 2,4 | `Measurement`, `Units` are dialog columns, not data columns; configurable headers with `°F`, `RH`; serial number/label can appear in headers. | docs |
| HOBO soil-temperature export parser | [secondary parser](https://raw.githubusercontent.com/mccar454/Hoboware-Soil-Temp-Compiler/main/SoilTempCompiler.py) | 2 | `Ch: 1 - Temperature   (°C)` (three spaces), `Date-Time (EST/EDT)`, `#`; values `53`, `00` are timestamp-string replacements, not readings. | seen (parser), unverified (native file) |
| Lascar EasyLog USB | [manufacturer](https://lascarelectronics.com/software/easylog-software/easylog-usb/) | 5 (export layout unverified) | Docs promise Excel export; no CSV headers shown. | docs |
| Lascar public preprocessing scripts | [script](https://raw.githubusercontent.com/lukas202420/CB_Lascar_PreProcessing/main/up2date/good_lascar_seasonality_too.py), [notebook](https://raw.githubusercontent.com/lukas202420/CB_Lascar_PreProcessing/main/up2date/!_jupyter_lascar_processor.ipynb) | 2,5 | `Time`, `T`, `RH`, `Td`; alternative `Temperature (°C)`, `RH (%)`, `Dew Point (°C)`; notebook `Celsius(�C)`, `Humidity(%rh)`, `Dew Point(�C)` (literal replacement char); no raw numeric samples. | seen (scripts), unverified (native CSV) |
| BMG plate-reader public CSV | [CSV](https://raw.githubusercontent.com/tadaskluonis/BMGPlateReaderPython/main/temp.csv) | 5 | `0`, `10`, `20` … `120`; values `17.0`, `20.33333333333337`, `26.66666666666663`. No unit; possibly transformed, not native. | seen (file), unverified (native format) |
| PheraStar TR-FRET public parser | [parser](https://raw.githubusercontent.com/kuraisle/plate-reader/main/app.py) | 2,4,5 | `Content`, `Well`, `Raw Data (337/665 A)`, `Raw Data (337/620 B)`; `Time` is a first-row marker. UI asks `seconds`, `minutes`, `hours`; no raw numeric samples. | seen (parser), unverified (native CSV) |
| QuantStudio3 public converter | [README](https://raw.githubusercontent.com/samt9892/quantstudio/main/README.md), [parser](https://raw.githubusercontent.com/samt9892/quantstudio/main/quantstudio3.R) | 2,5 | `.xls` `Well Position`, `Cycle`, `Delta Rn`, `CT`, `Tm1`…`Tm4`; manually structured `Comments`: `54`, `5`, `1` correspond to `Annealing temperature (°C)`, `primer concentration (uM)`, `primer volume (uL)`. | seen (secondary), unverified (native file) |
| Testo 174, 175/177, ComSoft | [174 specs](https://www.manualslib.com/manual/3281780/Testo-174.html?page=6), [export](https://www.manualslib.com/manual/1583297/Testo-400.html?page=18), [ComSoft XML](https://www.manualslib.com/manual/4816432/Testo-Comsoft-Cfr-3-4.html?page=47) | 4,5 (native CSV unverified) | Specs: `0 to 100 % RH`, `-20 to +70 °C`; `Date/Time`, `Lines`, `From time mark` are readout selectors. Export to Excel via copy/paste; XML exists. No raw CSV headers. | docs (manual mirrors) |

## Unit columns

- NIST `Units`: `kJ/mol`, `J/mol*K`, `K`, `bar`, `mol/l`; exact case and `*` preserved. Genuine separate per-row column.
- PubChem `RESULT_UNIT` is a **row tag**, not a column; across measurements: `NONE`, `PERCENT`, blank; `RESULT_ATTR_CONC_MICROMOL` is another row: `100`, `40`. Fails a name/value-column heuristic.
- HOBO dialog `Units` is UI, not data. No separate unit column confirmed for instrument CSVs above.

## False positives

- PubChem `Symbol`: `C` carbon, `K` potassium, `B` boron, `F` fluorine, `Pa` protactinium (also `H`, `N`, `S`, `V`, `W`, `Cd`); possible collisions: Celsius/coulomb, kelvin, byte, Fahrenheit/farad, pascal, henry, newton, siemens, volt, watt, candela (case-sensitive `cd`). `Gy` is gray, not an element; `Gd` gadolinium, `Y` yttrium. `C9H8O4`, `C2H6O`, `H2O`, `Si`, `TiO2` are formulas, not units. [PubChem](https://pubchem.ncbi.nlm.nih.gov/rest/pug/periodictable/CSV), [Materials Project](https://docs.materialsproject.org/downloading-data/using-the-api/examples.md).
- PubChem `CovalentUnitCount` means number of covalently bound units, not a unit column. `XLogP` is a partition coefficient, not an inline unit; `HBondDonorCount` is a count. Materials Project `Edge.K` means an XAS K edge, not kelvin.

## Temperatures and surprises

- Seen: `Temperature (K)`, `Temperature (°C)`, `Dew Point (°C)`, `Ch: 1 - Temperature   (°C)`, `Celsius(�C)`, `Dew Point(�C)`, `°F`, `°C`, `K`; `T`, `Td`, `Tm1`–`Tm4` carry no inline unit. No explicit temperature-difference marker or `°K` seen; NIST `ΔfH°` is enthalpy difference.
- PheraStar header `337/665 A` is a wavelength/channel-like identifier, not a unit ratio; `337/620 B` is a second channel. No numeric unit columns confirmed for plate readers.
- PubChem assay summary’s literal `uM` is ASCII; NIST retains `J/mol*K`; Lascar’s notebook has encoding replacement `�C`. No reliable prevalence rate from this purposive sample.
