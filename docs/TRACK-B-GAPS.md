# Track B: Feather gaps (experimental, not production-ready)

All changes below are **NOT TESTED**, per the current instruction to test at the end.

| Priority | Gap | State |
|---|---|---|
| P0 | Feather start, 1.16.5 join, walk, real Anvil chunk loading | Upstream capability claim only; our build and M1 not verified. Never open live worlds. |
| P0 | Original Forge 36.2.42 client, registries, IDs, mod list and custom packets | Opt-in strict login-plugin transcript replay integrated into pinned Feather source; no capture available, no client run, no proof of join. Does not implement registry remapping. |
| P0 | Mod logic, vehicles, weapons, item use | Not implemented. Login replay does not run mods. |
| P0 | 14 Bukkit plugins | Not implemented; JVM/Bukkit compatibility bridge and actual API surface remain to be designed. |
| P1 | Performance and resource consumption | No process measurements for Track B; no comparative claim. |
| P1 | Dependencies | Original lockfile retained for initial reproducibility. Dependency/security updates and license audit still needed. |

Forge transcript path `OXI_FORGE_REPLAY` is opt-in and should point to a private
local JSON array of `{message_id, channel, request, response}`, where each byte
field is an integer array. Each response is checked exactly; unknown, timed-out,
missing or differing exchanges fail closed. Session-specific data may make
replay invalid. Do not commit transcripts, tokens, client jars or player data.
Vanilla clients do not enter this path. This is an isolated research tool, not a
Forge implementation and not a basis for relaxing authentication.
