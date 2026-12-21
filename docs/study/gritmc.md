# gritmc

- List date (dayssincelastrustmcserver): 23 Oct 2026
- Source link on the list: https://github.com/PointOfPressure/gritmc
- GitHub repo: https://github.com/PointOfPressure/gritmc
- License (SPDX): MIT -> COPY allowed with credit in CREDITS.md
- Language: Rust; stars: 0; archived: True
- Default branch: main; last commit: 8b46b49c3cac26c8b524d5f9c5d0e1d70a4023f8 (2026-10-25T14:19:53Z)
- Description (from GitHub): A vanilla-parity Minecraft Java server in Rust. Stopped; MIT, copy freely. See Pumpkin, SteelMC or Horizon.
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
- Head SHA read live: `8b46b49c3cac26c8b524d5f9c5d0e1d70a4023f8` (default branch `main`). Archived upstream (2026-10-25): read-only.
- Licence: MIT. Copy allowed with notice; nothing copied in this read.
- CI: `ci/` directory holds attribution and bench scripts (names only): `bench-attrib-run.sh` (two-phase attribution sweep that refuses to measure on a busy box), `bench-attrib-through.sh`, `bench-boot-controls.sh`, `bench-boot-onecore.sh`, `bench-arms-setup.sh`, and a dated attribution output file.
- Method idea: a two-phase sweep (setup, then measure only when the host is quiet) and per-arm controls. Reimplement the idea only if our owner-mods bench needs it.
- Decision: METHOD only. Not adopted.
