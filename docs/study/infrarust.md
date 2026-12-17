# Infrarust

- Repo: https://github.com/Shadowner/Infrarust
- License: AGPL-3.0 (core); plugins may be any license per site
- Last commit / push: 2026-11-26T17:44:38Z
- What it is: Reverse proxy in Rust (domain routing, passthrough/offline modes). Not a game server; no tick or tracking code.
- Components: Metadata only. Components NOT READ. Proxy role does not match RUST-01.
- Rule: no code is copied from a card without a compatible license in our repo (our repo has no LICENSE file yet).

## Decision
DESIGN-ONLY: ideas may be studied; no code copied.

Updated 2026-12-04 from GitHub API metadata and one file read where stated.

## STUDY-22 component read (2026-12-17, GitHub API, no code copied)
- Head SHA read live: `7aa83ad410b8064ff1b12b61402fa887d035496a` (default branch `main`).
- Licence: AGPL-3.0. REIMPLEMENT only; AGPL means no copy into a non-AGPL project. Read for method only.
- Workflows: `pr-checks.yml` (cargo-deny advisories, format check, admin frontend build, clippy, test matrix by suite), `latest-build.yml`, `release.yml`, `docker-build.yml`, `docs.yml`.
- Benchmarks in-tree (file names): `crates/infrarust-core/benches/` (codec_chain, event_contention, event_dispatch, intercepted_pipeline, shared/filters), plus a performance issue template.
- Method idea: benchmark the codec chain and the event dispatch separately from the pipeline, so a regression is attributed. Reimplement only.
- Decision: REIMPLEMENT (AGPL-3.0). Not adopted.
