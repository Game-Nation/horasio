"""Posteaza corpul din /tmp/soak-body.md ca si comentariu pe issue-ul #68.

Folosit de .github/workflows/live.yml (jobul status). Nu printeaza tokenul si
nu esueaza zgomotos: un soak care nu poate posta lasa urmarile in log.
"""
import json
import os
import urllib.request

BODY = "/tmp/soak-body.md"
API = "https://api.github.com/repos/{repo}/issues/68/comments"


def main():
    repo = os.environ.get("GITHUB_REPOSITORY", "")
    token = os.environ.get("GH_TOKEN") or os.environ.get("GITHUB_TOKEN", "")
    if not repo or not token:
        print("soak: fara repository sau token, sar peste postare")
        return 0
    body = open(BODY, encoding="utf-8").read()
    req = urllib.request.Request(
        API.format(repo=repo),
        data=json.dumps({"body": body}).encode(),
        headers={
            "Accept": "application/vnd.github+json",
            "Authorization": "Bearer " + token,
            "Content-Type": "application/json",
            "User-Agent": "horasio-soak",
        },
        method="POST",
    )
    try:
        with urllib.request.urlopen(req, timeout=60) as r:
            print("soak: HTTP", r.status)
    except Exception as err:  # noqa: BLE001 - postura nu trebuie sa rupa jobul
        print("soak: postare esuata:", err)
        return 0
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
