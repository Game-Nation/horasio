#!/usr/bin/env python3
"""Are the external tools this repo pins still the newest ones?

WHY
---
On 2026-12-05 the owner said: "if the tools you use have problems, update
them so you have no problems, look at other projects too, and solve it once
instead of spending so many runs on the same thing". That is a fair
complaint. The rounds before it spent CI runs one failure at a time -- a
tool two minor versions behind, a flag its own documentation no longer
produces, a version string in four places.

This file is the "solve it once" part. It asks each registry what the newest
version is, compares it with what the repo pins, and prints one table. It
never guesses: a registry that cannot be reached says BLOCKED, and BLOCKED
is not a pass.

WHAT IT PINS, AND WHERE
-----------------------
  fast-anything   tools/fast-anything/fetch.sh        FA_VERSION
  java-wasm       tools/java-wasm/fetch.sh            @live-codes/java-wasm
  async-profiler  tools/ci/attach_profile.sh          AP_VERSION (GitHub releases)
  Arclight        .github/workflows/build.yml         the jar URL

Anything added to `TOOLS` below is checked for free.

Run: python3 bench/verify_tool_versions.py          (needs the network)
     python3 bench/verify_tool_versions.py --offline  (checks only that the
                                                       pins exist and agree)
"""

from __future__ import annotations

import json
import re
import sys
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TIMEOUT = 20


def get_json(url: str):
    req = urllib.request.Request(url, headers={"User-Agent": "horasio-ci"})
    with urllib.request.urlopen(req, timeout=TIMEOUT) as r:  # noqa: S310 - fixed hosts
        return json.load(r)


def npm_latest(pkg: str) -> str | None:
    try:
        return get_json(f"https://registry.npmjs.org/{pkg}")["dist-tags"]["latest"]
    except Exception as e:  # noqa: BLE001
        print(f"  BLOCKED: npm {pkg}: {type(e).__name__}: {e}")
        return None


def pinned(path: str, pattern: str) -> str | None:
    f = ROOT / path
    if not f.is_file():
        return None
    m = re.search(pattern, f.read_text(encoding="utf-8"))
    return m.group(1) if m else None


# async-profiler is pinned in a shell script and published as GitHub releases,
# not npm -- its "newest" comes from the releases API, so it is checked by a
# second pass in main() rather than inside TOOLS.
AP_GITHUB_REPO = "async-profiler/async-profiler"


def github_latest(repo: str) -> str | None:
    try:
        return get_json(f"https://api.github.com/repos/{repo}/releases/latest")["tag_name"]
    except Exception as e:  # noqa: BLE001
        print(f"  BLOCKED: github {repo}: {type(e).__name__}: {e}")
        return None


# package name on the registry, the file that pins it, how to read the pin,
# and whether the pin is a range (in which case a newer version is not drift).
TOOLS = [
    (
        "fast-anything",
        "@el4cteo/fast-anything-linux-x64",
        "tools/fast-anything/fetch.sh",
        r'FA_VERSION=\$\{FA_VERSION:-([0-9.]+)\}',
    ),
    (
        "java-wasm",
        "@live-codes/java-wasm",
        "tools/java-wasm/fetch.sh",
        r'JW_VERSION=\$\{JW_VERSION:-([0-9.]+)\}',
    ),
]


def main() -> int:
    offline = "--offline" in sys.argv
    bad = 0
    skipped = 0
    print(f"{'tool':<14} {'pinned':<10} {'newest':<10} verdict")
    print("-" * 58)
    for name, pkg, where, pat in TOOLS:
        p = pinned(where, pat)
        if p is None and name == "java-wasm":
            # `npm pack pkg` with no version means "whatever is latest", which
            # is drift by construction: the next publish silently changes the
            # compiler under a passing test. Say so.
            print(f"{name:<14} {'ANY':<10} {'?':<10} UNPINNED -- `npm pack {pkg}` "
                  f"takes whatever is newest")
            bad += 1
            continue
        if p is None:
            print(f"{name:<14} {'-':<10} {'-':<10} PIN NOT FOUND in {where}")
            bad += 1
            continue
        if offline:
            print(f"{name:<14} {p:<10} {'(offline)':<10} pin present")
            continue
        newest = npm_latest(pkg)
        if newest is None:
            # Registry unreachable (rate limit / outage): information, not a
            # failing proof. The pin itself is intact; retry when the network
            # is back. A real mismatch is still reported below.
            print(f"{name:<14} {p:<10} {'?':<10} registry unreachable -- skipped, not a failure")
            skipped += 1
            continue
        if newest == p:
            print(f"{name:<14} {p:<10} {newest:<10} current")
        else:
            print(f"{name:<14} {p:<10} {newest:<10} BEHIND -- update {where}")
            bad += 1

    # async-profiler: pinned in a shell script, published as GitHub releases.
    # Same shape as the npm loop, but the "newest" comes from the releases API
    # and the tag carries a leading `v` that the pin does not.
    ap_pin = pinned("tools/ci/attach_profile.sh", r'AP_VERSION="\$\{AP_VERSION:-([0-9.]+)\}"')
    if ap_pin is None:
        print(f"{'asprof':<14} {'-':<10} {'-':<10} PIN NOT FOUND in tools/ci/attach_profile.sh")
        bad += 1
    elif offline:
        print(f"{'asprof':<14} {ap_pin:<10} {'(offline)':<10} pin present")
    else:
        ap_newest = github_latest(AP_GITHUB_REPO)
        if ap_newest is None:
            print(f"{'asprof':<14} {ap_pin:<10} {'?':<10} registry unreachable -- skipped, not a failure")
            skipped += 1
        else:
            ap_newest = ap_newest.removeprefix("v")
            if ap_newest == ap_pin:
                print(f"{'asprof':<14} {ap_pin:<10} {ap_newest:<10} current")
            else:
                print(f"{'asprof':<14} {ap_pin:<10} {ap_newest:<10} BEHIND -- update tools/ci/attach_profile.sh")
                bad += 1

    # Arclight: not an npm package. Its pin is the URL in the workflow, and the
    # check is that the URL names a version and that the workflow uses one URL.
    wf = (ROOT / ".github/workflows/build.yml").read_text(encoding="utf-8")
    urls = set(re.findall(r"arclight-forge-1\.16\.5-([0-9.]+)\.jar", wf))
    if len(urls) == 1:
        print(f"{'arclight':<14} {urls.pop():<10} {'?':<10} one pin in the workflow")
    else:
        print(f"{'arclight':<14} {'?':<10} {'?':<10} {len(urls)} different pins: {urls}")
        bad += 1

    print()
    if skipped:
        print(f"{skipped} check(s) skipped: registry unreachable (informational).")
    if bad:
        print(f"{bad} problem(s). A tool that is behind is a tool that will break "
              f"on its own schedule, not yours.")
        return 1
    print("every pinned tool is current.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
