# Track B area rules

- See root `AGENTS.md` and `.agents/skills/{protocol,world-format,mods,parity}/SKILL.md`.
- Feather is pinned Apache-2.0; confirm per-file license and provenance before
  reuse. Do not copy newer-version packet formats into the 1.16.5 implementation.
- Never enable replay on a live server; it does not execute Forge mods/plugins.
- Keep changes to the pinned overlay fail-closed on source mismatch; test both
  standalone and after application to upstream source, in debug and release.
- M1 requires an observed plain client loading real Anvil chunks. Build-only,
  synthetic and partial protocol checks are not M1.
