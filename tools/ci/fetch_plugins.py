#!/usr/bin/env python3
"""Fetch plugins from the owner's release `Plugin` (2026-12-31 — CUANTIC set = vechi).

Ordin owner 2026-12-31: „facem strict pe releases `mods` + `Plugin`". Manifestul
bench/lineup/plugins.json numește cele 54 jaruri; descărcarea merge pe CI cu
`gh release download` (release assets sunt blocante din sandbox, nu din CI).
hash-check: gh verifică sha256 la download; lista e spec, nu numele goale.
Rebuild plugins/ from bench/lineup/plugins.json, hash-checked.

WHY THIS EXISTS
---------------
Every capacity number this project has published was measured on a server with
an EMPTY plugins/ directory. Not because plugins were judged unnecessary, but
because the fourteen jars in bench/lineup/srv-live/plugins are excluded by
.gitignore and a CI runner has never had them. The hold measured mods-only and
the receipt said "mods on the server: N" without ever saying "and zero plugins".

The owner's request was one server with both. This fetches half of that.

WHAT IT REFUSES TO DO
---------------------
Seven of the fourteen jars have no GitHub release asset: LuckPerms, SkinsRestorer,
Chunky, WorldEdit, WorldGuard and ClaimChunk ship through Hangar or their own
sites, and the brand plugin is the owner's own. Those entries carry `url: ""` and
this script SKIPS them while naming them, so the receipt can say exactly which
half of the owner's plugin set was present. A run that quietly dropped them would
be the same failure as the empty mods/ directory: a number about a server nobody
runs.

    python3 tools/ci/fetch_plugins.py                    # into bench/lineup/srv-live/plugins
    python3 tools/ci/fetch_plugins.py --dir /tmp/plugins
    python3 tools/ci/fetch_plugins.py --check            # report only, download nothing
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import sys
import urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
MANIFEST = os.path.join(ROOT, "bench/lineup/plugins.json")
DEFAULT_DIR = os.path.join(ROOT, "bench/lineup/srv-live/plugins")


def _is_zip(path: str) -> bool:
    try:
        with open(path, "rb") as fh:
            return fh.read(2) == b"PK"
    except OSError:
        return False


def sha1_of(path: str) -> str:
    h = hashlib.sha1()
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def fetch(url: str, dest: str) -> None:
    req = urllib.request.Request(url, headers={"User-Agent": "horasio-ci/1.0"})
    with urllib.request.urlopen(req, timeout=120) as resp, open(dest, "wb") as out:
        while True:
            chunk = resp.read(1 << 20)
            if not chunk:
                break
            out.write(chunk)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--dir", default=DEFAULT_DIR)
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()

    try:
        manifest = json.load(open(MANIFEST, encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        print(f"cannot read {MANIFEST}: {exc}")
        return 1

    jars = manifest.get("jars", [])
    fetchable = [j for j in jars if j.get("url")]
    unfetchable = [j for j in jars if not j.get("url")]

    print(f"manifest: {len(jars)} jars, {len(fetchable)} fetchable, {len(unfetchable)} not")
    print(f"target:   {manifest.get('target', 'unspecified')}")

    os.makedirs(args.dir, exist_ok=True)
    got = failed = skipped_existing = bad_hash = 0

    for j in fetchable:
        name, url, want = j["name"], j["url"], j.get("sha1")
        dest = os.path.join(args.dir, name)
        if os.path.exists(dest) and want and sha1_of(dest) == want:
            skipped_existing += 1
            continue
        if args.check:
            print(f"  would fetch {name}")
            continue
        try:
            fetch(url, dest)
            # Towny 0.96.x (versiunea pentru MC 1.16.*) se publica DOAR ca
            # .zip ("Towny.Advanced.0.96.7.0.zip"); jar-ul e inauntru. Un
            # zip salvat ca Towny.jar = "Could not load 'plugins/Towny.jar'"
            # la fiecare boot (masurat 24-25 dec: api-version 1.19 si forma
            # gresita, rand pe rand).
            if url.endswith(".zip") or _is_zip(dest):
                import zipfile
                with zipfile.ZipFile(dest) as zf:
                    inner = [n for n in zf.namelist()
                             if n.lower().endswith(".jar") and "towny" in n.lower().split("/")[-1]]
                    if not inner:
                        inner = [n for n in zf.namelist() if n.lower().endswith(".jar")]
                    if not inner:
                        raise RuntimeError("zip fara niciun .jar inauntru")
                    data = zf.read(inner[0])
                with open(dest, "wb") as out:
                    out.write(data)
                print(f"  unzip    {name}: extras {inner[0]} ({len(data)} bytes)")
        except Exception as exc:  # noqa: BLE001 - any network/disk error is the finding
            print(f"  FAILED   {name}: {exc}")
            failed += 1
            continue
        if want:
            have = sha1_of(dest)
            if have != want:
                # A plugin that updated under us is a different experiment. Say so
                # and do not use it: the byte count in the receipt would otherwise
                # describe a jar nobody chose.
                print(f"  REJECTED {name}: sha1 {have[:12]} != manifest {want[:12]}")
                os.unlink(dest)
                bad_hash += 1
                continue
        got += 1
        print(f"  fetched  {name} ({os.path.getsize(dest)} bytes)")

    if unfetchable:
        print("\nnot fetchable from GitHub (Hangar / vendor site / owner's own):")
        for j in unfetchable:
            note = j.get("note") or "no url in the manifest"
            print(f"  - {j['name']}: {note}")

    present = [f for f in os.listdir(args.dir) if f.endswith(".jar")]
    print(f"\n{len(present)} plugin jar(s) in {args.dir}")
    print(f"fetched={got} already={skipped_existing} failed={failed} bad_hash={bad_hash}")
    if len(present) < len(jars):
        print(f"\nPLUGIN CAVEAT: {len(present)} of {len(jars)} of the owner's plugins.")
        print("A hold number from this directory is a MODS+PARTIAL-PLUGINS number,")
        print("and must be reported as one.")
    return 1 if (failed or bad_hash) else 0


if __name__ == "__main__":
    sys.exit(main())
