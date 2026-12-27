#!/usr/bin/env python3
"""Print one method body as compact `offset op operand` text, in notice-sized chunks.

Used to read a rule exactly. Not committed; only printed to GitHub annotations.
usage: javap_body.py DUMP METHOD_SUBSTR [max_notices]
"""
import re
import sys


def main(path, want, max_notices=4):
    lines = []
    inside = False
    for raw in open(path, encoding="utf-8", errors="replace"):
        line = raw.rstrip("\n")
        if re.match(r"^  \S", line):
            if inside:
                break
            if want + "(" in line and not lines:
                inside = True
                lines.append("HDR " + line.strip()[:120])
            continue
        if not inside:
            continue
        m = re.match(r"^\s*(\d+): (\w+)\s*(.*)$", line)
        if m:
            operand = re.sub(r"\s+", " ", m.group(3))
            operand = re.sub(r"// (Method|Field|InterfaceMethod|class) ", "", operand)
            lines.append(f"{m.group(1)} {m.group(2)} {operand[:110]}")
    if not inside:
        print(f"::notice title=body {want}::not found")
        return
    chunks, cur = [], ""
    for l in lines:
        if len(cur) + len(l) + 3 > 3500:
            chunks.append(cur)
            cur = ""
        cur += l + " | "
    chunks.append(cur)
    for i, c in enumerate(chunks[:max_notices]):
        print(f"::notice title=body {want} {i+1}/{len(chunks)}::{c}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], int(sys.argv[3]) if len(sys.argv) > 3 else 4)
