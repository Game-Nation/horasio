#!/usr/bin/env bash
# Prerelease notes only. No branch push, no generated binaries and no force-update.
set -euo pipefail
root=$(git rev-parse --show-toplevel)
cd "$root"
: "${REPORT_BRANCH:?set to the branch whose HEAD is being published}"
: "${REPORT_REPO:?set to owner/repository}"
: "${REPORT_DAY:?set to the UTC reporting day YYYY-MM-DD}"
[[ "$REPORT_REPO" == 'Game-Nation/horasio' || "$REPORT_REPO" == 'iZentric/horasio' ]] || { echo 'Wrong repository' >&2; exit 1; }
git check-ref-format --branch "$REPORT_BRANCH" >/dev/null
sha=$(git rev-parse --verify 'HEAD^{commit}')
remote_sha=$(git ls-remote --exit-code origin "refs/heads/$REPORT_BRANCH" | cut -f1)
[[ "$sha" == "$remote_sha" ]] || { echo 'Checked-out commit is not the named remote branch HEAD' >&2; exit 1; }
scratch=$(mktemp -d "${TMPDIR:-/tmp}/horasio-daily.XXXXXXXX")
trap 'rm -rf -- "$scratch"' EXIT
python3 tools/release/daily_notes.py --repo "$REPORT_REPO" --sha "$sha" --date "$REPORT_DAY" > "$scratch/notes.md"
# Inspect exactly the remotely generated archive before creating its release.
curl --fail --silent --show-error --location --proto '=https' --proto-redir '=https' \
  --connect-timeout 15 --max-time 120 \
  "https://github.com/$REPORT_REPO/archive/$sha.tar.gz" -o "$scratch/source.tar.gz"
python3 tools/release/check_source_archive.py "$scratch/source.tar.gz"
tag="daily-$REPORT_DAY"
# Creating the ref is atomic and fails on collision. Never reuse or move an
# existing tag: gh release create alone can silently reuse a pre-existing ref.
# If release creation fails afterwards, the new tag remains for manual review.
gh api --method POST "repos/$REPORT_REPO/git/refs" -f "ref=refs/tags/$tag" -f "sha=$sha" > "$scratch/ref.json"
gh release create "$tag" --repo "$REPORT_REPO" --verify-tag --target "$sha" --prerelease \
  --title "Daily project snapshot $REPORT_DAY" --notes-file "$scratch/notes.md"
