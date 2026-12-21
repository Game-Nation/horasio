# Soulshale

- Repo: https://github.com/hthoene/soulshale
- License: Apache-2.0 (GitHub API; site also says Apache 2.0)
- Last commit / push: 2026-12-17T06:11:40Z
- What it is: Site: Rust server with native/WASM plugins; Spigot/Paper plugins via Open Bukkit Layer (beta). Site benchmarks (Ryzen 5 5560U, 4 cores, 8 GiB; runs 2026-12-08..12) are self-reported and not verified here.
- Components: Read metadata and file list only (crates/soulshale-command-exec/src/tracker.rs exists; not read). Components NOT READ.
- Rule: no code is copied from a card without a compatible license in our repo (our repo has no LICENSE file yet).

## Decision
DESIGN-ONLY: ideas may be studied; no code copied.

Updated 2026-12-04 from GitHub API metadata and one file read where stated.

## STUDY-22 component read (2026-12-17, GitHub API, no code copied)
- Head SHA read live: `1f4a9efc40c153bf6ff74182fded982e12a1d900` (default branch `main`). Last push 2026-12-17.
- Licence: Apache-2.0. Copy allowed with notice; nothing copied in this read.
- Workflows: `ci.yml`, `docker.yml`, `nightly.yml`, `release.yml`, `release-retry.yml`, `windows-plugins.yml`.
- Benchmarks (`benchmarks/`): nightly `cargo xtask bench` generates the README and `results/latest.json`. Fixed hardware: a cgroup pinned to 4 CPUs with a 400% quota and 8 GiB limit; a separate 1 CPU / 1 GiB "weak" scenario; host load per CPU recorded and runs above 1.0 marked unreliable; regression alerts only beyond a noise threshold (median of last 3 runs); bots from `tools/loadbot` (headless, no rendering).
- Their own published claim (not verified here): on 4,000 animals in force-loaded chunks, balanced profile MSPT p95 31.28 → 8.81 ms against their Vanilla comparison.
- Decision: METHOD adopted as the template for our bench (fixed cgroup, unreliable-run marking, noise threshold). Code: not copied (a Rust server, not a Forge host).
