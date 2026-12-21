#!/usr/bin/env python3
"""List GC pauses at or above a threshold, placed on the bot clock.

gc.log uptimes are seconds since JVM start. clock.txt holds two epoch seconds:
the JVM start and the moment the bots began (w0). A pause at uptime u happens
at epoch jvm_start + u, which is (jvm_start + u - w0) seconds after the bots
began. Usage: gc_join_overlap.py gc.log clock.txt [threshold_ms] [limit]
Output lines: "pause at +Xs from bots start: Y ms (<cause>)".
"""
import re
import sys

LINE = re.compile(r"\[(\d+(?:\.\d+)?)s\].*?GC\((\d+)\) (Pause .*?) ([0-9.]+)ms\s*$")


def main():
    gc_path, clock_path = sys.argv[1], sys.argv[2]
    thr = float(sys.argv[3]) if len(sys.argv) > 3 else 50.0
    limit = int(sys.argv[4]) if len(sys.argv) > 4 else 8
    jvm_start, w0 = (int(x) for x in open(clock_path).read().split()[:2])
    hits = []
    with open(gc_path, encoding="utf-8", errors="replace") as fh:
        for line in fh:
            m = LINE.search(line.rstrip())
            if not m:
                continue
            ms = float(m.group(4))
            if ms < thr:
                continue
            rel = jvm_start + float(m.group(1)) - w0
            hits.append((ms, rel, m.group(3).strip()))
    print(f"pauses >= {thr:g} ms: {len(hits)}")
    for ms, rel, cause in sorted(hits, key=lambda h: h[1])[:limit]:
        print(f"pause at +{rel:.1f}s from bots start: {ms:.1f} ms ({cause})")


if __name__ == "__main__":
    main()
