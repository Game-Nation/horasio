# TOTUL ÎN 1 — proiectul pe o singură pagină

> Ultima actualizare: **rs-247 (2027-01-01)**.
> Regula paginii: fiecare cifră are o **dovadă pe care o poți deschide** (run,
> receipt pe [#68](https://github.com/Game-Nation/horasio/issues/68), tag).
> Ce nu e dovedit scrie „nemăsurat".
> Detalii fine: [RUST-PE-SCURT.md](RUST-PE-SCURT.md) (kernelii, pe lung) ·
> [BENCH-INDEX.md](BENCH-INDEX.md) (măsurătorile) · [INVENTAR-RS.md](INVENTAR-RS.md) (receipts).

---

## 1) Ce e asta, în 2 fraze

Serverul tău Minecraft **1.16.5 rămâne EXACT același** — aceleași moduri Forge,
aceleași pluginuri Bukkit, zero schimbări de comportament. Noi am adăugat
**31 de „nucleare" în Rust**: bucate de cod scrise de la 0, care preiau
lucrurile cele mai scumpe (compresie, lumină, decizii pe mobi, salvat lume)
și le fac de **3–28× mai repede**.

Dacă una dintre ele greșește, Java preia automat cu motorul vanilla
(**fail-open**) — serverul nu cade din cauza noastră, niciodată.

---

## 2) Numerele de care te uiți prima dată

| # | Ce | Cifra | Dovada |
|---|---|---|---|
| 1 | Ping la public (poarta Rust, fără JVM) | **0.092–0.26 ms** ( Mohist: 40–80 ms ) | [rs-19/58](https://github.com/Game-Nation/horasio/issues/68) |
| 2 | RAM la 100 jucători (motor pur) | **6.9 MB** vs 3826 MB | [rs-35](https://github.com/Game-Nation/horasio/issues/68) |
| 3 | Cost per jucător în plus | **0.162 MB · 0.042% CPU** — 5 jucători consumă cât 1 | [rs-35/58](https://github.com/Game-Nation/horasio/issues/68) |
| 4 | Capacitate (scara de lag) | **2000 boți simultani, ZERO morți**, lag p99 21 ms | [run 52396578321](https://github.com/Game-Nation/horasio/actions/runs/52396578321) |
| 5 | Tick cu jarul nostru (A/B, 100 boți) | **p50 −50%** (0.929 vs 1.874 ms), CPU −16%, boot −32% | [run 50489938059](https://github.com/Game-Nation/horasio/actions/runs/50489938059) |
| 6 | Compresie pachete (kernel) | **5.24×** mai repede, byte-identic | [#68](https://github.com/Game-Nation/horasio/issues/68) |
| 7 | Culling entități (SIMD) | **3.81×** (14.48 → 3.80 ns/cutie) | [run 50795707612](https://github.com/Game-Nation/horasio/actions/runs/50795707612) |
| 8 | Cramming mobi | **14 ms → 0.03 ms** per tick | [#68](https://github.com/Game-Nation/horasio/issues/68) |
| 9 | Lumina (motor complet, kernel-level) | **12–28×**; în jar: boot-proof | [#68](https://github.com/Game-Nation/horasio/issues/68) |
| 10 | Hibrizi, aceeași sarcină | **oxihybrid 100% — câștigător** (catserver-rust 82%, forge 81%) | [run 50613731364](https://github.com/Game-Nation/horasio/actions/runs/50613731364) |
| 11 | Scriere confirmată de server | place **35/35**, p50 = 2.0–2.5 ms | [run 52419968643](https://github.com/Game-Nation/horasio/actions/runs/52419968643) |
| 12 | Chunk salvat | **byte-identic după kill -9** (Anvil în Rust) | [rs-58](https://github.com/Game-Nation/horasio/issues/68) |

---

## 3) Cum e construit (schița pe o linie)

```
client Forge 1.16.5  (modurile tale, neschimbate)
   │  ping / login
   ▼
[ POARTA RUST ]        ping sub-milisecundă, MOTD din secunda 1,
   │                   limbo politicos pentru versiuni mai vechi
   ▼
[ HIBRID 1.16.5 ]      Arclight — încarcă modurile + pluginurile tale
   ▼                   exact ca un server obișnuit
[ AGENTUL nostru ]     jarul oxihybrid-core: O singură intrare JNI
   ▼                   pe pachet / tick, pe căile fierbinți
[ 31 KERNELI RUST ]    compresie · culling · decizii AI/fizică ·
                       lumină · redstone · NBT · salvat lume
```

---

## 4) Cele 31 de kerneli, pe grupe (scurt)

| Grupa | Câți | Cine | Ce-ți dă ție |
|---|---|---|---|
| **LIVE acum** | 6 | packet_zlib, packet_admit, entity_cull, long_map, clumps_xp, tracker_delta | viteză reală la fiecare pachet/tick, de azi |
| **WIRAT (1 apel/tick pentru tot lotul)** | 8 | ai_decide, physics_decide, hoppers, cramming, stove_cook, afk_idle, net_stage, gc_free | profilul Pufferfish, în Rust, cu zero alocări |
| **DATE REALE (noaptea de 1 ian)** | 4 | redstone, multiversion, nbt_tape, limbo | kernelii mănâncă DATELE TALE reale, nu sintetice |
| **COMPILED (în așteptarea call-site-ului)** | 13 | light_full (12–28×), section_arena, palette_codec, static_store, tick_budget, tick_loop, spatial_hash, light, light_pool, heightmap_codec, worldgen*, host, tracker FAZA 2 | următorul val de viteză, gata compilat |

\* worldgen_noise = port GPL, carantinat; se reimplementează clean-room în coadă.

Explicația fiecăruia „ca la prosti" → [RUST-PE-SCURT.md](RUST-PE-SCURT.md)

---

## 5) Ce s-a făcut zi cu zi (istoria recentă, receipts numerotate)

| rs | Ziua | Ce s-a făcut | Dovada |
|---|---|---|---|
| rs-243 | 1 ian | redstone pe DATE REALE (paleta din NBT) + refmap reparat (rs-238..242 erau no-op pe SRG!) + limbo în gate + save path curățat | [#298](https://github.com/Game-Nation/horasio/pull/298) |
| rs-244 | 1 ian | multiversion pe handshake-ul REAL + pool de producție 8 MiB armat la boot | [#299](https://github.com/Game-Nation/horasio/pull/299) · [release](https://github.com/Game-Nation/horasio/releases/tag/rs244-real-wirings-2027-01-01) |
| rs-245 | 1 ian | About: diagnosticul EXACT („token lifetime > 366 zile interzis") + TOT RUSTUL PE SCURT | [#301](https://github.com/Game-Nation/horasio/pull/301) |
| rs-246 | 1 ian | README la adevăr: 31 kerneli (era 29/25), LIVE-urile în tabele, endurance pe Arclight | [#302](https://github.com/Game-Nation/horasio/pull/302) · [release](https://github.com/Game-Nation/horasio/releases/tag/rs246-readme-adevarat-2027-01-01) |
| rs-247 | 1 ian | **TOTUL ÎN 1** (pagina asta) + rândurile stricate din README reparate | [#303](https://github.com/Game-Nation/horasio/pull/303) |
| RUST-MAX | 31 dec | census 53 proiecte cu licențe + cutia de unelte (asprof 4.6, JFR) + tag mare | [release](https://github.com/Game-Nation/horasio/releases/tag/rustmax-2026-12-31) |
| rs-235 | 31 dec | census + răspunsul „DA, cu dovezi" la „sunt cele mai bune?" | [#68](https://github.com/Game-Nation/horasio/issues/68) |

Toate receipts: [#68](https://github.com/Game-Nation/horasio/issues/68) (rs-198...rs-247) · ledgerul complet: [LOOP.md](LOOP.md) · inventarul: [INVENTAR-RS.md](INVENTAR-RS.md)

---

## 6) Cum verifici ORICE rând din paginile astea

1. **Receipt-ul** — issue [#68](https://github.com/Game-Nation/horasio/issues/68): fiecare pas are un comentariu numerotat rs-NNN.
2. **Run-ul** — fiecare cifră din tabele are un link de GitHub Actions care se deschide.
3. **BENCH-INDEX** — [docs/BENCH-INDEX.md](BENCH-INDEX.md): toate măsurătorile într-un singur loc.

Regula repo-ului: **fără cifre fără dovadă.** Ce nu e măsurat scrie „nemăsurat".

---

## 7) Ce urmează (coada, în ordinea randamentului)

| # | Piesa | De ce e următoarea |
|---|---|---|
| 1 | **FAZA 2 tracker** | cel mai mare câștig rămas: hot path-ul de tracking în Rust, consumatorii pool-ului gc_free |
| 2 | **ai_decide v2 cu A\*** (TickRust, MIT) | pathfinding pe mobi, țintă −26..−55% MSPT |
| 3 | **plugin host v2** | pluginurile pe ABI C nativ (stive 16 MiB, -Xrs, libjsig) |
| 4 | **endurance 24h + A/B 2000 boți** | dovezile finale: 0 creștere RAM, tick −35..45% |
| 5 | **worldgen clean-room** | înlocuiește portul GPL carantinat |
| 6 | **stove/item/light agent hooks** | nuclearele există; apelurile din agent rămân de pus |

---

## 8) Singura problemă cunoscută AZI (1 click de owner)

**About-ul repo-ului** arată un string vechi pentru că PATCH-ul pică la politica
organizației: *„Game-Nation forbids classic tokens with lifetime greater than
366 days"* (diagnosticul real: [run 53059212909](https://github.com/Game-Nation/horasio/actions/runs/53059212909)
— tokenul e OK ca scopes, doar expirația prea lungă).

**Fix**: regenerezi tokenul la github.com/settings/tokens cu **expirare ≤ 366
zile** (ex. 90 zile sau 1 an) → workflow-ul intră imediat singur. Sau:
organizations/Game-Nation/settings/policies → Personal access tokens →
permitere lifetime > 366 days.
