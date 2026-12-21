# Headroom (vendored skill and docs)

Source: https://github.com/headroomlabs-ai/headroom (Apache-2.0, Headroom Contributors).
Fetched 2026-12-21, shallow clone, files copied unchanged.

- `skills/headroom/SKILL.md` and `plugin/` : skill and plugin manifest, unchanged.
- `.agents/skills/headroom/SKILL.md` : same skill file, so agent hosts that read `.agents/skills` load it.
- `llms.txt` : upstream index for LLM readers.
- `LICENSE`, `NOTICE` : upstream licence (Apache-2.0) and notice.
- Not vendored: the Python/Rust library and models (about 122 MB). It is installed from PyPI (`headroom-ai`) only if someone needs it at runtime.
