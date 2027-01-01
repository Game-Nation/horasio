"""Fetch the oxihybrid-core-jar artifact of a mod-jar run via the REST API,
check the jar has native .so files, and write its path to /tmp/newjar/PATH.
Uses only the standard library (the runner has no gh and no unzip)."""
import json, os, sys, urllib.request, zipfile

REPO = os.environ["GITHUB_REPOSITORY"]
RUN = os.environ["SRC_RUN"]
TOKEN = os.environ["GH_TOKEN"]
OUT = "/tmp/newjar"


class StripAuthOnRedirect(urllib.request.HTTPRedirectHandler):
    # the artifact blob lives on another host: never send the token there
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        new = super().redirect_request(req, fp, code, msg, headers, newurl)
        if new is not None:
            new.remove_header("Authorization")
        return new


def api(url):
    req = urllib.request.Request(url, headers={
        "Authorization": "Bearer " + TOKEN,
        "Accept": "application/vnd.github+json"})
    return urllib.request.build_opener(StripAuthOnRedirect).open(req, timeout=120)


os.makedirs(OUT, exist_ok=True)
with api(f"https://api.github.com/repos/{REPO}/actions/runs/{RUN}/artifacts?name=oxihybrid-core-jar") as r:
    arts = json.load(r)["artifacts"]
if not arts:
    sys.exit("no oxihybrid-core-jar artifact on run " + RUN)
zpath = os.path.join(OUT, "artifact.zip")
with api(arts[0]["archive_download_url"]) as r, open(zpath, "wb") as f:
    f.write(r.read())

z = zipfile.ZipFile(zpath)
jars = [n for n in z.namelist() if n.endswith(".jar") and "oxihybrid-core" in os.path.basename(n)]
if not jars:
    sys.exit("no oxihybrid-core jar inside the artifact")
z.extract(jars[0], OUT)
jar = os.path.join(OUT, jars[0])
so = sum(1 for n in zipfile.ZipFile(jar).namelist() if n.endswith(".so"))
if so == 0:
    sys.exit("jar has no native .so")
with open(os.path.join(OUT, "PATH"), "w") as f:
    f.write(jar)
print(f"newjar ok: {jar} bytes={os.path.getsize(jar)} so={so}")
