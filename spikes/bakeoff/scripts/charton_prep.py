#!/usr/bin/env python3
"""charton's CLI reads ISO-8601 strings as categorical (no temporal parsing), so
a floating-bar timeline needs numeric x. Write start/end as days since the first
interval to specs/charton/timeline_days.json."""
import json
from datetime import datetime
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
rows = json.loads((ROOT / "data" / "timeline.json").read_text())
ts = lambda s: datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
t0 = min(ts(r["start"]) for r in rows)
out = [{"device": r["device"], "state": r["state"],
        "start_day": round((ts(r["start"]) - t0) / 86400, 5),
        "end_day": round((ts(r["end"]) - t0) / 86400, 5)} for r in rows]
(ROOT / "specs" / "charton").mkdir(parents=True, exist_ok=True)
(ROOT / "specs" / "charton" / "timeline_days.json").write_text(json.dumps(out, indent=1) + "\n")
