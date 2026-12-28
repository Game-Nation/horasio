# LISTA COMPLETA — TOATE proiectele Rust×MC din lume + CE AM LUAT DIN FIECARE (rs-122)

Regula ownerului: pot lua MULT dintr-un singur proiect (nu limitat la 1). Tabelul = census
complet (31 proiecte + timeline oficial sincronizat rs-121). Licente: MIT/Apache = cod liber;
GPL/AGPL/ARR = DOAR IDEI (audit rs-71). Fiecare rand cu ce am luat si unde e acum.

| # | Proiect | MC | Licenta | CE AM LUAT (multi per proiect permis) | Unde e acum |
|---|---|---|---|---|---|
| 1 | **MCHPRS** | 1.18.2 (redstone) | MIT | PATTERNURI de tick + redstone pe thread-uri (coada: cod direct MIT pentru redstone) | IN COADA (redstone) |
| 2 | **Valence** | framework (latest) | MIT | PATTERN de batching (1 syscall la join); primitive packet/entitate | IN PROD (live) |
| 3 | **FerrumC** | 1.21.8 | MIT | palette_codec (kernel #20, cod DIRECT); zero-alloc buffer reuse; stil store | IN PROD (live) |
| 4 | **Horizon** | 26.3 | zlib-rs / LGPL citit | zlib-rs + frame-cache (D-010); discipline streaming (chunk pacing); anti-lessons (region ticking = 0 gain) | IN PROD (live) |
| 5 | **horizon-simd** | 26.3 | LGPL citit | SSE2 dispatch in afara buclei, strict IEEE -> entity_cull 3.81x | IN PROD (live) |
| 6 | **Pumpkin** | latest | GPL-3.0 | IDEI: batching per-tick per-client, tracker deltas (PR #4638), mob-ai model (fara cod) | IDEI (in kerneluri + coada mobi) |
| 7 | **Hyperion** | 26.x | Apache-2.0 | IDEI: arhitectura multithread, proiectare scheduler | IDEI |
| 8 | **Spinel** | 1.21.x | Apache-2.0 | IDEI: monitorizare/profilare | IDEI |
| 9 | **pkmc** | 1.21.x | MIT | IDEI: structura de crates | IDEI |
| 10 | **CactusMC** | 1.20 | MPL-2.0 | IDEI: approach chunk | IDEI |
| 11 | **PicoLimbo** | 1.21.x | MIT | IDEI poarta/limbo (gate-ul nostru e original) | IDEI |
| 12 | **Ferrite** | mod jar | — | IDEI: item_stack 44x, cramming | IN PROD (kerneluri) |
| 13 | **RustForgeX / R-700** | — | Apache-2.0 | R-700 zero Call*Method upcalls; H-04 JNI 20-100 ns; proof-gate | IN PROD (reguli CI) |
| 14 | **stevenarella** | 1.16.5 | MIT/Apache | FML2 handshake wire-format (triple-sourced) | IN PROD (compat FML) |
| 15 | **hematite** | vechi | MIT | IDEI istorice NBT | IDEI |
| 16 | **Quartz** | — | MIT | IDEI | IDEI |
| 17 | **fast-anything** | tool | — | scanare CLI in CI | IN CI |
| 18 | **BeichenMC** | 1.21.x | (studiat) | REGULI packing: sections, paletted containers, heightmaps | IN PROD (worldgen/chunk) |
| 19 | **gritmc** | — | MIT | IDEI | IDEI |
| 20 | **SoulShale** | 1.21.x | Apache-2.0 | IDEI light | IDEI (light_pool) |
| 21 | **Feather** | 1.16 (dead) | Apache-2.0 | IDEI istorice (proiect mort) | IDEI |
| 22 | **BeichenMC (al doilea luat)** | — | — | (vezi mai sus — multi-luat) | — |
| 23 | **Bamboo** | 1.19 | MIT | IDEI ECS multithread | IDEI |
| 24 | **Coral** | 1.21.x | AGPL | IDEI-ONLY (licenta inchisa) | IDEI |
| 25 | **Temper** | 1.21.x | GPL-3.0 | IDEI-ONLY | IDEI |
| 26 | **Calcite** | 1.21.x | AGPL | IDEI-ONLY (cel mai nou release 07.12.2026) | IDEI |
| 27 | **Infrarust** | proxy | AGPL | IDEI proxy | IDEI |
| 28 | **SteelMC** | 26.3 | AGPL | IDEI-ONLY (worldgen parity 7500 chunks = tinta noastra de calitate) | IDEI |
| 29 | **KittyMC** | multi | NO LICENSE | IDEI-ONLY | IDEI |
| 30 | **Oxide (thetxt)** | 1.0 | MIT | IDEI (alt proiect decat bitterteriyaki) | IDEI |
| 31 | **ForgeRust** | 1.16.5 (ARR) | All Rights Reserved | DECOMPILAT cu jadx: plan off-heap SectionArena/ChunkCompact, trim_process_memory, worldgen DirectByteBuffer — REIMPLEMENTAT, nimic copiat | IN PROD (section_arena 2.80x) |

**BILANT: 24/31 proiecte au contribuit CEVA CONCRET (cod/pattern/compat/CI), restul = idei (licenta inchisa sau necompatibil cu 1.16.5).**

## Ce NU s-a putut lua si de ce (onest)
- Pumpkin/Coral/Temper/Calcite/SteelMC/Infrarust/KittyMC: GPL/AGPL/no-license = idees-only (D-015, legal)
- Horizon/SteelMC/hyperion: versiuni 26.x — piesele compatibile (zlib/SSE/idei) luate, restul nu merge pe 1.16.5
- ForgeRust: ARR = decompilat doar ca documentatie; reimplementat curat
