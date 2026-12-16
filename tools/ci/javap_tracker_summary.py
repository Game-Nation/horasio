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
    text = open(path, encoding="utf-8", errors="replace").read().split("\n")
    header = [l for l in text if method + "(" in l]
    print(f"::notice title=javap summary::method={method} header_lines={len(header)} "
          f"total_invoke_lines={sum(1 for l in text if 'invoke' in l)}")
    inside = False
    counts = collections.Counter()
    for line in text:
        if re.match(r"^  \S", line):
            inside = (method + "(") in line
            continue
        if inside and "invoke" in line:
            target = line.split("// ")[-1] if "// " in line else line.strip()
            counts[target.strip()[:170]] += 1
    print(f"::notice title=javap summary::distinct_invoke_targets={len(counts)}")
    for t, n in counts.most_common(40):
        print(f"::notice title=javap invoke::x{n} {t}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
