#!/usr/bin/env python3
"""Labels for a pull request, from the paths it changes.

Adapted from horizon-rust/horizon `tools/ci/pr_labels.py`, with their areas file
replaced by the areas this repository actually has.

The rule the original enforces and this keeps: labels are computed from the API's
list of changed file names and nothing else. No file of the pull request is read,
run or imported -- which is what makes it safe to run with a write token on a
`pull_request_target` trigger. See the header of .github/workflows/pr-labels.yml.

    python3 tools/ci/pr_labels.py            # in CI, from the event
    python3 tools/ci/pr_labels.py --files a b c   # by hand
"""
from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys

# Path prefix -> label. First match wins, and every match is applied, so a pull
# request that touches Rust and docs gets both.
AREAS: list[tuple[str, str]] = [
    ("native/", "area: rust"),
    ("tools/mcp/", "area: mcp"),
    (".github/skills/", "area: skills"),
    (".github/workflows/", "area: ci"),
    ("tools/ci/", "area: ci"),
    ("mods/", "area: java-mod"),
    ("bench/", "area: benchmark"),
    ("docs/", "area: docs"),
    ("server/", "area: server"),
]

# A pull request that only touches these is documentation, not code.
DOCS_ONLY = ("docs/", "*.md", "README.md")

SIZE_EDGES = [(10, "size/xs"), (60, "size/s"), (300, "size/m"), (1000, "size/l")]
SIZE_HUGE = "size/xl"


def changed_files() -> list[str]:
    """The pull request's file names, from the API, paginated."""
    repo = os.environ["REPO"]
    pr = os.environ["PR"]
    names: list[str] = []
    page = 1
    while True:
        out = subprocess.run(
            ["gh", "api", f"repos/{repo}/pulls/{pr}/files?per_page=100&page={page}",
             "--jq", ".[].filename"],
            capture_output=True, text=True, check=False,
        )
        if out.returncode != 0:
            print(f"gh failed: {out.stderr[:200]}", file=sys.stderr)
            return names
        batch = [l for l in out.stdout.split("\n") if l.strip()]
        names.extend(batch)
        if len(batch) < 100:
            return names
        page += 1


def labels_for(files: list[str]) -> list[str]:
    labels: set[str] = set()
    for f in files:
        for prefix, label in AREAS:
            if f.startswith(prefix):
                labels.add(label)
                break
        else:
            labels.add("area: other")
    if files and all(f.startswith(DOCS_ONLY[:2]) or f.endswith(".md") for f in files):
        labels.add("kind: docs")
    elif files:
        labels.add("kind: code")

    n = len(files)
    for edge, label in SIZE_EDGES:
        if n <= edge:
            labels.add(label)
            break
    else:
        labels.add(SIZE_HUGE)
    return sorted(labels)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--files", nargs="*", default=None)
    ap.add_argument("--apply", action="store_true", help="actually write the labels to the pull request")
    args = ap.parse_args()

    files = args.files if args.files is not None else changed_files()
    if not files:
        print("no files in this pull request; nothing to label")
        return 0
    labels = labels_for(files)
    print(f"{len(files)} file(s) -> {', '.join(labels)}")

    if args.apply:
        repo, pr = os.environ["REPO"], os.environ["PR"]
        # One call with the whole list, in the shape the API documents.
        payload = json.dumps({"labels": labels})
        out = subprocess.run(
            ["gh", "api", "-X", "POST", f"repos/{repo}/issues/{pr}/labels", "--input", "-"],
            input=payload, capture_output=True, text=True, check=False,
        )
        if out.returncode != 0:
            print(f"could not label: {out.stderr[:300]}", file=sys.stderr)
            return 1
        print("labels applied")
    return 0


if __name__ == "__main__":
    sys.exit(main())
