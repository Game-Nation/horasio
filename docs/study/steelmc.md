# SteelMC

- Repo: NOT FOUND
- License: Not found (no GitHub repo on the site; GitHub search returned none)
- Last commit / push: -
- What it is: Site: 'Steel', still in development; vanilla parity and performance aims. No repo link on the page.
- Components: No source. SKIP stays until a repo link is published.
- Rule: no code is copied from a card without a compatible license in our repo (our repo has no LICENSE file yet).

## Decision
SKIP: no source repo.

Updated 2026-12-04 from GitHub API metadata and one file read where stated.

## STUDY-22 component read (2026-12-17, GitHub API, no code copied)
- Head SHA read live: `690c7c98681f82d1c5f5292364b970c221a4085f` (default branch `master`).
- Licence: AGPL-3.0. REIMPLEMENT only.
- Workflows: `test.yml` (`cargo test --workspace --verbose`), `lint.yml`, `docs.yml`, `release.yml`, `docker-build.yml`, `live_forever.yml`, `flint.yml` and `flint-comment.yml` (review bot), approval and PR-tag workflows.
- Benchmarks and perf tooling in-tree (file names): `steel-core/benches/entity_tick.rs`, `chunk_sender.rs`, `worldgen.rs`; in-server perf command `steel-core/src/command/builtins/perf.rs`, `steel-core/src/server/perf.rs`, benchmark support `steel-core/src/entity/manager/benchmark_support.rs`.
- Method idea: an entity-tick benchmark that reuses the server's own entity manager (benchmark_support) instead of a synthetic loop. Reimplement only.
- Decision: REIMPLEMENT (AGPL-3.0). Not adopted.
