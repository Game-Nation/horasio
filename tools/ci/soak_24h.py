#!/usr/bin/env python3
"""Analyse soak samples; live collection is blocked until its telemetry is valid.

Offline samples must contain contiguous real per-tick durations, process RSS
and observed player counts, with warm-up excluded. Less than 24 hours fails.
The synthetic self-test tests the analyser, not a running Minecraft server.
"""
from __future__ import annotations

import argparse
import json
import math
import os
import re
import statistics
import sys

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


def analyse(samples: list[dict], target_players: int = 100) -> dict:
    """Analyse contiguous windows of actual individual tick durations.

    Each sample describes (window_start, t], all tick durations in that
    interval, contiguous tick sequence numbers, server instance, process RSS,
    and observed player count. This is a contract for a future collector, not
    proof that the collector exists. A legacy single tick_ms per 5 seconds is
    rejected: it cannot show the other ticks or their spikes.
    """
    if not samples:
        return {"verdict": "NO DATA"}
    reasons = []
    ticks = []
    rss = []
    held = []
    prev_end = None
    prev_seq = None
    lowest_window_tps = None
    instance = None
    first_start = None

    def finite_number(v):
        return isinstance(v, (int, float)) and not isinstance(v, bool) and math.isfinite(v)

    for n, s in enumerate(samples):
        if not isinstance(s, dict):
            reasons.append(f"VOID: invalid sample {n}")
            continue
        start, end = s.get("window_start"), s.get("t")
        seq, values = s.get("tick_seq_start"), s.get("tick_durations_ms")
        sid, mem, players = s.get("server_instance"), s.get("rss_mb"), s.get("players")
        if not (finite_number(start) and finite_number(end) and 0 < end - start <= 60):
            reasons.append(f"VOID: invalid telemetry window {n}")
            continue
        if first_start is None:
            first_start = start
        if prev_end is not None and abs(start - prev_end) > 0.001:
            reasons.append(f"VOID: gap or overlap before window {n}")
        prev_end = end
        if not isinstance(sid, str) or not sid:
            reasons.append(f"VOID: missing server instance in window {n}")
        elif instance is None:
            instance = sid
        elif sid != instance:
            reasons.append(f"VOID: server instance changed in window {n}")
        if not isinstance(values, list) or not values:
            reasons.append(f"VOID: no individual tick durations in window {n}")
        elif (not isinstance(seq, int) or isinstance(seq, bool) or seq < 0 or
              any(not finite_number(v) or v < 0 for v in values)):
            reasons.append(f"VOID: invalid tick data in window {n}")
        else:
            if prev_seq is not None and seq != prev_seq:
                reasons.append(f"VOID: missing or repeated ticks before window {n}")
            prev_seq = seq + len(values)
            window_tps = len(values) / (end - start)
            lowest_window_tps = window_tps if lowest_window_tps is None else min(lowest_window_tps, window_tps)
            ticks.extend(values)
        if not finite_number(mem) or mem <= 0:
            reasons.append(f"VOID: invalid process RSS in window {n}")
        else:
            rss.append((end, mem))
        if not isinstance(players, int) or isinstance(players, bool) or players < 0:
            reasons.append(f"VOID: invalid observed player count in window {n}")
        else:
            held.append(players)
    hours = ((prev_end - first_start) / 3600.0
             if prev_end is not None and first_start is not None else 0.0)
    if hours < 24.0:
        reasons.append(f"VOID: {hours:.4f} h, less than 24 uninterrupted hours")
    if target_players <= 0:
        reasons.append("VOID: target players must be positive")
    elif held and min(held) < target_players:
        reasons.append(f"observed players fell below {target_players}")
    out: dict = {"hours": round(hours, 4), "samples": len(samples),
                 "tick_count": len(ticks),
                 "scope": "Server tick timings and observed player snapshots only; not proof of zero network/client lag."}
    if ticks:
        ordered = sorted(ticks)
        def percentile(p):
            return ordered[max(0, math.ceil(p * len(ordered)) - 1)]
        out["tick_ms"] = {"p50": round(percentile(.50), 3),
                          "p95": round(percentile(.95), 3),
                          "p99": round(percentile(.99), 3),
                          "max": round(ordered[-1], 3),
                          "over_budget_count": sum(1 for v in ticks if v > 50)}
        out["average_tps"] = round(len(ticks) / (hours * 3600), 3) if hours else None
        out["minimum_window_tps"] = round(lowest_window_tps, 3)
        if lowest_window_tps < 19:
            reasons.append("observed tick rate below 19 TPS in a window")
        if out["tick_ms"]["over_budget_count"]:
            reasons.append("one or more recorded ticks exceeded the 50 ms budget")
    if rss:
        slope = slope_per_hour(rss)
        out["rss_mb"] = {"first": round(rss[0][1], 1), "last": round(rss[-1][1], 1),
                         "peak": round(max(v for _, v in rss), 1),
                         "slope_per_hour": round(slope, 1) if slope is not None else None}
    if held:
        out["players_observed"] = {"min": min(held), "max": max(held)}
    out["verdict"] = "DID NOT MEET REQUIREMENTS" if reasons else "RECORDED TICK TARGET MET"
    out["reasons"] = reasons
    return out


def selftest() -> int:
    # Synthetic only. One minute per window, 20 individual ticks per second.
    values = [12.0] * 1200
    day = [{"window_start": n * 60, "t": (n + 1) * 60,
            "tick_seq_start": n * 1200, "tick_durations_ms": values,
            "server_instance": "synthetic", "rss_mb": 1000, "players": 100}
           for n in range(1440)]
    cases = [("full synthetic day", day, "RECORDED TICK TARGET MET"),
             ("23h59 is not 24h", day[:-1], "DID NOT MEET REQUIREMENTS"),
             ("a gap invalidates the day", day[:10] + day[11:], "DID NOT MEET REQUIREMENTS"),
             ("old sparse samples cannot pass", [{"t": 86400, "tick_ms": 12}], "DID NOT MEET REQUIREMENTS"),
             ("empty data", [], "NO DATA")]
    bad = 0
    for name, data, want in cases:
        got = analyse(data)["verdict"]
        ok = got == want
        print(f"  {'ok  ' if ok else 'FAIL'} {name} (want {want}, got {got})")
        bad += not ok
    print(f"\n{len(cases) - bad} passed, {bad} failed")
    return 1 if bad else 0


def run(cmd: str, hours: float, out_path: str) -> int:
    # The previous runner measured a shell's RSS, treated "Can't keep up"
    # cumulative lag as tick duration, supplied players=None, and read stdout
    # with blocking readline. It did not start bots. Starting a 24-hour job
    # with those defects could make a green but meaningless claim.
    print("BLOCKED: live soak cannot measure real tick durations, bot population "
          "or server RSS reliably. No server started; no day verdict.", file=sys.stderr)
    return 2


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--serve-cmd", default="")
    ap.add_argument("--hours", type=float, default=24.0)
    ap.add_argument("--players", type=int, default=100)
    ap.add_argument("--out", default="soak.jsonl")
    ap.add_argument("--analyse", default="")
    ap.add_argument("--selftest", action="store_true")
    args = ap.parse_args()

    if args.selftest:
        return selftest()
    if args.analyse:
        samples = [json.loads(l) for l in open(args.analyse, encoding="utf-8") if l.strip()]
        result = analyse(samples, args.players)
        print(json.dumps(result, indent=2, allow_nan=False))
        return 0 if result["verdict"] == "RECORDED TICK TARGET MET" else 1
    if not args.serve_cmd:
        print("--serve-cmd is required unless --analyse or --selftest")
        return 2
    return run(args.serve_cmd, args.hours, args.out)


if __name__ == "__main__":
    sys.exit(main())
