#!/usr/bin/env python3
"""No string ships to a player in a language it was not translated into.

The failure this prevents, copied from horizon-rust/horizon's l10n-paths check:
a key is added to the source language (English) and never added to Romanian, so
a player whose client is Romanian sees an English sentence in the middle of a
Romanian screen. Nothing in a compiler, a test suite or a review catches it,
because both files are valid.

Two rules, both cheap and both real:
  1. A translation may not be MISSING a key the source has.
  2. A translation may not have a key the source does not -- that is a rename
     that left a corpse, and it shows up nowhere else.
An empty value counts as missing: "" renders as blank in the client, which is
worse than the English word.

Where the files live is discovered, not hard-coded: every `lang/en_us.json`
makes its sibling `lang/*.json` translatable. A language nobody has written yet
is not an error -- a missing language is a decision, a missing key is a bug.

    python3 tools/ci/l10n_check.py
    python3 tools/ci/l10n_check.py --selftest
"""
from __future__ import annotations

import json
import os
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
# Both formats this project can meet: JSON (Minecraft 1.13+) and the key=value
# .lang files Forge 1.16.5 uses. A checker that only knows JSON would report this
# repository clean forever while the mod's own language files went unchecked.
SOURCES = ("en_us.json", "en_US.lang")


def find_catalogues(root: str = ROOT) -> list[str]:
    """Every source catalogue under the repository, skipping build output."""
    found = []
    skip = {".git", "target", "build", "node_modules", ".live", "dist", "out"}
    for base, dirs, files in os.walk(root):
        dirs[:] = [d for d in dirs if d not in skip]
        for src in SOURCES:
            if src in files:
                found.append(os.path.join(base, src))
    return sorted(found)


def keys_of(path: str) -> dict[str, str] | None:
    """Read either a JSON catalogue or a Forge key=value .lang file."""
    try:
        raw = open(path, encoding="utf-8").read()
    except OSError as exc:
        print(f"  unreadable: {path}: {exc}")
        return None
    if path.endswith(".json"):
        try:
            data = json.loads(raw)
        except json.JSONDecodeError as exc:
            print(f"  does not parse: {path}: {exc}")
            return None
        if not isinstance(data, dict):
            print(f"  not an object: {path}")
            return None
        return {k: v for k, v in data.items() if isinstance(v, str)}
    out: dict[str, str] = {}
    for line in raw.split("\n"):
        line = line.strip()
        if not line or line.startswith("#") or "=" not in line:
            continue
        k, v = line.split("=", 1)
        out[k.strip()] = v.strip()
    return out


def check_one(source_path: str) -> tuple[int, int]:
    """Returns (problems, languages checked) for one catalogue directory."""
    base = os.path.dirname(source_path)
    source = keys_of(source_path)
    if source is None:
        return 1, 0
    src_keys = set(source)
    problems = 0
    languages = 0
    for name in sorted(os.listdir(base)):
        is_source = name in SOURCES
        if (not name.endswith(".json") and not name.endswith(".lang")) or is_source:
            continue
        languages += 1
        target_path = os.path.join(base, name)
        target = keys_of(target_path)
        if target is None:
            problems += 1
            continue
        missing = sorted(k for k in src_keys if k not in target)
        empty = sorted(k for k in src_keys if k in target and not target[k].strip())
        extra = sorted(k for k in set(target) - src_keys)
        for k in missing:
            print(f"  MISSING  {name}: {k}")
        for k in empty:
            print(f"  EMPTY    {name}: {k}")
        for k in extra:
            print(f"  ORPHAN   {name}: {k} (not in the source catalogue)")
        problems += len(missing) + len(empty) + len(extra)
    return problems, languages


def selftest() -> int:
    """Three catalogues with known answers; the checker must give them back."""
    cases = [
        ("a complete translation passes", {"a": "A", "b": "B"}, {"a": "A", "b": "B"}, 0),
        ("a missing key is reported", {"a": "A", "b": "B"}, {"a": "A"}, 1),
        ("an empty value is reported", {"a": "A"}, {"a": "  "}, 1),
        ("an orphan key is reported", {"a": "A"}, {"a": "A", "z": "Z"}, 1),
    ]
    bad = 0
    for name, src, tgt, want in cases:
        with tempfile.TemporaryDirectory() as d:
            os.makedirs(os.path.join(d, "lang"))
            json.dump(src, open(os.path.join(d, "lang", "en_us.json"), "w"))
            json.dump(tgt, open(os.path.join(d, "lang", "ro_ro.json"), "w"))
            got, _ = check_one(os.path.join(d, "lang", "en_us.json"))
            ok = (got > 0) == (want > 0)
            print(f"  {'ok  ' if ok else 'FAIL'} {name} (want {'problems' if want else 'clean'}, got {got})")
            bad += 0 if ok else 1
    # The Forge 1.16.5 format, which the mod will actually use: key=value with
    # comments. This case exists because the JSON cases alone would pass while the
    # reader silently returned {} for every .lang file, and an empty catalogue
    # compared against a non-empty one reports every key as missing -- noisy but
    # for the wrong reason, and the reverse reports nothing at all.
    with tempfile.TemporaryDirectory() as d:
        os.makedirs(os.path.join(d, "lang"))
        open(os.path.join(d, "lang", "en_US.lang"), "w").write(
            "# comment\nitem.one=One\nitem.two=Two\n\ntile.three=Three\n")
        open(os.path.join(d, "lang", "ro_ro.lang"), "w").write(
            "item.one=Unu\nitem.two=Doi\ntile.three=Trei\n")
        got, langs = check_one(os.path.join(d, "lang", "en_US.lang"))
        ok = got == 0 and langs == 1
        print(f"  {'ok  ' if ok else 'FAIL'} a complete .lang translation passes (got {got}, {langs} language(s))")
        bad += 0 if ok else 1
        cases.append(("", {}, {}, 0))

    print(f"\n{len(cases) - bad} passed, {bad} failed")
    return 1 if bad else 0


def main() -> int:
    if "--selftest" in sys.argv:
        return selftest()

    catalogues = find_catalogues()
    if not catalogues:
        print("no en_us.json or en_US.lang in this repository: nothing to check")
        print("the checker is installed and runs the day the first catalogue is added")
        return 0

    total = 0
    for c in catalogues:
        rel = os.path.relpath(c, ROOT)
        print(f"\n{rel}")
        problems, languages = check_one(c)
        print(f"  {languages} translation(s), {problems} problem(s)")
        total += problems
    print(f"\n{len(catalogues)} catalogue(s), {total} problem(s)")
    if total:
        print("A missing key ships English into a translated screen. Add it or delete the language.")
    return 1 if total else 0


if __name__ == "__main__":
    sys.exit(main())
