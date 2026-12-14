#!/usr/bin/env python3
"""Deterministically generate the bake-off datasets into ../data/."""
import json
import math
import random
from datetime import datetime, timedelta, timezone
from pathlib import Path

DATA = Path(__file__).resolve().parent.parent / "data"
UTC = timezone.utc


def iso(dt):
    return dt.strftime("%Y-%m-%dT%H:%M:%SZ")


def clamp(x, lo=0.0, hi=1.0):
    return max(lo, min(hi, x))


# ---------------------------------------------------------------- line.json
def gen_line(rng):
    start = datetime(2026, 9, 1, tzinfo=UTC)
    pipelines = {"build": 0.975, "deploy": 0.985, "e2e": 0.94}
    # (pipeline, first_day, last_day, rate) one-day dips
    dips = {("build", 12): 0.86, ("build", 41): 0.83, ("deploy", 25): 0.88,
            ("deploy", 50): 0.79, ("e2e", 7): 0.85, ("e2e", 55): 0.87}
    # multi-day incident on e2e: flaky browser image
    incident = {33: 0.71, 34: 0.52, 35: 0.44, 36: 0.58, 37: 0.81}
    rows = []
    for day in range(60):
        t = start + timedelta(days=day)
        for name, base in pipelines.items():
            v = base + rng.gauss(0, 0.015)
            if (name, day) in dips:
                v = dips[(name, day)] + rng.gauss(0, 0.01)
            if name == "e2e" and day in incident:
                v = incident[day] + rng.gauss(0, 0.01)
            rows.append({"time": iso(t), "pipeline": name,
                         "success_rate": round(clamp(v, 0, 1.0), 4)})
    return rows


def gen_line_50k(rng):
    """Stress set: 3 series x 16,667 one-minute points (~11.6 days)."""
    start = datetime(2026, 9, 1, tzinfo=UTC)
    n = 16667
    rows = []
    for name, base, phase in (("build", 0.97, 0.0), ("deploy", 0.98, 1.7), ("e2e", 0.93, 3.1)):
        v = base
        for i in range(n):
            # mean-reverting random walk plus a daily wave
            v += (base - v) * 0.02 + rng.gauss(0, 0.004)
            wave = 0.02 * math.sin(2 * math.pi * i / 1440 + phase)
            rows.append({"time": iso(start + timedelta(minutes=i)), "pipeline": name,
                         "success_rate": round(clamp(v + wave), 4)})
    return rows


# ------------------------------------------------------------ timeline.json
def overlay(intervals, outages):
    """Cut `unavailable` windows into a list of (start, end, state) intervals."""
    out = []
    for s, e, st in intervals:
        pieces = [(s, e, st)]
        for os_, oe in outages:
            nxt = []
            for ps, pe, pst in pieces:
                if oe <= ps or os_ >= pe or pst == "unavailable":
                    nxt.append((ps, pe, pst))
                    continue
                if ps < os_:
                    nxt.append((ps, os_, pst))
                nxt.append((max(ps, os_), min(pe, oe), "unavailable"))
                if oe < pe:
                    nxt.append((oe, pe, pst))
            pieces = nxt
        out.extend(pieces)
    # merge adjacent identical states
    merged = []
    for s, e, st in sorted(out):
        if merged and merged[-1][2] == st and merged[-1][1] == s:
            merged[-1] = (merged[-1][0], e, st)
        else:
            merged.append((s, e, st))
    return merged


def toggles(start, end, on_windows):
    """Build alternating off/on intervals from sorted (on_start, on_end) windows."""
    res, cur = [], start
    for s, e in on_windows:
        if s > cur:
            res.append((cur, s, "off"))
        res.append((s, e, "on"))
        cur = e
    if cur < end:
        res.append((cur, end, "off"))
    return res


def gen_timeline(rng):
    t0 = datetime(2026, 12, 1, tzinfo=UTC)
    t1 = t0 + timedelta(days=7)
    m = lambda d, h, mi=0: t0 + timedelta(days=d, hours=h, minutes=mi)
    devices = {}

    # lamp: on in the evening, sometimes in the morning
    w = []
    for d in range(7):
        if rng.random() < 0.6:
            w.append((m(d, 6, rng.randint(30, 50)), m(d, 7, rng.randint(40, 59))))
        w.append((m(d, 17, rng.randint(0, 50)), m(d, 22, rng.randint(30, 59))))
    devices["living_room_lamp"] = toggles(t0, t1, w)

    # lock: "on" = locked; brief unlocks when people come and go
    w = []
    for d in range(7):
        for h in (8, 12, 18):
            if rng.random() < 0.8:
                s = m(d, h, rng.randint(0, 50))
                w.append((s, s + timedelta(minutes=rng.randint(1, 6))))
    off = toggles(t0, t1, w)
    devices["front_door_lock"] = [(s, e, "off" if st == "on" else "on") for s, e, st in off]

    # motion: short bursts during waking hours
    w = []
    for d in range(7):
        for h in range(7, 23, 2):
            if rng.random() < 0.7:
                s = m(d, h, rng.randint(0, 100))
                w.append((s, s + timedelta(minutes=rng.randint(2, 15))))
    devices["hallway_motion"] = toggles(t0, t1, sorted(w))

    # garage door contact: open a couple of times a day
    w = []
    for d in range(7):
        for h in (7, 17):
            s = m(d, h, rng.randint(0, 40))
            w.append((s, s + timedelta(minutes=rng.randint(3, 20))))
    devices["garage_sensor"] = toggles(t0, t1, w)

    # thermostat: heating cycles every ~3h
    w, cur = [], t0 + timedelta(minutes=20)
    while cur < t1 - timedelta(hours=1):
        dur = timedelta(minutes=rng.randint(25, 70))
        w.append((cur, cur + dur))
        cur += dur + timedelta(minutes=rng.randint(90, 200))
    devices["thermostat"] = toggles(t0, t1, w)

    outages = {k: [] for k in devices}
    # short outages (minutes)
    outages["living_room_lamp"].append((m(1, 13, 5), m(1, 13, 9)))
    outages["front_door_lock"].append((m(2, 9, 41), m(2, 9, 53)))
    outages["hallway_motion"].append((m(5, 20, 12), m(5, 20, 15)))
    outages["thermostat"].append((m(6, 4, 30), m(6, 4, 38)))
    # long outage (hours): garage sensor battery died, replaced next morning
    outages["garage_sensor"].append((m(3, 22, 47), m(4, 9, 15)))
    # correlated outage: Zigbee coordinator restart takes 4 devices down together
    for dev, lag in (("living_room_lamp", 0), ("front_door_lock", 1),
                     ("hallway_motion", 0), ("thermostat", 2)):
        outages[dev].append((m(4, 14, 2 + lag), m(4, 14, 27 + lag)))

    rows = []
    for dev, ivs in devices.items():
        for s, e, st in overlay(ivs, outages[dev]):
            rows.append({"device": dev, "start": iso(s), "end": iso(e), "state": st})
    return rows


# --------------------------------------------------------------- flame.txt
FLAME = [
    ("setup;checkout;git_clone", 14),
    ("setup;checkout;lfs_pull", 9),
    ("setup;toolchain;install_rust", 48),
    ("setup;toolchain;install_node", 22),
    ("setup;cache_restore", 31),
    ("build;compile;cargo_fetch", 37),
    ("build;compile;cargo_build_release", 412),
    ("build;compile;link", 58),
    ("build;frontend;npm_ci", 74),
    ("build;frontend;webpack", 96),
    ("build;docker;build_image", 143),
    ("build;docker;push_image", 39),
    ("test;unit;cargo_test", 188),
    ("test;unit;jest", 61),
    ("test;lint;clippy", 72),
    ("test;lint;eslint", 18),
    ("test;lint;fmt_check", 6),
    ("test;integration;start_services", 44),
    ("test;integration;api_tests", 156),
    ("test;integration;db_migrations", 27),
    ("test;e2e;browser_setup", 35),
    ("test;e2e;playwright_chromium", 231),
    ("test;e2e;playwright_firefox", 264),
    ("test;e2e;upload_artifacts", 12),
    ("deploy;staging;helm_upgrade", 53),
    ("deploy;staging;smoke_tests", 41),
    ("deploy;production;approval_wait", 120),
    ("deploy;production;helm_upgrade", 61),
    ("deploy;production;canary_analysis", 300),
    ("deploy;notify", 3),
    ("teardown;cache_save", 26),
]


def main():
    DATA.mkdir(parents=True, exist_ok=True)
    rng = random.Random(42)
    (DATA / "line.json").write_text(json.dumps(gen_line(rng), indent=1) + "\n")
    (DATA / "line_50k.json").write_text(json.dumps(gen_line_50k(random.Random(7))) + "\n")
    (DATA / "timeline.json").write_text(json.dumps(gen_timeline(random.Random(1234)), indent=1) + "\n")
    (DATA / "flame.txt").write_text("".join(f"ci;{p} {w}\n" for p, w in FLAME))
    flame = [{"path": ["ci"] + p.split(";"), "seconds": w} for p, w in FLAME]
    (DATA / "flame.json").write_text(json.dumps(flame, indent=1) + "\n")


if __name__ == "__main__":
    main()
