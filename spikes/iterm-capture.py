#!/usr/bin/env python3
"""Run Nushell commands in a new iTerm2 window and screenshot just that window.

    python3 spikes/iterm-capture.py out.png 'use spikes/show-inline.nu' 'show-inline chart.png'

The window runs interactive Nushell (your config and prompt) in the repo root,
types each command, waits for them to finish, captures the window, and closes
it. With --resize W,H it then resizes the window to W×H points and saves a
second screenshot as out-resized.png. Needs macOS Screen Recording permission
for the app that runs this script.
"""

import argparse
import os
import subprocess
import sys
import time
import uuid

NU = "/opt/homebrew/bin/nu"
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BOUNDS = "{80, 80, 1280, 880}"


def applescript_string(s):
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'


def iterm(script):
    result = subprocess.run(
        ["osascript", "-e", f'tell application "iTerm2" to {script}'],
        check=True, capture_output=True, text=True,
    )
    return result.stdout.strip()


def wait_for(window, text, timeout):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if text in iterm(f"contents of current session of window id {window}"):
            return
        time.sleep(0.2)
    raise TimeoutError(f"{text!r} never appeared in the iTerm2 window")


def capture(window, out):
    time.sleep(1)  # let the image layer draw
    subprocess.run(["screencapture", "-x", "-o", "-l", window, out], check=True)
    print(out)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("out")
    parser.add_argument("commands", nargs="+")
    parser.add_argument("--resize", metavar="W,H")
    args = parser.parse_args()
    out = os.path.abspath(args.out)
    token = uuid.uuid4().hex[:8]
    window = iterm(f"id of (create window with default profile command {applescript_string(NU)})")
    try:
        iterm(f"set bounds of window id {window} to {BOUNDS}")
        # Typed as "done-" + token, printed as done-<token>, so the typed line doesn't match.
        lines = [f"cd {ROOT!r}", *args.commands, f'print ("done-" + "{token}")']
        for line in lines:
            iterm(f"tell current session of window id {window} to write text {applescript_string(line)}")
        wait_for(window, f"done-{token}", timeout=30)
        capture(window, out)
        if args.resize:
            width, height = (int(n) for n in args.resize.split(","))
            iterm(f"set bounds of window id {window} to {{80, 80, {80 + width}, {80 + height}}}")
            capture(window, os.path.splitext(out)[0] + "-resized.png")
    finally:
        iterm(f"close window id {window}")


if __name__ == "__main__":
    main()
