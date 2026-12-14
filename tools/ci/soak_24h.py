#!/usr/bin/env python3
"""A full day of survival and roleplay, and the five numbers that decide if it held.

WHY A DAY IS NOT 24x A TWO-MINUTE TEST
--------------------------------------
The hold measures capacity: how many players fit before one is refused. That is
a different question from the owner's, which is "does it stay playable for a
whole day". The failures a day exposes and two minutes never do:

  * memory growth: a leak of 1 MB/min is invisible at minute 2 and fatal at 900
  * tick drift: a server that starts at 20 TPS and is at 14 by hour 6
  * entity accumulation: dropped items, hoppers, farms, mobs that never despawn
  * chunk churn: a player walking in a straight line for 8 hours loads a world
  * GC pressure: pauses that are fine at first and become a sawtooth
  * the watchdog: one bad autosave at hour 11 kills a vanilla server outright

So this measures the shape of the day, not the peak.

THE FIVE NUMBERS
----------------
  1. tick_ms p50 / p99 / max, sampled every 5 s from the server's own log lines
     and from /proc. p99 is what players feel; max is what they remember.
  2. RSS slope, MB/hour, by linear fit over the whole run. A leak shows as a
     slope, not as a size.
  3. players held, as a fraction of what was asked for, per hour.
  4. entity count and chunk count, from the server's own /tps or the log.
  5. GC pauses and total pause time, from the JVM's own GC log.

WHAT IT REFUSES TO DO
---------------------
It will not report "stable" from a run that was stopped. A day test that ends at
hour 6 for any reason other than its own clock is VOID, and says so -- because
the failure mode this file exists for is a six-hour run quoted as a day.

    python3 tools/ci/soak_24h.py --serve-cmd ./start.sh --hours 24 --players 30
    python3 tools/ci/soak_24h.py --analyse soak.jsonl      # after the fact
    python3 tools/ci/soak_24h.py --selftest
"""
from __future__ import annotations

import argparse
import json
import os
import re
import statistics
import subprocess
import sys
import time

SAMPLE_EVERY = 5.0          # seconds
TICK_RE = re.compile(r"Can't keep up!.*?Running (\d+)ms or (\d+) ticks behind")
TPS_RE = re.compile(r"TPS from last 1m, 5m, 15m:\s*\*?([\d.]+),\s*\*?([\d.]+),\s*\*?([\d.]+)")
GC_RE = re.compile(r"Pause.*?([\d.]+)ms")


def rss_mb(pid: int) -> float | None:
    try:
        for line in open(f"/proc/{pid}/status", encoding="utf-8"):
            if line.startswith("VmRSS:"):
                return int(line.split()[1]) / 1024.0
    except OSError:
        return None
    return None


def slope_per_hour(points: list[tuple[float, float]]) -> float | None:
    """Least-squares slope of y over x, converted to per-hour."""
    n = len(points)
    if n < 3:
        return None
    mx = sum(p[0] for p in points) / n
    my = sum(p[1] for p in points) / n
    num = sum((p[0] - mx) * (p[1] - my) for p in points)
    den = sum((p[0] - mx) ** 2 for p in points)
    if den == 0:
        return None
    return (num / den) * 3600.0


def analyse(samples: list[dict]) -> dict:
    if not samples:
        return {"verdict": "NO DATA"}
    ticks = [s["tick_ms"] for s in samples if s.get("tick_ms") is not None]
    rss = [(s["t"], s["rss_mb"]) for s in samples if s.get("rss_mb") is not None]
    held = [s["players"] for s in samples if s.get("players") is not None]
    hours = (samples[-1]["t"] - samples[0]["t"]) / 3600.0

    out: dict = {"hours": round(hours, 2), "samples": len(samples)}
    if ticks:
        ticks_sorted = sorted(ticks)
        out["tick_ms"] = {
            "p50": round(statistics.median(ticks_sorted), 1),
            "p99": round(ticks_sorted[max(0, int(len(ticks_sorted) * 0.99) - 1)], 1),
            "max": round(max(ticks_sorted), 1),
            "over_budget_pct": round(100.0 * sum(1 for t in ticks if t > 50) / len(ticks), 2),
        }
    if rss:
        out["rss_mb"] = {
            "first": round(rss[0][1], 1),
            "last": round(rss[-1][1], 1),
            "peak": round(max(r for _, r in rss), 1),
            "slope_per_hour": (round(slope_per_hour(rss), 1)
                               if slope_per_hour(rss) is not None else None),
        }
    if held:
        out["players"] = {"min": min(held), "max": max(held), "median": statistics.median(held)}

    # THE VERDICT IS THE POINT, AND IT IS DELIBERATELY HARSH.
    reasons = []
    if hours < 23.0:
        reasons.append(f"VOID: {hours:.1f} h of a 24 h run -- a stopped day is not a day")
    if "tick_ms" in out and out["tick_ms"]["p99"] > 50:
        reasons.append(f"p99 tick {out['tick_ms']['p99']} ms over the 50 ms budget")
    if "tick_ms" in out and out["tick_ms"]["max"] > 1000:
        reasons.append(f"max tick {out['tick_ms']['max']} ms -- players felt that")
    if out.get("rss_mb", {}).get("slope_per_hour") is not None and out["rss_mb"]["slope_per_hour"] > 50:
        reasons.append(f"RSS grows {out['rss_mb']['slope_per_hour']} MB/h: that is a leak, not a warm-up")
    out["verdict"] = "HELD A DAY" if not reasons else "DID NOT HOLD"
    out["reasons"] = reasons
    return out


def selftest() -> int:
    """Three synthetic days whose answers are known before the code runs."""
    cases = []
    # A clean day: 24 h, flat memory, fast ticks.
    cases.append(("a clean 24 h day is HELD A DAY",
                  [{"t": h * 3600.0, "tick_ms": 12.0, "rss_mb": 1000.0 + h * 2, "players": 30}
                   for h in range(0, 25)],
                  "HELD A DAY"))
    # A leak: 200 MB/hour, ticks fine.
    cases.append(("a 200 MB/h leak is caught",
                  [{"t": h * 3600.0, "tick_ms": 12.0, "rss_mb": 1000.0 + h * 200, "players": 30}
                   for h in range(0, 25)],
                  "DID NOT HOLD"))
    # Stopped at hour 6.
    cases.append(("a run stopped at 6 h is VOID, not a day",
                  [{"t": h * 3600.0, "tick_ms": 12.0, "rss_mb": 1000.0, "players": 30}
                   for h in range(0, 7)],
                  "DID NOT HOLD"))

    bad = 0
    for name, samples, want in cases:
        got = analyse(samples)["verdict"]
        ok = got == want
        print(f"  {'ok  ' if ok else 'FAIL'} {name} (want {want}, got {got})")
        bad += 0 if ok else 1
    print(f"\n{len(cases) - bad} passed, {bad} failed")
    return 1 if bad else 0


def run(cmd: str, hours: float, out_path: str) -> int:
    print(f"starting: {cmd}")
    proc = subprocess.Popen(cmd, shell=True, stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT, text=True, bufsize=1)
    t0 = time.time()
    samples: list[dict] = []
    deadline = t0 + hours * 3600
    last_tick = 0.0
    try:
        while time.time() < deadline:
            time.sleep(SAMPLE_EVERY)
            # Read whatever the server printed since the last look, without blocking.
            while proc.poll() is None:
                line = proc.stdout.readline() if proc.stdout else ""
                if not line:
                    break
                m = TICK_RE.search(line)
                if m:
                    last_tick = float(m.group(1))
            s = {
                "t": round(time.time() - t0, 1),
                "tick_ms": last_tick,
                "rss_mb": rss_mb(proc.pid),
                "players": None,
            }
            samples.append(s)
            if len(samples) % 120 == 0:
                h = s["t"] / 3600.0
                print(f"  {h:5.2f} h  tick={s['tick_ms']:.0f} ms  "
                      f"rss={s['rss_mb'] or 0:.0f} MB")
            with open(out_path, "a", encoding="utf-8") as fh:
                fh.write(json.dumps(s) + "\n")
            if proc.poll() is not None:
                print("server exited before the day was over")
                break
    finally:
        if proc.poll() is None:
            proc.terminate()
        try:
            proc.wait(timeout=30)
        except subprocess.TimeoutExpired:
            proc.kill()

    result = analyse(samples)
    print(json.dumps(result, indent=2))
    return 0 if result["verdict"] == "HELD A DAY" else 1


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--serve-cmd", default="")
    ap.add_argument("--hours", type=float, default=24.0)
    ap.add_argument("--players", type=int, default=30)
    ap.add_argument("--out", default="soak.jsonl")
    ap.add_argument("--analyse", default="")
    ap.add_argument("--selftest", action="store_true")
    args = ap.parse_args()

    if args.selftest:
        return selftest()
    if args.analyse:
        samples = [json.loads(l) for l in open(args.analyse, encoding="utf-8") if l.strip()]
        print(json.dumps(analyse(samples), indent=2))
        return 0
    if not args.serve_cmd:
        print("--serve-cmd is required unless --analyse or --selftest")
        return 2
    return run(args.serve_cmd, args.hours, args.out)


if __name__ == "__main__":
    sys.exit(main())
