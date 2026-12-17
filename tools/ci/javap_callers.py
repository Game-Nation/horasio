#!/usr/bin/env python3
"""Print which methods of a javap -c -p dump contain an invoke of a target member.

Usage: javap_callers.py <dump.txt> <member-name>
Prints one line per enclosing method header that invokes the member. Print-only.
"""
import re
import sys


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: javap_callers.py <dump.txt> <member>", file=sys.stderr)
        return 2
    path, member = sys.argv[1], sys.argv[2]
    header = None
    hits = []
    with open(path, encoding="utf-8", errors="replace") as fh:
        for line in fh:
            s = line.rstrip("\n")
            if re.match(r"^  \S.*\(.*\);\s*$", s) or re.match(r"^  \S.*\(.*\)\s*(throws .*)?;?\s*$", s):
                header = s.strip()
                continue
            if header and member in s and "invoke" in s:
                hits.append((header, s.strip()))
    seen = set()
    for h, op in hits:
        key = (h, op)
        if key in seen:
            continue
        seen.add(key)
        print(f"CALLER {h} :: {op[:160]}")
    print(f"CALLERS total={len(seen)} member={member}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
