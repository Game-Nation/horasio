# STUDY-22 card: Spinel (Spinel-MC/Spinel)

Read via GitHub API on 2026-12-21 (read only, no clone build, no run).

- Repo: https://github.com/Spinel-MC/Spinel, default branch `master`, language Rust
- Last commit read: `c0b718ca` (2026-08-21, "Restore private file ignore rules");
  repo pushed_at 2026-09-04. Not archived. 16 stars.
- Licence: Apache-2.0 (LICENSE file = Apache 2.0 text). NOTICE: "Copyright 2025 Vaprant".
  Apache-2.0 allows copying with notice kept; not copied in this card.
- Target version: README badge says 1.21.11. Not 1.16.5, not Forge, not Bukkit.
- Layout: Cargo workspace with spinel, spinel-client, -core, -events, -macros,
  -nbt, -network, -registry, -server, -utils, test_client, test_server.
- CI: no `.github/workflows` directory (API 404). No workflow, runner, bench or
  parity suite to inspect.
- Public statements: README says "early development", features are a module
  system, event system and networking system. No performance numbers or claims.
- Relevance to OxiHybrid: low. It is a standalone Rust server framework for a
  different version and loader. The packet/NBT crates are the only possibly
  reusable code, and only after a version and parity check.
- DECISION: REIMPLEMENT ideas only (event-system layout). No code copied.
  No performance claim.
