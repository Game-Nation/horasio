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

OPS = ("if_icmpge", "if_icmpgt", "if_icmple", "if_icmplt", "if_icmpeq", "if_icmpne", "ifle", "ifge", "iflt", "ifgt",
       "ifeq", "ifne", "dcmpg", "dcmpl", "lcmp", "dsub", "dadd", "dmul", "ddiv", "imul", "iadd", "isub", "i2d", "d2i", "i2l", "lshl", "land", "ior", "ixor")


def main(path, wanted):
    text = open(path, encoding="utf-8", errors="replace").read().split("\n")
    for want in wanted:
        inside = False
        name = ""
        invokes = collections.Counter()
        ops = collections.Counter()
        fields = collections.Counter()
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
            m = re.match(r"^\s*\d+: (\w+)", line)
            if m and m.group(1) in OPS:
                ops[m.group(1)] += 1
            f = re.search(r"(getfield|getstatic|putfield)\s+#\d+\s+// Field (\S+)", line)
            if f:
                fields[f.group(2)[:90]] += 1
            if "invoke" in line:
                target = line.split("// ")[-1] if "// " in line else line.strip()
                invokes[target.strip()[:140]] += 1
        if not name:
            print(f"::notice title=ops {want}::not found in dump")
            continue
        inv = " ; ".join(f"x{n} {t}" for t, n in invokes.most_common(25))
        opsum = ",".join(f"{k}={v}" for k, v in ops.most_common())
        flds = " ; ".join(f"x{n} {t}" for t, n in fields.most_common(15))
        msg = f"{name} || ops: {opsum} || fields: {flds} || invokes: {inv}"
        print(f"::notice title=ops {want}::{msg[:3800]}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2:])
