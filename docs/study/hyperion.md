# Hyperion

- List date (dayssincelastrustmcserver): 14 Mar 2024
- Source link on the list: https://github.com/andrewgazelka/hyperion
- GitHub repo: https://github.com/andrewgazelka/hyperion
- License (SPDX): Apache-2.0 -> COPY allowed with credit in CREDITS.md
- Language: Rust; stars: 1097; archived: False
- Default branch: main; last commit: 85abe336514e507b72a38e351b5df5a641a4bf30 (2026-08-03T08:01:47Z)
- Description (from GitHub): Minecraft game engine for massive custom events
- Workflows (file names only): bench.yml, ci.yml, conventional.yml, deploy.yml
- AI-agent files in root: CLAUDE.md
- LICENSE file in root: yes

## Components for 1.16.5 (COPY / REIMPLEMENT / SKIP)
- STUDY-H1 partial read (2026-12-04, one file read; no source stored):
  - crates/hyperion/src/egress/sync_entity_state.rs, blob 7a00de6a1f709b7d6d64646516c2de7a29602584 (32,768 bytes). Keeps every observer's view of an entity up to date. Uses track_previous per component to send only changes; positions are delta-encoded i16 (encode_delta(from, to)); projectile velocity is broadcast separately.
  - Visibility distance is NOT in this file. Next read: crates/hyperion/src/egress/sync_chunks.rs (blob ea3ff1b52c8ee5358c784c153c5796a4d1bf5e58), to see whether chunk loading gates entity sync.
  - Idea to test on our side: send changed entities only, with i16 position deltas. Needs an A/B on our server before any claim.
- Default license class: COPY allowed with credit in CREDITS.md (Apache-2.0). No file copied so far.

## Benchmarks and numbers
- Their own published numbers: NOT READ (no number is copied into this card).

## Adopt / Adapt / Skip
- Pending: a component is only ADOPTED after a read of the file and an A/B on our server.

Generated 2026-12-17 from GitHub API metadata only. No source fetched or stored.

## STUDY-22 component read (2026-12-17, GitHub API, no code copied)
- Head SHA read live: `85abe336514e507b72a38e351b5df5a641a4bf30` (study-verify run 50099716315 table).
- Licence: Apache-2.0. Copy only with notice; nothing copied in this read.
- Workflows: `bench.yml` (workflow_dispatch only; export job builds a baseline with `cargo export`, compare job runs it on another runner; RUSTFLAGS use `-Ctarget-cpu=x86-64-v3` so baseline binaries do not SIGILL on mixed runners), `ci.yml`, `conventional.yml`, `deploy.yml`. CI triggers were disabled by the maintainers in the file header (signal-to-noise reasons).
- Architecture (README, reimplement idea only): proxy layer for ingress/egress and multicast; game engine ticks in one core; BVH region multicast (`crates/bvh-region`, has its own benches).
- Their own published numbers (README table, their machine, not verified here): tick 0.24 ms at 1 player, 1.42 ms at 5,000 players. Not comparable to our server (different engine, no Forge/Bukkit). Not used as evidence.
- Decision for our goal: REIMPLEMENT the per-region multicast idea only if our packet path measures a hot spot; no code adopted.
