# OPTIMIZĂRI ADUSE — fiecare cu sursa, testul și numărul ei (2026-12-27)

Regula casei (D-014, best-of-breed per funcție): pe fiecare zonă câștigă cea mai bună
implementare din TOATE proiectele; înlocuirea se decide CU NUMĂR; fără măsurătoare nu
intră nimic. Licențele: doar permissive se copiază (MIT/Apache); GPL/AGPL = doar idei,
read-only; ARR (ForgeRust) = doar idei. Auditul complet: [LICENSE-AUDIT.md](study/LICENSE-AUDIT.md).

## A. Kernels (25 în workspace, toate cu teste de paritate în CI)

| Kernel | Zonă | Sursa (proiect, licență) | Tehnică | Număr măsurat | Stare |
|---|---|---|---|---|---|
| packet_zlib | compresie pachete | Horizon (LGPL, read-only) — zlib-rs + flate2 | frame cache (hash→compresat), Inflated Done/Full/Bad, fail-closed | **−39% CPU** | **WIRAT** (loop106-107: client real decompresă + world.rs) |
| entity_cull | culling entități | horizon-simd (idee, reimplementat) | SSE2 2 cutii/vector, fără FMA, paritate bit-la-bit vs scalar | **3.81×** | wirmat (JNI) |
| tracker_delta | delta de tracker | Ferrite + R-700 batch discipline | delta pe loturi, 0 upcalls per element | **4.3–5.1×** | wirmat |
| item_stack | operații pe stack | Ferrite | fără alocări pe calea fierbinte | **44×** (−97.7%) | wirmat |
| light_pool | light engine | Horizon (light 18.7%→0.3% la ei) | pool de sectiuni | **2.02×** (38.87 µs/sectiune) | wirmat |
| section_arena | churn sectiuni | FerrumC (MIT, stil arena) | arena per sectiune, batch | **2.80×** | wirmat |
| cramming | entity cramming | Ferrite (14 ms→0.03 ms la ei) | batch + paritate | 0 mismatch / 10.8M | wirmat |
| clumps_xp | XP orbs | R-700 (Apache) | arrays + batch | paritate CI | wirmat |
| afk_idle | AFK | R-700 | afkDecideAll (o intrare/lot) | paritate CI | wirmat |
| palette_codec | pallete chunk | intern (ABI 2001) | codec paritate | 1.00–1.01× (citire) | wirmat |
| heightmap_codec | heightmaps | intern (ABI 2101) | codec paritate | paritate CI | wirmat |
| worldgen (terrain) | perlin clean-room în motor | **math public-domain (Ken Perlin) + spec vanilla; kernel Pumpkin GPL carantinat; inspiratii Horizon/FerrumC/Valence (MIT)** | 3 octave, dealuri 4..=32, heightmaps pe coloane | **WIRAT** (rs-69..70) |
| net_stage | retea | MCHPRS (MIT, batch/conexiune) | sink per tick, stage/drain | paritate CI | wirmat |
| packet_admit | admite pachete | intern | gate înainte de parse | paritate CI | wirmat |
| tick_budget / tick_loop | tick 20 TPS | intern | buget per tick, loop real | CPU 6.4% @100 boti | motor |
| spatial_hash / static_store | căutări spațiale / store | intern | hash pe loturi | paritate CI | wirmat |
| stove_cook / long_map / light / host | cuptor / long map / lumini / host | intern | paritate CI | paritate CI | wirmat |
| ai_decide (#26) | decizia AI pe loturi | Pufferfish-idei (DAB, sleeping entities), reimplementat | urgent/water/aproape rulează acum, departe = 1 pas din 4, stagger pe id | paritate + no_alloc CI | **WIRAT** (kernels/ai_decide) |
| hoppers (#27) | timingul hopperelor | vanilla 8-tick cooldown, pull priority, push fallback | cooldown in-place, decizie pe lot | paritate + no_alloc CI | **WIRAT** (kernels/hoppers; FAZA 1 receipts-only) |
| physics_decide (#28) | decizia de fizică pe loturi | Pufferfish "skip sleeping entities" | odihnă+departe = SLEEP, urgent = acum, contor in-place | paritate + no_alloc CI | **WIRAT** (kernels/physics_decide) |
| plugin_bus (#30) | plugin bus nativ | ember (MIT: ABI versionat + panic isolation) + Qexed (MIT: capabilities glob + budget watchdog) | tabelă plată 1 crossing/tick, deny-by-default, violații numărate | paritate + no_alloc CI | **WIRAT** (kernels/plugin_bus) |
| — ASM kernels | — | intern | fail-closed (nu tace la greșită) | — | gardă |

## B. Motorul Rust pur (OxiMC + gate) — fiecare piesă cu run-ul ei

| Optimizare | Sursa ideii | Test | Număr | Run/tag |
|---|---|---|---|---|
| Ping gate la public (fără JVM la poartă) | limbo-server-e (PicoLimbo, MIT, disciplină) | ping sub load | **0.092–0.26 ms** | rs-19/58 |
| Batching writer (1 write/syscall la join) | **Valence (MIT)** | syscalls count | **4+0** (55× mai puține) | rs-35 |
| Buffer reuse zero-alloc (>64 KiB reuse/shrink) | **FerrumC (MIT)** | RSS pe motor repornit | **6.9 MB @100 boti** (era 32.5) | rs-35 |
| Cost per jucător (curba monoton descrescătoare) | intern | scaling bench | **0.162 MB/cap**, 5=1 (+0.23–0.51 MB, 0.0–0.1% CPU) | rs-27/28/58 |
| Compresie kernel end-to-end | Horizon | client real decompresă | spawn prin gate=1, thr 256 | rs-50 |
| frame format corect zlib(id+body) | wiki.vg | client real + test | fix corupere Z_DATA_ERROR | rs-50 |
| Tick thread scrie COMPRESAT (comp_shared) | intern | leak bench | fix stream corupt | rs-53 |
| Login flush înainte de burst | intern | combat/leak | fix ordine + EOF | rs-54/56 |
| Combat feedback sub-ms | intern | attack_latency 100 lovituri | **p50 0.375 / p95 0.571 ms**, deaths 0 | rs-56/61 |
| Anvil persist în Rust (NBT subset + region + atomic rename + fail-closed) | ForgeRust (ARR, idei) + intern | kill -9 + restart | **hash A==B byte-identic**, 49 chunks | rs-58 |
| Stats server la 5s (rss/store/streamed) + STREAMED counter | intern | stats în raport | RSS vizibil live | rs-60 |
| mallopt ARENA_MAX=2 + TRIM 128KB + malloc_trim 5s | glibc (standard) | leak 200 cicluri + smaps | RSS odihnă **3–4 MB** (era 10-16); leak **+0.111→+0.057 MB/ciclu** | rs-61 |
| Streaming chunks la mers | intern | walk 20 Hz | chunks cresc 2→11/6s, zombie chase 20/s | rs-61 |
| Storm loginuri paralele | intern | 100 conexiuni | **0.08–0.14 s** total | rs-58/61 |
| Join total | intern | join_latency | **~4 ms** (vs 400 MSPT Mohist) | rs-58/61 |
| offline UUID v3 (bit-ops pe most/least) | standard offline-mode | paritate hash | paritate CI | rs-7+ |
| GC boot −73% (hibrid) | intern | boot bench | −73% timp boot | rs-30 |
| Endurance 24h | intern | soak/hold | Mohist 1800s CPU 6% RSS 3828 MB vs motor **MB-scale**; soak owner SUCCESS | hold.yml |

## C. Bug-uri reale prinse de testare (fiecare cu run-ul care l-a arătat)

| Bug | Cum l-a prins testul | Fix | Run |
|---|---|---|---|
| frame_zlib scria declared+id+zlib(body) | client real Z_DATA_ERROR | plain=vi(id)+body, comprimă (id+body) | rs-50 |
| THRESH global în bench (conn2 decompresa Set Compression) | bots=0/100, PERSIST NOCHUNK | stare per conexiune | rs-52 |
| tick thread scria RAW în stream comprimat | zlib.error mid-stream | comp_shared + frame_zlib | rs-53 |
| send_pkt dublu-framing (combat) | EOFError: closed | raw id+body | rs-55/56 |
| persist outer length fără id (off-by-one) | hs next tăiat → Status | pkt() = vi(len(id+body))+id+body | rs-58 |
| walk trimitea pkt(pl) prin send_pkt (id=lungime) | STREAM=0 + zombie-ți înghețați | send_pkt(s, pl, comp) | rs-60/61 |
| drain cu timeout tăia frame-uri la jumătate | desync la primul chunk mare | BufferedConn (frame-uri complete) | rs-60 |
| arene glibc la high-water ("leak") | smaps: pdirty crește, anon mic | mallopt + malloc_trim | rs-60/61 |

## D. Ce am verificat de la restul lumii (census)

- **23/23 proiecte MC-Rust** + **ForgeRust decompilat** (jadx): [census](study/rust-mc-census-2026.md),
  [COVERAGE](study/COVERAGE-dayssincelastrustmcserver-2026-12-21.md), [FORGERUST-decompiled](study/FORGERUST-decompiled-2026-12-22.md),
  [matricea harvest→perf](study/HARVEST-TO-PERF-matrix.md) — fiecare proiect are README/LICENSE/AGENTS în [docs/study/](study/).
- Read-only (fără copiat): Oxide, Coral, Infrarust, Pumpkin, SteelMC, Calcite, Temper (AGPL/GPL), KittyMC (no license), ForgeRust (ARR).
- Copiat cu licență permisivă + atribuit: Valence (batching), FerrumC (arena/reuse), Horizon (zlib-rs disciplină), MCHPRS (net batch), Ferrite (item/cramming), R-700/RustForgeX (batch JNI discipline).

## Plugin host v1 (loop119, rs-77)

| piesa | sursa ideii | test | run |
|---|---|---|---|
| trait Plugin + registry + 6 comenzi | Valence (MIT) command dispatch + BeichenMC (MIT) plugin-host model | unit: fiecare comanda advertisement raspunde; unknown=None | rs-77 |
| clientbound 0x0E System Message | wiki.vg 1.16.5 (ID confirmat din minecraft-data) | bench plugin_chat.py: /ping -> pong prin gate | rs-77 |

## /spawn nativ + audit pluginuri (loop120, rs-80)

| piesa | sursa ideii | test | run |
|---|---|---|---|
| /spawn teleport absolut (y=worldgen) | EssentialsXSpawn (JVM) -> nativ pe motor | bench: 0x35 PRIMIT dupa /spawn | rs-80 |
| audit 76 pluginuri (SCOT/TIN/DE CONFIRMAT) | cerinta owner | docs/PLUGIN-AUDIT.md | rs-80 |
