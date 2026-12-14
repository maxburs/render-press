#!/usr/bin/env python3
"""Probe which inline image protocols the current terminal supports.

Run it in each terminal you want to test:

    python3 spikes/terminal-image-probe.py

It queries the terminal, prints what it found, draws the same test chart with
each protocol, and saves the query results to /tmp/nu-render-probe-<terminal>.json.
Uses only the Python standard library.
"""

import base64
import json
import math
import os
import re
import select
import struct
import sys
import termios
import time
import tty
import zlib

W, H = 480, 240
PALETTE = [(255, 255, 255), (220, 220, 220), (40, 40, 40), (31, 119, 180), (255, 127, 14)]
BG, GRID, AXIS, BLUE, ORANGE = range(len(PALETTE))
MARGIN = 24


def draw_chart():
    px = [[BG] * W for _ in range(H)]
    for x in range(MARGIN, W, 48):
        for y in range(H - MARGIN):
            px[y][x] = GRID
    for y in range(H - MARGIN, 0, -48):
        for x in range(MARGIN, W):
            px[y][x] = GRID
    for x in range(MARGIN, W):
        px[H - MARGIN][x] = AXIS
    for y in range(H - MARGIN + 1):
        px[y][MARGIN] = AXIS

    def plot(color, fn):
        prev = None
        for x in range(MARGIN + 1, W):
            y = int(fn((x - MARGIN) / (W - MARGIN)))
            lo, hi = (y, y) if prev is None else (min(prev, y), max(prev, y))
            for yy in range(lo - 1, hi + 2):
                if 0 <= yy < H - MARGIN:
                    px[yy][x] = color
            prev = y

    mid = (H - MARGIN) / 2
    plot(BLUE, lambda t: mid - math.sin(t * 4 * math.pi) * mid * 0.7)
    plot(ORANGE, lambda t: mid - math.cos(t * 3 * math.pi) * mid * 0.4 + 20)
    return px


def to_png(px):
    raw = b"".join(b"\x00" + bytes(c for i in row for c in PALETTE[i]) for row in px)

    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    header = struct.pack(">IIBBBBB", W, H, 8, 2, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b"")


def run_length(chars):
    out, i = [], 0
    while i < len(chars):
        j = i
        while j < len(chars) and chars[j] == chars[i]:
            j += 1
        n = j - i
        out.append(f"!{n}{chars[i]}" if n > 3 else chars[i] * n)
        i = j
    return "".join(out)


def to_sixel(px):
    out = ["\x1bPq", f'"1;1;{W};{H}']
    for i, (r, g, b) in enumerate(PALETTE):
        out.append(f"#{i};2;{r * 100 // 255};{g * 100 // 255};{b * 100 // 255}")
    for top in range(0, H, 6):
        rows = px[top : top + 6]
        for color in range(len(PALETTE)):
            chars = []
            for x in range(W):
                bits = sum(1 << k for k, row in enumerate(rows) if row[x] == color)
                chars.append(chr(63 + bits))
            if any(c != "?" for c in chars):
                out.append(f"#{color}{run_length(chars)}$")
        out.append("-")
    out.append("\x1b\\")
    return "".join(out)


def kitty_sequence(png):
    data = base64.standard_b64encode(png).decode()
    parts = [data[i : i + 4096] for i in range(0, len(data), 4096)]
    out = []
    for i, part in enumerate(parts):
        more = 1 if i < len(parts) - 1 else 0
        keys = f"a=T,f=100,q=2,m={more}" if i == 0 else f"m={more}"
        out.append(f"\x1b_G{keys};{part}\x1b\\")
    return "".join(out)


def iterm2_sequence(png):
    data = base64.standard_b64encode(png).decode()
    return f"\x1b]1337;File=inline=1;size={len(png)};preserveAspectRatio=1:{data}\x07"


QUERIES = (
    b"\x1b_Gi=31,s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\"  # kitty graphics support query
    b"\x1b[>0q"  # XTVERSION: terminal name and version
    b"\x1b[16t"  # cell size in pixels
    b"\x1b[14t"  # text area size in pixels
    b"\x1b]11;?\x1b\\"  # background color
    b"\x1b[c"  # DA1, which every terminal answers; also lists sixel support
)


def query_terminal(timeout=2.0):
    try:
        fd = os.open("/dev/tty", os.O_RDWR | os.O_NOCTTY)
    except OSError as e:
        return {"error": f"no tty: {e}"}
    old = termios.tcgetattr(fd)
    buf = b""
    try:
        tty.setraw(fd)
        os.write(fd, QUERIES)
        deadline = time.monotonic() + timeout
        while not re.search(rb"\x1b\[\?[\d;]*c", buf):
            remaining = deadline - time.monotonic()
            if remaining <= 0 or not select.select([fd], [], [], remaining)[0]:
                break
            buf += os.read(fd, 4096)
    finally:
        termios.tcsetattr(fd, termios.TCSADRAIN, old)
        os.close(fd)

    def find(pattern):
        m = re.search(pattern, buf)
        return [g.decode(errors="replace") for g in m.groups()] if m else None

    da1 = find(rb"\x1b\[\?([\d;]*)c")
    kitty = find(rb"\x1b_Gi=31;([^\x1b]*)\x1b\\")
    cell = find(rb"\x1b\[6;(\d+);(\d+)t")
    area = find(rb"\x1b\[4;(\d+);(\d+)t")
    return {
        "kitty_query": kitty[0] if kitty else None,
        "xtversion": (find(rb"\x1bP>\|([^\x1b]*)\x1b\\") or [None])[0],
        "cell_px": {"height": int(cell[0]), "width": int(cell[1])} if cell else None,
        "text_area_px": {"height": int(area[0]), "width": int(area[1])} if area else None,
        "background": (find(rb"\x1b\]11;([^\x07\x1b]*)") or [None])[0],
        "da1": da1[0] if da1 else None,
        "sixel_in_da1": bool(da1) and "4" in da1[0].split(";"),
        "raw": buf.decode(errors="replace"),
    }


def main():
    env_keys = ["TERM", "TERM_PROGRAM", "TERM_PROGRAM_VERSION", "LC_TERMINAL", "LC_TERMINAL_VERSION", "COLORTERM", "TMUX"]
    env = {k: os.environ.get(k) for k in env_keys}
    results = {"env": env, "query": query_terminal()}

    print("Environment:", json.dumps(env, indent=2))
    print("Query results:", json.dumps({k: v for k, v in results["query"].items() if k != "raw"}, indent=2))

    px = draw_chart()
    png = to_png(px)
    for label, seq in [
        ("1) kitty graphics protocol", kitty_sequence(png)),
        ("2) iTerm2 inline images (OSC 1337)", iterm2_sequence(png)),
        ("3) sixel", to_sixel(px)),
    ]:
        print(f"\n{label}:")
        sys.stdout.write(seq)
        sys.stdout.flush()
        print()

    slug = re.sub(r"[^A-Za-z0-9._-]", "_", env.get("TERM_PROGRAM") or "unknown")
    path = f"/tmp/nu-render-probe-{slug}.json"
    with open(path, "w") as f:
        json.dump(results, f, indent=2)
    print(f"\nSaved query results to {path}")


if __name__ == "__main__":
    main()
