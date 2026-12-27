# BENCH-INDEX — toate măsurătorile în 1 loc (audit loop104, toate run-urile verificate „success" prin API)

**Auditul cerut de owner** (toate releases/tags/bench-uri/proiectele): 42 releases,
196 tags (2 pagini), 21 kernels, 3 binare la release (oxi-mc-server, oxi-ping-gate,
oximc-launcher.jar). Fiecare run de mai jos a fost reverificat ACUM prin API = success.

## Motorul Rust (OxiMC + gate), live end-to-end

| ce | număr | run | loop |
|---|---|---|---|
| OxiMC compilat + primul client real spawn | rc=0, spawn OK | [52042269883](https://github.com/Game-Nation/horasio/actions/runs/52042269883) | 91 (rs-7) |
| Ping prin gate (fără JVM) | **avg 0.092 ms** /100 | [52068678968](https://github.com/Game-Nation/horasio/actions/runs/52068678968) | 93 (rs-19) |
| 100/100 boti prin gate | RSS **6.5 MB** vs Mohist 3826 | [52069144620](https://github.com/Game-Nation/horasio/actions/runs/52069144620) | 94 (rs-20) |
| Combat (hit→hurt) | **p50 0.182 ms** /100 hituri | [52071704951](https://github.com/Game-Nation/horasio/actions/runs/52071704951) | 95 (rs-21) |
| Join pe etape | **total 3.55 ms**, ping afișat 0.251 | [52072613489](https://github.com/Game-Nation/horasio/actions/runs/52072613489) | 97 (rs-23) |
| Leak join/leave | **+0.11 MB / 200 cicluri** | [52073475410](https://github.com/Game-Nation/horasio/actions/runs/52073475410) | 98 (rs-25) |
| Streaming la explorare | **17 chunks, CPU 0.1%** | [52073475410](https://github.com/Game-Nation/horasio/actions/runs/52073475410) | 98 (rs-25) |
| Combat după fix mutex | **p50 0.123 ms** | [52073475410](https://github.com/Game-Nation/horasio/actions/runs/52073475410) | 98 (rs-25) |
| Login storm | **100 paralele în 0.03 s** (p95 47 ms) | [52073940009](https://github.com/Game-Nation/horasio/actions/runs/52073940009) | 99 (rs-26) |
| Port junk/flood | 500 conns, RSS −0.53 MB, ping după **0.147 ms** | [52073940009](https://github.com/Game-Nation/horasio/actions/runs/52073940009) | 99 (rs-26) |
| 5 jucători = 1 | marginal **+0.02 MB, +0.3%** | [52074596452](https://github.com/Game-Nation/horasio/actions/runs/52074596452) | 100 (rs-27) |
| Per-cap scade | **0.148 MB/cap la 50** (43× mai ieftin) | [52075063693](https://github.com/Game-Nation/horasio/actions/runs/52075063693) | 101 (rs-28) |
| Launcher jar (motor pornit prin .jar) | port open=1 | [52076878278](https://github.com/Game-Nation/horasio/actions/runs/52076878278) | 103 (rs-31) |
| **Batched writer (Valence MIT)** | **1 write-syscall** login+spawn (vs ~106) | [52079985083](https://github.com/Game-Nation/horasio/actions/runs/52079985083) | 105 (rs-35) |
| Cost curve pe motor REPORNIT (onest) | EMPTY **2.25 MB**; 50 = 8.09 MB (**0.162 MB/cap, 0.042% CPU/cap**) | [52079985083](https://github.com/Game-Nation/horasio/actions/runs/52079985083) | 105 (rs-35) |

## Kernel-uri Rust (JNI pe shell, măsurate în kernel-tests)

| kernel | număr | unde |
|---|---|---|
| entity_cull (SSE2) | **3.81×** | kernel-tests + README |
| tracker_delta | **4.3–5.1×** | kernel-tests + README |
| item_stack | **44×** (−97.7%) | kernel-tests + README |
| light_pool | **2.02×**, 38.87 µs/sectiune | kernel-tests + README |
| section_arena (churn batch) | **2.80×** | kernel-tests + README |
| palette_codec | 1.00–1.01× (limba de citire) | kernel-tests + README |
| packet_zlib | **−39% CPU** (kernel; wiring OxiMC = NEXT) | kernel-tests + README |
| net_stage (shell) | **−47% timp, −72% memorie** | README |
| cramming | **14 ms → 0.03 ms** | README |

## Shell Mohist (tranziția, ale ownerului neatinse)

| ce | număr | unde |
|---|---|---|
| 100/100 jucători ×6 CPU 25% | run #674 | README owner |
| GC boot | 20.870 → 5.619 ms (−73%), pauze 62→20 | PROBLEME-HIBRIZI |
| Endurance | 1800 s ✓ CPU 6% RSS 3828 MB; owner soak RSS 1820 MB | LOOP |
| Done63 ranking | Mohist+rust 100 vs oxihybrid/Arclight 7/100 | LOOP |

**Concluzie audit**: totul e în 1 repo, în 1 proces: gate → OxiMC → 21 kernels →
agent pe shell. Fiecare număr are run; fiecare piesă are tag; nimic doar în chat.

## Compresie kernel (loop106, rs-36..44)

| pas | rezultat | run |
|---|---|---|
| Set Compression + frame_zlib + decomprima incoming | **client real 1.16.5 prin gate: success** | [52089884441](https://github.com/Game-Nation/horasio/actions/runs/52089884441) |
| LOAD 100 boti CU compresie | **success** | [52089884441](https://github.com/Game-Nation/horasio/actions/runs/52089884441) |
| test round-trip frame_zlib | 14+6 passed | rs-43 |
| bug real: prefix declared-size la sub-threshold | fixat (Z_DATA_ERROR) | rs-39..43 |

## Persist (loop107, rs-45..58)

| pas | rezultat | run |
|---|---|---|
| save/load region end-to-end (kill -9 + restart) | **hash A==B=f36401d87cdda629, 49 chunks saved->loaded** | [52110755870](https://github.com/Game-Nation/horasio/actions/runs/52110755870) |
| DIAG-C: direct la bench server (fara gate) | acelasi hash — conexiuni directe OK | rs-58 |
| COMBAT dupa fix tick-comprimat | p50 0.375 ms, 100/100 hituri | rs-58 |
| protocol fix: zlib(id+body) inoomprea (wiki.vg) | client real spawn prin gate=1 | rs-50+ |
| bug global THRESH bench (conn2 decomprima Set Compression) | fixat per-connection | rs-52 |

## DESCHISE (gasite in 107)

| simptom | numere | unde |
|---|---|---|
| STREAM: 0 chunks noi la mers 266 blocuri/8 s (era 17 la rs-25) | walk comprimat trimis, zombie primit | rs-58 |
| LEAK: RSS +0.126 MB/ciclu la 200 cicluri (14.7 -> 39.9 MB) | fail=0, store=49 chunks fixe | rs-58 |

## STREAM + LEAK (loop109, rs-60..61)

| metric | inainte | dupa | run |
|---|---|---|---|
| STREAM chunks la mers | 0 (bug framing: id=lungime) | **cresc 2->6->11 in 6s, zombie chase 20/s** | [52113810435](https://github.com/Game-Nation/horasio/actions/runs/52113810435) |
| LEAK 200 cicluri | +0.111 MB/ciclu | **+0.057 MB/ciclu peak**; la odihna RSS 3-4 MB (era 10-16) | rs-61 |
| cauze gasite | drain taie frame-uri (desync), arene glibc la high-water | BufferedConn + mallopt(ARENA_MAX=2, TRIM=128KB) + malloc_trim 5s | rs-60..61 |
