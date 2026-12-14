# Spike: Vega-Lite in Node

Draws `tests/fixtures/synthetic/daily-users.csv` as a Vega-Lite line chart
with vega, then turns the SVG into a PNG with @resvg/resvg-js, timing each
step. The results are in
[the report](../../reports/node-vega-timing.md).

Used Node 24.22.3, pnpm 12.29.0, vega 6.4.2, vega-lite 6.5.0 and
@resvg/resvg-js 2.6.2 on macOS (arm64), on 2026-12-13.

```sh
pnpm install
node script.mjs < ../../../../../tests/fixtures/synthetic/daily-users.csv
FONTS=arial node script.mjs < ../../../../../tests/fixtures/synthetic/daily-users.csv
node script.mjs --big   # 100,000 synthetic rows, no series
```

The script writes `out.svg` and `out.png` (or `out-big.*`) beside itself and
prints its timings to stderr as JSON. `FONTS=arial` loads only macOS's Arial
instead of every system font. [daily-users.png](./daily-users.png) is the
Arial-only output. [bench.md](./bench.md) has hyperfine's comparison with
vl-convert 1.9.0.
