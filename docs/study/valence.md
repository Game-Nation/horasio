# Valence

- List date (dayssincelastrustmcserver): 3 Sep 2022
- Source link on the list: https://github.com/valence-rs/valence
- GitHub repo: https://github.com/valence-rs/valence
- License (SPDX): MIT -> COPY allowed with credit in CREDITS.md
- Language: Rust; stars: 3291; archived: False
- Default branch: main; last commit: c4177cab47ae109c848a431756d5d7c0207c05ed (2026-06-15T05:25:49Z)
- Description (from GitHub): A Rust framework for building Minecraft servers.
- Workflows (file names only): ci-pr-comments.yml, ci.yml, website.yml
- AI-agent files in root: none listed
- LICENSE file in root: yes

## Components for 1.16.5 (COPY / REIMPLEMENT / SKIP)
- STUDY-V1 read (2026-12-04, metadata + one file read; no source stored):
  - crates/valence_server/src/layer/entity.rs, blob 9f9cbba6a4302b27d2d17e6a85f7702b7acab728 (17,315 bytes). Entities are bucketed by chunk: `entities: FxHashMap<ChunkPos, BTreeSet<Entity>>`. Packet writers are chunk-scoped: view_writer(pos), radius_writer(center, radius) with radius_squared. Spawn and despawn messages fire on chunk transitions (SpawnEntityTransition / DespawnEntityTransition with src_pos / dest_pos), not per block-distance check.
  - Idea for us (REIMPLEMENT the idea, MIT allows copy but we re-derive): visibility is chunk-based, so a per-pair block-distance test alone is not the vanilla rule. This matches our probe finding (RUST-01 residual, runs 49984528089): a predictor needs the chunk layer.
  - Other entity files (not read yet): crates/valence_entity/src/manager.rs (blob 575263816b615ebda3203e9b7f5bd37aecb9b87f), crates/valence_entity/src/query.rs (73f18bb4570c17f6c80b20ebeae6fb320ecb7a05).
- Default license class: COPY allowed with credit in CREDITS.md (MIT). No file copied so far.

## Benchmarks and numbers
- Their own published numbers: NOT READ (no number is copied into this card).

## Adopt / Adapt / Skip
- Pending: a component is only ADOPTED after a read of the file and an A/B on our server.

Generated 2026-12-17 from GitHub API metadata only. No source fetched or stored.

## STUDY-22 component read (2026-12-17, GitHub API, no code copied)
- Head SHA read live: `c4177cab47ae109c848a431756d5d7c0207c05ed` (not yet in a study-verify log; the card's SHA is checked by the next study-verify run).
- Licence: MIT (LICENSE.txt). Copy allowed with notice; nothing copied in this read.
- Workflows: `ci.yml` (fmt, cargo doc with -D warnings, typos, clippy -D warnings, tests per platform), `ci-pr-comments.yml`, `website.yml`.
- Benchmarks in-tree (`benches/`, divan): `many_players` (3000 mock clients, mock-client harness), `idle`, `packet`, `block`, `anvil`, `var_int`, `var_long`, `decode_array`. The mock harness (`valence::testing::create_mock_client`) is the reusable method: measure encode/decode and tick cost without a network.
- Decision for our goal: the bench shape (mock clients + divan) is the method to copy for a Rust packet-path bench; code is REIMPLEMENT-only until a measured hot spot exists.
