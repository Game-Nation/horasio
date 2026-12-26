# Rust MC census — 2026-12-27 (dayssincelastrustmcserver.com, fetched today)

Owner directive: every Rust MC server project on the census site goes through
docs/study/. Each name below was checked against docs/study/ contents — all
22 are already referenced there; counts are `grep -rls <name> docs/study/`.
Licences matter: MIT/Apache = code may be taken; AGPL/no-license = ideas only.

| project | last release | refs in docs/study | licence note |
|---|---|---|---|
| Calcite | 2026-12-06 | 9 | check licence before copying |
| BeichenMC | 2026-12-06 | 11 | check licence before copying |
| Soulshale | 2026-11-24 | 12 | check licence before copying |
| gritmc | 2026-10-23 | 9 | check licence before copying |
| Horizon | 2026-10-11 | 24 | check licence before copying |
| Infrarust | 2026-06-08 | 11 | AGPL — ideas only, no code |
| Coral | 2026-06-18 | 10 | check licence before copying |
| Temper | 2026-04-29 | 10 | check licence before copying |
| Spinel | 2025-11-01 | 9 | check licence before copying |
| Steel MC | 2025-10-15 | 3 | check licence before copying |
| PicoLimbo | 2025-05-13 | 15 | limbo-class, low relevance |
| KittyMC | 2025-03-28 | 7 | check licence before copying |
| Oxide | 2025-03-26 | 9 | latest alpha; proxy+server ideas |
| PKMC | 2025-01-20 | 6 | check licence before copying |
| FerrumC | 2024-09-08 | 13 | MIT — copyable; 2.5k stars, ECS, multithreaded, vanilla 1.21.8 world import |
| Pumpkin | 2024-07-30 | 19 | MIT — copyable |
| Hyperion | 2024-03-14 | 13 | check licence before copying |
| Cactus | 2023-01-05 | 9 | old |
| Valence | 2022-09-03 | 13 | MIT — framework-style |
| Bamboo | 2022-01-26 | 7 | old |
| MCHPRS | 2020-06-19 | 10 | GPL-class — verify before copying |
| Feather | 2019-08-31 | 10 | dead, ideas only |

Harvest ranking for our 1.16.5 goal (copy candidates first):
1. FerrumC (MIT) — ECS + world storage patterns; closest modern architecture.
2. Pumpkin (MIT) — chunk/lighting structures.
3. Valence (MIT) — packet/entity primitives.
4. Oxide — vanilla world save/load, proxy debug frame.
5. Hyperion/Calcite/Horizon — profile claims need licence check first.

Rule kept from owner 2026-12-26: attribution line goes into the kernel header
when code or an idea lands in native/kernels/*.
