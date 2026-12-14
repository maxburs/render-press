#!/usr/bin/env python3
"""Build self-contained Vega-Lite specs (inline data) for vl-convert and charton.

vl-convert silently draws an empty chart for a relative `data.url`, so the rows
are inlined -- which is what a Nushell `render` would do with a piped table anyway.
"""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA, SPECS = ROOT / "data", ROOT / "specs" / "vl"
SCHEMA = "https://vega.github.io/schema/vega-lite/v5.json"
# 600x300 overall (axes and legend included); vl-convert --scale 2 gives 1200x600
SIZE = {"width": 600, "height": 300, "autosize": {"type": "fit", "contains": "padding"}}


def load(name):
    return json.loads((DATA / name).read_text())


def line(rows):
    return {"$schema": SCHEMA, **SIZE, "data": {"values": rows}, "mark": "line",
            "encoding": {"x": {"field": "time", "type": "temporal"},
                         "y": {"field": "success_rate", "type": "quantitative"},
                         "color": {"field": "pipeline", "type": "nominal"}}}


def timeline(rows):
    return {"$schema": SCHEMA, **SIZE, "data": {"values": rows}, "mark": "bar",
            "encoding": {"y": {"field": "device", "type": "nominal"},
                         "x": {"field": "start", "type": "temporal"},
                         "x2": {"field": "end"},
                         "color": {"field": "state", "type": "nominal"}}}


def icicle_layout(rows):
    """Folded paths -> one rect per node: x0/x1 in seconds, depth from the root."""
    tree = {}
    for r in rows:
        node = tree
        for name in r["path"]:
            node = node.setdefault(name, [0, {}])
            node[0] += r["seconds"]
            node = node[1]
    out = []

    def walk(children, depth, x0, stage):
        for name, (secs, kids) in children.items():
            st = stage or (name if depth == 1 else None)
            out.append({"name": name, "depth": depth, "x0": x0, "x1": x0 + secs,
                        "seconds": secs, "stage": st or name})
            walk(kids, depth + 1, x0, st)
            x0 += secs

    walk(tree, 0, 0, None)
    return out


def flame(rows):
    W = "(scale('x', datum.x1) - scale('x', datum.x0))"
    enc = {"y": {"field": "depth", "type": "ordinal", "axis": None},
           "x": {"field": "x0", "type": "quantitative", "axis": None, "scale": {"nice": False}}}
    return {"$schema": SCHEMA, **SIZE, "data": {"values": icicle_layout(rows)},
            "encoding": enc,
            "layer": [
                {"mark": {"type": "rect", "stroke": "white"},
                 "encoding": {"x2": {"field": "x1"},
                              "color": {"field": "stage", "type": "nominal", "legend": None}}},
                # label each rect, truncated to its width; drop it when even "a…" won't fit
                # (Vega treats limit <= 0 as "no limit", so tiny rects need the guard)
                {"mark": {"type": "text", "align": "left", "dx": 3,
                          "limit": {"expr": f"max(1, {W} - 6)"},
                          "text": {"expr": f"{W} > 24 ? datum.name : ''"}}},
            ],
            "config": {"view": {"stroke": None}}}


def main():
    SPECS.mkdir(parents=True, exist_ok=True)
    which = sys.argv[1:] or ["line", "timeline", "flame", "line_50k"]
    build = {"line": lambda: line(load("line.json")),
             "line_50k": lambda: line(load("line_50k.json")),
             "timeline": lambda: timeline(load("timeline.json")),
             "flame": lambda: flame(load("flame.json"))}
    for name in which:
        (SPECS / f"{name}.vl.json").write_text(json.dumps(build[name]()) + "\n")


if __name__ == "__main__":
    main()
