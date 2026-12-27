#!/usr/bin/env python3
"""Print one short line per bytecode op of one method (read-only, for annotation chunks).

Usage: javap_compact.py <dump.txt> <method>
Output lines: "<offset> <opcode> <short target>" with the owner class and member name only.
"""
import re
import sys


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: javap_compact.py <dump> <method>", file=sys.stderr)
        return 2
    path, method = sys.argv[1], sys.argv[2]
    on = False
    n = 0
    with open(path, encoding="utf-8", errors="replace") as fh:
        for line in fh:
            s = line.rstrip("\n")
            if re.match(r"^  \S", s):
                on = (" " + method + "(") in s or s.strip().startswith(method + "(")
                continue
            if not on:
                continue
            m = re.match(r"^\s*(\d+):\s+(\w+)\s*(.*)$", s)
            if not m:
                continue
            off, op, rest = m.group(1), m.group(2), m.group(3)
            tgt = ""
            t = re.search(r"//\s*(?:Method|Field|InterfaceMethod|class)?\s*([\w/$]+)[.]?([\w$<>]*)", rest)
            if t:
                owner = t.group(1).split("/")[-1]
                tgt = owner + "." + t.group(2) if t.group(2) else owner
            n += 1
            print(f"{off} {op} {tgt}".rstrip())
    print(f"OPS {n}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
