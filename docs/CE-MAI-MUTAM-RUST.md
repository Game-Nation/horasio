# CE MAI E DE MUTAT ÎN RUST — auditul complet (rs-110, cerut de owner înainte de bundle)

## A. CE E DEJA RUST (nu se mai atinge — dovedit)
| Strat | Ce | Dovadă |
|---|---|---|
| Poarta | gate 100% Rust (ping 0.108 ms, MOTD, proxy) | rs-19..80; bins ELF pe host (rs-103) |
| Sub Mohist (jar fin-final-15) | 22 kerneluri LIVE: packet_zlib, entity_cull(SSE2 3.81×), cramming, net_stage, static_store, tracker_delta, light_pool, section_arena, palette_codec, umbra, afk_idle, heightmap_codec, host | hold 100/100, FFI 64–74 ns |
| Motorul pur oximc | protocol 754, worldgen perlin clean-room, Anvil persist (A==B kill -9), plugin host v1, /spawn, combat, tick 20, streaming | rs-7..105 |

## B. CE MAI ARE DE MUTAT — lista completă cu sursă, licență, efort, câștig

### B1. Kerneluri COMPILE dar NEFIRE în jar (cel mai ieftin câștig — codul există deja!)
| Kernel | Ce face | Câștig estimat | Efort |
|---|---|---|---|
| **tick_loop** | bucla de tick măsurată | control TPS direct | mic (1 call-site ASM) |
| **tick_budget** | buget per-tick | anti-lag spikes | mic |
| **packet_admit** | admiterea pachetelor | protecție flood | mic |
| **light** | light engine suplimentar | împreună cu light_pool | mediu |
| **long_map** | mapări long->obiect | alloc în minus | mic |
| **clumps_xp** | grupare XP | mai puține entități | mic |
| **stove_cook** | cuptoare | tick-uri economisite | mic |
| **spatial_hash** | index spațial | căutări entități O(1) | mediu |
| worldgen_noise | PORT Pumpkin | **NU se fire-ază — GPL carantinat** | — |
→ **9 kerneluri gata compilate, fiecare cu cargo test verde** — doar call-sites. ASTA e „ce mai mutăm" cu cel mai mare randament.

### B2. Piese noi de scris în motorul pur oximc
| Piesa | Sursa best-of-breed | Licență | Când |
|---|---|---|---|
| **Redstone** | MCHPRS (plot-uri pe thread) | **MIT = cod luabil direct** | FINAL-FORM următor |
| **Inventar + containere** | FerrumC | MIT | FINAL-FORM |
| **Mob AI + pathfinding** | Pumpkin (idei-only) | GPL→idei | FINAL-FORM |
| **Light propagare continuă** | kernel light_pool (2.05×) + Horizon idei | propriu/LGPL-citit | FINAL-FORM |
| **LRU chunk eviction** | MCHPRS style | MIT-idei | FINAL-FORM |
| **Structuri/biome vanilla** | clean-room | — | catch-up |

### C. CE NU SE MUTĂ NICIODATĂ (decizie, nu limitare)
- **Mohist** = shell JVM (compatibilitate Forge+Bukkit = scopul proiectului)
- **Mods + pluginuri tale** = jar-uri JVM nemodificate (rulăm, nu rescriem)
- worldgen_noise = rămâne carantinat (GPL)

## D. ORDinea recomandată (randament/efort)
1. **B1: 9 kerneluri nefire** (cod gata) — câștig imediat pe live
2. **Bundle TOT-ÎN-1** (decizii blocate: 43+script, fin-final-15, gate DA)
3. **Redstone (MCHPRS MIT)** — cea mai mare piesă FINAL-FORM
4. Inventar → mobi → light → LRU
