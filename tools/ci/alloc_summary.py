#!/usr/bin/env python3
"""Top allocation sites from a JFR recording (jdk.ObjectAllocationSample).

Reads `jfr print --events jdk.ObjectAllocationSample <file>` text output and
sums the sampled weight per object class and per top stack frame. Prints the
top N as plain lines. Weights are JFR's sampled bytes, not exact counts, so
the numbers are shares, not totals. Usage: alloc_summary.py <jfr-file> [N]
"""
import re
import subprocess
import sys
from collections import Counter

UNITS = {"bytes": 1, "kB": 1e3, "MB": 1e6, "GB": 1e9}


def weight(text):
    m = re.match(r"([\d.]+)\s*(bytes|kB|MB|GB)", text.strip())
    return float(m.group(1)) * UNITS[m.group(2)] if m else 0.0


def main():
    path = sys.argv[1]
    top = int(sys.argv[2]) if len(sys.argv) > 2 else 10
    out = subprocess.run(["jfr", "print", "--events", "jdk.ObjectAllocationSample", path],
                         capture_output=True, text=True).stdout
    by_class, by_frame, by_app, total = Counter(), Counter(), Counter(), 0.0
    for block in out.split("\njdk.ObjectAllocationSample")[1:]:
        cls = re.search(r"objectClass = (\S+)", block)
        w = re.search(r"weight = (.+)", block)
        if not cls or not w:
            continue
        wb = weight(w.group(1))
        total += wb
        by_class[cls.group(1)] += wb
        frame = re.search(r"stackTrace = \[\s*\n\s*(.+?)\s*line:", block)
        if frame:
            by_frame[frame.group(1).strip()] += wb
        # first frame outside the JDK: the caller that asked for the allocation
        app = None
        for fm in re.finditer(r"^\s*([\w$.<>]+)\(.*?line:", block, re.M):
            name = fm.group(1)
            if not name.startswith(("java.", "jdk.", "sun.", "com.sun.")):
                app = name
                break
        if app:
            by_app[app] += wb
    if total == 0:
        print("no ObjectAllocationSample events found")
        return
    print(f"sampled allocation weight: {total/1e6:.1f} MB")
    print("top classes:")
    for c, wb in by_class.most_common(top):
        print(f"  {100*wb/total:5.1f}%  {c}")
    print("top allocation sites:")
    for f, wb in by_frame.most_common(top):
        print(f"  {100*wb/total:5.1f}%  {f}")
    print("top first non-JDK caller (who asked for the allocation):")
    for f, wb in by_app.most_common(top):
        print(f"  {100*wb/total:5.1f}%  {f}")


if __name__ == "__main__":
    main()
