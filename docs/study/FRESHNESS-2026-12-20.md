# Minecraft-Rust freshness, 2026-12-20

Source: GitHub REST API `repos/<owner>/<repo>` (pushed_at, archived, license.spdx_id), read 2026-12-20 from this sandbox. Licence values are GitHub's detection, not a legal review. NOASSERTION or none = reimplement the idea only.

| Project | Last push | Archived | Licence (GitHub) | Stars | Use for us |
|---|---|---|---|---|---|
| Calcite | 2026-12-19 | no | AGPL-3.0 | 75 | idea only |
| BeichenMC | 2026-12-20 | no | MIT | 16 | copy with notice allowed |
| gritmc | 2026-10-25 | yes | MIT | 0 | archived, skip |
| Coral | 2026-12-19 | no | NOASSERTION | 54 | idea only |
| PicoLimbo | 2026-12-18 | no | MIT | 585 | copy with notice allowed |
| KittyMC | 2025-05-14 | no | none | 18 | idea only, stale |
| PKMC | 2025-06-19 | no | MIT | 44 | copy with notice allowed, stale |
| FerrumC (ferrumc-rs) | 2026-11-04 | no | MIT | 2480 | copy with notice allowed |
| Hyperion | 2026-10-29 | no | Apache-2.0 | 1098 | copy with notice allowed |
| CactusMC | 2026-10-31 | no | MPL-2.0 | 5 | idea only |
| Valence | 2026-06-15 | no | MIT | 3290 | copy with notice allowed |
| Bamboo | 2024-01-21 | no | MIT | 34 | stale |
| MCHPRS | 2026-12-17 | no | MIT | 2357 | copy with notice allowed |
| Feather | 2024-04-12 | no | Apache-2.0 | 2697 | stale |
| Spinel | 2026-09-04 | no | Apache-2.0 | 16 | copy with notice allowed |
| dayssincelastrustmcserver | 2026-12-08 | no | GPL-3.0 | 136 | catalogue only |
| iZentric/ForgeRust | 2026-11-27 | no | NOASSERTION | 0 | All Rights Reserved; architecture idea only |
| iZentric/RustForgeX | not found (404 from sandbox) | - | - | - | unverified |

Not checked here: Pumpkin (pumpkinmc.org), Temper, Infrarust, SteelMC, Horizon, Oxide, Soulshale, Horizon (site-only). Those need their own repo lookups.
Notes: Hyperion appears under the org hyperion-mc in the API; the study list had andrewgazelka. Redirect followed.

## Second pass (same day, same method)

| Project | Repo checked | Last push | Archived | Licence | Stars | Use for us |
|---|---|---|---|---|---|---|
| Pumpkin | Pumpkin-MC/Pumpkin | 2026-12-20 | no | GPL-3.0 | 13347 | idea only (GPL), most active |
| Infrarust | shadowner/Infrarust | 2026-11-26 | no | AGPL-3.0 | 250 | idea only (AGPL) |
| Temper | temper-mc/temper | 2026-11-13 | no | GPL-3.0 | 119 | idea only (GPL) |
| SteelMC | not found under 3 guessed names | - | - | - | - | unverified; site link is the only source |
| Horizon | playhorizon/horizon not found | - | - | - | - | unverified |
| Oxide | thetxt/oxide not found | - | - | - | - | unverified (site link git.thetxt.io, not GitHub) |
| RustForgeX | not found by search | - | - | - | - | unverified |

Summary: checked by API: 17 (first pass) + 3 (second pass) = 20 repos. Unverified: SteelMC, Horizon, Oxide, RustForgeX, Soulshale (not checked). Most active by push date: Pumpkin (today), BeichenMC (today), Calcite and Coral (2026-12-19).

## Third pass (names found by web search, then GitHub API)

| Project | Repo | Last push | Archived | Licence | Stars | Use for us |
|---|---|---|---|---|---|---|
| SteelMC | Steel-Foundation/SteelMC | 2026-12-20 | no | AGPL-3.0 | 1045 | idea only (AGPL). README: no Forge/Bukkit compatibility |
| Horizon (game) | horizon-rust/horizon | 2026-12-20 | no | NOASSERTION | 15428 | idea only; Minecraft 26.3 client, not 1.16.5 |
| Horizon server | horizon-rust/horizon-server | 2026-10-29 | no | MIT | 14 | copy with notice allowed; no mods (Horizon mod SDK only) |
| Oxide | T-x-T/oxide (mirror; primary git.thetxt.io) | 2026-12-19 | no | GPL-3.0 | 80 | idea only (GPL); alpha, no packet compression |

Still unverified: RustForgeX (not found), Soulshale (not checked). Horizon and SteelMC both target modern Minecraft (26.x), so their code does not apply to 1.16.5 directly.

## Fourth pass (last two open names)

| Project | Repo | Last push | Archived | Licence | Stars | Use for us |
|---|---|---|---|---|---|---|
| RustForgeX | JLSkyzer/RustForgeX | 2026-12-11 | no | Apache-2.0 | 0 | COPY-OK with NOTICE (Apache 4d). Target is Forge 1.20.1 (Java 17), not 1.16.5. Its design is the same as ours: Java by default, native only where the transform is proven equivalent, /rfx status. Read its ADRs first |
| Soulshale | soulshale/soulshale (also hthoene/soulshale) | 2026-12-18 | no | Apache-2.0 | 1 | COPY-OK with NOTICE. Targets MC 26.4, not 1.16.5. Has an Open Bukkit Layer (C interface, beta) for Paper/Spigot plugins: an idea to study for our 14 plugins |

All 22 projects from the dayssincelastrustmcserver timeline now have a checked repo or a checked site, or are explicitly marked "idea only" above. Status: no open names left in the study list.
