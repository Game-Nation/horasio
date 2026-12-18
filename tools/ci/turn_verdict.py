#!/usr/bin/env python3
"""End-of-turn gate. Reads docs/receipts/latest.json and checks it against GitHub.

Checks (each PASS/FAIL, printed as a table, exit 1 if any FAIL):
  runs      every run_urls entry is a run in this repo and has status completed
  claims    every claim's value appears in that run's annotations or job logs
  commits   every commits[] entry is an ancestor of HEAD or of origin/main
  next      docs/NEXT.md changed between receipt.base and HEAD
  hygiene   no *.jar path in base..HEAD, no token-like string in added lines

Uses GITHUB_TOKEN (actions: read, checks: read, contents: read) through `gh`.
Never prints secrets. The receipt is the only input; nothing else is trusted.
"""
import io
import json
import os
import re
import subprocess
import sys
import zipfile

REPO = os.environ.get("GITHUB_REPOSITORY", "Game-Nation/horasio")
RECEIPT = os.environ.get("RECEIPT", "docs/receipts/latest.json")
TOKEN_RE = re.compile(r"(ghp_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}|gho_[A-Za-z0-9]{20,}|ghs_[A-Za-z0-9]{20,}|AKIA[0-9A-Z]{16})")


def sh(args, check=True):
    p = subprocess.run(args, capture_output=True, text=True)
    if check and p.returncode != 0:
        raise RuntimeError(f"{' '.join(args[:3])} rc={p.returncode}: {p.stderr.strip()[:200]}")
    return p


def gh_json(path):
    return json.loads(sh(["gh", "api", path]).stdout)


def gh_bytes(path):
    p = subprocess.run(["gh", "api", "-H", "Accept: application/vnd.github+json", path], capture_output=True)
    if p.returncode != 0:
        return b""
    return p.stdout


def run_id_of(url):
    m = re.search(r"/actions/runs/(\d+)", url or "")
    return m.group(1) if m else None


def run_text(run_id):
    """Annotations and job logs of one run, as one string."""
    chunks = []
    jobs = gh_json(f"repos/{REPO}/actions/runs/{run_id}/jobs?per_page=100").get("jobs", [])
    for job in jobs:
        ann = gh_json(f"repos/{REPO}/check-runs/{job['id']}/annotations?per_page=100")
        for a in ann:
            chunks.append(f"{a.get('title','')}|{a.get('message','')}")
    raw = gh_bytes(f"repos/{REPO}/actions/runs/{run_id}/logs")
    if raw:
        try:
            with zipfile.ZipFile(io.BytesIO(raw)) as z:
                for name in z.namelist():
                    chunks.append(z.read(name).decode("utf-8", "replace"))
        except zipfile.BadZipFile:
            pass
    return "\n".join(chunks)


def main():
    rec = json.load(open(RECEIPT, encoding="utf-8"))
    results = []  # (check, status, detail)

    # runs
    run_ids = {}
    bad = []
    for url in rec.get("run_urls", []):
        rid = run_id_of(url)
        if not rid:
            bad.append(f"no run id in {url}")
            continue
        try:
            r = gh_json(f"repos/{REPO}/actions/runs/{rid}")
            if r.get("status") != "completed":
                bad.append(f"{rid} status={r.get('status')}")
            run_ids[rid] = True
        except RuntimeError as e:
            bad.append(f"{rid}: {e}")
    results.append(("runs", "FAIL" if bad or not rec.get("run_urls") else "PASS",
                    "; ".join(bad) or f"{len(run_ids)} runs completed"))

    # claims
    cache = {}
    missing = []
    for c in rec.get("claims", []):
        rid = run_id_of(c.get("run_url"))
        if not rid:
            missing.append(f"no run for claim {c.get('text','?')}")
            continue
        if rid not in cache:
            try:
                cache[rid] = run_text(rid)
            except RuntimeError as e:
                cache[rid] = ""
                missing.append(f"{rid}: {e}")
        if str(c.get("value", "")) not in cache[rid]:
            missing.append(f"value {c.get('value')!r} not in run {rid}")
    results.append(("claims", "FAIL" if missing or not rec.get("claims") else "PASS",
                    "; ".join(missing) or f"{len(rec.get('claims', []))} claims found in run output"))

    # commits
    head = sh(["git", "rev-parse", "HEAD"]).stdout.strip()
    sh(["git", "fetch", "--quiet", "origin", "main"], check=False)
    bad = []
    for sha in rec.get("commits", []):
        ok = sh(["git", "merge-base", "--is-ancestor", sha, head], check=False).returncode == 0
        ok = ok or sh(["git", "merge-base", "--is-ancestor", sha, "origin/main"], check=False).returncode == 0
        if not ok:
            bad.append(sha)
    results.append(("commits", "FAIL" if bad or not rec.get("commits") else "PASS",
                    "; ".join(bad) or f"{len(rec.get('commits', []))} commits on branch or main"))

    # next (docs/NEXT.md changed this turn)
    base = rec.get("base", "")
    if base and sh(["git", "cat-file", "-e", base], check=False).returncode == 0:
        changed = sh(["git", "diff", "--name-only", base, head]).stdout.split()
        results.append(("next", "PASS" if "docs/NEXT.md" in changed else "FAIL",
                        "docs/NEXT.md changed" if "docs/NEXT.md" in changed else "docs/NEXT.md not changed since base"))
    else:
        changed = []
        results.append(("next", "FAIL", f"base {base!r} not found in history"))

    # hygiene
    jars = [p for p in changed if p.lower().endswith(".jar")]
    diff = sh(["git", "diff", base, head], check=False).stdout if base else ""
    added = "\n".join(l[1:] for l in diff.splitlines() if l.startswith("+") and not l.startswith("+++"))
    leaks = TOKEN_RE.findall(added)
    hygiene_bad = []
    if jars:
        hygiene_bad.append(f"jar files: {jars[:3]}")
    if leaks:
        hygiene_bad.append("token-like string in diff")
    results.append(("hygiene", "FAIL" if hygiene_bad else "PASS",
                    "; ".join(hygiene_bad) or "no jars, no token-like strings"))

    width = max(len(n) for n, _, _ in results)
    lines = ["| check | result | detail |", "| --- | --- | --- |"]
    for name, status, detail in results:
        print(f"{name:<{width}}  {status}  {detail}")
        lines.append(f"| {name} | {status} | {detail} |")
    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        with open(summary, "a", encoding="utf-8") as fh:
            fh.write("\n".join(lines) + "\n")
    return 0 if all(s == "PASS" for _, s, _ in results) else 1


if __name__ == "__main__":
    sys.exit(main())
