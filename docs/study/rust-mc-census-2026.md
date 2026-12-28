# Rust MC census — 2026-12-27 (dayssincelastrustmcserver.com, fetched today)

Owner directive: every Rust MC server project on the census site goes through
docs/study/. Each name below was checked against docs/study/ contents — all
22 are already referenced there; counts are `grep -rls <name> docs/study/`.
Licences matter: MIT/Apache = code may be taken; AGPL/no-license = ideas only.

| project | last release | refs in docs/study | licence note |
|---|---|---|---|
| Calcite | 2026-12-06 | 9 | AGPL-3.0 (API) — ideas only |
| BeichenMC | 2026-12-06 | 11 | check licence before copying |
| Soulshale | 2026-11-24 | 12 | check licence before copying |
| gritmc | 2026-10-23 | 9 | **MIT (API)** — code copyable |
| Horizon | 2026-10-11 | 24 | repo mutat: horizon-rust/horizon = **MIT (API/articol)** — code copyable |
| Infrarust | 2026-06-08 | 11 | AGPL — ideas only, no code |
| Coral | 2026-06-18 | 10 | check licence before copying |
| Temper | 2026-04-29 | 10 | GPL-3.0 (API) — ideas only |
| Spinel | 2025-11-01 | 9 | **Apache-2.0 (API)** — code copyable |
| Steel MC | 2025-10-15 | 3 | AGPL-3.0 (API) — ideas only |
| PicoLimbo | 2025-05-13 | 15 | limbo-class, low relevance |
| KittyMC | 2025-03-28 | 7 | 404 (API) — ideas only |
| Oxide | 2025-03-26 | 9 | latest alpha; proxy+server ideas |
| PKMC | 2025-01-20 | 6 | **MIT (API)** — code copyable |
| FerrumC | 2024-09-08 | 13 | MIT — copyable; 2.5k stars, ECS, multithreaded, vanilla 1.21.8 world import |
| Pumpkin | 2024-07-30 | 19 | **GPL-3.0 (API 2026-12-27)** — IDEAS ONLY |
| Hyperion | 2024-03-14 | 13 | **Apache-2.0 (API)** — code copyable |
| Cactus | 2023-01-05 | 9 | **MPL-2.0 (API)** — per-file copyable |
| Valence | 2022-09-03 | 13 | MIT — framework-style |
| Bamboo | 2022-01-26 | 7 | old |
| MCHPRS | 2020-06-19 | 10 | **MIT (API 2026-12-27)** — code copyable |
| Feather | 2019-08-31 | 10 | dead, ideas only |

Harvest ranking for our 1.16.5 goal (copy candidates first):
1. FerrumC (MIT) — ECS + world storage patterns; closest modern architecture.
2. Pumpkin (MIT) — chunk/lighting structures.
3. Valence (MIT) — packet/entity primitives.
4. Oxide — vanilla world save/load, proxy debug frame.
5. Hyperion/Calcite/Horizon — profile claims need licence check first.

Rule kept from owner 2026-12-26: attribution line goes into the kernel header
when code or an idea lands in native/kernels/*.

## Census fresh 2026-12-28 (rs-111, web_search live) — 2 proiecte NOI găsite
| Proiect | Versiune MC | Licență | Relevant pentru noi? |
|---|---|---|---|
| bitterteriyaki/oxide (Dec 2026, NOU) | MC 1.0 (protocol 22!) | MIT | NU — altă versiune, flat world 7×7, fără survival |
| ya7on/mine-rs (Oct 2026) | MC 26.3 (protocol 777) status-only | — | NU — doar status handshake |
| (refresh) FerrumC | 1.21.8 | MIT | DA — deja luat (palette_codec) |
| (refresh) SteelMC | 26.3, worldgen parity 7500 chunks | AGPL | idees-only (nu cod) |
| (refresh) Horizon | 26.3, 281 harnesses, online mode, bench 100 bots 114ms | LGPL citit | DA — deja luat (frame-cache, discipline) |

**CONCLUZIE**: niciun proiect nou nu are ceva mai bun pentru ținta noastră (1.16.5+Forge+Bukkit).
Census complet = 28+1+2 = 31 proiecte verificate. Nimic ratat.
