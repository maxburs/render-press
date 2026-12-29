# Counterexamples: names like starts and ends that aren't times

## Sources

| Source | Mark | Start column and value | Code | Unit: where/which | End: mode, column, value | Other time columns |
|---|---|---|---|---|---|---|
| [UCSC BED](https://genome.ucsc.edu/FAQ/FAQformat.html#format1) | seen | `chromStart=1000` | X | docs: bases | end `chromEnd=5000` | `thickStart=1000`, `thickEnd=5000`, `blockStarts=0,3512`; no times |
| [UCSC GFF2](https://genome.ucsc.edu/FAQ/FAQformat.html#format3) | seen | `start=10000000` | X | docs: bases | end `end=10001000` | `score=500`; no times |
| [GMOD GFF3](https://gmod.org/wiki/GFF3) | seen | `start=1300` | X | docs: bases | end `end=1500` | `phase=.`; no times |
| [UCSC PSL](https://genome.ucsc.edu/FAQ/FAQformat.html#format2) | seen | `qStart=171` | X | docs: bases | end `qEnd=1062` | `tStart=13073589`, `tEnd=13073753`; no times |
| [Ensembl overlap API](https://rest.ensembl.org/overlap/region/human/7:140424943-140424950?feature=gene;content-type=application/json) | seen | `start=140404043` | X | docs: bases | end `end=140427974` | `strand=1`, `seq_region_name="7"`; no times |
| [Microsoft LSP](https://raw.githubusercontent.com/microsoft/vscode-languageserver-node/main/types/src/main.ts) | seen | `start={line:5,character:23}` | X | name/docs: line, character | end `end={line:6,character:0}` | none |
| [GitHub SARIF examples](https://docs.github.com/en/code-security/reference/code-scanning/sarif-files/sarif-support) | seen | `startLine=2`; `startColumn=7` | X | name: line, column | end `endColumn=10`; `endLine` omitted | `partialFingerprints`; no times |
| [Tree-sitter Python](https://raw.githubusercontent.com/tree-sitter/py-tree-sitter/master/README.md) / [test](https://raw.githubusercontent.com/tree-sitter/py-tree-sitter/master/tests/test_tree.py) | seen | `start_byte=5` | X | name: bytes | end `old_end_byte=5`, `new_end_byte=7`; test `end_byte=edit_offset+2` | `start_point=(0,5)`, `old_end_point=(0,5)`, `new_end_point=(0,7)` |
| [Green Web IP test](https://raw.githubusercontent.com/thegreenwebfoundation/admin-portal/master/src/apps/accounts/tests/test_provider_ip_range.py) | seen | `start_ip="192.168.1.1"`; model `start` | X | name: IP address | end `end_ip="192.168.1.10"`; model `end` | `expected_size=10`; no times |
| [Rubybookings](https://raw.githubusercontent.com/henryaj/rubybookings/master/spec/parser_spec.rb) / [input](https://raw.githubusercontent.com/henryaj/rubybookings/master/spec/sample_booking_requests.txt) | seen | `start_seat="13"` | X | name: seats | end `end_seat="13"` | `start_row="89"`, `end_row="89"`; no times |
| [Seatwise reservation test](https://raw.githubusercontent.com/frank184/seatwise/main/test/controllers/api/v1/reservations_controller_test.rb) / [API](https://raw.githubusercontent.com/frank184/seatwise/main/app/controllers/api/v1/reservations_controller.rb) | seen | `seat_start=1` | X | name: seats | end `seat_end=3` | `row_id=17`, `quantity=3`, `starts_at`, `ends_at`, `expires_at` are event/hold datetimes |
| [PDF inventory test](https://raw.githubusercontent.com/Wayzer107/uma-musume-reference/main/tests/test_source_inventory.py) / [writer](https://raw.githubusercontent.com/Wayzer107/uma-musume-reference/main/scripts/source_inventory.py) | seen | `start_page=1` | X | name: pages | end `end_page=2` | `headings[].page=1`; no times |
| [GeoPolHist CSV](https://raw.githubusercontent.com/medialab/GeoPolHist/master/data/GeoPolHist_entities_status_over_time.csv) / [schema](https://raw.githubusercontent.com/medialab/GeoPolHist/master/datapackage.json) | seen | `start_year=1920` | X | name/schema: calendar year | end `end_year=1945` | `GPH_status="International"`; no times |
| [CryptoKitties API capture](https://github.com/cryptocopycats/awesome-cryptokitties-bubble/blob/master/README.md#L423-L426) | seen | `start_price="10500000000000000000"` | X | docs: ETH; raw integer string | end `end_price="10000000000000000000"` | `start_time="1513922541000"`, `end_time="1514095341000"`, `duration="172800000"`, `current_price="10000000000000000000"` |
| [Linux process maps](https://man7.org/linux/man-pages/man5/proc_pid_maps.5.html) | seen | `address="00400000-00452000"` (first) | X | values/docs: hex virtual bytes | end same field `00452000` | `offset=00000000`; no times |
| [HTTP byte ranges](https://www.rfc-editor.org/rfc/rfc9110.txt) | seen | `first-pos=42` in `Content-Range` | X | values: `bytes` | end `last-pos=1233` | `complete-length=1234`; no times |

## Numbers with a unit in the name

Non-time units: `start_byte/end_byte`, `old_end_byte/new_end_byte` (bytes); `start_page/end_page` (pages); `start_year/end_year` (calendar years); `start_seat/end_seat`, `seat_start/seat_end`, `start_row/end_row` (seat/row indexes); `startColumn/endColumn`, `startLine/endLine` (source positions); `start_ip/end_ip` (addresses); `start_price/end_price` (currency). None is Unix, an offset, or arbitrary-clock time. `start_time/end_time` in CryptoKitties have no suffix and are quoted Unix milliseconds; `duration` is a length.

## Lengths of spans and runs

BED example: 4,000 bases each; documented zero insertion. GFF2: 101–5,001 bases inclusive in its example, envelope 25,001. GFF3: 201–2,001 bases inclusive, envelope 7,951. PSL: target 121–164 bases. Ensembl: 23,931 bases; no run. IP: 1–257 addresses in fixture. Ruby seats: 1–4 seats; HTTP examples: 500, 734 or 1,192 bytes; total 1,234. PDF: 2 pages. GeoPolHist: 0–206 years difference; envelope 1816–2022; 294 equal-year rows. Crypto: prices descend 0.5 ETH; auction duration 172,800,000 ms. LSP: one line ending; SARIF: 3 columns; Tree-sitter: 2-byte edit. Other extrema: none seen.

## Unfinished or missing

BED: equal start/end means zero-length insertion, not unfinished. GFF3: equal is a zero-length feature; `.` means absent score/phase. GeoPolHist: `?` in 7 `start_year` rows (e.g. `?`/`1981`); schema also allows empty, but no empty `end_year` seen. PDF rejects `0` and reversed ranges; IP model returns 0 if either endpoint missing; [SARIF schema](https://www.schemastore.org/sarif-2.1.0.json) uses `-1` for unspecified `charOffset`/`byteOffset`. HTTP `*` means unknown total, or unsatisfied range. Others: none seen.

## What the rules get wrong

- **1/4:** `start_page=1/end_page=2`, `start_byte=5/new_end_byte=7`, `start_year=1920/end_year=1945`: suffixes are units, but not time. Bare `start/end` are also used for genome positions. If forced into a chart, they would plot pages, bytes, years or bases as time; a generic start/end suffix lexer must reject them, not infer offsets.
- **2/3:** Crypto `start_price` and `end_price` are huge descending strings beside `start_time="1513922541000"`/`end_time="1514095341000"`; the latter are Unix milliseconds despite no suffix. Coerced prices would give a backward span, not a duration.
- **4/5:** Seatwise has `seat_start=1/seat_end=3` alongside event `starts_at/ends_at`; the named datetime should win, not the seats. Ensembl's `start=140404043/end=140427974` would label an axis with meaningless genomic coordinates if forced.
- **6:** GeoPolHist `start_year="?"` with `end_year="1981"` is unknown, not an empty ongoing end. Rubybookings `start_seat="13"/end_seat="13"` is one seat, not zero duration.

## Surprises

- BED `0` is a valid start; GFF/GFF3 start at `1`. PSL and Ensembl show independent coordinate spaces; nested fields can coexist with genuine datetimes.
- End inclusivity differs: BED and Tree-sitter are end-exclusive; HTTP, GFF, PDF and seat ranges are end-inclusive. `seat_end=3` in Seatwise means three seats when starting at 1.
