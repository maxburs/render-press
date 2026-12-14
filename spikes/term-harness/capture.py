#!/usr/bin/env python3
"""Screenshot terminal output as VS Code's terminal would draw it, headless.

    nu -c 'use spikes/show-inline.nu; show-inline --cols 80 chart.png' > out.bin
    spikes/.venv/bin/python spikes/term-harness/capture.py shot.png out.bin

Feeds each input file (or - for stdin) in order to index.html, which runs the
xterm.js and image add-on versions VS Code 1.150 ships, in Google Chrome at 2×
pixel density. Saves a screenshot of the terminal and prints the cursor position
and any replies the terminal sent, as JSON. Run fetch-vendor.sh first.
"""

import argparse
import base64
import json
import pathlib
import sys
from urllib.parse import urlencode

from playwright.sync_api import sync_playwright

HERE = pathlib.Path(__file__).resolve().parent


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("out", help="PNG screenshot to write")
    parser.add_argument("inputs", nargs="+", help="files of terminal output, or - for stdin")
    parser.add_argument("--cols", type=int, default=100)
    parser.add_argument("--rows", type=int, default=30)
    parser.add_argument("--images-off", action="store_true", help="like VS Code's default settings")
    args = parser.parse_args()

    # VS Code uses the WebGL renderer, but headless Chrome draws no WebGL text.
    # The DOM renderer draws text; the image layer is the same add-on either way.
    query = {"cols": args.cols, "rows": args.rows, "renderer": "dom"}
    if args.images_off:
        query["images"] = "off"
    url = (HERE / "index.html").as_uri() + "?" + urlencode(query)

    with sync_playwright() as p:
        browser = p.chromium.launch(channel="chrome")
        page = browser.new_page(device_scale_factor=2, viewport={"width": 1600, "height": 1000})
        page.goto(url)
        page.wait_for_function("window.ready === true")
        state = None
        for name in args.inputs:
            data = sys.stdin.buffer.read() if name == "-" else pathlib.Path(name).read_bytes()
            state = page.evaluate("b64 => feedBase64(b64)", base64.b64encode(data).decode())
        page.locator("#term").screenshot(path=args.out)
        browser.close()
    print(json.dumps(state))


if __name__ == "__main__":
    main()
