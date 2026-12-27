#!/usr/bin/env python3
"""List the classes whose dump declares a method, with its opcode and field summary.

One notice line, so the 10-notice-per-step cap is respected.
usage: javap_overrides.py DUMP METHOD_SUBSTR
"""
import re
import sys


def main(path, want):
    cls = None
    hits = []
    in_method = False
    cur = None
    for line in open(path, encoding="utf-8", errors="replace"):
        line = line.rstrip("\n")
        m = re.match(r"^(?:public |protected |private |final |abstract )*(?:class|interface) (\S+)", line)
        if m:
            cls = m.group(1)
            continue
        if re.match(r"^  \S", line):
            in_method = want + "(" in line
            cur = (cls, line.strip()[:90]) if in_method else None
            if in_method:
                hits.append([cls, line.strip()[:90], 0, []])
            continue
        if in_method and hits:
            if re.search(r"invoke|getfield|getstatic|if_icmp|ifle|ifge|iflt|ifgt|dcmp", line):
                hits[-1][2] += 1
                f = re.search(r"Field (\S+)|Method (\S+)", line)
                if f and len(hits[-1][3]) < 6:
                    hits[-1][3].append((f.group(1) or f.group(2))[:60])
    parts = [f"{c} :: {sig} :: ops={n} :: {' ; '.join(refs)}" for c, sig, n, refs in hits[:12]]
    print(f"::notice title=overrides {want}::count={len(hits)} :: " + " || ".join(parts)[:3800])


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
