# OxiHybrid — 1.16.5, hibrid cu Rust pe căile fierbinți

Un singur hibrid ales: **Mohist + Rust „v7"** — 20 moduri Forge originale + 14 pluginuri Bukkit, jucătorii intră cu client Forge normal, Java 11, două javaagent-e, 15 librării `.so`. Fiecare cifră de aici are un log sau un test în spate. Ce nu e dovedit scrie „nemăsurat".

## Promisiunea, în scris (2026-12-25)

Fac **cel mai light și cel mai performant server hibrid cu putință**: **de 3 ori mai mulți jucători** pe aceleași 2 vCPU / 4 GB, cu **Rust peste tot ce mișcă** — tick, entități, rețea, hărți, economie de obiecte — **păstrând toate modurile și pluginurile noastre**. Nu tăiem funcționalitate ca să câștigăm cifre; când un mod stă în drum, îl înlocuim cu kernel Rust care face același lucru.

## Ce e dovedit azi

| Ce | Cifra | Dovadă |
|---|---|---|
| Acoperire funcțională hibrid | **100/100** teste, 6 runde la rând | rulări #665, #668, #674 |
| Cât aduce Rust față de stock | **+59** puncte (stock Mohist **41** → **100**) | A/B pe același lineup |
| Nativi încărcați și chemați | `nativ_activ=2 encode_gate=3 static_store=6 tracker_gate=1` | `bench/lineup/*-live.txt` |
| Contopire entități (Clumps → Rust) | **14 ms → 0,03 ms** pe operație | `native/kernels/cramming` |
| Culling entități SIMD | **3,81×** vs scalar | `native/kernels/entity_cull` |
| Stage de rețea | **timpi cu 47% mai mici, memorie cu 72% mai mică** | `native/kernels/net_stage` |
| Hard-limit de entitate pe un chunk | **1000 → 100** hash-uri (spatial_hash) | `native/kernels/spatial_hash` |
| Serverul live acum | `169.58.65.236:25574`, **20 moduri / 14 pluginuri**, **1735 MB**, **lag total 0** | Rulare 118, thread #68 |
| Boot / CPU | **78 s**, **25%** din 2 nuclee | rulările de live |
| Login | mediu **4,1 s**, p95 **10,8 s** (stock, dovedit) | issue #657 |

## Diferența față de celelalte (păstrată, ca să se vadă de ce Mohist)

| server | boot | CPU | RSS | GC (pauze / timp) | funcțional |
|---|---|---|---|---|---|
| forge simplu | 66 s | 2,5 nuclee | 1409 MB | 247 / 2526 ms | fără pluginuri |
| arclight | 100 s | 2,8 nuclee | 1477 MB | 290 / 4198 ms | **60/100** |
| catserver | 106 s | 2,6 nuclee | 1461 MB | 245 / 2661 ms | **8/100** |
| mohist stock | — | — | — | — | **41/100** |
| **mohist + rust v7** | **78 s** | **25%** | **1735 MB** | — | **100/100** |

Arclight costă ~12% mai mult CPU și ~58% mai mult GC decât Forge simplu la aceeași sarcină; CatServer a picat funcțional. **Mohist a câștigat pentru că pe el se pot atârna javaagent-ele și nativii noștri**, nu pentru că era cel mai rapid din cutie.

## Ce NU e dovedit (ca să nu-ți vând cifre goale)

| Ce | Stare |
|---|---|
| 3× jucători la TPS ≥ 19,5 | **nemăsurat** pe 30+ jucători; avem 4 de probă și 100 boți pe alt lineup |
| `.so` `tracker_delta` în jar | gate-ul se dovedește din log, lib-ul lipsește din release → de împachetat |
| `item_stack` (zItemStacker → Rust) | necris |
| 24 h fără lag | `lag_total=0` până acum; dovada lungă e pe masina (cron `lag-hourly.sh`) |
| RSS sub 2035 MB la 20+ jucători | **neplafonat** — Xmx/G1 de fixat |

## De unde furăm Rust (licențe verificate, SHA fix în thread #68)

**Se copiază (MIT / Apache-2.0 / BSD, cu NOTICE):** `hyperion` (Apache-2.0, streaming de entități), `MCHPRS` (MIT, multithreading de tick/redstone), `PicoLimbo` (MIT, login/ping), `valence` (MIT), `ferrumc` (MIT), `soulshale` (Apache-2.0), `feather` (Apache-2.0), `beichenmc`, `gritmc`, `pkmc`, `bamboo`, `Spinel`.
**Doar de citit, redeschis în Rust (GPL/AGPL/fără licență):** `Pumpkin` (GPL-3.0), `Calcite` (AGPL-3.0), `Coral`, `kittymc`, `CactusMC` (MPL-2.0), hibrizii Java (Mohist/Arclight/CatServer).

## Cum se rulează

Workflow-ul de live (`live.yml`) pornește **din tag, nu din branch**, ca să nu umfle diful: build Java pe Temurin 11, nativii se reinjectează din release, jarul urcă pe release `live-jar`, starea se postează pe thread #68. Pe mașină: `resurrect.sh` (minut) + `lag-hourly.sh` (oră).

## Regulile proiectului

1. Client Forge 1.16.5 normal intră fără să instaleze nimic; Rust nu atinge protocolul, registrele, ID-urile de bloc, handshake-ul.
2. Ce nu bate Java stă oprit: fiecare kernel are comutator și fallback.
3. Fără moduri de performanță de la alții în serverul final — doar ca să vedem cât loc mai are Rust.
4. **Zero dif din agent:** nimic informativ în branch; starea, arhiva și memoria trăiesc pe thread #68 și pe taguri, nu în fișiere.
5. Niciodată „nu se poate": 3 eșecuri → caut metoda altcuiva, alte 2 → las balta și trec mai departe.

## Structura

| cale | ce e |
|---|---|
| `native/kernels/` | **16 kerneli Rust** (62 fișiere `.rs`), teste de paritate + `no_alloc` |
| `mods/oxihybrid-core/` | modul Forge: mixin-uri, JNI, comutator nativ/Java |
| `tools/ci/`, `tools/live/` | build, probe, harness de live (arhivate pe #68) |
| `bench/hold/` | receipts: fiecare rulare reală cu cifrele ei |

Licența hibrizilor rămâne GPL (nu-i copiăm, îi rulum). Nu se comit jar-uri, date de lume, IP-uri sau tokenuri.
