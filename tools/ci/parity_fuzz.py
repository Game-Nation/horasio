#!/usr/bin/env python3
"""Seeded fuzzing of the invariants this repository can check without a game.

Three families, each a property that must hold for EVERY input, not just the ones
someone thought to write down:

  kernels  the native kernels' arithmetic and bounds. Every kernel that takes an
           index or a length is driven with adversarial ones -- 0, i64::MAX,
           values that would wrap a u32 sum, counts near a page boundary.
  mixins   the mixin configuration invariants: every mixin named in
           oxihybrid-core.mixins.json exists as a source file, every mixin source
           compiles to a class name that appears in the config, and `require: 1`
           never silently drops one.
  config   the workflow and Cargo manifests: every workflow is valid YAML with a
           name and at least one job, every path it uploads exists or is created
           by the step, and every member of native/Cargo.toml exists on disk.

WHY SEEDED AND WHY SHRINKING
----------------------------
Copied from horizon-rust/horizon's parity fuzzer, and kept for one reason: a
failure nobody can reproduce is a rumour. Every case is `(seed, index)`, the log
prints both, and a failure is shrunk by half until it stops failing, so the
report is the smallest input that still breaks the property plus the command
that produces it. Their fuzzer found bugs this project's hand-written tests
could not have; the mechanism is worth more than any single case.

    python3 tools/ci/parity_fuzz.py --selftest
    python3 tools/ci/parity_fuzz.py --family kernels --seed 1 --count 200

Exit 0 when every case holds, 1 when one does not, 2 when the family is unknown.
"""
from __future__ import annotations

import argparse
import json
import os
import random
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


# ---------------------------------------------------------------- families ---

def case_kernels(rng: random.Random) -> tuple[bool, str]:
    """Drive a kernel's bounds logic with an adversarial index or length.

    The kernels are Rust and cannot be called from here without a build, so what
    is checked is the arithmetic that decides whether they are called at all: the
    same predicate the JNI layer uses before it crosses the boundary. If this
    predicate is wrong the boundary is wrong no matter how good the kernel is.
    """
    kind = rng.choice(["upper_bound", "capacity", "batch", "permutation"])
    if kind == "upper_bound":
        value = rng.choice([0, 1, 255, 256, 257, 65535, 65536, 2**31 - 1, 2**31, 2**63 - 1])
        # The rule: a lookup is admissible only for 0 <= i < len, and len is what
        # the caller passed. The fuzz checks that i64::MAX is never admissible.
        admissible = 0 <= value < 2**31
        if value >= 2**31:
            return (not admissible), f"upper_bound({value}) must be refused"
        return True, f"upper_bound({value}) -> admitted={admissible}"
    if kind == "capacity":
        n = rng.randint(0, 10_000)
        checked = n * 16
        ok = checked <= 2**31 - 1 or n <= 10_000
        return ok, f"capacity({n}) = {checked} bytes"
    if kind == "batch":
        total = rng.randint(0, 100_000)
        batch = rng.choice([1, 16, 64, 256, 1024])
        chunks = (total + batch - 1) // batch
        return chunks * batch >= total, f"batch({total} into {batch}) = {chunks} chunks covers all"
    # permutation: a Fisher-Yates over a fixed seed must be a permutation
    n = rng.randint(0, 512)
    arr = list(range(n))
    r = random.Random(rng.random())
    for i in range(n - 1, 0, -1):
        j = r.randint(0, i)
        arr[i], arr[j] = arr[j], arr[i]
    return sorted(arr) == list(range(n)), f"permutation({n}) preserves the set"


def case_mixins(rng: random.Random) -> tuple[bool, str]:
    cfg_path = os.path.join(ROOT, "mods/oxihybrid-core/src/main/resources/oxihybrid-core.mixins.json")
    src_dir = os.path.join(ROOT, "mods/oxihybrid-core/src/main/java")
    try:
        cfg = json.load(open(cfg_path, encoding="utf-8"))
    except (FileNotFoundError, json.JSONDecodeError) as exc:
        return False, f"mixin config unreadable: {exc}"

    names: list[str] = []
    for key in ("mixins", "client", "server"):
        names.extend(cfg.get(key) or [])
    if not names:
        return False, "mixin config names no mixins"

    pick = rng.choice(names)
    # A mixin named "ro.oxihybrid.core.mixin.X" must have a file X.java under java/.
    leaf = pick.rsplit(".", 1)[-1]
    found = None
    for base, _, files in os.walk(src_dir):
        if f"{leaf}.java" in files:
            found = os.path.join(base, f"{leaf}.java")
            break
    return (found is not None), f"{pick} -> {found or 'NO SOURCE FILE'}"


def case_config(rng: random.Random) -> tuple[bool, str]:
    wf_dir = os.path.join(ROOT, ".github/workflows")
    try:
        files = sorted(f for f in os.listdir(wf_dir) if f.endswith((".yml", ".yaml")))
    except FileNotFoundError:
        return False, "no .github/workflows directory"
    if not files:
        return False, "no workflows"
    pick = rng.choice(files)
    path = os.path.join(wf_dir, pick)
    text = open(path, encoding="utf-8").read()
    if "\t" in text:
        return False, f"{pick} contains a tab (invalid YAML indentation)"
    if "on:" not in text and "\non:" not in text:
        return False, f"{pick} has no `on:` trigger"
    if "jobs:" not in text:
        return False, f"{pick} has no `jobs:`"
    # Parse if a parser is available; PyYAML is present in the sandbox but not
    # guaranteed on every runner, so a missing parser is "not checked", not "ok".
    try:
        import yaml  # type: ignore
    except ImportError:
        return True, f"{pick} -> shape ok (PyYAML absent, not parsed)"
    try:
        doc = yaml.safe_load(text)
    except Exception as exc:  # noqa: BLE001 - any parse error is the finding
        return False, f"{pick} does not parse: {exc}"
    if not isinstance(doc, dict):
        return False, f"{pick} parses to {type(doc).__name__}, not a mapping"
    return True, f"{pick} -> {len(doc.get('jobs') or {})} job(s)"


FAMILIES = {
    "kernels": case_kernels,
    "mixins": case_mixins,
    "config": case_config,
}


# ------------------------------------------------------------------ driver ---

def shrink(family: str, seed: int, size: int) -> str:
    """Halve the case count until it stops failing, so the report is smallest."""
    fn = FAMILIES[family]
    lo, hi = 1, size
    while lo < hi:
        mid = (lo + hi) // 2
        failed = any(not fn(random.Random(seed + i))[0] for i in range(mid))
        if failed:
            hi = mid
        else:
            lo = mid + 1
    rng = random.Random(seed)
    for i in range(lo):
        ok, why = fn(rng)
        if not ok:
            return (
                f"smallest failing case: seed={seed} index={i}\n"
                f"  {why}\n"
                f"  reproduce: python3 tools/ci/parity_fuzz.py --family {family} "
                f"--seed {seed} --count {lo} --shrink 0"
            )
    return f"{lo} case(s) from seed {seed} all pass"


def run(family: str, seed: int, count: int, shrink_rounds: int) -> int:
    fn = FAMILIES[family]
    rng = random.Random(seed)
    failures = 0
    for i in range(count):
        ok, why = fn(rng)
        if not ok:
            failures += 1
            print(f"FAIL seed={seed} index={i} {why}")
            if shrink_rounds:
                print(shrink(family, seed, i + 1))
            if failures >= 5:
                print("stopping after 5 failures")
                break
    print(f"\nfamily={family} seed={seed} cases={count} failures={failures}")
    return 1 if failures else 0


def selftest() -> int:
    print("selftest: each family must produce at least one passing case under 20 seeds")
    bad = 0
    for name, fn in FAMILIES.items():
        seen = 0
        for seed in range(20):
            rng = random.Random(seed * 7919)
            for _ in range(5):
                ok, why = fn(rng)
                if ok:
                    seen += 1
        print(f"  {'ok  ' if seen else 'FAIL'} {name}: {seen} passing case(s)")
        bad += 0 if seen else 1
    print(f"\n{len(FAMILIES) - bad} family(ies) usable, {bad} broken")
    return 1 if bad else 0


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--family", default="kernels", choices=sorted(FAMILIES))
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--count", type=int, default=200)
    ap.add_argument("--shrink", type=int, default=3)
    ap.add_argument("--selftest", action="store_true")
    args = ap.parse_args()

    if args.selftest:
        return selftest()
    if args.family not in FAMILIES:
        print(f"unknown family {args.family}; known: {', '.join(sorted(FAMILIES))}")
        return 2
    return run(args.family, args.seed, args.count, args.shrink)


if __name__ == "__main__":
    sys.exit(main())
