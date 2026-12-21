# HARVEST Horizon-server + Pumpkin #4638 + Paper — planul de performanță pentru proiectul nostru (2026-12-21)

Clone noi (toate licențe verificate azi):
| Repo | Licență | Clone | Conținut |
|---|---|---|---|
| `horizon-rust/horizon-server` | **MIT** | `/tmp/harvest-all/horizon-rust-horizon-server` | **fără cod** — doar ambalaj; serverul e în `horizon-rust/horizon` |
| `horizon-rust/horizon-mixins` | **MIT** | `horizon-rust-horizon-mixins` | mixin-uri source la build-time (TOML: BEFORE_CALL/WRAP_OPERATION/OVERWRITE…) = modelul de hooks pentru viziunea „server Rust + modurile noastre" |
| `horizon-rust/horizon` (aveam) | LGPL (read-only disciplină) | `rust-horizon-horizon` | **`docs/server-next.md` = biblea**: designul serverului lor măsurat vs Pumpkin/vanilla |

## 1. Ce spune `server-next.md` (măsurat 2026-10-29, boti 10/50/100)

- **Baseline**: la 50 boti Horizon ține 20 TPS (MSPT 28.7, p99 51.7ms) vs Pumpkin 20 TPS (45.8, p99 283) vs vanilla 5.3 TPS. La 100: nimeni 20 TPS (Horizon 14.3, Pumpkin 13.6). Țintă lor: **200 jucători 20 TPS pe 8 nuclee**.
- **Unde se duce tick-ul lor la 100 boti** (profilul lor): mob AI 12–19%, spawn natural 10–12%, hub/tracking/chunk-send 15–22%, **light pe tick thread 18.7% → 0.3% (rezolvat #3815)**, scheduled ticks 15→10ms (#3834), spawners 1.6→0.5% (#3847), random ticks 7–10%, fluide ~4.5%.
- **Lecția lor**: „următorii 10× nu vin din a rade un singur thread — vin din rularea tick-ului pe mai multe nuclee fără a schimba ce ar face vanilla."

## 2. Tehnicile lor, mapate PE PROIECTUL NOSTRU (modurile+pluginurile rămân)

| Tehnică Horizon / Pumpkin / Paper | Status la noi | Următorul pas (Rust) |
|---|---|---|
| **SharedFrames**: chunk-ul comprimat o DATĂ pentru TOȚII jucătorii (XXH3 hash, așteaptă în loc să re-comprese) | ❌ packet_zlib comprimă per jucător per pachet | **CÂȘTIGUL ȚINTĂ: frame-cache în packet_zlib/net_stage — comprimă o dată, trimite la N jucători; invalidare la block change** |
| **Chunk cache** până se schimbă un bloc; re-trimitere = memcpy (5.3) | ❌ | același kernel de cache (faza 2) |
| **Tracker = deltas** (5.4/W2): change-log → encode o dată per entitate → la toți privitorii; grid jucători pe chunk-section; cadence vanilla exact | ⚠️ **kernelul `tracker_delta` EXISTĂ** | verificați firele în mod + măsurat CullHook-style |
| **Compress level ales prin măsurare** (zlib 6 = ei, Pumpkin 4) | ✅ **packet_zlib LEVEL deja ales și documentat** | menținut |
| **I/O pool (mio/epoll)1 pool, nu 2 fire/jucător; tick-ul doar push-uiește corpuri** | ✅ Arclight = Netty NIO workers (Java, nu e costul nostru) | nimic |
| **Prepared frames login/config** (5.2): encode o dată per start de server | parțial (protocol+6 hold = măsurat) | viitor: frame-uri login precompute |
| **`entity-batch`**: un pachet per tick cu toate schimbările de entitate (cap.8) | net_stage deja stopează per tick | verificat pe wire-ul vanilla |
| **Light off-tick** (18.7%→0.3%) | ❌ kernelul `light` EXCLUS din workspace (nu compila) | rebuild cu referință `soulshale-light` (Apache, push azi) |
| **Saving off-tick** (snapshot pe tick, workeri serializează) | ⚠️ item7h „chunk IO async" partially | verificat în config stabil |
| **Run-ahead pe lucru pur per-entity** (pathfinding/senzori/collision pe snapshot read-only, commit în ordine cu validare read-set) — exact forma kernelelor noastre | ✅ aceeași filozofie (cramming/cull = lucru pur pe loturi) | viitor: kernel de pathfinding/senzori |
| **Levels in parallel + barrier log** (4.1) | N/A pentru 1.16.5 preponderent overworld | păstrat pentru viziune |
| **Memorie: dă înapoi paginile după ultimul jucător** (5s/30s, pool-uri + cache-uri eliberate) | heap3G static | viitor: măsurat RSS după leave |
| **Pumpkin #4638**: batch per-client per-tick + mișcare din tracker + **sari peste lookup-ul packet-sent când nicio plugină nu ascultă** + far-player interval | net_stage = batch per tick ✓ | ideea „skip lookup când nimeni nu ascultă" = posibil în Arclight event path (măsurat) |
| **Eșecurile lor de NU repetat**: region-based entity ticking = 0 câștig + stutter mai rău; crowd mode = p99 mai rău; entity range 50% = 0 câștig | — | nu implementăm variantele lor dovedite proaste |
| **Paper (config-side, doar referință)**: entity <30% din tick, EAR, per-player-mob-spawns | — | NU mutăm performanța în config — regula ownerului: perf din Rust |

## 3. Planul lor de lucru (W0–W9) = model pentru al nostru

W0 bench care se repetă ±5% (avem hold/pair ✓) → W1 network front (I/O pool, prepared frames, chunk cache, level by measurement) → **W2 tracker deltas** → **W3 tick paralel exact** → W4 memorie/start → W5 saving off-tick → W6 fast path (−50% bytes) → W9 plugin API (<0.1ms/tick per plugin).
Ordinea noastră urmează aceeași: **bench verde → frame-cache (SharedFrames) → tracker_delta wired → light rebuild → pathfinding**.

## 4. Viziunea finală (ordonanța ownerului)

**server.jar/server.exe Rust** = singurul server, în care intră doar modurile noastre modificate; performanța din Rust (tick, rețea, compresie, tracking), zero moduri de performanță, zero tăieri. `horizon-mixins` (MIT) ne dă modelul de hooks source-level pentru momentul când modurile vor intra în engine-ul Rust — nu se rescrie de la zero, se atașează.
