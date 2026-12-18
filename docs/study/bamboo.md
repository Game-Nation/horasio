# Bamboo

- List date (dayssincelastrustmcserver): 26 Jan 2022
- Source link on the list: https://github.com/macmv/bamboo
- GitHub repo: https://github.com/macmv/bamboo
- License (SPDX): MIT -> COPY allowed with credit in CREDITS.md
- Language: Rust; stars: 34; archived: False
- Default branch: main; last commit: aa48cff62a6fb4c941dbcdd7e5646cfc4c640487 (2023-10-16T00:19:31Z)
- Description (from GitHub): A safe, fast, and secure Minecraft server optimized for minigames. This is a mirror of the Gitlab repo: https://gitlab.com/macmv/bamboo
- Workflows (file names only): none listed
- AI-agent files in root: none listed
- LICENSE file in root: yes

## Components for 1.16.5 (COPY / REIMPLEMENT / SKIP)
- NOT READ yet for this card. Default for this license: COPY allowed with credit in CREDITS.md.

## Benchmarks and numbers
- Their own published numbers: NOT READ (no number is copied into this card).

## Adopt / Adapt / Skip
- Pending: a component is only ADOPTED after a read of the file and an A/B on our server.

Generated 2026-12-17 from GitHub API metadata only. No source fetched or stored.

## STUDY-22 component read (2026-12-17, GitHub API, no code copied)
- Head SHA read live: `aa48cff62a6fb4c941dbcdd7e5646cfc4c640487` (default branch `main`). Last push 2024-01-21: stale.
- Licence: MIT. Copy allowed with notice; nothing copied in this read.
- Workflows: none (no `.github/workflows` in the API result).
- Benchmark method (file names): `bb_server/benches/terrain.rs` and `bb_common/benches/chunk.rs`, `fast_math.rs` use criterion with `pprof` as the profiler (flamegraph output). Method idea: criterion + pprof per hot function, which is the pattern our patterns-bench lacks.
- Decision: method only (MIT, stale project). Not adopted.
