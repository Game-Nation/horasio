# AUDIT BEST-OF-BREED — fiecare kernel vs. cel mai bun din lume (rs-249)

> Întrebarea ownerului: „peste 200 rs — ce face fiecare? sunt odonate?
> e cea mai bună piesă din toate proiectele, sau ceva slab de înlocuit?"
> Metoda: census **53 proiecte Rust×MC** (licențe verificate via API),
> criteriu = cod/licență permisivă luat cu atribuire > idee reimplementată
> curat; fiecare verdict cu motiv și acțiune. Nimic apărat din ghieț.

## Verdictul pe scurt

| Verdict | Câți | Care |
|---|---|---|
| **KEEP — cel mai bun disponibil** | 27 | vezi tabelul |
| **SWAP în coadă** (mai bun există, se scrie) | 2 | worldgen_noise (GPL→clean-room), light (superseded de light_full) |
| **DECIZIE owner** (duplicat cu plugin live) | 1 | afk_idle vs EssentialsX |
| **CLEAN** (unic, niciun dublet) | — | clumps_xp (Clumps NU e în pachet) |

## Cele 31 de kerneli, unul câte unul

| # | Kernel | Sursa/ideea (licență) | Alternative din census | Verdict + motiv |
|---|---|---|---|---|
| 1 | `packet_zlib` | zlib-rs + frame-cache (Horizon **MIT**, cod+idee) | Valence, MCHPRS — nu au frame-cache | **KEEP** — același stack ca Horizon + cache propriu; 5.24× |
| 2 | `packet_admit` | casă (spec wiki.vg) | nimeni nu are admit-gate | **KEEP** — unic în census; scapă de book/chunk ban |
| 3 | `entity_cull` | horizon-simd (**LGPL citit**), SSE2 reimplementat bit-exact | FerrumC culling (mai simplu) | **KEEP** — singurul cu SIMD + paritate vanilla |
| 4 | `long_map` | casă (înlocuiește fastutil) | Valence/FerrumC hashmap | **KEEP** — pattern open-addressing, dense în cache |
| 5 | `clumps_xp` | ClumpsMod-idei | — (Clumps jar NU e în pachet) | **KEEP** — kernelul e singurul decizor, zero dublet |
| 6 | `tracker_delta` | Pumpkin (**GPL citit**), reimplementat | Hyperion (Apache) tracker | **KEEP** — 4.3–5.1×; FAZA 2 (consumatorii) în coadă |
| 7 | `ai_decide` | Pufferfish-idei + **TickRust MIT** (A*, rs-248) | Pumpkin AI complet (GPL = idei) | **KEEP** — A* propriu cu euristica reparată (rs-248) |
| 8 | `physics_decide` | Pufferfish sleeping-entities | Hyperion scheduler | **KEEP** — același profil + batch-in-1-call |
| 9 | `hoppers` | Pufferfish hopper-tweaks-idei | n/a | **KEEP** — regula 8-tick, lot-intreg |
| 10 | `cramming` | Ferrite-idei (**MIT** verificat) | vanilla math | **KEEP** — 14 ms → 0.03 ms |
| 11 | `stove_cook` | Farmer's Delight port | — | **KEEP** — piesa de compat mods, lot 256 |
| 12 | `afk_idle` | decizia EssentialsX, batched | — | **DECIZIE OWNER** — EssentialsX rulează ȘI el (plugin live): kernelul trebuie să devină SINGURUL decizor (wire pe path-ul real) SAU se scoate; azi = logică duplicată |
| 13 | `plugin_bus` | ember (MIT: C ABI) + Qexed (MIT: fuel/capabilities) | Soulshale WASM (Apache) | **KEEP** — cel mai complet pattern din census |
| 14 | `net_stage` | MCHPRS (**MIT**), batch per conexiune | Valence writer | **KEEP** — −47%/−72% mem/tick |
| 15 | `gc_free` | ForgeRust-idei (ARR), reimplementat | FerrumC reuse | **KEEP** — pool 8 MiB producție (rs-244), zero-alloc dovedit |
| 16 | `redstone` | **MCHPRS MIT** (patterns + atribuire) | — | **KEEP** — vârful clasei, licență liberă, date reale (rs-243) |
| 17 | `multiversion` | PicoLimbo (**MIT**) + Soulshale | Infrarust (AGPL = idei) | **KEEP** — handshake real (rs-244), tabelă 1.7.2..1.16.5 |
| 18 | `nbt_tape` | simdnbt-tehnică (nightly-only → clean-room) | FerrumC NBT | **KEEP** — stable, fuzz 20k, zero-alloc |
| 19 | `limbo` | PicoLimbo (**MIT**), cod de la 0 | Soulshale | **KEEP** — în gate (rs-243), hold 73–98 s |
| 20 | `light` | casă, BFS bucketed | — | **CONSOLIDARE** — superseded de light_full (aceleași BFS + sky + Dijkstra); se topește în light_full, rămâne doar ca fallback synthetic-parity |
| 21 | `light_pool` | casă (workers persistenti) | — | **KEEP** — 2.02×; devine driverul paralel al lui light_full |
| 22 | `light_full` | Starlight-idei (**LGPL citit**), clean-room | Horizon light | **KEEP** — 12–28× kernel-level; cel mai complet din census pentru 1.16.5 ; rs-255: integrity-shadow live pe toate nibble-urile reale (nop-solid-box), rs-256 opacitate reala, rs-257 fereastra+flip |
| 23 | `section_arena` | ForgeRust-idei (ARR), reimplementat | FerrumC arena (MIT) | **KEEP** — 2.80×; FerrumC confirmă abordarea |
| 24 | `palette_codec` | **FerrumC MIT** (cod luat direct) | BeichenMC reguli | **KEEP** — bit-exact, paritate 4096×7 |
| 25 | `heightmap_codec` | FerrumC-idei | — | **KEEP** — ABI curat; rs-258: paritate kernel-vs-oracol pe hartile reale la sav (call-site LIVRAT) |
| 26 | `spatial_hash` | casă | — | **KEEP** — call-site LIVRAT: SweepKernelHook cu boxuri REALE batched (sweep 1/256, poison-on-loss) |
| 27 | `static_store` | ForgeRust-idei (ARR) | MCHPRS store | **KEEP** — 0.11 MB/200 cicluri; eviction LRU→disc în coadă |
| 28 | `tick_budget` | Pumpkin-idei (GPL citit) | Hyperion scheduler | **KEEP** — FAZA 1 live (masuratoare la poarta de tick); call-site full random-tick = la cens boot |
| 29 | `tick_loop` | **Pumpkin citit** (GPL→idee reimplementată) | — | **KEEP** — deadline math pur |
| 30 | `host` | casă | — | **KEEP** — granita JNI comună |
| 31 | `worldgen_noise` | port 1:1 Pumpkin = **GPL-3.0** | Horizon MIT (worldgen parity!) | **SWAP ÎN COADĂ** — kernelul GPL e CARANTINAT (nu poate fi legat în binar); clean-room (Perlin math = public domain + spec vanilla) de scris — optimizările deja validate există în istoric (rs-118 legacy: dealuri 3 octave, 80/80 client-side) |

## Odonate găsite (răspunsul direct la întrebare)

1. **`worldgen_noise` = port GPL** — cea mai slabă piesă din repo DIN MOTIV LEGAL, nu de calitate: nu poate fi legată în binar. Carantină documentată; swap-ul clean-room e primul din coada de kerneli.
2. **`light` = dublet intern** — face ce face light_full mai prost; se consolidează (light_full + light_pool ca driver), fallback-ul synthetic rămâne doar pentru parity-teste.
3. **`afk_idle` = dublet EXTERN** — EssentialsX e încărcat pe server și decide deja AFK; kernelul trebuie să devină singurul decizor sau se scotește (nu putem avea două reguli care decid același lucru). Decizia: la wire-ul FAZA 2, kernelul preia path-ul; până atunci rămâne boot-only.
4. **Clumps** — NU e în pachet, kernelul `clumps_xp` e singurul decizor: curat, rămâne.

## Regula de aur aplicată (pentru viitor)

- **Licență permisivă există** → se ia CODUL (atribuit): MCHPRS, FerrumC, Valence, PicoLimbo, TickRust, ember, Qexed, zlib-rs, Hyperion, gritmc, Spinel, PKMC, CactusMC(MPL).
- **GPL/AGPL/ARR/no-license** → doar IDEEA, reimplementată curat (Pumpkin, Horizon-LGPL, ForgeRust, Starlight, Infrarust, SteelMC, Calcite).
- **Sursă mai bună apare** → swap imediat, cu cifrele vechi păstrate în BENCH-INDEX (istoric onest, nu ștears).
- **Dublet intern/extern** → consolidare sau decizie de owner — niciodată două reguli pentru același lucru.
