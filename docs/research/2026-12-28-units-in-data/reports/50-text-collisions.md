# Text collisions with unit symbols

## Sources

Where: 1 values, 2 names, 3 separate column, 4 external metadata, 5 nowhere. These are deliberately code-heavy samples, not a representative corpus. “Seen” means fetched; “docs” means documentation only.

| Dataset/API/format | Where | Exact names and quoted samples | Status |
|---|---|---|---|
| [ISO country list](https://raw.githubusercontent.com/datasets/country-list/main/data.csv) | 5 | `Code`: `"GB"`, `"KG"`, `"MS"`, `"PT"`, `"IN"`; `Name`: `"United Kingdom"`, `"Kyrgyzstan"`, `"Montserrat"`, `"Portugal"`, `"India"` | seen |
| [NOAA GHCN FIPS countries](https://www.ncei.noaa.gov/pub/data/ghcn/daily/ghcnd-countries.txt) | 5 | `CODE`: `"GB"` (Gabon), `"UK"` (United Kingdom), `"MB"` (Martinique), `"KG"` (Kyrgyzstan), `"IN"` (India) | seen |
| [NOAA GHCN states/provinces](https://www.ncei.noaa.gov/pub/data/ghcn/daily/ghcnd-states.txt) | 5 | `CODE`: `"MB"` (Manitoba), `"MS"` (Mississippi), `"IN"` (Indiana) | seen |
| [NOAA GHCN station inventory](https://www.ncei.noaa.gov/pub/data/ghcn/daily/ghcnd-stations.txt) | 5 | `STATE`: `"MB"`, `"MS"`, `"IN"`; first station IDs `"CAN05010547"`, `"US1MSAC0002"`, `"US1INAD0001"` | seen |
| [US Census 2020 state codes](https://www2.census.gov/geo/docs/reference/codes2020/national_state2020.txt) | 5 | `STATE`: `"IN"`, `"MS"`; `STATE_NAME`: `"Indiana"`, `"Mississippi"` | seen |
| [Nasdaq other-exchange directory](https://www.nasdaqtrader.com/dynamic/SymDir/otherlisted.txt) | 5 | `ACT Symbol`: `"KB"` (KB Financial Group), `"MS"` (Morgan Stanley), `"B"` (Barrick), `"C"` (Citigroup), `"F"` (Ford) | seen |
| [Nasdaq-listed directory](https://www.nasdaqtrader.com/dynamic/SymDir/nasdaqlisted.txt) | 5 | `Symbol`: `"KG"` (Kestrel Group), `"MSFT"` (Microsoft) | seen |
| [MASS cats CSV](https://vincentarelbundock.github.io/Rdatasets/csv/MASS/cats.csv), [docs](https://vincentarelbundock.github.io/Rdatasets/doc/MASS/cats.html) | 4 | `Sex`: `"F"`, `"M"`; `Bwt`: `"2"`, `"2.1"`; `Hwt`: `"7"`, `"7.4"`; docs: kg and g | seen |
| [UCI Abalone data](https://archive.ics.uci.edu/ml/machine-learning-databases/abalone/abalone.data), [docs](https://archive.ics.uci.edu/ml/machine-learning-databases/abalone/abalone.names) | 4 | `Sex` (headerless data): `"M"`, `"F"`, `"I"` (infant); `Length`, `Diameter`, `Height`: `mm` in docs | seen |
| [Clothing-size CSV](https://raw.githubusercontent.com/monak12/clothing_size_predictor/main/data/sizing_data.csv), [source/provenance](https://github.com/monak12/clothing_size_predictor) | 4 | `size`: `"S"`, `"M"`, `"L"`; `weight`: `"50"`, `"61"`; `height`: `"160.02"`, `"165.1"`; docs: kg/cm | seen |
| [Periodic-table JSON](https://raw.githubusercontent.com/Bowserinator/Periodic-Table-JSON/master/PeriodicTableJSON.json) | 3, 2 | `symbol`: `"C"`, `"K"`, `"F"`, `"B"`; `density_unit`: `"g/L"`; `density_g_cm3`: `0.0001786` | seen |
| [NYC restaurant grades](https://data.cityofnewyork.us/resource/43nn-pn8j.csv?$select=grade,count(*)&$group=grade&$order=grade) | 5 | `grade`: `"A"`, `"B"`, `"C"`, `"N"`, `"P"`, `"Z"`; blank also present | seen |
| [UK Ofqual CSV format](https://assets.publishing.service.gov.uk/media/69c6a598cdfd19de13d0f7f8/Vocational_quarterly_file_format.csv) | 4 | `Name`: `"Certification End Date"`; `Description of Regular Expression`: `"Format accepted dd/mm/yyyy"`; `"Month"` values `"January"`, `"February"` | seen |
| [EBI MONDO tuberculosis](https://www.ebi.ac.uk/ols4/api/ontologies/mondo/terms?iri=http%3A%2F%2Fpurl.obolibrary.org%2Fobo%2FMONDO_0018076) | 5 | `label`: `"tuberculosis"`; `synonyms`: `"TB"`, `"active tuberculosis"` | seen |
| [Vega-Lite aggregation](https://vega.github.io/vega-lite/docs/aggregate.html) | 4 | `op`: `"min"`, `"max"`; `"min"` means minimum, not minute; operation in configuration, not an observed data row | docs |
| [NOAA GHCN daily format](https://www.ncei.noaa.gov/pub/data/ghcn/daily/readme.txt), [sample](https://www.ncei.noaa.gov/pub/data/ghcn/daily/all/USW00094728.dly) | 4 | `ELEMENT`: `"TMAX"`, `"TMIN"`; `MFLAG1`: `"B"`, `"C"`, `"F"`, `"K"`; `QFLAG1`: `"K"`, `"M"` | seen |

## Unit columns

Only `density_unit` above holds real measurement units, `"g/L"`; it is separate, not named `unit` exactly. NOAA’s `ELEMENT` holds measurement **codes** (`TMAX` etc.), not unit symbols; units come from external docs. No `unit`, `units`, `unit_of_measurement` or `uom` was found in these sources.

## False positives and rates

- ISO: five selected collisions in 249 country rows (2.0%); each once. NOAA FIPS has 219 codes; `GB` means Gabon but ISO `GB` is United Kingdom; NOAA uses `UK`. `MB` is Martinique in NOAA FIPS but Manitoba in NOAA’s state list. `MS` is Montserrat in ISO, Mississippi in state lists, Morgan Stanley in tickers; Microsoft’s ticker is `MSFT`, not `MS`. `KG` is Kyrgyzstan in ISO and Kestrel Group in Nasdaq. `KB` is KB Financial Group, not a byte unit, in Nasdaq.
- NOAA state inventory: `IN` 2,108, `MB` 772, `MS` 691 among 133,041 stations (3,571/133,041 = 2.68%); among 89,059 with a state field, 4.01%. Counts are inventory, not global incidence estimates.
- `M/F`: cats 97/144 `M`, 47/144 `F`; UCI Abalone 1,528 `M`, 1,307 `F`, 1,342 `I` out of 4,177 (M/F combined 67.9%).
- `S/M/L`: clothing data 21,924/119,734 `S`, 29,712 `M`, 17,587 `L` (57.8% combined); extended sizes `"XXS"`, `"XL"`, etc. keep the domain clear.
- NYC `grade`: B 17,841; C 12,594; together 20.85% of 145,997 nonblank grades (150,274 blanks separately). `B`, `C`, `F` are also ticker identifiers; `C`, `K`, `F`, `B` are element symbols. NOAA’s flag `K` is conversion from knots, not kelvin.

## Temperatures

NOAA documents `TMAX`/`TMIN` as tenths of degrees C; raw values include `-17` and `-72` (−1.7/−7.2 °C). `TMIN` is minimum, not minute; no separate temperature-difference field identified. `mm` is millimeters in NOAA and UCI, but month in Ofqual’s `dd/mm/yyyy`. The `min` collision is verified as an operation name, not as a raw column value; no public row-level rate claimed.

## Surprises

- The same spelling crosses standards and industries (`GB`, `MS`, `MB`, `KG`); a vocabulary-only detector cannot safely disambiguate it.
- `TB` is explicitly a tuberculosis synonym in a public ontology; no row-level rate is claimed. `KB` is a real stock ticker, not just a hypothetical code.
- `M`/`F` alone can be a complete column domain; the `I` in Abalone is a useful disambiguator, but a detector accepting “at least one” known token still misclassifies it.
