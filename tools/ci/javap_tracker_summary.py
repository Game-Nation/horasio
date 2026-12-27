#!/usr/bin/env python3
"""Summarise the invoke targets of one method in a `javap -c -p` dump.

Prints GitHub notice lines only: no bytecode is copied, so nothing from the
Minecraft jar is committed or published beyond counts and call targets.

usage: javap_tracker_summary.py DUMP METHOD_NAME
"""
import collections
import re
import sys


def main(path, method):
    # GitHub keeps at most 10 notices per step, so this prints ONE notice line.
    text = open(path, encoding="utf-8", errors="replace").read().split("\n")
    header = sum(1 for l in text if method + "(" in l)
    total = sum(1 for l in text if "invoke" in l)
    inside = False
    counts = collections.Counter()
    for line in text:
        if re.match(r"^  \S", line):
            inside = (method + "(") in line
            continue
        if inside and "invoke" in line:
            target = line.split("// ")[-1] if "// " in line else line.strip()
            counts[target.strip()[:120]] += 1
    parts = [f"x{n} {t}" for t, n in counts.most_common(30)]
    msg = (f"method={method} header_lines={header} total_invoke_lines={total} "
           f"distinct_targets={len(counts)} :: " + " ; ".join(parts))
    print(f"::notice title=javap invokes::{msg[:3800]}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
