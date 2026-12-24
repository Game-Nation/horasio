#!/usr/bin/env python3
"""Descarca cel mai recent jar de pe Hangar (hangar.papermc.io) pentru un slug.

Hangarul gazduieste exact pluginurile care NU au release pe GitHub:
LuckPerms, WorldEdit, WorldGuard, ClaimChunk, Residence s.a. API v1:
  GET /api/v1/projects/{slug}/versions?limit=1&platform=bukkit
fiecare versiune are downloads.<PLATFORM>.file_url.
Fara sha1 pre-cunoscut (nu-l putem calcula in sandbox) — se noteaza sha1-ul
descarcat in receipt, ca sa-l putem fixa in manifest dupa prima rulare.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import sys
import urllib.request

API = "https://hangar.papermc.io/api/v1/projects/{slug}/versions?limit=1&platform={plat}"


def get(url: str) -> dict:
    req = urllib.request.Request(url, headers={"User-Agent": "horasio-ci/1.0"})
    with urllib.request.urlopen(req, timeout=60) as resp:
        return json.load(resp)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("slug")
    ap.add_argument("destdir")
    ap.add_argument("--platform", default="bukkit")
    args = ap.parse_args()

    try:
        data = get(API.format(slug=args.slug, plat=args.platform))
    except Exception as exc:  # noqa: BLE001 - motivul exact e raportul
        print(f"  hangar {args.slug}: API {type(exc).__name__}: {exc}")
        return 1

    versions = data.get("data") or []
    for v in versions:
        dl = (v.get("downloads") or {}).get(args.platform.upper()) or {}
        file_url = dl.get("file_url")
        if not file_url:
            continue
        dest = os.path.join(args.destdir, f"{args.slug}.jar")
        req = urllib.request.Request(file_url, headers={"User-Agent": "horasio-ci/1.0"})
        with urllib.request.urlopen(req, timeout=120) as resp, open(dest, "wb") as out:
            while True:
                chunk = resp.read(1 << 20)
                if not chunk:
                    break
                out.write(chunk)
        h = hashlib.sha1()
        with open(dest, "rb") as fh:
            for chunk in iter(lambda: fh.read(1 << 20), b""):
                h.update(chunk)
        print(f"  hangar {args.slug}: {v.get('name')} -> {os.path.getsize(dest)} bytes sha1={h.hexdigest()}")
        return 0
    print(f"  hangar {args.slug}: nicio versiune cu download {args.platform}")
    return 1


if __name__ == "__main__":
    sys.exit(main())
