# Daily progress releases

The owner requests a durable daily GitHub Release so that a future session can
recover the work without relying on chat. Each daily prerelease is **a status
snapshot**, not a claim that the server works, a release of the modpack, or a
promise of active work. It links to versioned status, daily log, agent memory
and the pinned status issue. Use immutable commit links for the historical
record. Record honest failures, incomplete tests and next steps before publishing.

## Scope and safety

- No separately attached server, modpack, world, credentials, player data, or
  plugin JARs are published by this job. Never add these to release notes.
- Before publication, the workflow runs `tools/check_public_tree.py --all` on
  the checked-out reporting branch. It rejects selected tracked paths and
  sensitive/binary suffixes; three exact `tools/ci/tick_agent/test/net/minecraft/`
  Java files are allowlisted as project-owned synthetic fixtures. The allowlist
  does not extend to sibling files or compiled/game binaries.
- GitHub automatically generates source archives for release tags. The repo
  already contains 14 tracked third-party plugin JARs; `.gitattributes`
  excludes JARs and certain binary/private file types from new source archives,
  without deleting or rewriting existing tracked content. `publish_daily.sh`
  downloads the actual GitHub-generated tarball for the exact commit and blocks
  publication if its filename/type scan finds selected unsafe paths. Neither
  filename scan proves copyright, privacy, provenance, or secret-content safety.
  Existing releases, git history and the repository itself are not cleaned by this.
- No version tag is reused or moved. The script creates a `daily-YYYY-MM-DD`
  ref atomically, then creates a prerelease using `--verify-tag`. If publication
  fails after ref creation, it leaves the tag for human inspection rather than
  deleting or rewriting it. Concurrent/same-day attempts may fail on collision;
  inspect before intervening. This job must not set `Latest` or trigger legacy
  `v*` release workflows. It uses no result-committing jobs.

## Activation and verification

`.github/workflows/daily-release.yml` schedules 06:17 UTC and also supports
manual dispatch. **GitHub only executes scheduled workflows from the default
branch**. A post-change GitHub check confirmed the default branch is `main`;
`gh workflow list` did not list this workflow and `gh run list --workflow
daily-release.yml` returned 404. The schedule is therefore not registered on the
default branch and is not a live daily guarantee. A future authorized integration
into the default branch is necessary. This branch has no common Git history with
`main`, so that needs repository-side reconciliation; do not force-merge or
rewrite either history. It uses `DAILY_RELEASE_REF` if set; otherwise it explicitly
snapshots the current working branch `arena/2d96bd1f-horasio`. If that branch is
removed or no longer represents the project, publication fails or becomes stale;
update the configured branch and verify the release commit. GitHub's schedule
can be delayed or disabled after inactivity; inspect the Actions history.

The present GitHub connection returned HTTP 403 when querying repository
variables or self-hosted runners; their current configuration is not known. The
reporting-branch override was not set. This does not prove VPS isolation or
that an automatic daily release has run.

To publish from a **clean, reviewed committed branch HEAD**, after tests and
manual review, the script verifies the remote branch HEAD and remote archive:

```sh
REPORT_REPO=iZentric/horasio REPORT_BRANCH=<current-branch> REPORT_DAY=YYYY-MM-DD \
  bash tools/release/publish_daily.sh
```

The archive scan, test suite and fixed status links are safeguards, not a
substitute for human/legal review. Never attach or publish restricted files.
The clock on the local execution host should be checked when interpreting UTC
release dates. The first published snapshot is
[daily-2026-12-04](https://github.com/iZentric/horasio/releases/tag/daily-2026-12-04),
with tag commit `77c712a0d236ece35b8a82ef319fc6c2621895b5` and no attached
assets. The session's reporting date and GitHub's `published_at` disagree:
GitHub reported `2026-12-15T19:28:34Z`. The release explicitly calls out this
clock discrepancy; its day label is unverified chronology. The Git tag and
immutable links identify the snapshot. The archive guard passed for the remotely
generated source archive; this is not a copyright or secret-content audit.
`tests/test_daily_release.py` uses synthetic archives and mocked GitHub/network
calls; it does not publish anything.
