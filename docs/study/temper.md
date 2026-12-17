# Temper

- Repo: https://github.com/temper-mc/temper
- License: GPL-3.0 (GitHub API)
- Last commit / push: 2026-11-13T14:28:00Z
- What it is: Rust server with ECS (bevy_ecs). Entity tracking lives in game_systems/background.
- Components: READ: src/game_systems/src/background/src/entity_tracking.rs (2,574 bytes via gh api contents). Rule: each tick, each player keeps a tracked set; an entity is tracked iff its chunk is in the player's loaded chunk set (chunk-set membership, NOT a distance range). Adds go to to_track, removes to to_untrack (diff-based sync). Player entities also need a running StreamWriter. Not vanilla's rule: cannot be ported as parity. GPL-3.0 and no license in our repo: no code copied; the diff-based to_track/to_untrack idea is design-only.
- Rule: no code is copied from a card without a compatible license in our repo (our repo has no LICENSE file yet).

## Decision
DESIGN-ONLY: ideas may be studied; no code copied.

Updated 2026-12-04 from GitHub API metadata and one file read where stated.

## STUDY-22 component read (2026-12-17, GitHub API, no code copied)
- Head SHA read live: `32a441b5ef59170d1384004cdcbd1f12e590e6ca` (default branch `dev`).
- Licence: GPL-3.0. REIMPLEMENT only.
- Workflows: `rust.yml` (fmt, `cargo clippy --all-targets -- -D warnings`, cargo-audit, JDK installed for a Java-side check), `nightly.yml`, `release.yml`, `test-results.yml`.
- Benchmarks in-tree: `src/adapters/anvil/benches/anvil.rs`, `scripts/compression_bencher.py` (compression sweep script) with sample region files under `.etc/benches/`.
- Method idea: a compression-level sweep script over real region files before choosing a codec setting. Reimplement only.
- Decision: REIMPLEMENT (GPL-3.0). Not adopted.
