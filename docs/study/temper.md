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
