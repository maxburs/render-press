#!/usr/bin/env python3
"""Time the bake-off renderers. Run from spikes/bakeoff after building them.

Cold: median of 5 runs from process start to PNG written.
Warm: Vega-Lite renders inside one process, if vl_convert is importable
(spikes/.venv has it: ../.venv/bin/python scripts/time_renders.py).
"""

import json
import statistics
import subprocess
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = Path(tempfile.mkdtemp())
RUST = ROOT / "rust" / "target" / "release"
VL = ROOT / "bin" / "vl-convert"

COLD = {
    "vl-convert line": [VL, "vl2png", "-i", "specs/vl/line.vl.json", "-o", OUT / "a.png", "--scale", "2"],
    "vl-convert timeline": [VL, "vl2png", "-i", "specs/vl/timeline.vl.json", "-o", OUT / "a.png", "--scale", "2"],
    "vl-convert flame": [VL, "vl2png", "-i", "specs/vl/flame.vl.json", "-o", OUT / "a.png", "--scale", "2"],
    "vl-convert line 50k": [VL, "vl2png", "-i", "specs/vl/line_50k.vl.json", "-o", OUT / "a.png", "--scale", "2"],
    "charts-rs line": [RUST / "chartsrs-render", "line", "data/line.json", OUT / "a.png"],
    "charts-rs gantt": [RUST / "chartsrs-render", "gantt", "data/timeline.json", OUT / "a.png"],
    "charts-rs line 50k": [RUST / "chartsrs-render", "line", "data/line_50k.json", OUT / "a.png"],
    "plotters line": [RUST / "plotters-render", "data/line.json", OUT / "a.png"],
    "plotters line 50k": [RUST / "plotters-render", "data/line_50k.json", OUT / "a.png"],
    "inferno icicle": [RUST / "flame-render", "data/flame.txt", OUT / "a.png", "--inverted"],
}


def median_ms(fn, runs):
    times = []
    for _ in range(runs):
        start = time.perf_counter()
        fn()
        times.append((time.perf_counter() - start) * 1000)
    return round(statistics.median(times))


def main():
    for name, cmd in COLD.items():
        if not Path(cmd[0]).exists():
            print(f"{name}: skipped, {cmd[0]} not found")
            continue
        runs = 3 if "50k" in name else 5
        ms = median_ms(lambda: subprocess.run(cmd, cwd=ROOT, check=True, capture_output=True), runs)
        print(f"{name}: {ms} ms")

    try:
        import vl_convert
    except ImportError:
        print("warm Vega-Lite: skipped, vl_convert not installed")
        return
    start = time.perf_counter()
    vl_convert.vegalite_to_png(json.loads((ROOT / "specs/vl/line.vl.json").read_text()), scale=2)
    print(f"warm Vega-Lite, first render (starts the engine): {round((time.perf_counter() - start) * 1000)} ms")
    for name in ["line", "timeline", "flame", "line_50k"]:
        spec = json.loads((ROOT / f"specs/vl/{name}.vl.json").read_text())
        runs = 3 if name == "line_50k" else 7
        print(f"warm Vega-Lite {name}: {median_ms(lambda: vl_convert.vegalite_to_png(spec, scale=2), runs)} ms")


if __name__ == "__main__":
    main()
