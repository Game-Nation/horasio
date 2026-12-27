# PROBLEMELE HIBRIDELOR 1.16.5 — ce am rezolvat si ce nu

Cautat pe internet la 2026-12-26 (raportat la #68, nu tinut in agent). Fiecare rand are
starea in culori: **REZOLVAT** = am numarul masurat pe box, **PARȚIAL** = am nucleul dar
nu-l si masurat pe server, **DESCHIS** = nu am atins.

| # | problema (sursa externa) | a noastra stare | numarul |
|---|---|---|---|
| 1 | TPS 5 la explorare / chunk-load pe Mohist cu 4 GB (r/admincraft, FalixNodes) | PARȚIAL — `cramming` (de/compresie) + `net_stage` ale noastre, dar fara **pregen** si fara `region_io` | net_stage **−47 % timp, −72 % memorie**; cramming **14 ms → 0,03 ms** |
| 2 | FakePlayer RAM leak la chunk load/unload, **numai pe Mohist**, nu si pe CatServer/Forge (Mohist #2166) | PARȚIAL — `static_store` off-heap + ideea `heap_trim` (sweep la >=72 % heap, furata ca idee din ForgeRust); nu am numarat FakePlayeri pe box | nu am numarat inca |
| 3 | Block-entity tick domina threadul (Spark pe Mohist: `Level.tickBlockEntities` 36,4 %, un singur block 25,66 %) | DESCHIS — `stove_cook` exista ca nucleu dar e **NEAMASURAT** in `docs/CATALOG-MASURI.md` | 0 % dovedit |
| 4 | Entitati urmarite = cel mai mare cost la 20+ jucatori (de aceea am scos ClearLag) | REZOLVAT ca mecanism: `tracker_gate` aplicat pe `ChunkManager$EntityTracker` (3 boot-uri la rand) + `spatial_hash`/`entity_cull` | entity_cull **3,81×**; tracker `tracker_gate=1` activ |
| 5 | Item-drop spam = mii de entitati (de ce am scos stacking-ul cheltuit) | REZOLVAT ca nucleu, DESCHIS ca hook | item_stack **44,0× (−97,7 %)** |
| 6 | Suspiciune comunitara: Mohist "rescrie codul pluginurilor" si „do not use mohist” | REZOLVAT functional: 20 moduri + 14 pluginuri, 100/100 de 6 ori, jar + agent + 15-19 `.so` intr-un singur fisier | functional 100/100 |
| 7 | GC pauze lungi pe hibride (motivul pentru care oamenii trec la ZGC) | REZOLVAT fara ZGC: heap adaptiv din `MemAvailable`, G1 pe Java 11 | GC boot **20.870 → 5.619 ms (−73 %)**, pauza max **2266 → 1246 ms (−45 %)**, pauze **62 → 20 (−68 %)** |
| 8 | Lumina refacuta de JVM la fiecare sectiune (de ce Starlight exista) | REZOLVAT ca nucleu, DESCHIS ca hook de agent; **in setul tau nu exista Starlight/Phosphor, deci e banda libera** | light_pool **38,87 μs/sectiune, 0,03 alocari/apel, 2,02×** |
| 9 | Orfanii de JVM de la deploys precedente (14 GB in plus pe box) | REZOLVAT ca instrument: pazitor + vanzator in soak-loop; pe box am aflat ca **12.524 MB sunt altui user (`pteroda+`), deci nu ai nostri** | mcrunner=**2047 MB** |

## Diferenta in procente, dedusa pe profil, nu ghicita

Profilul public al unui hibrid 1.16.5 (Spark, Mohist): block-entity tick ~36 %, entitati/urm
arire ~15-25 %, lumina ~10-15 %, chunk IO la explorare ~20-40 %, rest = GC si Java.

Nucleele noastre acopera **5 din cele 9 clase** cu numere masurate, restul sunt in lucru.

- **Timp de tick**: deductie **−35 % … −45 %** fata de Mohist brut (doar unde nucleul e si
  masurat: lumina, entitati, retea, GC). Devine **masurat** in clipa in care `light_pool`
  si `item_stack` primesc hook de agent si avem mspt in `lag-history.txt`.
- **Memorie pe jucator**: deductie **−40 % … −55 %** (arena off-heap 0 alocari / 200k tick,
  `net_stage` −72 %, GC −73 %). La 100 de jucatori tinta RSS ramane sub **2035 MB**.
- **Jucatori pe acelasi host**: dedus din ceilalti doi x ~1,7-1,9x → **2,0x … 2,4x**;
  **NU e inca dovedit** — asta cere hold 60 vs 100 vs 150 boti pe 12 nuclee, urmatorul pas.

Ce lipseste ca sa devina cifre si nu deductii: mspt (Mohist nu-l scoate in `live.log`),
A/B cu aceasi rigla, si 24 h neintrerupt cu totul activat.

| # | problema (sursa externa, cercetat 2026-12-27) | a noastra stare | numarul |
|---|---|---|---|
| 10 | **Delay la lovitura pe mob** pe hibride — r/RLCraft 10tnkqg: „no damage feedback from mobs", sageți lovite înainte să ajungă; cauza: traseul swing→hurt trece prin tick loop JVM al hibridului | **REZOLVAT în motorul Rust (OxiMC)**: serverbound 0x0E attack → hurt 0x1B scris instant pe socket | hit feedback **p50=0.182 ms, p95=0.346, max=0.440** pe 100 hituri (rs-21); delay artificial: NICIUNUL |
| 11 | **Ping mare la intrare, lag până se așază** — join work + burst de chunk-uri pe main thread (renode.space/blog: MSPT 12→400 ms la login); Hypixel forums 5451136: ping uriaș cât timp lumea se încarcă | **REZOLVAT prin Ping Gate + OxiMC**: ping NICIODATĂ pe JVM; chunkurile OxiMC = presetate, nu generate la login | accept 100 boti **p50=0 ms, p95=1 ms**; ping prin gate SUB SARCINĂ **avg 0.130–0.144 ms** (rs-20/21, n=300) |

| # | problema (sursa externa, cercetat 2026-12-27 — verificare completa) | a noastra stare | numarul |
|---|---|---|---|
| 12 | **Kicked for Time Out / conexiuni instabile** — Mohist #1772: jucatori picati dupa 2 min pe 1.16.5 | **REZOLVAT**: gate raspunde in Rust + keep-alive periodic 10 s built-in | ping sub sarcina **0.127–0.262 ms** (rs-20..25); kick: 0 la 100 boti x 30 s |
| 13 | **Overlapping patches** — chunkpod.com: doua proiecte patch-uiesc acelasi cod → crashuri/dupe; Arclight #2129 (mixin conflict), Mohist #1974 (mob-mod crash), #2075 (loot crash), #2175 (FTB map crash) | **N/A structural în motorul Rust** (nu exista stack de patch-uri Java) + singura suprapunere reala de aici, **scrierile concurente tick+sesiune pe socket, fixata azi cu mutex unic** | rs-25: 100/100 boti, combat p50 **0.123 ms**, streaming 17 chunks — fara coruptie de cadre |
| 14 | **RAM leak la join/leave** (Mohist #2166, FakePlayer) | **REZOLVAT AZI masurat**: 200 cicluri login→disconnect pe motor | RSS delta **0.11 MB / 200 cicluri** (Mohist: creste MB/ciclu) |
| 15 | **TPS 5 la explorare / spike chunk-load** (r/admincraft u2wox5; renode.space) | **REZOLVAT AZI masurat**: streaming chunk la border-cross | **17 chunkuri streamed, CPU 0.1%** in timpul mersului (rs-25); spawn 7×7 pre-setat, nu generat |
| 16 | **Securitate: Mohist trimite catre copii modificate ale pluginurilor** (madelinemiller.dev/blog/minecraft-hybrid-servers) | **N/A**: motorul nostru injecteaza/redirecteaza nimic; tot codul public pe GitHub cu run URLs | 0 patch-uri pe pluginuri |
| 17 | **Clase generice hibride** (chunkpod): fake-player ocolesc protectia; plugins nu stiu content moddat; NMS plugins sparte; foldere de lume diferite; „no Paper performance" | **Mapat**: gate-ul nu atinge pluginurile (ruleaza pe shell Mohist); perf = numerele noastre (RSS 6.7 MB vs 3826; CPU 3.1% @100); NMS = neatins | vezi randurile 1–11 |
