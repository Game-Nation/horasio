#!/usr/bin/env bash
# Forks the study projects from tools/ci/study_repos.tsv into an account or org.
# Run by someone whose token can fork (the sandbox token returns 403 for forks
# and cannot create repos, 2026-12-17). Usage: fork_study.sh <owner-or-org>
set -uo pipefail
OWNER="${1:?usage: fork_study.sh <owner-or-org>}"
TSV="$(dirname "$0")/study_repos.tsv"
grep -v '^#' "$TSV" | while IFS=$'\t' read -r name repo decision; do
  case "$repo" in git.thetxt.io/*) echo "skip $name: host not on the allowed list"; continue;; esac
  out=$(gh repo fork "$repo" --org "$OWNER" --clone=false 2>&1 | tail -1)
  echo "$name ($repo) -> $out"
done
