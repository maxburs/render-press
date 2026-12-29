# SDMX and international-statistics exports

## Sources

`seen` = fetched and read; `docs` = official documentation; samples below are literal. CSV observations are generally bare numbers, with units in separate fields or metadata. This is a qualitative sample, not a frequency estimate.

| Dataset/API/format | Status; location | Exact field(s) | Sample values |
|---|---|---|---|
| [Eurostat GDP CSV](https://ec.europa.eu/eurostat/api/dissemination/sdmx/2.1/data/NAMA_10_GDP/A.CP_MEUR.B1GQ.DE?format=SDMX-CSV&startPeriod=2021&endPeriod=2022) | seen; 3 | `unit`, `OBS_VALUE` | `CP_MEUR`, `3713090.0`, `4010630.0` |
| [Eurostat water CSV](https://ec.europa.eu/eurostat/api/dissemination/sdmx/2.1/data/ENV_WAT_RES/A.AQUI.M3_HAB.AL?format=SDMX-CSV&startPeriod=2018&endPeriod=2019) | seen; 3 | `unit`, `OBS_VALUE` | `M3_HAB`, `120.99`, `105.63` |
| [Eurostat unit codelist TSV](https://ec.europa.eu/eurostat/api/dissemination/sdmx/2.1/codelist/ESTAT/unit?format=TSV) | seen; 4 | `unit` codelist (TSV has no field header) | `DEGC	Degree Celsius`, `PC	Percentage`, `T	Tonne` |
| [Eurostat cooling degree days CSV](https://ec.europa.eu/eurostat/api/dissemination/sdmx/2.1/data/nrg_chdd_a?format=SDMX-CSV&lastNObservations=1) / [indicator codelist](https://ec.europa.eu/eurostat/api/dissemination/sdmx/2.1/codelist/ESTAT/indic_nrg?format=TSV) | seen; 3, 4 | `unit`, `indic_nrg`, `OBS_VALUE` | `NR`, `CDD` = `Cooling degree days`, `25.38` |
| [OECD CLI CSV, code-only](https://sdmx.oecd.org/public/rest/v1/data/OECD.SDD.STES,DSD_STES@DF_CLI,4.1/USA.M.LI...AA...?lastNObservations=2&format=csvfile) | seen; 3 | `UNIT_MEASURE`, `UNIT_MULT`, `OBS_VALUE` | `IX`, `0`, `100.9379` |
| [OECD CLI CSV, labels](https://sdmx.oecd.org/public/rest/v1/data/OECD.SDD.STES,DSD_STES@DF_CLI,4.1/USA.M.LI...AA...?lastNObservations=2&format=csvfilewithlabels) | seen; 3 | `UNIT_MEASURE`, `Unit of measure`, `UNIT_MULT`, `Unit multiplier` | `IX`, `Index`, `0`, `Units` |
| [OECD CLI dataflow/codelists](https://sdmx.oecd.org/public/rest/v1/dataflow/OECD.SDD.STES/DSD_STES@DF_CLI?references=all) | seen; 4 | `CL_UNIT_MEASURE` | `C` = `Degrees celsius`, `PC` = `Percentage change`, `IX` = `Index` |
| [IMF WEO SDMX CSV](https://api.imf.org/external/sdmx/2.1/data/IMF.RES,WEO,9.0.0/USA.NGDPD+NGDP_RPCH?startPeriod=2023&endPeriod=2023) | seen; 3 | `UNIT`, `SCALE`, `OBS_VALUE` | `USD`/`9`/`27825875000000`; `PT`/`0`/`2.918628` |
| [IMF WEO dataflow/codelists](https://api.imf.org/external/sdmx/2.1/dataflow/IMF.RES/WEO/9.0.0?references=all) | seen; 4 | `UNIT`, `CL_UNIT` | `DC` = `Degrees Celsius`, `IX` = `Index`, `PT` = `Percent` |
| [IMF DataMapper WEO indicators JSON](https://www.imf.org/external/datamapper/api/v1/indicators) | seen; 4 | `indicators.<code>.unit` | `Annual percent change`, `Billions of U.S. dollars`, `Millions of people` |
| [ECB exchange rates CSV](https://data-api.ecb.europa.eu/service/data/EXR/D.USD.EUR.SP00.A?format=csvdata&startPeriod=2024-01-01&endPeriod=2024-01-05) | seen; 3 | `UNIT`, `UNIT_MULT`, `CURRENCY` | `USD`, `0`, `USD`; `CURRENCY_DENOM` = `EUR` |
| [ECB HICP inflation](https://data-api.ecb.europa.eu/service/data/ICP/M.DE.N.000000.4.ANR?format=csvdata&startPeriod=2024-01&endPeriod=2024-03) / [index](https://data-api.ecb.europa.eu/service/data/ICP/M.DE.N.000000.4.INX?format=csvdata&startPeriod=2024-01&endPeriod=2024-03) CSVs | seen; 3 | `UNIT`, `UNIT_MULT`, `UNIT_INDEX_BASE` | `PCCH`, `0`; `PURE_NUMB`, `2015 = 100` |
| [ECB unit codelist](https://data-api.ecb.europa.eu/service/codelist/ECB/CL_UNIT?format=csvdata) / [multiplier codelist](https://data-api.ecb.europa.eu/service/codelist/ECB/CL_UNIT_MULT?format=csvdata) | seen; 4 | `UNIT`, `UNIT_MULT` | `PC` = `Percent`, `PCCH` = `Percentage change`; `3` = `Thousands`, `6` = `Millions`, `9` = `Billions` |
| [BIS policy rates bulk CSV](https://data.bis.org/static/bulk/WS_CBPOL_csv_flat.zip) | seen; 3 | `UNIT_MEASURE:Unit of measure`, `UNIT_MULT:Unit Multiplier` | `368: Per cent per year`, `0: Units` |
| [BIS property prices bulk CSV](https://data.bis.org/static/bulk/WS_SPP_csv_flat.zip) | seen; 3 | `UNIT_MEASURE:Unit of measure`, `UNIT_MULT:Unit Multiplier` | `771: Year-on-year changes, in per cent`, `628: Index, 2010 = 100`, `0: Units` |
| [BIS exchange rates bulk CSV](https://data.bis.org/static/bulk/WS_XRU_csv_flat.zip) | seen; 3, 4 | `CURRENCY:Currency`, `UNIT_MULT:Unit Multiplier`, `TITLE:Title` | `EGP: Egyptian pound`, `0: Units`, `Exchange rates against USD Egypt - Egyptian pound - Quarterly - End of period` |
| [BIS consolidated banking bulk CSV](https://data.bis.org/static/bulk/WS_CBS_PUB_csv_flat.zip) | seen; 3 | `UNIT_MEASURE:Unit of measure`, `UNIT_MULT:Unit Multiplier` | `USD: US dollar`, `6: Millions` |
| [UN SDG poverty CSV](https://unstats.un.org/SDGAPI/v1/sdg/Series/DataCSV) / [API](https://unstats.un.org/SDGAPI/v1/sdg/Series/Data?seriesCode=SI_POV_DAY1&areaCode=840&timePeriodStart=2020&timePeriodEnd=2022&pageSize=3) | seen; 2, 3 | `[Units]` (CSV), `Units` (JSON); `SeriesDescription` | `PERCENT`, `PT` (JSON SDMX mapping), `Proportion of population below international poverty line (%)` |
| [UN SDG mortality CSV](https://unstats.un.org/SDGAPI/v1/sdg/Series/DataCSV) / [API](https://unstats.un.org/SDGAPI/v1/sdg/Series/Data?seriesCode=SH_DYN_MORT&areaCode=840&timePeriodStart=2020&timePeriodEnd=2022&pageSize=2) | seen; 2, 3 | `[Units]`, `SeriesDescription` | `PER_1000_LIVE_BIRTHS`, `Under-five mortality rate, by sex (deaths per 1,000 live births)`, `5.873756009` |

## Unit columns and false positives

The exact names above matter: Eurostat `unit`; OECD `UNIT_MEASURE` and human-readable `Unit of measure`; IMF/ECB `UNIT`; BIS `UNIT_MEASURE:Unit of measure`; UN `[Units]`. IMF `SCALE`, ECB/OECD `UNIT_MULT` and BIS `UNIT_MULT:Unit Multiplier` are separate scaling fields; IMF SDMX also documents `UNIT_MULT` in its [official guide](https://dsbb.imf.org/content/pdfs/IMFSDMXCentralWebServicesGuide.pdf) (docs). BIS `CURRENCY:Currency` is genuinely unit-bearing, but also a dimension. Eurostat's [TSV](https://ec.europa.eu/eurostat/en/web/user-guides/data-browser/api-data-access/api-faq/tsv-format) puts `unit` into a composite first-column key, e.g. `freq,unit,s_adj,nace_r2,indic,geo\TIME_PERIOD` and `M,I2015,CA,B,IS-IP,AT`; it is not a standalone column there.

False-positive examples from fetched sources: Eurostat `geo=DE`, `freq=A`; OECD `REF_AREA=USA`, `FREQ=M`, `ADJUSTMENT=AA`; ECB `FREQ=D`, `OBS_STATUS=A`; BIS `REF_AREA=BR`, `FREQ=D`; UN `[Sex]=MALE`, `FEMALE`, and `BOTHSEX`. `M`, `D` or `A` could look like symbols if case-insensitive/unit recognition is broadened. `UNIT_INDEX_BASE` is not a standalone unit: it is a base-period qualifier. `UNIT_MEASURE` is never enough alone when the same code can carry a denominator/base, e.g. `IX` versus BIS `628: Index, 2010 = 100`.

## Temperatures and surprises

- Eurostat codelist: `DEGC` = `Degree Celsius`; OECD codelist: `C` = `Degrees celsius`; IMF codelist: `DC` = `Degrees Celsius`. No fetched temperature observations or marked temperature differences; Eurostat `CDD` is degree days, not a temperature or temperature-difference field, and `unit=NR` is `Number`.
- IMF WEO CSV returned `27825875000000` with `SCALE=9`; IMF DataMapper separately reports `Billions of U.S. dollars`. Do not blindly multiply the CSV observation by its scale without checking provider behavior.
- OECD and BIS sometimes carry `0`/`0: Units` for an index or rate; a generic text-unit rule would miss numeric multipliers and would not establish that `IX` is an index or `PT` percent. OECD's label export emits an extra, separate field named `Unit of measure`.
- UN CSV headers use literal square brackets, and its `PERCENT` differs from SDMX `PT`. These are not unit suffixes in numeric values.
