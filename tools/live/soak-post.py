"""Posteaza corpul din /tmp/soak-body.md pe issue (numarul din SOAK_ISSUE).

Folosit de .github/workflows/soak-loop.yml si de jobul status din live.yml.
Nu printeaza tokenul niciodata.
"""
import json
import os
import re
import sys
import urllib.error
import urllib.request

BODY = os.environ.get("SOAK_BODY", "/tmp/soak-body.md")
ISSUE = os.environ.get("SOAK_ISSUE", "68")
# ordinea conteaza: pe runner-ul self-hosted GITHUB_TOKEN mosteneste permisiunile
# declarate in fisier, care pentru un workflow apelat pe tag nu ajung intotdeauna la
# issues:write; secretul mostenit de live.yml (PAT) functioneaza din 2026-12-25.
TOKEN_VARSE = ("GH_TOKEN", "SOAK_TOKEN", "GITHUB_TOKEN")


def token():
    for nume in TOKEN_VARSE:
        val = os.environ.get(nume, "")
        if val:
            return nume, val
    return "", ""


def from_event():
    """Cand jobul e pornit dintr-un comentariu, issue-ul vine din eveniment."""
    cale = os.environ.get("GITHUB_EVENT_PATH", "")
    if not cale or not os.path.isfile(cale):
        return ""
    try:
        dat = json.load(open(cale, encoding="utf-8"))
    except Exception:  # noqa: BLE001
        return ""
    nr = (dat.get("issue") or {}).get("number") or (dat.get("number") or "")
    return str(nr) if nr else ""


def main():
    repo = os.environ.get("GITHUB_REPOSITORY", "")
    if not repo:
        print("soak: GITHUB_REPOSITORY lipseste", file=sys.stderr)
        return 0
    if os.environ.get("SOAK_ISSUE", "") == "" and re.match(r"^\d+$", from_event()):
        ISSUE_NUM = from_event()
    else:
        ISSUE_NUM = ISSUE
    if not os.path.isfile(BODY):
        print("soak: corp de postare lipsa la %s" % BODY, file=sys.stderr)
        return 0
    body = open(BODY, encoding="utf-8").read().strip()
    if not body:
        print("soak: corp de postare gol, sar peste", file=sys.stderr)
        return 0
    nume_var, tok = token()
    if not tok:
        print("soak: niciun token in %s" % ", ".join(TOKEN_VARSE), file=sys.stderr)
        return 1
    print("soak: folosesc %s (lungime %d)" % (nume_var, len(tok)))
    url = "https://api.github.com/repos/%s/issues/%s/comments" % (repo, ISSUE_NUM)
    req = urllib.request.Request(
        url,
        data=json.dumps({"body": body}).encode(),
        headers={
            "Accept": "application/vnd.github+json",
            "Authorization": "Bearer " + tok,
            "Content-Type": "application/json",
            "User-Agent": "horasio-soak",
            "X-GitHub-Api-Version": "2022-11-28",
        },
        method="POST",
    )
    try:
        with urllib.request.urlopen(req, timeout=60) as r:
            loc = r.headers.get("Location", "")
            print("soak: HTTP %d postat pe issue %s cu tokenul %s" % (r.status, ISSUE_NUM, nume_var))
            print("soak: %s" % loc)
    except urllib.error.HTTPError as err:
        corp = err.read().decode("utf-8", "replace")[:400]
        print("soak: ESUATA HTTP %d pe issue %s cu tokenul %s" % (err.code, ISSUE_NUM, nume_var), file=sys.stderr)
        print("soak: raspuns: %s" % corp, file=sys.stderr)
        print("::error::soak: postarea pe issue %s a fost refuzata (HTTP %d) — verifica permisiunile issues: write ale workflow-ului" % (ISSUE_NUM, err.code))
        return 1
    except Exception as err:  # noqa: BLE001
        print("soak: esuat: %r" % (err,), file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
