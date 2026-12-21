# Calcite

- List date (dayssincelastrustmcserver): 6 Dec 2026
- Source link on the list: https://github.com/tinuxongit/calcite
- GitHub repo: https://github.com/tinuxongit/calcite
- License (SPDX): AGPL-3.0 -> REIMPLEMENT only (write the idea; do not copy code)
- Language: Rust; stars: 72; archived: False
- Default branch: main; last commit: 5dd27bb8187bd4495c6b1a64ef6d08142254d2bc (2026-12-13T18:30:02Z)
- Description (from GitHub): A Minecraft: Java Edition server rewritten from scratch, bug for bug.
- Workflows (file names only): none listed
- AI-agent files in root: none listed
- LICENSE file in root: yes

## Components for 1.16.5 (COPY / REIMPLEMENT / SKIP)
- NOT READ yet for this card. Default for this license: REIMPLEMENT only (write the idea; do not copy code).

## Benchmarks and numbers
- Their own published numbers: NOT READ (no number is copied into this card).

## Adopt / Adapt / Skip
- Pending: a component is only ADOPTED after a read of the file and an A/B on our server.

Generated 2026-12-17 from GitHub API metadata only. No source fetched or stored.

## STUDY-22 component read (2026-12-17, GitHub API, no code copied)
- Head SHA read live: `5dd27bb8187bd4495c6b1a64ef6d08142254d2bc` (default branch `main`).
- Licence: AGPL-3.0. REIMPLEMENT only (idea, not code).
- Workflows: none (no `.github/workflows` returned by the API).
- Perf-relevant files (names only): `crates/server/src/game/perf_report.rs`, `crates/server/src/game/commands/perf.rs` (an in-server perf report command), `crates/server/src/game/profile_cache.rs`.
- Decision: REIMPLEMENT (AGPL-3.0). The in-server perf report idea matches the one noted for Pumpkin. Not adopted.
