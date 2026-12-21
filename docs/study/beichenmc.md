# BeichenMC

- List date (dayssincelastrustmcserver): 6 Dec 2026
- Source link on the list: https://github.com/beichenmc/beichenmc
- GitHub repo: https://github.com/beichenmc/beichenmc
- License (SPDX): MIT -> COPY allowed with credit in CREDITS.md
- Language: Rust; stars: 13; archived: False
- Default branch: main; last commit: fece1b702967d91762f64001a6cf20a2644d339e (2026-12-16T10:56:16Z)
- Description (from GitHub): A fast, MIT-licensed Minecraft: Java Edition 26.4 server built from scratch in Rust — with native datapacks, Paper plugin compatibility, and 27 free WebAssembly plugins.
- Workflows (file names only): ci.yml, release-windows.yml
- AI-agent files in root: AGENTS.md
- LICENSE file in root: yes

## Components for 1.16.5 (COPY / REIMPLEMENT / SKIP)
- NOT READ yet for this card. Default for this license: COPY allowed with credit in CREDITS.md.

## Benchmarks and numbers
- Their own published numbers: NOT READ (no number is copied into this card).

## Adopt / Adapt / Skip
- Pending: a component is only ADOPTED after a read of the file and an A/B on our server.

Generated 2026-12-17 from GitHub API metadata only. No source fetched or stored.

## STUDY-22 component read (2026-12-17, GitHub API, no code copied)
- Head SHA read live: `2e304c920fb93d081a6d57d539254c86e53bede3` (default branch `main`).
- Licence: MIT. Copy allowed with notice; nothing copied in this read.
- Workflows: `ci.yml`, `release-windows.yml`.
- Perf-relevant files (names only): `crates/beichen-commands/src/registrars/admin/profiler_cmds.rs`, `crates/beichen-state/src/profiler.rs`, `crates/beichen-via/examples/bench_via.rs` (protocol bench example), `crates/beichen-menu/examples/item_component_bench.rs`.
- Decision: method only (profiler command shape and per-subsystem bench examples). Not adopted.
