# Spinel

- List date (dayssincelastrustmcserver): 1 Nov 2025
- Source link on the list: https://github.com/Spinel-MC/Spinel
- GitHub repo: https://github.com/Spinel-MC/Spinel
- License (SPDX): Apache-2.0 -> COPY allowed with credit in CREDITS.md
- Language: Rust; stars: 15; archived: False
- Default branch: master; last commit: c0b718cae1ac9c0f47626b68af2f328986f81ca0 (2026-08-21T20:57:51Z)
- Description (from GitHub): Rust framework for building custom Minecraft servers.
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
- Head SHA read live: `c0b718cae1ac9c0f47626b68af2f328986f81ca0` (default branch `master`).
- Licence: Apache-2.0. Copy allowed with notice; nothing copied in this read.
- Workflows: none (no `.github` directory in the repo, API returns 404).
- Perf-relevant code (file names): `spinel-server/src/entity/pathfinding/perfect/` (planner), `spinel-network/src/types/`, `spinel-registry/src/data_components/`.
- Benchmarks: none found in the tree; no published numbers read.
- Decision: no CI method to adopt; pathfinding planner is a candidate only if an entity-AI hot spot is measured. Not adopted.
