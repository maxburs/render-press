# Chart library bake-off

The same three datasets rendered with five libraries, to compare default chart
quality and speed for [the findings](../../README.md). Run on
2026-12-13 on an Apple Silicon Mac.

## Datasets

`scripts/gen_data.py` writes deterministic data to `data/`:

- `line.json`: daily success rate for three pipelines over 60 days, with a
  multi-day incident in `e2e`. `line_50k.json` is the same shape with 50,001
  rows.
- `timeline.json`: a week of on/off/unavailable intervals for five Home
  Assistant–style devices, with one long outage and one moment when four
  devices drop together.
- `flame.txt` and `flame.json`: a CI pipeline broken down by stage, job and step,
  as folded stacks.

## Results

Times are from process start to PNG written, at 1200×600 (2× of 600×300): the
median of five runs (three for 50k points), from `scripts/time_renders.py`.

| Renderer | Line | Timeline | Flamegraph | Line, 50k points | Binary |
|---|---|---|---|---|---|
| vl-convert 1.9.0 (Vega-Lite) | 389 ms | 439 ms | 446 ms (icicle) | 748 ms | 70 MB |
| charts-rs 2.6.1 | 23 ms | 30 ms (gantt) | none; sunburst only | 1,169 ms | 5.6 MB |
| plotters 0.3.7 | 31 ms | not tried | not tried | 127 ms | 1.1 MB |
| inferno 0.12.8 + resvg 0.51.0 | – | – | 37 ms | – | 4.1 MB |
| charton 0.9.3 (command-line tool) | broken time axis | numeric axis only | – | – | 7.0 MB |
| nu_plugin_charton 0.9.2 | 16 ms (109 ms first call) | no interval bars | – | 256 ms | 13 MB |

The Rust renderers are Intel builds running under Rosetta (see
[Building](#building)), so native builds would be somewhat faster. vl-convert
and charton are native prebuilt binaries. Most of vl-convert's time is starting
its embedded JavaScript engine: inside one process (vl-convert-python 1.9.0,
the same renderer), the first chart took 372 ms, then line 66 ms, timeline
104 ms, icicle 108 ms, and 50k points 446 ms. Repeat runs vary by about 10%.
nu_plugin_charton times are measured inside Nushell with `timeit`, with the
plugin already running after the first call.

## Notes per renderer

- **vl-convert** (`out/vl-convert/`) had the best defaults for all three charts.
  - Line: readable dates, a titled legend.
  - Timeline: ranged bars (`x`/`x2`) work. The time axis mixes label formats
    ("December", "Wed 02").
  - Flamegraph: an icicle drawn as `rect` marks, with the layout computed in
    `scripts/vl_specs.py` and labels truncated to fit.
  - `--theme dark` gives the `*-dark.png` variants.
  - A relative `data.url` silently produces an empty chart, so data must be
    inlined in the spec.
- **charts-rs** (`out/charts-rs/`) has an attractive default theme.
  - Line: picks up the time axis from ISO strings on its own, but the ticks have
    no year, the y axis runs to 1.2, and every point has a marker.
  - Gantt: works, but prints state labels on the bars, and rounded corners leave
    gaps between intervals.
  - No flamegraph or icicle; the sunburst is one shade and mostly unlabeled.
- **plotters** (`out/plotters/`) needed about 45 lines of styling: axis ranges,
  doubled fonts for 2× output, a hand-drawn legend. The grid is busy and the
  yellow series is hard to see.
- **inferno + resvg** (`out/inferno/`) draws both flamegraph and icicle, but bakes
  a "Flame Graph" title and a Search button into the image, and the root bar is
  empty. resvg must be given the system fonts or text silently disappears.
- **charton** (`out/charton/`) never reads ISO date strings as dates in its CLI,
  even with its own sample data, so the time axis shows raw timestamps. Floating
  bars for a timeline failed; a numeric workaround is in
  `scripts/charton_prep.py`.
- **nu_plugin_charton** (`out/nu_plugin_charton/`), the same library as a
  Nushell plugin, receives typed values, so `charton line -x time -y
  success_rate -c pipeline` on a table with a real `datetime` column draws a
  proper date axis and legend. Lines are thin and the default size is 800×600.
  Its marks have no end-of-interval field (`x2`), and `charton bar` with
  datetime x and string y failed with "Chart build error", so it can't draw
  the timeline or an icicle.
- **charming** (ECharts) was skipped: it needs Rust 1.98.1, and the local
  toolchain is 1.95.0.

## Building

```sh
python3 scripts/gen_data.py
python3 scripts/vl_specs.py         # writes specs/vl/*.vl.json

# vl-convert: download the macOS arm64 release of vl-convert 1.9.0 into bin/
./bin/vl-convert vl2png -i specs/vl/line.vl.json -o out/vl-convert/line.png --scale 2

# Rust renderers
cd rust
CARGO_TARGET_X86_64_APPLE_DARWIN_LINKER=$PWD/../scripts/cc-arm64.sh cargo build --release
./target/release/chartsrs-render line ../data/line.json ../out/charts-rs/line.png
./target/release/chartsrs-render gantt ../data/timeline.json ../out/charts-rs/timeline.png
./target/release/plotters-render ../data/line.json ../out/plotters/line.png
./target/release/flame-render ../data/flame.txt ../out/inferno/icicle.png --inverted
cd ..

# Timings. A venv with vl-convert-python adds the in-process Vega-Lite numbers.
python3 -m venv .venv && .venv/bin/pip install vl-convert-python==1.9.0
.venv/bin/python scripts/time_renders.py

# nu_plugin_charton: download the v0.9.2 nu_plugin_charton-aarch64-apple-darwin
# release into bin/dl/, then load it for one session only
nu --plugins '[bin/dl/nu_plugin_charton-aarch64-apple-darwin/nu_plugin_charton]' -c '
  open data/line.json | update time { into datetime }
  | charton line -x time -y success_rate -c pipeline -o out/nu_plugin_charton/line.png'
```

The linker override is needed only because this machine's rustup toolchain is
`x86_64-apple-darwin`, which can't use the arm64-only Command Line Tools linker.
With the native `aarch64-apple-darwin` toolchain, plain `cargo build --release`
should work.
