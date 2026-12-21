# Pumpkin

- Repo: https://github.com/Pumpkin-MC/Pumpkin
- License: GPL-3.0 (GitHub API)
- Last commit / push: 2026-12-17T04:05:25Z
- What it is: Rust server, single executable, Java and Bedrock players, early Bukkit/Paper plugins via PatchBukkit. Site claims about memory (about 100 MB) are unverified.
- Components: Metadata and file list only (no tracker file identified in the grep). Components NOT READ. The site's memory and startup numbers are not measured here.
- Rule: no code is copied from a card without a compatible license in our repo (our repo has no LICENSE file yet).

## Decision
DESIGN-ONLY: ideas may be studied; no code copied.

Updated 2026-12-04 from GitHub API metadata and one file read where stated.

## STUDY-22 component read (2026-12-17, GitHub API, no code copied)
- Head SHA read live: `b8f6b5d99ff8931528e5368d05941a33293852dd` (default branch `master`).
- Licence: GPL-3.0. REIMPLEMENT only: read for method, write our own code, copy nothing.
- Workflows: `rust.yml` (plan affected packages, `cargo fmt --check`, clippy per affected package, `cargo clippy --release --all-targets --all-features`, WIT validation), `nightly.yml`, `cargo-deny.yml`, `gametest-cli.yml`, `docker.yml`, `release.yml`, `nix.yml`, `sync-wit.yml`, `typos.yml`.
- Measurement tools in-tree (file names only): `crates/pumpkin-core/src/server/perf_profiler.rs`, `crates/pumpkin-core/src/command/commands/perf.rs` (in-server perf command), `crates/pumpkin-data/benches/` (has_random_ticks, recipe_matching), `crates/pumpkin-nbt/benches/nbt.rs`.
- Method idea for us (reimplement only): an in-server perf command plus per-package benches so each change is measured on the package it touched.
- Decision: REIMPLEMENT (GPL-3.0). Not adopted; no number from their repo used.
