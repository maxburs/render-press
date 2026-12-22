# Research: how other tools read types

How other tools infer column types from text, which naming conventions carry
units, which parsers read durations and sizes, and how those parsers are
tested. Done on 2026-12-21 for the
[data types RFC](../../rfc/2026-12-21-data-types/README.md), by a research
agent reading the tools' docs and source. Some results were run, not only
read: Nushell 0.117.0's durations, sizes and `detect type`, its polars
plugin, and jiff 1.1.1's friendly format, all [below](#run-here). The rest
is from the sources linked, read as of 2026-12-21, not pinned to versions.

## Summary

- **No tool reads durations with units, or sizes, from text.** agate reads
  clock text
  such as `1:42` as a duration, and strips `%` from numbers. The others
  read numbers, bools and dates.
- **Every tool gives a column the first kind every value fits,** and keeps
  it text otherwise, as `render` does.
- **No tool reads units from column names.** Conventions put units in
  names, though: Prometheus's base units, and Unix times' names in
  Prometheus and OpenTelemetry.
- **jiff, which `render` already uses, reads the basic forms of each
  duration format the RFC proposes,** days and weeks only as a calendar
  `Span`. Only the last part may have a fraction, and a bare `0` isn't
  read. It also reads clock text and a comma as the decimal point. Its
  units are lowercase, except in ISO 8601.
- **Nushell reads the negative durations it writes wrongly:** `-1hr 30min`,
  which it writes for −90 minutes, reads back as −30 minutes. Reported as
  [nushell/nushell#19828](https://github.com/nushell/nushell/issues/19828);
  0.118.0 changed only `into string`, which now writes `-1min -59sec`,
  while CSV, text and tables keep the old format
  ([nushell/nushell#19834](https://github.com/nushell/nushell/pull/19834)).
- **Parsers are tested with tables of cases, round trips of random values,
  fuzzing and real files,** in Go, jiff and DuckDB.

## Reading types from text

| Tool | Missing-value words | Thousands separators | Dates | Dates that read two ways |
|---|---|---|---|---|
| [pandas](https://github.com/pandas-dev/pandas/blob/main/pandas/_libs/parsers.pyx) `read_csv` | `#N/A`, `N/A`, `NA`, `NULL`, `NaN`, `None`, `n/a`, `nan`, `null`, `<NA>` and a few more; not `-`, `unavailable` or `#DIV/0!` | Only with `thousands=` | Only with `parse_dates`; `dayfirst=False` | Since 2.0, [the first value fixes the format](https://github.com/pandas-dev/pandas/blob/main/doc/source/whatsnew/v2.0.0.rst) for the column, with a warning |
| [polars](https://github.com/pola-rs/polars/blob/main/crates/polars-io/src/csv/read/schema_inference.rs) | Only empty cells, unless `null_values` is given | No; `decimal_comma` only | Only with `try_parse_dates`; [year–month–day and day–month–year patterns](https://github.com/pola-rs/polars/blob/main/crates/polars-core/src/chunked_array/temporal/string/patterns.rs) | `01/02/2026` is always 1 February; a conflict in a column falls back to text |
| [DuckDB](https://github.com/duckdb/duckdb-web/blob/main/docs/2.0/data/csv/auto_detection.md) | Only empty cells (`nullstr`) | Only when given | A list of candidate formats: ISO first, then day–month before month–day | Settled from the data: a later `21-02-2000` rules out month first; else the list's order |
| [ClickHouse](https://github.com/ClickHouse/ClickHouse/blob/master/docs/concepts/features/operations/insert/schema-inference.mdx) | n/a | n/a | With `input_format_try_infer_dates` and `_datetimes` | One value that doesn't fit makes the column text |
| [Vega](https://github.com/vega/vega/blob/main/packages/vega-loader/src/type.js) | `null` and `NaN` | No | `Date.parse` | Drops candidates one by one; a blank passes as the number 0 |
| [agate](https://github.com/wireservice/agate/blob/master/agate/data_types/number.py), used by csvkit | `''`, `na`, `n/a`, `none`, `null`, `.` | Removes the separator anywhere, so `1,2,3` is 123 | Natural language, by `parsedatetime` | The first kind not ruled out wins; [strips `%`](https://github.com/wireservice/agate/blob/master/tests/test_type_tester.py); reads `1:42` as a time delta |
| [qsv](https://github.com/dathere/qsv/blob/master/src/cmd/stats.rs) `stats` | n/a | n/a | Only with `--infer-dates`; month first unless `--prefer-dmy` | Warns that Unix times match dates by mistake |
| [xsv](https://github.com/BurntSushi/xsv/blob/master/src/cmd/stats.rs) `stats` | n/a | n/a | None: only null, text, float and integer | n/a |

Reading `-`, `unavailable` or Excel's `#DIV/0!` as missing goes beyond all
of them.

## Units in names

- **Prometheus** [names metrics in base units](https://github.com/prometheus/docs/blob/main/docs/practices/naming.md),
  such as `_seconds` and `_bytes`, and Unix times as `_timestamp_seconds`.
  `process_start_time_seconds` is a Unix time,
  [documented as seconds since the Unix epoch](https://github.com/prometheus/client_golang/blob/main/prometheus/process_collector.go),
  while `request_duration_seconds` is a duration, so only the words before
  the unit tell them apart.
  [promlint](https://github.com/prometheus/client_golang/blob/main/prometheus/testutil/promlint/validations/units.go)
  discourages short units in names, such as `s`, `ms`, `m`, `h`, `d` and
  `kb`.
- **OpenTelemetry** keeps units out of names, as
  [UCUM metadata](https://github.com/open-telemetry/semantic-conventions/blob/main/docs/general/metrics.md),
  with durations named `*.duration`. Unix times are the exception:
  `timeUnixNano` and `startTimeUnixNano` in OTLP, which its JSON writes
  [as decimal strings](https://github.com/open-telemetry/opentelemetry-proto/blob/main/docs/specification.md).
- **Google's [AIP-142](https://google.aip.dev/142)** names instants
  `*_time` and durations `*_duration`.
- **Home Assistant** writes
  [`m` for months and `min` for minutes](https://github.com/home-assistant/core/blob/dev/homeassistant/const.py).
- **Grafana** has separate units for
  [`percent` (0 to 100) and `percentunit` (0 to 1)](https://github.com/grafana/grafana/blob/main/packages/grafana-data/src/valueFormats/categories.ts),
  and for binary `bytes` and decimal `decbytes`.
- **No tool converts values by a unit in a column's name.** The nearest:
  Metabase [matches names only against columns of a fitting type](https://github.com/metabase/metabase/blob/master/src/metabase/analyze/classifiers/name.clj);
  qsv's `--dates-whitelist` picks which columns to try as dates; Grafana's
  [`guessFieldType.ts`](https://github.com/grafana/grafana/blob/main/packages/grafana-data/src/dataframe/guessFieldType.ts)
  takes a column as time by name only if it's exactly `date` or `time`.

## Parsers

- **jiff's friendly format**
  ([`fmt/friendly`](https://github.com/BurntSushi/jiff/blob/master/crates/jiff/src/fmt/friendly/mod.rs))
  reads Nushell's, Go's, words and ISO 8601. A leading sign or `ago` applies
  to the whole duration. Only the last part may have a fraction. `m` is
  always minutes, and `M` isn't read. `SignedDuration` doesn't take days or
  weeks; `Span` does.
- **Go's [`time.ParseDuration`](https://github.com/golang/go/blob/master/src/time/format.go)**
  takes no spaces and no `d`, and a fraction on any part. It reads a bare
  `0`, but not `3`, and both micro signs, `µ` and `μ`.
- **[humantime](https://github.com/chronotope/humantime/blob/main/src/duration.rs)**
  reads `M` as months of 30.44 days.
- **systemd's [time spans](https://www.freedesktop.org/software/systemd/man/latest/systemd.time.html)**
  read `m` as minutes and `M` as months, with spaces optional; a number
  with no unit is seconds.
- **Nushell's `into duration`** reads only its own format, and clock text
  such as `00:01:30`. It doesn't read `1.5s`, `1m30s`, `1.5 seconds`,
  `PT1M30S` or `5m`, and its largest unit is `wk`. Compound durations
  [are split at spaces and summed](https://github.com/nushell/nushell/blob/main/crates/nu-command/src/conversions/into/duration.rs),
  which is why a leading `-` negates only the first part
  ([below](#run-here)).
- **Sizes:** Nushell's `into filesize` reads `KB` as 1000, `KiB` as 1024,
  `12K` as 12,000, and `12 Mb` as megabytes.
  [bytesize](https://github.com/bytesize-rs/bytesize/blob/master/crates/bytesize/src/parse.rs)
  ignores case, with `k` and `kb` as 1000 and `ki` and `kib` as 1024;
  [byte-unit](https://github.com/magiclen/Byte-Unit/blob/master/src/unit/parse.rs)
  tells `Mb` from `MB` only when asked to respect case;
  [parse-size](https://github.com/kennytm/parse-size) lets the caller pick
  decimal or binary.

## Testing

- **Go** tests `ParseDuration` with
  [a table of cases, a table of errors, and round trips](https://github.com/golang/go/blob/master/src/time/time_test.go)
  of the largest and smallest durations and 100 random ones.
- **jiff** has [cargo-fuzz targets](https://github.com/BurntSushi/jiff/tree/master/fuzz),
  such as [`temporal_parse.rs`](https://github.com/BurntSushi/jiff/blob/master/fuzz/fuzz_targets/temporal_parse.rs),
  which parses, prints, parses again and checks both give the same value;
  a [quickcheck property](https://github.com/BurntSushi/jiff/blob/master/crates/jiff/src/span.rs)
  for spans; and inline insta snapshots for the friendly format, which has
  no fuzz target.
- **DuckDB** tests its sniffer on
  [real files](https://github.com/duckdb/duckdb/blob/main/test/sql/copy/csv/test_date_sniffer.test),
  including one whose second date format makes the column text, and
  commits the inputs fuzzing found, as in `data/csv/afl/`.
- **Nushell** tests duration parsing with `rstest` tables of cases, with no
  round trip, which is how its sign bug got through.
- **polars** uses Hypothesis for
  [round trips](https://github.com/pola-rs/polars/blob/main/py-polars/tests/unit/interop/test_roundtrip.py),
  and named regression cases for CSV.
- **ClickHouse** fuzzes its input formats with
  [AFL and libFuzzer](https://github.com/ClickHouse/ClickHouse/blob/master/src/Formats/fuzzers/format_fuzzer.cpp).

## Run here

Nushell 0.117.0, in the dev shell:

```nushell
["-1hr 30min", "-1sec 500ms", "1.5hr 30min"] | each { into duration }
# -30min, -500ms and 2hr
[[d]; [-90min]] | to csv
# d
# -1hr 30min
[[d]; [-90min]] | to csv | from csv | get d.0 | into duration
# -30min
```

jiff 1.1.1, parsing each text as a `SignedDuration` and as a `Span`:

| Text | `SignedDuration` | `Span` |
|---|---|---|
| `1sec 500ms`, `1.5s`, `1.5 seconds` | 1.5 s | 1.5 s |
| `1hr 30min`, `1m30s`, `1m 30s`, `PT1M30S`, `2h45m0s`, `950ms`, `300µs`, `300us` | Read | Read |
| `-1sec 500ms`, `-1hr 30min` | −1.5 s, −90 min | The same |
| `5m` | 5 minutes | 5 minutes |
| `2wk`, `1d 2h`, `1 day`, `3 days` | Not read | Read |
| `1.5hr 30min`, `1s 1s`, `5ms10h`, `1s-5s`, `1e3ms`, `0`, `1M` | Not read | Not read |
| `10:30:00` | 10 h 30 min | The same |
| `1,500ms`, `1,5s` | 1.5 ms, 1.5 s: the comma is a decimal point | The same |
| `1h, 30m`, `+1s`, `1h1.5m` | 90 min, 1 s, 61.5 min | The same |
| `5m ago` | −5 min | The same |
| `1d 10:30:00` | Not read | 1 day 10 h 30 min |
| `1.5h30m` | Not read | Not read |
| `1S`, `1H`, `1SEC`, `1MS`, `1Ms` | Not read | Not read |
| `pt1m30s` | 90 s | The same |
| `PT0,5S`, `PT1,500S` | 0.5 s, 1.5 s | The same |

More of Nushell 0.117.0:

| Input | Result |
|---|---|
| `"1.001sec" \| into duration` | 1,000,999,999 ns |
| `"1.001kB" \| into filesize` | 1000 B |
| `"1,234 MB" \| into filesize` | 1,234,000,000 B |
| `"1e3ms" \| into duration` | 1 s |
| `"1,234ms"` and `"+1s"` into a duration | Errors |
| `"1SEC"`, `"1Sec"` and `"1MS"` into a duration | Errors |
| `"1kb"`, `"1KB"` and `"1Kb"` into a size | 1000 B |
| `[[s d]; [1500b 1500ms] [1kb 90sec]] \| to csv` | `1.5 kB,1sec 500ms` and `1.0 kB,1min 30sec` |
| `detect type` of `1,234`, `-1,234`, `1,234,567` | Ints |
| `detect type` of `0,125` | 125 |
| `detect type` of `12,34`, `1,234.5`, `-12,345,678.9` | Text |
| `[2sec, "unavailable"] \| describe` | `list<oneof<duration, string>>` |

With the polars plugin 0.117.0, from Homebrew's Nushell, also 0.117.0, and
loaded with `nu --plugins`, since the dev shell doesn't have it yet,
`polars into-df`
stores durations and sizes as integers, and `polars into-nu` gives back
`table<d: int, size: int>`. `polars cast duration<ns> d` gives back
`table<d: duration>`.

## Formats the RFC cites

From the tools' docs and output, not run here:

- **docker:** `docker images --format json` gives sizes such as
  `"187MB"`, `docker stats` gives CPU use such as `"0.50%"`, `docker ps`
  statuses such as `Up 3 hours`, and the build cache can be `0B`.
- **Go:** `time.Duration` prints `1.5s`, `1m30s`, `2h0m0s` and `950ms`.
- **Traces:** Chrome's trace events give `ts` and `dur` in microseconds;
  ninja's `.ninja_log` gives starts and ends in milliseconds; browsers'
  performance entries give `startTime` and `duration` in milliseconds.
- **Sizes:** GNU `ls -h` and `du -h` write powers of 1024 as `1.5K` and
  `12M`; Elasticsearch's `_cat` APIs write `208b` and `5.1kb`; Kubernetes
  writes `128Mi`, and `free -h` writes `1.5Gi`.
- **Missing values:** Home Assistant's states `unavailable` and `unknown`,
  as in this repo's
  [`ha-states.json`](../../../tests/fixtures/derived/ha-states.json); and
  Excel's errors, such as `#N/A` and `#DIV/0!`.

## Not checked

ClickHouse's default `date_time_input_format`, and whether humantime reads
`1 2s` as 12 seconds.
