# Caveman (vendored)

Source: https://github.com/JuliusBrussee/caveman (Apache-2.0, Copyright 2026 Julius Brussee).
Fetched 2026-12-21 from the default branch, shallow clone.

- `skills/` : full upstream skill tree, copied unchanged (all SKILL.md, references, scripts, registries).
- `.agents/skills/<name>/SKILL.md` : each upstream SKILL.md, copied unchanged, so agent hosts that read `.agents/skills` load them.
- `LICENSE`, `NOTICE` : upstream licence and notice (Apache-2.0).
- Not vendored: the Go/TypeScript runtime (engine, proxy, mcp, mem, shrink, browse, extension, packages), about 43 MB. It is not needed for the Minecraft server work and is available upstream.

Local install check (sandbox, 2026-12-21): `npm install @caveman-ai/cli` works; binaries `caveman` and `cave` appear in node_modules/.bin.
