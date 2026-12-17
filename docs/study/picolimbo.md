# PicoLimbo

- List date (dayssincelastrustmcserver): 13 May 2025
- Source link on the list: https://github.com/Quozul/PicoLimbo
- GitHub repo: https://github.com/Quozul/PicoLimbo
- License (SPDX): MIT -> COPY allowed with credit in CREDITS.md
- Language: Rust; stars: 583; archived: False
- Default branch: master; last commit: bb1f468689b88b15e83c7f18eb678c1beabfb0f4 (2026-12-16T18:27:23Z)
- Description (from GitHub): A lightweight Minecraft server written from scratch in Rust supporting Minecraft versions from 1.7.2 up to 26.3.
- Workflows (file names only): ci.yml, deploy-docs.yml, release.yml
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
- Head SHA read live: `bb1f468689b88b15e83c7f18eb678c1beabfb0f4` (default branch `master`).
- Licence: MIT. Copy allowed with notice; nothing copied in this read.
- Workflows: `ci.yml` (cargo test, clippy `-D warnings`, fmt check), `deploy-docs.yml`, `release.yml`.
- Benchmark method (`docs/about/benchmarks.md`, their own claims, not verified here): SoulFire MC load client with 1,000 idle bots, join delay 10–30 s, JVM client flags ZGC generational; claims under 11 MB RAM for 1,000 idle players on a limbo server. Not comparable to our Forge+Bukkit server (limbo does no gameplay).
- Useful method: a staggered bot join with a join delay range, as our bot harness already does; reuse the idea only.
- Decision: COPY-OK (MIT) for code, but no code adopted; method only.
