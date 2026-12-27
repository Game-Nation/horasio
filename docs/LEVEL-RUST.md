# SUNTEM LA NIVELUL PROIECTELOR RUST? — audit pe zone (2026-12-27, rs-69)

Întrebare owner: „ești sigur că e la nivelul proiectelor în Rust sau mai trebuie mutat ceva în Rust?"
Răspuns scurt: **DA pe infrastructură (rețea/compresie/persist/RAM/latență) — NU încă pe gameplay
(worldgen/redstone/mobs/inventar)**, și acolo e coada. Niciun proiect Rust public nu acoperă
1.16.5 + Forge mods + Bukkit — asta rămâne unicitatea noastră (lane hibrid).

## A. Unde suntem LA NIVEL sau PESTE (cu numere vs cel mai bun din fiecare clasă)

| Zonă | Cei mai buni în Rust | Nivelul lor | Nostru | Verdict |
|---|---|---|---|---|
| Compresie pachete | Horizon (zlib-rs + flate2) | cel mai rapid stack din census | **același stack + frame cache** (−39% CPU, wirat end-to-end, client real) | **LA NIVEL** |
| Batching rețea | MCHPRS (batch per conexiune), Valence (batch writer) | 1 syscall/lot | **4+0 syscalls** la login+spawn, 55× mai puține | **LA NIVEL** |
| RAM / cost per cap | (niciunul publică cifre MB @100) | — | **6.9 MB @100**, 0.162 MB/cap, RSS 3–4 MB odihnă | **PESTE** (numere publice verificabile) |
| Latență poartă | PicoLimbo/Infrarust (limbo) | sub-ms ping | **0.092–0.26 ms** + gate în fața hibridului cu moduri | **LA NIVEL + unic** |
| Persistență lume | FerrumC (import 1.21.8), ForgeRust (idei ARR) | region read | **Anvil-NBT scrise+recite în Rust, byte-identic după kill -9** | **LA NIVEL** (1.16.5) |
| Protocol 1.16.5 Forge | stevenarella (FML2 1.13.2–1.16.5) | handshake FML | **login+play 754, client real prin gate, 50/50 boti** | **LA NIVEL** |
| Stabilitate la cicluri | — | — | 200 cicluri fail=0, leak +0.057 MB/ciclu peak, RSS plat (mallopt+trim) | **LA NIVEL** |

## B. Unde NU suntem încă la nivel — ce TREBUIE mutat/făcut în Rust (coada, în ordine)

| Zonă | Cine e cel mai bun | Gap-ul nostru onest | Acțiune |
|---|---|---|---|
| **Worldgen teren** | Pumpkin (GPL idei) / FerrumC (MIT) | ~~teren simplu~~ → **REPARAT (118)**: perlin clean-room 3 octave, dealuri 4..=32, layering vanilla, heightmaps pe coloane | **GATA (rs-69/70)**; paritatea vanilla completă (structuri/biome) = catch-up |
| **Redstone** | MCHPRS (serverul de redstone din Rust, plot-uri pe thread) | zero redstone în motor | paritate minimă (repeater/torch/lampă) după MCHPRS-style |
| **Mob AI completă** | Pumpkin (mob-ai vanilla 1.21) | doar zombie chase 20/s | pathfinding simplu + mai multe tipuri |
| **Mods native (plugin host)** | BeichenMC (MIT) / Valence (MIT) | comenzi plugin v1 (ping/tps/mem/version/plugins/help) + on_join | **V1 GATA (rs-77)**; Bukkit complet = coada |
| **Inventar / blocuri interact** | FerrumC/Pumpkin | chestii minime | sloturi + open/close container |
| **Light engine complet** | Horizon (18.7%→0.3% la ei) | burst simplu la spawn, fără propagare continuă | kernel light_pool wiring în motor |
| **Store eviction** | MCHPRS (plot-uri la disc) | store crește nelimitat cu lumea explorată (49 chunks OK; ore de mers = problema) | LRU chunk → disc, cap RAM |
| **Multi-versiune** | FerrumC 1.21.8, Pumpkin latest+Bedrock | doar 754 | în afara scopului (owner a fixat 1.16.5) — NU se face |

## C. Ce NU se mută în Rust (măsurat, nu părere)

- **Moduri + pluginuri Bukkit**: rămân JVM (compatibilitate = scopul proiectului; client Forge nemodificat).
  JNI lane-ul le ține intacte; kernelurile apelate din ele sunt deja Rust (~2× vs Java, bench FFI agent-2,
  run 52144913127).
- **EULA/auth**: offline-mode standard, nimic de mutat.
- **Vercel/Pages site**: static, nu e caz de Rust.

## D. Verdict

- Infrastructura (poartă, rețea, compresie, tick, persist, RAM) = **la nivelul celor mai bune
  proiecte Rust, cu numere publice** — și peste pe RAM/cost-per-cap (unicul cu cifre MB-scale publicate).
- Gameplay-ul de motor pur = **în urmă** față de Pumpkin/FerrumC/MCHPRS pe zonele din tabelul B —
  acestea sunt exact piesele FINAL-FORM rămase (worldgen wiring → redstone → mods native → catch-up).
- % functional general rămâne **~99.8%** pe scopul ownerului (server 1.16.5 cu moduri, light, fără lag):
  tabelul B e despre paritate vanilla de motor, care duce la 100%.

Sursa nivelurilor: [census](study/rust-mc-census-2026.md) (FerrumC 1.21.8, Pumpkin latest+Bedrock,
MCHPRS 1.20.4 redstone, Valence framework), [matricea harvest](study/HARVEST-TO-PERF-matrix.md),
numerele noastre: [BENCH-INDEX](BENCH-INDEX.md), [OPTIMIZARI](OPTIMIZARI.md).
