#!/usr/bin/env python3
"""Live check of every project on dayssincelastrustmcserver.com (GitHub API via gh).

Reads tools/ci/study_repos.tsv, asks the API for the licence, last push, archived
flag, default branch and the head commit SHA, and prints a markdown table.
Read-only. Uses GITHUB_TOKEN (or the runner's gh auth). Nothing is copied here.
"""
import csv
import json
import subprocess
import sys


def gh(path, jq):
    p = subprocess.run(["gh", "api", path, "--jq", jq], capture_output=True, text=True)
    return p.stdout.strip() if p.returncode == 0 else None


def main():
    rows = []
    with open("tools/ci/study_repos.tsv", encoding="utf-8") as fh:
        for raw in fh:
            if raw.startswith("#") or not raw.strip():
                continue
            name, repo, decision = raw.rstrip("\n").split("\t")
            if "git.thetxt.io" in repo:
                rows.append((name, repo, "-", "-", "-", "-", decision))
                continue
            info = gh(f"repos/{repo}", '[.full_name,(.license.spdx_id//"NONE"),.pushed_at,(.archived|tostring),.default_branch]|join("|")')
            if not info:
                rows.append((name, repo, "NOT FOUND", "-", "-", "-", decision))
                continue
            full, lic, pushed, archived, branch = info.split("|")
            sha = gh(f"repos/{full}/commits/{branch}", ".sha[0:12]") or "?"
            rows.append((name, full, lic, pushed[:10], archived, sha, decision))
    print("| project | repo (live) | licence | last push | archived | head SHA | decision |")
    print("| --- | --- | --- | --- | --- | --- | --- |")
    for r in rows:
        print("| " + " | ".join(r) + " |")
    print(f"\nchecked={len(rows)} found={sum(1 for r in rows if r[2] not in ('NOT FOUND','-'))}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
