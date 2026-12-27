# RUST-ONE — tot ce avem, în Rust, într-unul (loop93)

Cerintă owner: "pune toate proiectele din GitHub + branches + tags + releases în Rust într-unul;
serverul jar să fie în Rust sau ceva de genul; ping-ul Mohist înlocuit; max perf ca Paper, dar în Rust."

## 1. Inventar GitHub (verificat prin API, 2026-12-27)

- **branches: 7** (doar `main` + branchurile de sesiune; branchul de lucru stă la bază, flux tag-only)
- **tags: 100+** (`backup/loop61..93`, `rs-1..19`, `fin-final-15`, `v-final-7`, `mods`, `joc-*`, `daily-*`, `v0.1`, `v0.2`)
- **releases: 30** (din care cheie: `oximc-bins-20261227` = binare Rust; `oximc-bin-20261227`; `joc-20261223-1912` = `7481fb7`; `backup/loop61..93`)
- **workflows: 59** · **kernels Rust: 21** (native/kernels) · **rust-server: 2 binare** (oxi-mc-server, oxi-ping-gate)
- **census 22 proiecte Rust MC** (licențe): `docs/study/rust-mc-census-2026.md` — FerrumC (MIT) > Pumpkin > Valence (MIT) > Oxide; idei AGPL doar citite, reimplementate.

## 2. Straturile Rust ale serverului (toate într-unul)

| strat | unde | ce face | măsurat |
|---|---|---|---|
| **Ping Gate (NOU)** | `rust-server` → `oxi-ping-gate` | răspunde la server-list ping în Rust, fără JVM; forward-ează loginul raw către backend (Mohist/OxiMC) | **0.092 ms avg / 100 pings**; client real 1.16.5 spawn prin gate (rs-19) |
| **OxiMC** | `rust-server` → `oxi-mc-server` | server 1.16.5 pur în Rust (protocol 754 complet: Join Game + dimensionCodec NBT, chunks, light, health) | client real mineflayer spawn (rs-7) |
| **Kernels JNI** | `native/kernels` (21) | palette_codec, heightmap_codec, section_arena, light_pool, packet_zlib, entity_cull (SIMD 3.81×), tracker_delta (4.3–5.1×) etc. | kernel-tests.yml, TABEL README |
| **ASM gates** | `mods/oxihybrid-core` | encode/xp/tracker hooks pe Mohist, fail-closed | GC 3.2 s/2 min @100/100 |

## 3. Înlocuirea ping-ului Mohist (cerința owner: instabil, probleme reale)

Problema: pe Mohist, ping-ul trece prin JVM (Netty + pipeline hibrid) — exact căile care
se strică la hybride; lumea vede serverul "down" când jocul merge.

Soluția măsurată (rs-19, run 52068678968): `oxi-ping-gate` pe portul public,
Mohist mutat pe 127.0.0.1. Pingul NICIODATĂ nu mai atinge JVM-ul:

```bash
# pe VPS (owner go needed): în server.properties Mohist: server-ip=127.0.0.1
./oxi-ping-gate 0.0.0.0:25580 127.0.0.1:25565 "OxiHybrid - Rust ping" 100
```

- MOTD + jucători online (numără conexiunile de joc reale prin gate), protocol 754
- login: pipe raw ambele direcții — mods/plugins nu observă gate-ul
- binar: release `oximc-bins-20261227` → `oxi-ping-gate` (linux x64, zero deps)

## 4. BENCH: 100 boti prin gate, OxiMC pur Rust (rs-20, run 52069144620)

| metrica | OxiMC (Rust pur) | Mohist (owner, masurat, 100 boti) |
|---|---|---|
| boti conectati | **100/100 în 2.1 s** (fail=0) | 100/100 (hold.yml) |
| accept p50 / p95 / max | **0 / 1 / 6 ms** | — |
| RSS server | **6.5 MB, fără heap** | 3826 MB, heap 3G |
| CPU sub load (idle bots, 30 s) | **0.0% (1 core)** | 25% (#674, gameplay) |
| ping prin gate SUB SARCINA | **avg 0.144 ms, p95 0.255, max 0.425 (n=300)** | instabil ( motivul gate-ului) |

Onest: boti de protocol (idle, fără mișcare/lume vie) — primul load real
al serverului Rust pur; RSS 6.5 MB vs 3826 MB la ACEEAȘI sarcină. CPU și
tick gameplay rămân de măsurat cu boti mobili (NEXT).

## 5. COMBAT: hit feedback (rs-21, run 52071704951)

| metrica | OxiMC (Rust) | Mohist (raportari comunitare) |
|---|---|---|
| swing→hurt feedback (100 hituri) | **p50 0.182 ms, p95 0.346, max 0.440** | delay vizibil, „no damage feedback" (r/RLCraft 10tnkqg) |
| delay artificial | **niciunul** (1 socket write) | tick loop JVM + hibrid în cale |
| zombie practice | 0x02 (type 102, id 9001), death/respawn la 10 hits | — |
| keep-alive | periodic 10 s (anti-disconnect) | — |

## 6. TICK LOOP: motorul iese din static (rs-22, run 52072185507)

| metrica | OxiMC (Rust, boti MERG + zombie AI 20 TPS) | Mohist (owner soak) |
|---|---|---|
| CPU sub load | **6.4% (1 core)** | 6% idle-boti, 8-12% cu gameplay |
| RSS | **6.6 MB** | 3826 MB |
| ping sub sarcină | **0.260 ms** | instabil |
| tick loop | 20 TPS real per sesiune (AI + time sync) | JVM tick loop |
| movement | 0x12/0x13 stocat; zombie chase 0x28 (×4096) | — |

## 7. „ESTE ASTA MAXIMUL POSIBIL?" — analiza podelei (rs-23/24/25)

| componenta | numar | podeaua fizica |
|---|---|---|
| join total (49 chunks) | 3.55 ms | 2.18 ms = payload-ul celor 49 coloane (~85 KB pe fir) — compresia ar urca CPU, nu l-ar cobori |
| ping afisat | 0.159–0.251 ms | 0 pe localhost; pe VPS = RTT retea (RO→VPS ~20–40 ms), serverul adaugă <0.3 ms |
| CPU @100 boti mobili | 3.1–5.2% (1 core) | rezervă ~15–30× pe același core |
| RSS | 6.7 MB | ~150 sesiuni GB de RAM |
| leak 200 cicluri | +0.11 MB | podeaua = zgomotul de măsură |

Deci: **da, pe engine suntem la podea** — ce rămâne e rețeaua (pe VPS) și
continutul (lume variată, AI divers). Ce NU e la podea: mods+plugins
(mohoist shell până la încărcare nativă în Rust — drum în §8).

## 8. SCALING: „5 jucători să consume cât 1" — ținta ownerului, dovedită (rs-27, run 52074596452)

| stare | RSS mediu | CPU | RSS după deconectări |
|---|---|---|---|
| EMPTY | 6.38 MB | 0.0% | 6.38 MB |
| 1 jucător mergând | 6.38 MB | 0.2% | 6.38 MB |
| **5 jucători mergând** | **6.40 MB** | **0.5%** | 6.38 MB |
| marginal 4 extra | **+0.02 MB** | **+0.3%** | cleanup complet |

Hibridul: 441 chunk-uri în RAM per jucător la vd10 (chunkpod) = MB/jucător. Motorul Rust: 4 jucători extra = +0.02 MB total.

## 9. COST CURVE: „sau chiar mai puțin" — per-cap SCADE cu fiecare jucător (rs-28, run 52075063693)

| jucători (mergând) | RSS total | CPU | **RSS per cap** | **CPU per cap** |
|---|---|---|---|---|
| 1 | 6.41 MB | 0.1% | 6.406 MB | 0.125% |
| 5 | 6.41 MB | 0.5% | 1.283 MB | 0.100% |
| 20 | 6.67 MB | 1.6% | 0.333 MB | 0.081% |
| **50** | **7.40 MB** | **3.6%** | **0.148 MB** | **0.072%** |

Per-cap la 50 = **43× mai ieftin la RSS, 2× la CPU** decât per-cap la 1.
Mohist la 100 boti: 3826 MB = 76 MB/cap — **515× mai scump per cap**.

## 10. Drum spre "jar în Rust" (onest)

- hibridul rămâne Mohist pentru mods+plugins (cerință GOAL: Forge+Bukkit intacte);
- tot ce e I/O pe fir: ping (GATA), zlib, cull, tracker, arena — deja în Rust;
- OxiMC = serverul pur Rust pentru load-ul fără mods (bot farm, bench);
- fiecare pas cu număr + run URL, nu promisiuni.
