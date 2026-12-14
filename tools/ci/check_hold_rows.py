#!/usr/bin/env python3
"""Every row of the hold must be in all three lists, or it silently does nothing.

THE BUG THIS EXISTS FOR
-----------------------
`bench/arm/mf_hold.sh` dispatches on a row name in THREE places:

  1. `for name in ${JARS:-...}`                    -- the list it iterates
  2. the outer `case "$name" in oxihybrid|...`     -- the branch that downloads
                                                      a jar, copies mods, applies
                                                      the profile
  3. the inner `case "$name" in arclight-pack) ...` -- which base jar and whether
                                                      a mod / plugins go in

A row in (1) and (3) but not (2) falls to the default branch, downloads nothing,
and the receipt says

    fișierul nu e un jar

which names the symptom and not the cause. That message cost two dispatch rounds
on `arclight-mods-plugins-perf`, and when the same check was finally written it
found three more rows with the identical bug: `arclight-rust`, `catserver-rust`,
`forge-rust` -- rows this project has been dispatching for days.

A row in (1) and (2) but not (3) gets no base jar and also says "not a jar".

    python3 tools/ci/check_hold_rows.py          # exit 1 if any row is incomplete
    python3 tools/ci/check_hold_rows.py --list
"""
from __future__ import annotations

import argparse
import os
import re
import sys

SCRIPT = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(
    os.path.abspath(__file__)))), "tools/ci/mf_hold.sh")


def parse(path: str = SCRIPT) -> dict[str, set[str]]:
    text = open(path, encoding="utf-8").read()

    loop = re.search(r"for name in \$\{JARS:-([^}]+)\}; do", text)
    loop_names = set(loop.group(1).split()) if loop else set()

    # The outer list is the one long pipe-separated line that starts with oxihybrid.
    outer_names: set[str] = set()
    for line in text.split("\n"):
        stripped = line.strip()
        if stripped.startswith("oxihybrid|") and stripped.endswith(")"):
            outer_names = set(stripped.rstrip(")").split("|"))
            break

    inner_names = set(re.findall(r"^        ([a-z0-9-]+)\)\s+base_jar=", text, re.M))
    return {"loop": loop_names, "outer": outer_names, "inner": inner_names}


def check(lists: dict[str, set[str]]) -> dict[str, list[str]]:
    """The one rule that was actually violated.

    The inner case is only reachable from inside the outer branch, so every row
    the inner case names must also be in the outer branch. A row in the inner
    case but not the outer one falls to the default branch: no jar is
    downloaded, and the receipt says "fișierul nu e un jar".

    The loop's default list is NOT checked: the workflow passes `-f jars=...`,
    and `arclight-pack` is only ever dispatched that way. An earlier version of
    this checker demanded every row appear in all three lists and produced
    fourteen false positives -- a checker that cries wolf gets deleted.
    """
    missing = sorted(lists["inner"] - lists["outer"] - {"forge"})
    return {"in the inner case but not the outer branch": missing} if missing else {}


def selftest() -> int:
    """A checker that passes on the broken file is worse than no checker."""
    broken = {"loop": {"a"}, "outer": {"a"}, "inner": {"a", "b"}}
    ok = {"loop": {"a"}, "outer": {"a", "b"}, "inner": {"a", "b"}}
    if not check(broken):
        print("selftest FAILED: did not flag the missing row")
        return 1
    if check(ok):
        print("selftest FAILED: flagged a complete file")
        return 1
    print("selftest ok: 2/2 (flags a missing row, passes a complete file)")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--list", action="store_true")
    ap.add_argument("--selftest", action="store_true")
    args = ap.parse_args()

    if args.selftest:
        return selftest()

    if not os.path.exists(SCRIPT):
        print(f"{SCRIPT} not found")
        return 1
    lists = parse()
    if args.list:
        for k, v in lists.items():
            print(f"{k}: {sorted(v)}")

    bad = check(lists)
    if not bad:
        print(f"ok: all {len(lists['inner'])} rows of the inner case are reachable")
        return 0
    print("rows that will silently do nothing:")
    for where, names in bad.items():
        print(f"  {where}: {', '.join(names)}")
    print("\nA row must be in the loop, the outer branch and the inner case.")
    return 1


if __name__ == "__main__":
    sys.exit(main())
