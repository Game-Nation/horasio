# MCHPRS

- List date (dayssincelastrustmcserver): 19 Jun 2020
- Source link on the list: https://github.com/MCHPR/MCHPRS
- GitHub repo: https://github.com/MCHPR/MCHPRS
- License (SPDX): MIT -> COPY allowed with credit in CREDITS.md
- Language: Rust; stars: 2353; archived: False
- Default branch: master; last commit: 956202b484ba36ab7a5b9133c7f0c9960b678361 (2026-11-23T23:17:30Z)
- Description (from GitHub): A multithreaded Minecraft server built for redstone.
- Workflows (file names only): build.yml, ci.yml, docker.yml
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
- Head SHA read live: `956202b484ba36ab7a5b9133c7f0c9960b678361` (default branch `master`).
- Licence: MIT. Copy allowed with notice; nothing copied in this read.
- Workflows: `ci.yml` (cargo fmt --check, `cargo clippy --workspace --all-features --all-targets`, tests), `build.yml`, `docker.yml`.
- Perf-relevant code: `crates/core/src/profile.rs` is a player-profile type (UUID lookup), not a profiler; no benchmark directory read.
- Decision: CI method only; redstone-specific engine, not a Forge or Bukkit hybrid. Not adopted.
