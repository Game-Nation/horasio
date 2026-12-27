# HARVEST → PERF: ce am luat de la fiecare proiect și ce e implementat în al nostru (2026-12-21)

Regula: **performanța maximă din fiecare, în proiectul nostru, păstrând modurile și pluginurile.**

## REGULA OWNERULUI (2026-12-23) — BEST-OF-BREED PER FUNCȚIE (D-014)

1. **Pe fiecare ZONĂ (funcție) câștigă CELE MAI BUNĂ implementare din TOATE proiectele** — chiar dacă vine din alt proiect decât restul părților deja adunate în build.
2. **Dacă un proiect are două chestii OP, iar alt proiect are o versiune MAI BUNĂ pe una dintre ele, intră versiunea mai bună (din al doilea) și cea mai slabă se ÎNLOCUIEȘTE** — nu se adună două pentru aceeași zonă.
3. **Dacă două sunt egale (OP vs OP): UN SINGUR câștigă per zonă** — nu se iau amândouă doar pentru că sunt din proiecte diferite.
4. **Fiecare înlocuire se decide cu NUMĂR** (care dă mai bine, intră); fără măsurătoare, nu se înlocuiește nimic.
5. Exemplu curent: **light** = horizon (18.7%→0.3%) vs soulshale-light → comparație, UNUL câștigă; celălalt nu intră „de rezervă" pe aceeași zonă.
Coloana „în al nostru" e verificată în cod, nu presupusă.(Clone: `/tmp/harvest` + `/tmp/harvest-all`, SHA în COVERAGE.)

## A. De la fiecare — matricea

| Proiect (licență) | Tehnică de performanță | În oxihybrid? |
|---|---|---|
| **Horizon** (LGPL, read-only disciplină) | `flate2 + zlib-rs` pentru comprimare pachete (alegerea lor pentru job) | ✅ **packet_zlib = flate2/zlib-rs + runtime_detection** (cităm sursa lor în Cargo.toml) |
| **Horizon** `horizon-simd` | dispatch ISA **o dată per apele, în afara buclei**; IEEE strict, **fără FMA**; încărcări nealiniate | ✅ **NOU azi**: `entity_cull/src/simd.rs` — SSE2 2-cazi/apel, reimplementat (nu copiat), paritate bit-la-bit |
| **ForgeRust** (ARR — doar idei) | off-heap stores, chunk CoW, Word-RLE+LZ77, region inflate, **fail-closed fallback**; comenzi `/forgerust status|memory|diagnostics` | ⚠️ idei în studiu; comanda de status = model pentru NativeProbe; **nu copiem cod** |
| **RustForgeX** (Apache+NOTICE) | **R-700: <50 traversări JNI per tick, batch per-tick**; proof-gate „activ doar dacă dovedit + rollback"; kernels puri probați bit-exact | ✅ **audit azi**: 0 upcalls Rust→Java în toate kernels; intrări pe loturi (`afkDecideAll`, `random_tick_batch`, `clumps` arrays, `cullEntities` 1-apel/lote); proof-gate = parity tests + poison switch (avem) |
| **Ferrite** (studiul anterior) | cramming 14ms→0.03ms, 0 mismatches 10.8M | ✅ kernel `cramming` în workspace, comentariu în Cargo.toml |
| **MCHPRS** (MIT) | `flate2` pe network, batch pe conexiune | ✅ paralel direct cu net_stage (sink per tick, stage/drain) |
| **stevenarella** (Apache/MIT) | protocol FML2 1.13.2–1.16.5 | ✅ referință loadbot (byte-pinned) |
| **fast-anything** (MIT/Apache) | scan → port → **verify replay** → bench, cu măsurători A/A | ✅ **înlănțuit operațional** (D-007, `bench/fast-anything/warm_loop`, CI copy-before-verify) + **instalat v1.8.1** aseară |
| **PicoLimbo/Valence/FerrumC/PKMC/Bamboo/gritmc** (MIT) | (studiate; nu au nimic peste ce avem pe traseul nostru 1.16.5 Forge) | — monitorizare |
| **Pumpkin/SteelMC/Calcite/Tempers** (GPL/AGPL, read-only) | Pumpkin worldgen+ticks, SteelMC chunk-gen, Calcite storage | ❌ fără cod; idei de urmărit în studii |
| **Soulshale** (Apache, push azi) | benchmarke 1c1g + redstone-optimization | ❌ redstone nu e traseul nostru; `soulshale-light` = candidat la următoarea revizie a kernelului light |
| **BeichenMC** (MIT, push azi) | server 26.4 multi-version + 27 pluginuri | ❌ altă versiune de MC; model de plugin-host de urmărit |
| **KittyMC** (fără licență) | doar 1.12.2 protocol | ❌ read-only |
| **Oxide/Coral/Infrarust** (AGPL) | — | ❌ read-only |

## B. Ce am implementat AZI (nou, cu paritate)

1. **SSE2 pe `entity_cull`** (`native/kernels/entity_cull/src/simd.rs`):
   - 2 cutii per secvență vectorială; normalele planurilor rămân scalare (1 ramură per plan, nu per lanț);
   - `mul`/`add` separate în aceeași asociere ca scalarul → **bit-identic**, fără FMA;
   - `_mm_cmplt_pd` = `dot < 0.0` cu aceeași conduită NaN (NaN → ținut);
   - coadă scalară pentru n impar; `prep()` comun = cele două căi nu pot diferi despre ce e legal.
2. **Teste de paritate**: fixtures + loturi aleatorii LCG (n ∈ {1,2,3,17,64,999}, NaN la i%97, cutii degenerate, al doilea set de planuri „cull-heavy") — `cull_boxes_scalar` vs `cull_boxes`, byte-identic.
3. **Benchmark** `examples/cull_bench.rs`: ns/box scalar vs SSE2 pe 500k cutii × 20 iterații, cu verificare de paritate și în timpul măsurării.
4. **Audit R-700 consemnat**: zero `Call*Method` în orice `jni.rs` → nicio traversare per-element din Rust în Java; bugetul real e la intrări Java→Rust, toate pe loturi.

## C. Următorul nivel (după acest patch)

1. CI kernels-matrix verde pe acest patch (test + clippy + release) → apoi `cull_bench` pe runner = ns/box oficial.
2. Dacă ns/box scade ≥20%: rulare hold cu CullHook stats (visible/culled per tick) → traducerea în ms/tick.
3. Candidat următor: SIMD pe `clumps_xp`/`worldgen_noise` (tot cu paritate, tot după profil — regula din EXPLICATIE: mixin → profil → SIMD).
4. `soulshale-light` (Apache) citit pentru rebuild-ul kernelului `light` exclus din workspace.

## D. Adaos 2026-12-21 (după pagina org horizon-rust a ownerului)

| Proiect nou | Tehnică | În al nostru? |
|---|---|---|
| **horizon-server (MIT, clone)** | fără cod; arată DE UNDE vine performanța: `horizon/docs/server-next.md` | ✅ planul complet mapat în `HARVEST-horizon-server-next-2026-12-21.md` |
| **horizon (server-next.md)** | SharedFrames (comprimă 1× la N jucători), chunk cache, tracker deltas, prepared login frames, light/saving off-tick, run-ahead pur pe entity, level paralel, memory give-back; **anti-lesiuni**: region-ticking/crowd = 0 câștig | ⚠️ **ȚINTA URMĂTOARE = frame-cache în packet_zlib**; tracker_delta kernel există de verificat; light de rebuilduit; restul = roadmap |
| **horizon-mixins (MIT, clone)** | mixin-uri source la build-time, declarative | ✅ model pentru viziunea finală (modurile noastre în engine Rust) |
| **Pumpkin PR #4638 (read-only, idee)** | batch per-client per-tick, mișcare din tracker, skip lookup când nicio plugină nu ascultă, far-player interval; 1500 jucători 20 TPS pe M4 Pro | ⚠️ batch per-tick = net_stage ✓; skip-lookup = de măsurat în Arclight event path |
| **Paper (referință config)** | entity <30% din tick, EAR, per-player-mob-spawns | ❌ NU mutăm perf în config (regula ownerului: perf din Rust) |
| **ForgeRust (ARR, jar decompilat 21-12)** | SectionArena + ChunkCompact (secțiuni off-heap comprimate), trim_process_memory (pagini la OS), worldgen pe DirectByteBuffer, stats `memory_bytes` în fiecare store, single-bridge RegisterNatives | ⚠️ **de reimplementat: arena/compactare de secțiuni + trim** (ținta GC invizibil); worldgen = avem direcția; restul client-side/nepotrivit |

## D-015 (owner, 2026-12-23): PERMISIUNE MAXIMĂ — idei ȘI cod din TOATE proiectele rust + căutare dincolo de listă

Owner: „ia TOT la maxim, idei și cod... nu te limita, caută și alte proiecte față de cele pe care ți-am dat."
**Granița de licență rămâne lege (regula ownerului, neschimbată):**
- **MIT / Apache-2.0 / BSD → COD luat direct** (cu NOTICE/CREDITS): Valence (valence_nbt, BVH spatial),
  FerrumC (Anvil/NBT/LMDB patterns, MIT), Soulshale (Apache), MCHPRS, Spinel, gritmc, BeichenMC, PKMC, PicoLimbo, Bamboo, Feather, Hyperion.
- **GPL / AGPL / ARR → doar IDEI reimplementate** (curat, fără cod): Pumpkin, Temper, Calcite, SteelMC, Oxide, Coral, Infrarust, ForgeRust, KittyMC(fără licență).
- „Modificările la motorul nostru" = permisiunea ownerului pentru a primi orice piesă în build-ul nostru Apache-2.0.

### Re-scan (2026-12-23, web) — ce e NOU față de studiul din 21-12:
1. **Soulshale (Apache-2.0, #20 din timeline) = BENCHMARKUL „LIGHT" DIN LUME:**
   **47 MiB idle / 304 MiB cu100 jucători / start0.5s / 8–11 ms per tick /155 MiB cu1 jucător** (vs Paper:1366 idle /3003@100 /13.6s).
   → țintele noastre de „light": RSS@100 = țintă ~1-2GB, boot <10s undeva, ms/tick 8-11 sub sarcă.
   → **cod Apache: `soulshale-light` deja candidat; ACUM și Open Bukkit Layer (plugins Bukkit în Rust) = de studiat pentru cele14 pluginuri.**
2. **Valence (MIT, #4):** `valence_nbt` (NBT rapid) + **BVH pentru query-uri spatiale entități** → candidați cod-din-cod (MIT): NBT paths + posibil peste spatial_hash (D-014: comparativ, câștigătorul cu numărul).
3. **FerrumC (MIT, #8):** neîntreținut (v2 on hold) — idei: LMDB KV pe chunks, Anvil/NBT proprii cu SIMD brut.
4. **Ferrum = rebrand Pumpkin (GPL)** → read-only, ca Pumpkin.
5. **Horizon vs Paper (știre măsurată, oct2026):** „Paper a avut tick mediu MAI MIC la fiecare număr de jucători testat; Horizon câștigă la memorie" → cinstit: pe tick, Paper rămâne reperul de bătut — iar noi suntem pe Forge+mods (altă ligă), dar reperul se notează.
6. Timeline-ul dayssincelastrustmcserver = aceleași22 (Calcite/Beichen6Dec) — **niciun proiect NOU ratat**.

## UPDATE 2026-12-27 (rs-71): audit API — deblocate + corectate

| Proiect | Licență reală (API) | Ce luăm acum |
|---|---|---|
| MCHPRS | **MIT** (era „GPL-class") | **COD**: redstone engine, plot-per-thread, net batch |
| Hyperion | **Apache-2.0** (era „check") | **COD**: scheduler, profiled runtime |
| gritmc / Spinel / PKMC | MIT / Apache / MIT (era „check") | **COD**: idei live din cod |
| CactusMC | **MPL-2.0** | COD per-fișier cu notice |
| Pumpkin | **GPL-3.0** (era „MIT copyable") | COBORÂT la idei-only (chunk/light = idei) |
| Horizon (nou) | **MIT** (horizon-rust/horizon) | COD candidat: worldgen parity, upgrade saves |
| Calcite | AGPL | idei (claims −56% CPU/−71% RAM = ținte de bătut) |

Decizie D-015 (owner): zonele parțiale ne-deținute = libere; complaint→replace; GPL/AGPL rămân
idei-only (legal, nu „înlocuim mai târziu"). Audit complet: LICENSE-AUDIT-2026-12-27.md.
