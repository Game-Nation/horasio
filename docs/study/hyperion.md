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
