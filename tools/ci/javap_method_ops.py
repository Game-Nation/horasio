#!/usr/bin/env python3
"""Compact view of named methods in a `javap -c -p` dump: one notice per method.

Lists the invoke targets (unique, with counts) and the comparison and arithmetic
opcodes, so the range rule can be read without copying bytecode into the repo.
GitHub keeps at most 10 notices per step, so keep the method list short.

usage: javap_method_ops.py DUMP METHOD_SUBSTR [METHOD_SUBSTR ...]
"""
import collections
import re
import sys

OPS = ("if_icmp", "ifle", "ifge", "iflt", "ifgt", "ifeq", "ifne", "dcmp", "dcmpg", "dcmpl",
       "lcmp", "dsub", "dadd", "dmul", "imul", "iadd", "isub", "i2d", "d2i", "ldc2_w", "i2l", "lshl", "land")


def main(path, wanted):
    text = open(path, encoding="utf-8", errors="replace").read().split("\n")
    for want in wanted:
        inside = False
        name = ""
        invokes = collections.Counter()
        ops = collections.Counter()
        for line in text:
            if re.match(r"^  \S", line):
                if inside:
                    break  # the wanted method ended at the next header
                if want in line and not name:
                    inside = True
                    name = line.strip()[:110]
                continue
            if not inside:
                continue
            m = re.search(r"\s(\w+)\s", line)
            if m:
                op = m.group(1)
                for o in OPS:
                    if op == o:
                        ops[op] += 1
            if "invoke" in line:
                target = line.split("// ")[-1] if "// " in line else line.strip()
                invokes[target.strip()[:140]] += 1
        if not name:
            print(f"::notice title=ops {want}::not found in dump")
            continue
        inv = " ; ".join(f"x{n} {t}" for t, n in invokes.most_common(25))
        opsum = ",".join(f"{k}={v}" for k, v in ops.most_common())
        msg = f"{name} || ops: {opsum} || invokes: {inv}"
        print(f"::notice title=ops {want}::{msg[:3800]}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2:])
