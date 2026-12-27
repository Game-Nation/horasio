#!/usr/bin/env python3
"""Verify that a mods folder holds exactly the owner's mod set, and nothing else.

Owner rule (2026-12-04): the only mods are the ones listed in docs/MODS-MANIFEST.md.
No other mod jar, no other modpack, no gameplay mod from anywhere else.

Usage:
  owner_mod_set.py verify DIR       # exit 0 only if DIR == the manifest set, hash for hash
  owner_mod_set.py list             # print the expected file names and sha256

The check is fail-closed: a missing file, an extra file, a renamed file or a
changed byte each make it exit non-zero. The jars themselves are never read
from git; DIR is a private folder (for example /home/user/private-mods).
"""
import hashlib
import os
import re
import sys

MANIFEST = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "docs", "MODS-MANIFEST.md")

# A table row of the manifest: | file | mod id | version | bytes | `sha256` | category | note |
ROW = re.compile(r"^\|\s*([^|]+?\.jar)\s*\|[^|]*\|[^|]*\|\s*(\d+)\s*\|\s*`([0-9a-f]{64})`\s*\|")


def expected(manifest_path=MANIFEST):
    """Return {file name: (bytes, sha256)} from the manifest table."""
    out = {}
    with open(manifest_path, encoding="utf-8") as fh:
        for line in fh:
            m = ROW.match(line)
            if m:
                out[m.group(1).strip()] = (int(m.group(2)), m.group(3))
    return out


def sha256_of(path):
    h = hashlib.sha256()
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def verify(folder, manifest_path=MANIFEST):
    """Return a list of problems. Empty list means the folder is exactly the owner set."""
    want = expected(manifest_path)
    if len(want) != 20:
        return [f"manifest lists {len(want)} jars, expected 20"]
    if not os.path.isdir(folder):
        return [f"folder missing: {folder}"]
    have = sorted(f for f in os.listdir(folder) if not f.startswith("."))
    problems = []
    for extra in sorted(set(have) - set(want) - {"SHA256SUMS.txt"}):
        problems.append(f"NOT IN OWNER SET (remove it): {extra}")
    for name, (size, digest) in sorted(want.items()):
        path = os.path.join(folder, name)
        if not os.path.isfile(path):
            problems.append(f"missing: {name}")
            continue
        if os.path.getsize(path) != size:
            problems.append(f"size differs: {name} ({os.path.getsize(path)} != {size})")
        if sha256_of(path) != digest:
            problems.append(f"sha256 differs: {name}")
    return problems


def main(argv):
    if len(argv) >= 2 and argv[1] == "list":
        for name, (size, digest) in sorted(expected().items()):
            print(f"{digest}  {size:>9}  {name}")
        return 0
    if len(argv) == 3 and argv[1] == "verify":
        problems = verify(argv[2])
        if problems:
            for p in problems:
                print("FAIL", p)
            return 1
        print(f"OK: {argv[2]} is exactly the owner mod set (20 jars, sha256 matched)")
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
