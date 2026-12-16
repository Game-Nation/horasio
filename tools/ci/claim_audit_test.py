#!/usr/bin/env python3
"""The claim audit tested against inputs whose answers are known.

The audit was written once and reported "0 uncited numbers across 77 files" --
a perfect score produced by a regex alternative that matched the empty string.
Nothing caught it because nothing tested the checker. This does: five cases,
each with the answer stated in the case, so a change that makes the audit stop
seeing claims fails here instead of quietly granting clean reports.

    python3 tools/ci/claim_audit_test.py     # 5 passed
"""
from __future__ import annotations

import subprocess
import sys
import tempfile
import os

HERE = os.path.dirname(os.path.abspath(__file__))

CASES: list[tuple[str, str, int]] = [
    (
        "a number with no source anywhere near it is reported",
        "# T\n\nA câștigat 3.62x la cramming.\n\nText care nu spune nimic.\n\n"
        "Iar alt text, încă un paragraf întreg, fără nicio referință.\n",
        1,
    ),
    (
        "a number with its run id on the same line is not reported",
        "# T\n\nA câștigat 3.62x (`49248035073`).\n",
        0,
    ),
    (
        "a table row owes its citation to the caption above it",
        "# T\n\nCifrele, din `bench/hold/mf-2026-12-14T08-52-34Z.txt`:\n\n"
        "| server | RSS |\n|---|---|\n| arclight | 15.0 MB |\n| oxihybrid | 48 MB |\n",
        0,
    ),
    (
        "a number marked NEVERIFICAT is not reported: the doc already says so",
        "# T\n\nProiectul are 1 040 stele NEVERIFICAT.\n",
        0,
    ),
    (
        "prose right after a cited table inherits that table's citation",
        "# T\n\nSursa: `bench/results/kernel-java-vs-rust.txt`.\n\n"
        "| a | b |\n|---|---|\n| 5.36x | 97% |\n\n"
        "Atenție: 97% din teste sunt evitate, nu altceva.\n",
        0,
    ),
]


def run_case(text: str) -> int:
    with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8") as fh:
        fh.write(text)
        path = fh.name
    try:
        out = subprocess.run(
            [sys.executable, os.path.join(HERE, "claim_audit.py"), "--file", path, "--quiet"],
            capture_output=True, text=True, check=False,
        ).stdout
    finally:
        os.unlink(path)
    # The summary line is "N file(s) scanned, M uncited number(s)"; the count that
    # matters is M, the second number. The first version of this parsed the FIRST
    # token and got the file count, which is why four correct cases "failed".
    for line in out.split("\n"):
        if "uncited number(s)" in line:
            return int(line.split(",")[1].split()[0])
    raise AssertionError(f"no count in the audit's output:\n{out}")


def main() -> int:
    passed = failed = 0
    for name, text, want in CASES:
        got = run_case(text)
        if got == want:
            passed += 1
            print(f"  ok    {name} (want {want}, got {got})")
        else:
            failed += 1
            print(f"  FAIL  {name} (want {want}, got {got})")
    print(f"\n{passed} passed, {failed} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
