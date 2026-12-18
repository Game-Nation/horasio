#!/usr/bin/env python3
"""Summarise a JDK 17 unified GC log (-Xlog:gc:file=gc.log:uptime,level,tags).

Usage: gc_summary.py gc.log [bench.env] [bots.log]
Prints one JSON object. Allocation rate is estimated from heap occupancy:
  alloc_i = before_i - after_(i-1)   (memory filled between two collections)
  alloc_mb_s = sum(alloc_i) / (last uptime - first uptime)
GC pause share is total pause ms / wall ms of the logged window (not host CPU).
Everything is read from the run's own files; nothing is estimated from a model.
"""
import json
import re
import sys

UNIT = {"K": 1 / 1024, "M": 1.0, "G": 1024.0}
LINE = re.compile(r"\[(\d+(?:\.\d+)?)s\].*?GC\((\d+)\) Pause (.*?) (\d+)([KMG])->(\d+)([KMG])\((\d+)([KMG])\) ([0-9.]+)ms")
PAUSE = re.compile(r"Pause.*?\s([0-9.]+)ms\s*$")
# ZGC (JDK 17, -Xlog:gc): every "Pause ... <n>ms" line is one stop, and a cycle line
# "Garbage Collection (<cause>) <before>M(<pct>%)->..." gives allocation and occupancy.
ZPAUSE = re.compile(r"\[(\d+(?:\.\d+)?)s\].*?\]\s*GC\(\d+\)\s*Pause (?:Mark Start|Mark End|Relocate Start|Mark Start Generation)?.*?([0-9.]+)ms\s*$")
ZCYCLE = re.compile(r"\[(\d+(?:\.\d+)?)s\].*?Garbage Collection \((.*?)\) (\d+)([KMG])\((\d+)%\)->(\d+)([KMG])\((\d+)%\)")


def mb(v, u):
    return float(v) * UNIT[u]


def main():
    gc_path = sys.argv[1]
    out = {"pauses": 0, "total_pause_ms": 0.0, "max_pause_ms": 0.0, "full_gcs": 0,
           "alloc_mb_s": None, "window_s": None, "heap_mb": None}
    first_t = last_t = None
    prev_after = None
    alloc = 0.0
    zgc_prev_after = None
    with open(gc_path, encoding="utf-8", errors="replace") as fh:
        for line in fh:
            zc = ZCYCLE.search(line)
            if zc:
                t = float(zc.group(1))
                before = mb(zc.group(3), zc.group(4))
                after = mb(zc.group(6), zc.group(7))
                pct = float(zc.group(5)) or 1.0
                out["heap_mb"] = round(before * 100.0 / pct, 1)
                if first_t is None:
                    first_t = t
                last_t = t
                if zgc_prev_after is not None:
                    alloc += max(0.0, before - zgc_prev_after)
                zgc_prev_after = after
                out["gc_flavour"] = "zgc"
            zp = ZPAUSE.search(line)
            if zp and "Pause" in line and "->" not in line and "(" not in line.split("Pause", 1)[1]:
                ms = float(zp.group(2))
                out["pauses"] += 1
                out["total_pause_ms"] += ms
                out["max_pause_ms"] = max(out["max_pause_ms"], ms)
                continue
            if "Pause" in line:
                m = PAUSE.search(line.rstrip())
                if m:
                    ms = float(m.group(1))
                    out["pauses"] += 1
                    out["total_pause_ms"] += ms
                    out["max_pause_ms"] = max(out["max_pause_ms"], ms)
                    if "Full" in line:
                        out["full_gcs"] += 1
            m = LINE.search(line)
            if m:
                t = float(m.group(1))
                before = mb(m.group(4), m.group(5))
                after = mb(m.group(6), m.group(7))
                out["heap_mb"] = mb(m.group(8), m.group(9))
                if first_t is None:
                    first_t = t
                last_t = t
                if prev_after is not None:
                    alloc += max(0.0, before - prev_after)
                prev_after = after
    if first_t is not None and last_t is not None and last_t > first_t:
        out["window_s"] = round(last_t - first_t, 2)
        out["alloc_mb_s"] = round(alloc / (last_t - first_t), 2)
    if out["window_s"]:
        out["gc_pause_share_pct"] = round(100.0 * out["total_pause_ms"] / (out["window_s"] * 1000.0), 3)
    out["total_pause_ms"] = round(out["total_pause_ms"], 1)
    out["max_pause_ms"] = round(out["max_pause_ms"], 1)
    print(json.dumps(out))


if __name__ == "__main__":
    main()
