#!/usr/bin/env python3
"""Every number in the docs must carry the run, file or measurement behind it.

WHY THIS EXISTS
---------------
This project has been corrected by its owner for quoting numbers that were not
measured ("2.00x" from a C transcription described as Rust; "215 tests" about a
run that never compiled; "clippy clean" when clippy never ran). Every one of
those was a number in a document with nothing next to it saying where it came
from. A reader cannot tell a measurement from a memory, and neither can the next
agent, which then quotes the memory.

Pumpkin counts what is missing (pumpkinmc.org/tracker). Horizon counts what
passes (281 differential harnesses). Neither publishes a figure without the run.
This script is the smallest version of that rule: find the figures, find the
citation, name the ones without one.

WHAT COUNTS AS A CITATION
-------------------------
On the same line, or the two lines after it:
  * a run id of six or more digits, in backticks      `49248035073`
  * a path into evidence    bench/... .live/... docs/... native/... server/...
  * the word NEVERIFICAT (the claim is explicitly marked unverified)
  * a fenced code block opening right after (the number IS the output)

WHAT THIS DOES NOT DO
---------------------
It does not check that the number is CORRECT -- only that the document says
where it came from, so a wrong number has somewhere to be checked against. A
false citation passes here and fails at the file. That is the next instrument,
and building it before this one produced numbers with no home.

    python3 tools/ci/claim_audit.py                 # report, exit 0
    python3 tools/ci/claim_audit.py --strict        # exit 1 on any uncited claim
    python3 tools/ci/claim_audit.py --file a.md     # one file
"""
from __future__ import annotations

import argparse
import glob
import os
import re
import sys

# Numbers a document states as fact. Deliberately conservative: a range like
# "1.8-2.2 GB" and a bare list item are skipped rather than guessed at, because a
# checker that cries wolf gets turned off, and a turned-off checker measures nothing.
CLAIM = re.compile(
    r"""(?:
          \d+(?:\.\d+)?\s*[x×]\b                      # 3.62x  7000×
        | \d+(?:\.\d+)?\s*(?:ns|µs|us|ms|s|MB|GB|KB)\b  # 147.60 ns  1.47 GB
        | \d+(?:\.\d+)?\s*%                             # 63.8%
        | \b\d{2,}\s+(?:tests?|teste)\b                 # 215 tests
        | \b(?:run|run-ul)\s+`?\d{6,}`?                 # run 49248035073
    )""",
    re.VERBOSE,
)

CITATION = re.compile(
    r"""(?:`\d{6,}`                        # a run id, quoted
        | (?:bench|\.live|docs|native|server|srv|tools)/[\w./*-]+   # a file in this repo
        | `[\w.-]+/[\w.-]+`               # an external repo, owner/name in backticks
        | api\.github\.com                 # named as the source of the numbers
        | COVERAGE\.md|README\.md         # a named file of the project being described
        | NEVERIFICAT
    )""",
    re.VERBOSE,
)

# Lines that describe a target, a plan, or an OUTSIDE project's published figure.
# A citation is not owed to this repo for someone else's measurement: Horizon's
# 242 hitches a minute is Horizon's number, and demanding a run id for it would
# make the checker wrong about the thing it exists to check.
#
# A MULTILINE PATTERN MATCHED AN EMPTY STRING FOR THE FIRST RUN OF THIS FILE.
# The alternative `^\s*\|?\s*-{2,}` with re.VERBOSE let the `|` separate an
# empty branch, so `SKIP.search()` matched at position 0 of every line and the
# audit reported "0 uncited numbers" across 77 files -- a perfect score produced
# by a broken filter, which is this project's signature failure. The empty
# alternative is gone and a line is only skipped when something actually matched.
SKIP = re.compile(
    r"(?:\bTODO\b|\bPLAN\b|\bțint[ăa]\b|\btarget\b"
    r"|\bHorizon\b|\bPumpkin\b|Java Edition|NEVERIFICAT"
    r"|^\s{0,3}#{1,6}\s"          # headings describe, they do not claim
    r"|^\s*\|?\s*-{2,}\s*\|"    # table separator rows
    r")"
)


def audit(path: str, window: int = 2) -> list[tuple[int, str]]:
    with open(path, encoding="utf-8", errors="replace") as fh:
        lines = fh.read().split("\n")

    # A table's caption -- the prose or heading ABOVE it -- is where a table states
    # its source ("all figures from run `49245918920`", "bench/hold/mf-....txt").
    # A row of that table owes its citation to the caption, not to itself. Looking
    # only at the row reported 486 numbers and most of them were the second and
    # third rows of correctly-cited tables; that is a checker being wrong about a
    # project that was right, and it teaches you to ignore it.
    def row_is_cited(i: int) -> bool:
        j = i - 1
        hops = 0
        # Walk up past the table's own rows AND the blank line and paragraph that
        # separate a table from its caption. The first two versions of this walked
        # only past table rows and then stopped at the blank line, so every table
        # whose caption sat two lines up -- which is how a Markdown table is
        # written -- was reported uncited while being correctly cited.
        while j >= 0 and hops < 30:
            up = lines[j]
            stripped = up.strip()
            if stripped.startswith("|") or stripped == "":
                j -= 1
                hops += 1
                continue
            if CITATION.search(up):
                return True
            # The caption's own continuation lines sit directly above the table with
            # no blank between them ("Comparație nativ vs nativ..." then the table).
            # Keep walking over TOO FEW lines to accept a citation from a different
            # section: the bound is the heading, which starts a new subject.
            if stripped.startswith("#"):
                return False
            j -= 1
            hops += 1
        return False

    out = []
    for i, line in enumerate(lines):
        if not CLAIM.search(line) or SKIP.search(line):
            continue
        is_row = line.lstrip().startswith("|")
        if is_row and row_is_cited(i):
            continue
        span = "\n".join(lines[i : i + window + 1])
        if CITATION.search(span):
            continue
        # Prose that discusses a table discusses its caption too: "the 97% there
        # means loop iterations avoided" refers to the already-cited table above it.
        # A nearby citation is accepted, within one screenful and not across a
        # heading, which is where the subject changes.
        back = lines[max(0, i - 15) : i]
        if any(l.strip().startswith("#") for l in back[-4:]):
            back = []
        if CITATION.search("\n".join(back)):
            continue
        out.append((i + 1, line.strip()[:150]))
    return out


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--file", action="append", default=[])
    ap.add_argument("--strict", action="store_true")
    ap.add_argument("--quiet", action="store_true")
    args = ap.parse_args()

    # An explicitly named file is taken as named. The first version ran every
    # --file path through glob() and dropped the ones that did not match, which
    # made a test that passed a temp file audit zero files and report a clean
    # sheet. A checker that silently skips its input is worse than no checker.
    if args.file:
        files = args.file
    else:
        files = sorted(glob.glob("docs/*.md")) + ["README.md", "SERVER.md", "REZULTAT.md"]
        files = [f for f in files if os.path.exists(f)]

    total_claims = 0
    total_uncited = 0
    report = []
    for path in files:
        found = audit(path)
        if not found:
            continue
        total_uncited += len(found)
        report.append((path, found))

    if not args.quiet:
        for path, found in report:
            print(f"\n{path}: {len(found)} number(s) with no source on the line or the two after it")
            for lineno, text in found[:12]:
                print(f"  {lineno:>5}  {text}")
            if len(found) > 12:
                print(f"  ... and {len(found) - 12} more")

    print(f"\n{len(files)} file(s) scanned, {total_uncited} uncited number(s)")
    if total_uncited:
        print("A number without a run id or a path is a memory, not a measurement.")
        print("Fix by naming the run (`49248035073`), the file (bench/hold/...), or writing NEVERIFICAT.")
    if args.strict and total_uncited:
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
