# Prompt

Each of 50 researchers, all MAI Code 2.1 agents, was given the brief below
and one slice of the world's data, and wrote one report. At most 32 ran at
once. Claude Opus 5.6 then read the reports and wrote the
[findings](README.md).

## Slices

| # | Report |
|---|---|
| 01 | [Home Assistant: where units live](reports/01-home-assistant.md) |
| 02 | [Home automation other than Home Assistant](reports/02-home-automation.md) |
| 03 | [Hobby and maker IoT: where units live](reports/03-iot-platforms.md) |
| 04 | [Cloud IoT services and digital twins: unit placement](reports/04-cloud-iot.md) |
| 05 | [Industrial data: units](reports/05-industrial.md) |
| 06 | [Commercial and free weather APIs: where units live](reports/06-weather-apis.md) |
| 07 | [National meteorological services and personal weather stations](reports/07-met-services.md) |
| 08 | [Air quality: where units live](reports/08-air-quality.md) |
| 09 | [Hydrology and earth science](reports/09-hydrology.md) |
| 10 | [Energy and grid: where units live](reports/10-energy-grid.md) |
| 11 | [Solar and battery systems: units](reports/11-solar.md) |
| 12 | [SDMX and international-statistics exports](reports/12-sdmx.md) |
| 13 | [National statistics offices: where units live](reports/13-national-statistics.md) |
| 14 | [Global development data: where units live](reports/14-development.md) |
| 15 | [Units in curated datasets](reports/15-owid-kaggle.md) |
| 16 | [City and government open-data portals](reports/16-open-data-portals.md) |
| 17 | [Earth and climate science: where units live](reports/17-earth-science.md) |
| 18 | [Clinical and lab data: where units live](reports/18-clinical.md) |
| 19 | [Personal health and fitness exports](reports/19-health-fitness.md) |
| 20 | [Food and nutrition: where units live](reports/20-nutrition.md) |
| 21 | [Metrics conventions and exports](reports/21-metrics-conventions.md) |
| 22 | [Cloud monitoring APIs and console exports](reports/22-cloud-monitoring.md) |
| 23 | [Observability SaaS: where units live](reports/23-observability-saas.md) |
| 24 | [Time-series databases and query output](reports/24-tsdb.md) |
| 25 | [Charting and dashboard tools: where units come from](reports/25-charting-tools.md) |
| 26 | [BI tools: units and formats](reports/26-bi-tools.md) |
| 27 | [Spreadsheets and hand-made CSVs](reports/27-spreadsheets.md) |
| 28 | [Table formats and unit metadata](reports/28-metadata-formats.md) |
| 29 | [Unit vocabularies and spellings](reports/29-unit-vocabularies.md) |
| 30 | [Units in data-science libraries](reports/30-units-libraries.md) |
| 31 | [Benchmark and build-timing units](reports/31-benchmarks.md) |
| 32 | [Units in command-line system tools](reports/32-system-tools.md) |
| 33 | [Cloud cost and usage exports](reports/33-cloud-billing.md) |
| 34 | [Money in data](reports/34-finance.md) |
| 35 | [ERP, inventory and commerce: unit placement](reports/35-erp-commerce.md) |
| 36 | [Agriculture and environment: where units live](reports/36-agriculture.md) |
| 37 | [Transportation: where units live](reports/37-transportation.md) |
| 38 | [Vehicle and drone logs: where units live](reports/38-vehicle-logs.md) |
| 39 | [Sports and activity files: where units live](reports/39-sports-files.md) |
| 40 | [Chemistry, materials and lab instruments](reports/40-chemistry-lab.md) |
| 41 | [Astronomy catalogs and tables](reports/41-astronomy.md) |
| 42 | [Surveys, social data and sports: unit evidence](reports/42-surveys-social.md) |
| 43 | [Health records and public health: where units live](reports/43-ehr.md) |
| 44 | [Building automation: where units live](reports/44-buildings.md) |
| 45 | [Networking: where units live](reports/45-networking.md) |
| 46 | [PC hardware monitoring: units in real logs](reports/46-pc-hardware.md) |
| 47 | [OS performance and power logs](reports/47-os-performance.md) |
| 48 | [Teaching and ML datasets: where units live](reports/48-teaching-datasets.md) |
| 49 | [`unit` that does not mean units of measure](reports/49-unit-not-unit.md) |
| 50 | [Text collisions with unit symbols](reports/50-text-collisions.md) |

## The brief

You're one of 50 researchers, each given one slice of the world's data. Cover
your slice well and stay inside it; others cover the rest. Don't rename the
chat. Don't edit any repository. The only file you write is your report.

### Background

`render` is a command-line tool that draws charts from tables (CSV, JSON).
It picks columns by itself, so it must guess each column's unit: whether
`state` is in °F or W, and whether two columns can share an axis. It's
deciding how to find units. The options are:

1. **In the values:** `21.5 °C`, `45%`, `1.2 GB`, `250m`, `128Mi`.
2. **In the column name:** `temp_c`, `took_ms`, `latency_seconds`,
   `temperature_2m (°C)`, `CPU [°C]`, `tempF`.
3. **In a separate column** of the same table, one per row:
   Home Assistant's `state` beside `unit_of_measurement` (`°F`, `%`, `W`).
4. **In metadata outside the table:** a schema, a sidecar file, an API's
   `hourly_units` object, NetCDF attributes, a data dictionary.
5. **Nowhere:** the reader has to know.

The proposal on the table is to treat a text column as a **unit column**
only if it's named exactly `unit`, `units`, `unit_of_measurement` or `uom`
and holds at least one unit the tool knows (°C, °F, %, ms, s, MB, ...). The
owner asked:

- How often do real datasets put units in the values, and how often in a
  separate column? (and in names, metadata, or nowhere)
- How often is the separate column named with "unit"? What are such columns
  actually called (`unit`, `uom`, `UNIT_MEASURE`, `unit_desc`, `valueuom`,
  `UnitOfMeasure`, `pricing/unit`, ...)? What do they hold: symbols (`°C`,
  `kWh`), words (`Celsius`, `Percent`), codes (UCUM `Cel`, SDMX `PC`), or
  blanks?
- If the tool dropped the name rule and treated any text column whose
  values look like units as a unit column, what would it get wrong? For
  example `sex` = `M`/`F` (F as Fahrenheit?), sizes `S`/`M`/`L`, element
  symbols `C`, `K`, `F`, `B`, country or state codes `GB`, `MB`, `KG`, `MS`,
  `PT`, `IN`. And which columns named like unit columns aren't units:
  systemd's `unit` (`nginx.service`), `business_unit`, a hospital `unit`,
  an apartment `unit`, `unit_price`?
- How are temperatures named and written: `temp_c`, `tempF`, `maxtempC`,
  `(°C)`, `degC`, `°K`? Are temperature differences marked?

### Your slice

Given in your prompt. Look at **real, public** datasets, APIs, export
formats and docs in it: fetch them, read schemas and sample rows, and read
blog posts, forum threads, issues and papers about them. Prefer primary
sources: an actual file, an API response or the official docs. Look for the
niche and the old as well as the popular. Skip anything behind a login.
Don't copy personal data; quote column names and a few values only.

### What to write

Write your report to the file path in your prompt, in Markdown, at most 900
words:

1. **Sources:** a table with one row per dataset, API or format you looked
   at: name, URL, where its units are (1–5 above, can be several), the
   exact column name(s), and two or three sample values quoted as they
   appear. Mark each row **seen** (you fetched it and saw it) or **docs**
   (from documentation) or **unverified** (from memory or a secondary
   source). Aim for 8–20 rows.
2. **Unit columns:** every column you found that holds units, its exact
   name and what it holds.
3. **False positives:** columns whose values or names look like units but
   aren't, with the source.
4. **Temperatures:** names and units seen, and whether differences are
   marked.
5. **Anything surprising** that the questions above don't cover, in a few
   bullets.

Then reply with two lines only: the file path, and your single most useful
finding.
