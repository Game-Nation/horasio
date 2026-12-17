#!/usr/bin/env python3
"""Generate docs/study/<project>.md cards and docs/PROJECTS.md from GitHub API METADATA ONLY.

No project source is fetched or written. Each card records: license (SPDX), default branch,
last commit SHA and date, stars, language, workflow file names, and presence of AI-agent
files in the root listing. Fields the metadata cannot give are written as NOT READ, not guessed.

Rule applied (owner rules section 0b.6): MIT/Apache-2.0/BSD/GPL-3.0 -> COPY allowed with credit;
AGPL, no license, unknown -> REIMPLEMENT (write the idea, do not copy code).
"""
import datetime
import json
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
OUT = os.path.join(ROOT, "docs", "study")

# (slug, display name, github "owner/repo" or None, site/url from the list)
PROJECTS = [
    ("calcite", "Calcite", "tinuxongit/calcite", "https://github.com/tinuxongit/calcite", "6 Dec 2026"),
    ("beichenmc", "BeichenMC", "beichenmc/beichenmc", "https://github.com/beichenmc/beichenmc", "6 Dec 2026"),
    ("soulshale", "Soulshale", None, "https://soulshale.org/", "24 Nov 2026"),
    ("gritmc", "gritmc", "PointOfPressure/gritmc", "https://github.com/PointOfPressure/gritmc", "23 Oct 2026"),
    ("horizon", "Horizon", None, "https://playhorizon.dev/", "11 Oct 2026"),
    ("coral", "Coral", "Rinny-Inc/Coral", "https://github.com/Rinny-Inc/Coral", "18 Jun 2026"),
    ("infrarust", "Infrarust", None, "https://infrarust.dev/", "8 Jun 2026"),
    ("temper", "Temper", None, "https://temper-mc.com/", "29 Apr 2026"),
    ("spinel", "Spinel", "Spinel-MC/Spinel", "https://github.com/Spinel-MC/Spinel", "1 Nov 2025"),
    ("steelmc", "Steel MC", None, "https://steelmc.dev/", "15 Oct 2025"),
    ("picolimbo", "PicoLimbo", "Quozul/PicoLimbo", "https://github.com/Quozul/PicoLimbo", "13 May 2025"),
    ("kittymc", "KittyMC", "Kek5chen/kittymc", "https://github.com/Kek5chen/kittymc", "28 Mar 2025"),
    ("oxide", "Oxide", None, "https://git.thetxt.io/thetxt/oxide", "26 Mar 2025"),
    ("pkmc", "PKMC", "Vulae/pkmc", "https://github.com/Vulae/pkmc", "20 Jan 2025"),
    ("ferrumc", "FerrumC", "sweattypalms/ferrumc", "https://github.com/sweattypalms/ferrumc", "8 Sep 2024"),
    ("pumpkin", "Pumpkin", None, "https://pumpkinmc.org/", "30 Jul 2024"),
    ("hyperion", "Hyperion", "andrewgazelka/hyperion", "https://github.com/andrewgazelka/hyperion", "14 Mar 2024"),
    ("cactus", "Cactus", "Cactus-minecraft-server/CactusMC", "https://github.com/Cactus-minecraft-server/CactusMC", "5 Jan 2023"),
    ("valence", "Valence", "valence-rs/valence", "https://github.com/valence-rs/valence", "3 Sep 2022"),
    ("bamboo", "Bamboo", "macmv/bamboo", "https://github.com/macmv/bamboo", "26 Jan 2022"),
    ("mchprs", "MCHPRS", "MCHPR/MCHPRS", "https://github.com/MCHPR/MCHPRS", "19 Jun 2020"),
    ("feather", "Feather", "feather-rs/feather", "https://github.com/feather-rs/feather", "31 Aug 2019"),
]

COPY_OK = {"MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "GPL-3.0", "GPL-3.0-only", "GPL-3.0-or-later"}
AI_FILES = {"AGENTS.md", "CLAUDE.md", "CURSOR.md", ".cursorrules", ".github/copilot-instructions.md", "SKILL.md"}


def gh(path, jq=None):
    cmd = ["gh", "api", path]
    if jq:
        cmd += ["--jq", jq]
    r = subprocess.run(cmd, capture_output=True, text=True, timeout=60)
    if r.returncode != 0:
        return None, r.stderr.strip()[:200]
    return r.stdout.strip(), None


def meta(repo):
    out, err = gh(f"repos/{repo}")
    if out is None:
        return {"error": err}
    d = json.loads(out)
    info = {
        "license": (d.get("license") or {}).get("spdx_id") or "NONE",
        "default_branch": d.get("default_branch"),
        "pushed_at": d.get("pushed_at"),
        "stars": d.get("stargazers_count"),
        "language": d.get("language"),
        "description": (d.get("description") or "").strip(),
        "archived": d.get("archived"),
    }
    sha, _ = gh(f"repos/{repo}/commits?per_page=1", ".[0] | [.sha, .commit.committer.date] | @tsv")
    if sha:
        s, date = sha.split("\t")
        info["last_commit_sha"] = s
        info["last_commit_date"] = date
    wf, _ = gh(f"repos/{repo}/contents/.github/workflows", "[.[].name] | join(\", \")")
    info["workflows"] = wf or "none listed"
    root, _ = gh(f"repos/{repo}/contents", "[.[].name] | join(\" \")")
    names = set((root or "").split())
    info["ai_files"] = sorted(f for f in AI_FILES if f in names or (f.startswith(".github") and f in names))
    info["root_has_license"] = any(n.upper().startswith("LICENSE") for n in names)
    return info


def card(slug, name, repo, url, listed):
    lines = [f"# {name}", "", f"- List date (dayssincelastrustmcserver): {listed}",
             f"- Source link on the list: {url}"]
    if repo is None:
        lines += [
            "- GitHub repo: NOT on the list (site only). Metadata: NOT READ. License: NOT READ.",
            "- Rule: no code is copied from a site-only project. Read the public site/docs only if needed.",
            "- Actions: NOT READ. Components: NOT READ.",
            "", "## Decision", "SKIP for now: no verified license and no source. Re-check on the next Monday list refresh.",
            "", f"Generated {datetime.date.today().isoformat()} from metadata only.",
        ]
        return "\n".join(lines) + "\n", None
    m = meta(repo)
    if "error" in m:
        lines += [f"- GitHub repo: {repo} (API error: {m['error']}). Metadata: NOT READ. License: NOT READ.",
                  "", "## Decision", "SKIP until metadata reads; no license verified.",
                  "", f"Generated {datetime.date.today().isoformat()}."]
        return "\n".join(lines) + "\n", None
    lic = m["license"]
    rule = "COPY allowed with credit in CREDITS.md" if lic in COPY_OK else "REIMPLEMENT only (write the idea; do not copy code)"
    lines += [
        f"- GitHub repo: https://github.com/{repo}",
        f"- License (SPDX): {lic} -> {rule}",
        f"- Language: {m['language']}; stars: {m['stars']}; archived: {m['archived']}",
        f"- Default branch: {m['default_branch']}; last commit: {m.get('last_commit_sha','NOT READ')} ({m.get('last_commit_date','NOT READ')})",
        f"- Description (from GitHub): {m['description'] or 'none'}",
        f"- Workflows (file names only): {m['workflows']}",
        f"- AI-agent files in root: {', '.join(m['ai_files']) or 'none listed'}",
        f"- LICENSE file in root: {'yes' if m['root_has_license'] else 'no'}",
        "",
        "## Components for 1.16.5 (COPY / REIMPLEMENT / SKIP)",
        f"- NOT READ yet for this card. Default for this license: {rule}.",
        "",
        "## Benchmarks and numbers",
        "- Their own published numbers: NOT READ (no number is copied into this card).",
        "",
        "## Adopt / Adapt / Skip",
        "- Pending: a component is only ADOPTED after a read of the file and an A/B on our server.",
        "",
        f"Generated {datetime.date.today().isoformat()} from GitHub API metadata only. No source fetched or stored.",
    ]
    return "\n".join(lines) + "\n", m


def main():
    os.makedirs(OUT, exist_ok=True)
    index = []
    for slug, name, repo, url, listed in PROJECTS:
        text, m = card(slug, name, repo, url, listed)
        with open(os.path.join(OUT, f"{slug}.md"), "w", encoding="utf-8") as fh:
            fh.write(text)
        lic = m["license"] if m and "license" in m else ("site only" if repo is None else "NOT READ")
        index.append((name, slug, repo or "site only", lic, (m or {}).get("last_commit_date", "NOT READ")))
        print(f"{slug}: {lic} {(m or {}).get('last_commit_date', '-')}", file=sys.stderr)
    with open(os.path.join(ROOT, "docs", "PROJECTS.md"), "w", encoding="utf-8") as fh:
        fh.write("# PROJECTS (docs/study index)\n\n")
        fh.write("Source list: https://dayssincelastrustmcserver.com/ (repo: https://github.com/GoldenStack/dayssincelastrustmcserver)\n\n")
        fh.write("Cards are generated from GitHub API metadata only (tools/ci/study_cards.py). No project source is stored here.\n")
        fh.write("Components, actions and numbers are marked NOT READ until a card is updated from a read of the file.\n\n")
        fh.write("| Project | Card | Repo | License (SPDX) | Last commit |\n|---|---|---|---|---|\n")
        for name, slug, repo, lic, date in index:
            fh.write(f"| {name} | [{slug}](study/{slug}.md) | {repo} | {lic} | {date} |\n")
    print(f"cards: {len(index)}", file=sys.stderr)


if __name__ == "__main__":
    main()
