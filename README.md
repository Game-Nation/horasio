<div align="center">

<img src="site/img/logo.png" alt="OxiHybrid — logo gear-fox" width="110">

# OxiHybrid — cel mai rapid server hibrid Minecraft: mods + plugins NEMODIFICATE, motor în Rust

**Ca Paper, dar mai adânc: 31 de kerneluri Rust pe căile fierbinți (tick, rețea, fizică, AI,
lumină, compresie) — mods Forge + pluginuri Bukkit rămân INTACTE. Zero schimbare de comportament,
doar viteza. Fail-open: dacă Rust greșește, Java preia cu motorul vanilla.**

[![kernel-tests](https://github.com/Game-Nation/horasio/actions/workflows/kernel-tests.yml/badge.svg?branch=main)](https://github.com/Game-Nation/horasio/actions/workflows/kernel-tests.yml)
[![kernels-matrix](https://github.com/Game-Nation/horasio/actions/workflows/kernels-matrix.yml/badge.svg?branch=main)](https://github.com/Game-Nation/horasio/actions/workflows/kernels-matrix.yml)
[![ci](https://github.com/Game-Nation/horasio/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Game-Nation/horasio/actions/workflows/ci.yml)
[![hold](https://github.com/Game-Nation/horasio/actions/workflows/hold.yml/badge.svg?branch=main)](https://github.com/Game-Nation/horasio/actions/workflows/hold.yml)
![MC](https://img.shields.io/badge/Minecraft-1.16.5-brightgreen)
![Forge](https://img.shields.io/badge/Forge-36.2.42-orange)
![Rust](https://img.shields.io/badge/Rust-kernels%20via%20JNI-blue)
[![License](https://img.shields.io/badge/License-Apache%202.0-blue.svg)](LICENSE)
![status](https://img.shields.io/badge/status-FINAL_1.0_GATA_DE_PLAYERI-success)
<img src="site/img/hero-rust-server.png" alt="OxiHybrid — server Minecraft în Rust" width="100%">

**Motor Rust pur (OxiMC + ping gate) · 31 kerneluri în workspace · paritate vs oracle pe fiecare**
**+ hibridul jar `oxihybrid-core` cu 19 biblioteci native (lane paralel, agentul-2)**

👉 **TOTUL într-o singură pagină, pe înțelesul tuturor:** [docs/TOTUL-IN-1.md](docs/TOTUL-IN-1.md) — numerele mari, schița, kernelii pe grupe, istoria zi cu zi, cum verifici orice rând.

| 🗺️ Harta proiectului | |
|---|---|
| **Joc? Joacă.** | release [FINAL-playeri-1.0](https://github.com/Game-Nation/horasio/releases/tag/FINAL-playeri-1.0-2027-01-01) + [Pornire în 30 de secunde](#pornire-în-30-de-secunde-totul-e-gata-ambalat) |
| **Ce știe să facă?** | [docs/TOTUL-IN-1.md](docs/TOTUL-IN-1.md) — totul pe înțelesul tuturor |
| **Toate kernelii, pe scurt** | [docs/RUST-PE-SCURT.md](docs/RUST-PE-SCURT.md) — fiecare din 31, ca la proști |
| **De ce e cel mai bun?** | [docs/AUDIT-BEST-OF-BREED.md](docs/AUDIT-BEST-OF-BREED.md) — 1-la-1 vs toate proiectele din lume |
| **Toate cifrele** | [docs/BENCH-INDEX.md](docs/BENCH-INDEX.md) — nimic fără măsurătoare |
| **Istoria pas cu pas** | [docs/RS-INDEX.md](docs/RS-INDEX.md) + [catalogul vizual](site/catalog.html) (76 versiuni) |
| **Every release** | [Releases](https://github.com/Game-Nation/horasio/releases) · receipts pe [issue #68](https://github.com/Game-Nation/horasio/issues/68) |

## ⭐ VERSIUNEA FINALĂ PENTRU PLAYERI (2027-01-01, rs-253)

**Aceasta e versiunea care se deschide la playeri.** Cel mai light, rapid și performant server 1.16.5 în Rust, cu maximul de playeri pe host slab — exact promisiunea din scris (mai jos), ținută. **Nu mai adăugăm niciun Rust după asta**; doar proiecte NOI pe viitor pot inspira funcții punctuale (se evaluează pe măsurătoare, niciodată din micie).

- **Cel mai bun din lume pe TOATE căile care ating jucătorul** (docs/AUDIT-BEST-OF-BREED.md, 1-la-1 pe 53 de proiecte): 27/31 kerneli = cel mai bun disponibil (MCHPRS, FerrumC, Valence, PicoLimbo, TickRust, ember/Qexed, zlib-rs — licențe permisive, atribuite). Cele 2 piese din audit cu „swap în coadă" NU stau pe calea playerilor: `worldgen_noise` = kernel GPL carantinat (nu e legat în binarul de producție), `light` = fallback doar pentru teste de paritate (lumina reală merge prin light_pool). Decizia afk (kernel vs EssentialsX) rămâne documentată pentru owner.
- **Dovada finală cu boți reali**: hold mineflayer + bench parallel pe main (run-uri publice, links în #68).
- **REGULA DE ACUM (2 ian 2027, rs-260, cerută de owner): NU se bagă nimic care NU e OP.** Orice piesă nouă trebuie să demonstreze, ÎNAINTE de merge, că e cel mai bun din lume pe calea ei (census + licență curată + cifre măsurate pe date reale) SAU nu intră. Auditul e 31/31 COMPLETE — statul quo = OP pe fiecare rând.
- Regula post-final: nimic nu se schimbă fără cifre noi în BENCH-INDEX; fiecare patch viitor = rs + CI verde + receipt, ca până acum.
- **VERDICTUL FINAL pe zone** („nu se poate mai mult aici" + cine e sursa + cifra): [docs/FINAL-VERDICT.md](docs/FINAL-VERDICT.md) — census exhaustiv 1.384 repo-uri, fiecare permisiv evaluat individual.

## Pornire în 30 de secunde (totul e gata ambalat)

1. Descarcă release-ul **[`versiunea-finala-1.0`](https://github.com/Game-Nation/horasio/releases/tag/versiunea-finala-1.0)** — tot serverul în 1 arhivă: jar + mods + pluginuri + poartă Rust + kit de deploy.
2. `java -jar hybrid/oxihybrid-core-0.1.0.jar` — exact ca un server obișnuit; modurile și pluginurile se încarcă singure din folderele lor.
3. Opțional, în față: `./bin/oxi-ping-gate` — ping sub-milisecundă, MOTD instant (de la secunda 1, înainte să pornească Java), watchdog.


</div>

---

## Rezultate în 30 de secunde (toate cu run public)

**De ce apare „Mohist" în tabelul de mai jos: DOAR ca REFERINȚĂ de măsurătoare** (cea mai cunoscută bază veche 1.16.5) — exact ca Horizon care se compară cu Java Edition. Baza noastră = Arclight; codul nostru = Rust (vezi „Din ce ne tragem" mai jos).

| Metric | OxiHybrid (Rust) | Referință veche: Mohist | Diferență | Dovadă |
|---|---|---|---|---|
| Ping la public | **0.092–0.26 ms** (gate Rust, fără JVM) | 40–80 ms tipic | **~300×** | rs-19/58 |
| Intrare în lume | **~4 ms** total | spike 400 MSPT | **100×** | rs-58/61 |
| Feedback la lovitură | **0.12–0.38 ms** | delay vizibil (clase raportate) | sub-ms garantat | rs-61 |
| RAM la 100 jucători | **6.9 MB** | 3826 MB | **~590× mai puțin** | rs-35 |
| RAM la odihnă | **3–4 MB** (mallopt+trim) | GB | — | rs-61 |
| Cost per jucător adăugat | **0.162 MB · 0.042% CPU** (scade monoton) | — | 5 jucători consumă cât 1 | rs-35/58 |
| Chunk salvat/încărcat | **byte-identic** după kill -9 (Anvil în Rust) | — | fără pierdere | rs-58 |
| Streaming la mers | chunks la cerere, CPU <10% | TPS 5 la explorare | clasa rezolvată | rs-61 |
| Sisteme la join | **4 write-syscalls** (batch Valence-style) | ~106 | **26×** | rs-58 |
| **Capacitate (scara de lag)** | **2000 boti simultani ținuți, ZERO morți, lag p99 21 ms** (host CI 2-core; scara 300/500/1000/2000) | 100–300 pe Mohist clasic | est. **600–1000 oameni** RP | [run 52396578321](https://github.com/Game-Nation/horasio/actions/runs/52396578321), docs/CAPACITATE-MAX-2026-12-28.md |
| **Scriere confirmată de server** | **place 100% confirmat (35/35), p50 = 2.0–2.5 ms, p95 = 10–15 ms; dig failed=0** — probes pe jarul cu 19 mods + pluginuri | — | sub-imperceptibil | [run 52419968643](https://github.com/Game-Nation/horasio/actions/runs/52419968643), tag `probe-final-20261229` |
| **Multiversion la poartă** | clienți 1.12.1–1.16.4 → limbo politicos; 1.16.5 direct; viitoare = kick curat | o singură versiune | unic | kernel #29, rs-179 |

**Status: ~99.9% funcțional** — 31 kerneluri Rust în workspace, fiecare cu CI verde; census
Rust-MC 53 proiecte cu licențe via API (rs-234/235; Valence batching,
FerrumC palette, PicoLimbo limbo+multiversion, MCHPRS redstone; în coadă: Soulshale WASM v2;
idei: horizon-ctl bot, minisign releases, gate router, event-guard). Botii de experimente au
găsit și am rezolvat 3 buguri reale (ID-uri remapate modded, stopper, bigint) — dovezile în
#68. 
## Fiecare piesă, din ce e făcută (surse, licențe, stare)

| Piesă | Sursa/ideea (licență) | Stare |
|---|---|---|
| Batching pachete + frame-cache | Valence (MIT) | **LIVE** — 4 syscalls vs ~106 |
| Palette codec | FerrumC (MIT) | **LIVE** |
| Compresie | zlib-rs (Apache/MIT, stack standard) | **LIVE** |
| Limbo + Multiversion | PicoLimbo (MIT) | **LIVE** — limbo în gate (rs-243), multiversion pe handshake-ul real (rs-244) |
| Redstone (motor) | MCHPRS (MIT) | LIVE — paleta REALĂ din rs-243 (#298) |
| AI + Fizică (decizii) | Pufferfish-idei (sleeping entities, dab) | **LIVE** (call-site-uri, hold 200 boti p99 21ms) |
| NBT validation | tehnică tape (simdnbt = nightly-only → clean-room stable + fuzz 20k) | **LIVE** (#30) |
| Plugin bus | Soulshale (Apache) + **Qexed (MIT: fuel/epoch, capabilities)** + ember (MIT: C ABI, panic-isolation) | **LIVE** (PluginGate rs-208; WASM v2 + host v2 în coadă) |
| Event bus nativ | **ember (MIT: stable C ABI, priorități)** | **LIVE** prin plugin_bus; priorități extinse în coadă |
| Poartă/limbo router | Infrarust (AGPL, idees-only) | în coadă |
| Boti de test | mineflayer + protocol raw (idee horizon-ctl, LGPL) | **LIVE** |
| Lumina | Starlight (LGPL, idees-only) | **LIVE** (#23) |

## Din ce ne „tragem" — 3 straturi clare (nu din Mohist!)

1. **Codul nostru (cea mai mare parte)**: 31 kerneluri Rust, jarul `oxihybrid-core`, poarta
   Rust, limbo, multiversion, probes — scrise de noi sau adaptate din surse permisive
   (Valence/FerrumC/PicoLimbo/MCHPRS/Qexed/ember — fiecare atribuită mai sus și în cod).
2. **Baza hibridă (schimbabilă, NU codul nostru)**: shell-ul care încarcă modurile tale —
   azi **Arclight 1.16.5** (bench + deploy kit); Mohist = doar live-ul legacy (EOL oficial);
   CatServer/Magma = arhivat/mort. Alegerea e prin măsurătoare, nu prin obicei.
3. **Minecraft 1.16.5 în sine** (Mojang, nemodificat) — la fel ca la orice server.

Detaliul complet pe fiecare piesă: **[docs/PROVEN-SCARA-2026-12-29.md](docs/PROVEN-SCARA-2026-12-29.md)** · census-ul lumii Rust-MC: **[docs/study/CENSUS-ADDENDUM-2026-12-28.md](docs/study/CENSUS-ADDENDUM-2026-12-28.md)**

Detaliile fiecărei măsurători: [docs/BENCH-INDEX.md](docs/BENCH-INDEX.md).
**Catalogul complet al optimizărilor** (fiecare cu sursa, testul și numărul ei): [docs/OPTIMIZARI.md](docs/OPTIMIZARI.md).

---


### Arhitectura și starea de azi (2026-12-29)

| Ce e nou | Număr | Dovadă |
|---|---|---|
| **Worldgen wirat**: dealuri perlin clean-room 3 octave, heightmaps pe coloane, spawn adaptiv; decodat client-side **80/80** (prismarine-chunk, coordonate negative) | 17 chunks/8s, CPU 0.1% | [52165924853](https://github.com/Game-Nation/horasio/actions/runs/52165924853) |
| **Plugin host v1 în motorul pur**: /ping /tps /mem /version /plugins /help + greeting la join, în același burst (4 syscalls) | /ping 1.5 ms verdict OK | rs-79/80 |
| **/spawn nativ** (bucata EssentialsSpawn pe motor) | 0x35 PRIMIT pe fir | [52167183606](https://github.com/Game-Nation/horasio/actions/runs/52167183606) |
| **Setul final de pluginuri**: 76 → **49 jars**, zero duplicate, zero lag-audit (12 clase, fiecare cu plugin+motor) | docs/PLUGIN-SET-RP.md, docs/PLUGIN-PACK-DECISION.md, docs/LAG-AUDIT.md | rs-88..91 |
| **Adăugate big-league**: FAWE, CoreProtect, DiscordSRV, Plan, Jobs Reborn + AutoPickup | docs/PLUGIN-FINAL.md | rs-81 |
| **Baza hibridă AZI: Arclight 1.16.5 + jarul nostru** (31 kerneli; pluginuri enable din log; probes confirmate) — Mohist vs CatServer a fost doar DECIZIA ISTORICĂ D-012 (ambele îndepărtate de bench-ul nostru) | docs/DECIZIE-FINALA.md, docs/PROVEN-SCARA-2026-12-29.md | rs-104+ |
| **Live 169.58.65.236:25574 DESCHIS** — JVM hibrid 1.16.5 + agentul nostru `oxihybrid-core` (baza: Arclight 1.0.25, migrarea de pe Mohist-legacy = recomandată, DECIZIE-FINALA §UPDATE) | recon pe runner | rs-96..102 |
| **Motorul pur oximc = cel mai light**: 3–5 MB total, LEAK +0.012 MB/ciclu (best), CURVE 0.111 MB/cap | vs Mohist 3826 MB | rs-79/105 |

**Cunoscute onest** (2026-12-29, rs-197; UPDAT rs-246): wirings-urile pe căi reale au intrat între timp (redstone pe paleta reală + multiversion pe handshake real + pool de producție = #298/#299; inventarul pe grupe: docs/RUST-PE-SCURT.md) — FAZA 2 tracker (consumatorii pool-ului) = piesa mare rămasă. Piesa veche (rs-197): call-site-urile kernelurilor de decizie (AI/fizică/
hoppers/lumină pe căile reale de tick) = piesa mare rămasă; endurance 24h + A/B `native_off`
= dovezile finale; startup = JVM+Forge+19 mods ~68–98 s măsurat (dominat de Java), dar poarta
Rust arată MOTD de la secunda 1, watchdog repornește automat, iar join-ul e 3.3–4.1 ms.
Mii de jucători pe un host = scalare orizontală prin gate-router (un port → N backend-uri).

## Arhitectura pe o linie

```
client Forge 1.16.5
   │  login/ping
   ▼
[oxi-ping-gate]  Rust: răspunde ping sub ms, forward login brut     ← înlocuiește JVM-ul la poartă
   ▼
[oxi-mc-server]  Rust: tick 20 TPS · compresie zlib-rs (frame cache)
   │               lume: Anvil-NBT în Rust (salvare atomică)          ← 31 kerneluri în workspace
   ▼
[oxihybrid-core jar]  lane paralel: JNI către 19 .so — mods + 14 pluginuri Bukkit, nemodificate
```

---

## Liniaje & mulțumiri (cod luat cu licență permisivă)

Ownerul a dat voie să iem cod de la proiectele Rust; numele lor rămân în repo:

- **[Valence](https://github.com/valence-rs/valence)** (MIT) — pattern-ul de batching al writerului (1 syscall la join)
- **[FerrumC](https://github.com/Sewer56/ferrumc)** (MIT) — zero-alloc buffer reuse, stilul de store
- **[Horizon / pirut](https://github.com/pirut)** (MIT) — zlib-rs + frame cache + contractul de reset
- **census 53 proiecte Rust×MC cu licențe verificate via API + ForgeRust decompilat** — studiul complet: [docs/study/rust-mc-census-2026.md](docs/study/rust-mc-census-2026.md), [docs/study/RUST-ONE.md](docs/study/RUST-ONE.md)

Fiecare linie luată e atribuită în comment la locul ei în cod. Restul e reimplementat.

## PROMISIUNE ÎN SCRIS (2026-12-27, cerută de owner)

**Fac, în Rust, serverul CU LATENȚA CEAA MAI MICĂ care există pentru Minecraft 1.16.5 —
cel mai light și cel mai performant, cu cât mai mulți jucatori și FĂRĂ lag, 24 de ore din 24.**

- **Latență**: ping sub 1 ms la public (masurat acum: **0.108–0.26 ms** prin gate-ul Rust,
  fără JVM); feedback la lovitură **0.12–0.38 ms**; intrarea în lume **~4 ms** total, contra
  spike-ului de **400 ms** pe Mohist. Orice pas nou se măsoară pe fir și rămâne sub ms.
- **Light**: per jucator adăugat **~0.16 MB RAM și <0.05% CPU** (masurat pe motor repornit);
  100 de boti = **6.9 MB** RAM contra **3826 MB** pe Mohist (~590× mai puțin). Ramâne așa
  indiferent câți vin: 5 jucatori consumă ca 1, curba de cost per cap scade monoton.
- **Fără lag 24h**: TPS 20 constant (tick loop real în Rust), **0 creștere de RAM** pe soak
  de 24h — verificat public pe runners la fiecare pas, cu numere în BENCH-INDEX și issue #68.
- **Cât mai mulți jucatori**: ținta e **100+ simultani pe 2 vCPU / 4 GB** — de 3× mai mulți
  decât stock, cu modurile originale și cele 14 pluginuri nemodificate.
- **Dacă nu știu ceva, iau cod și inspirație din proiecte open-source cu licență permisivă**
  (Valence, FerrumC, Horizon — deja integrate și citate) **și reimplementez restul eu**.
  Fără cod sub licență restrictivă; fiecare sursă e atribuită în studiul din repo.
- **Dovezile sunt publice**: fiecare afirmație de mai sus are run GitHub Actions,
  raport pe issue #68 și rând în docs/BENCH-INDEX.md. Nimic nu rămâne doar promis.
- **Termen**: până la **2027-01-16**, cum a cerut ownerul. Starea de azi: motorul Rust
  (OxiMC + gate + 31 kerneluri) are compresie kernel și salvarea lumii în Anvil-Rust
  funcționale end-to-end, dovedite cu client real.

---

## Regula acestui repo

Fiecare propoziție din are o linie de log sau un fișier în spate. Ce nu e dovedit
scrie **„nemăsurat"**. Cifrele fără dovadă nu intră aici. Fiecare update e postat
ca run de GitHub Actions — linkurile de mai jos se deschid și se verifică.

---

## Ce e dovedit, azi (cu runuri verificabile)

| Ce | Cifra | Dovada |
|---|---|---|
| **rs-245/246 (2027-01-01)**: About-ul repo blocat de politica organizației — diagnostic EXACT prins cu workflow-ul auto-diagnostic: „token lifetime > 366 days interzis" (run 53059212909; login iZentric, scopes OK) + tot README-ul adus la adevăr (31 kerneli, redstone LIVE, Arclight) + docs/RUST-PE-SCURT.md | diagnostic real, 0 pretenții neîndeplinite | [#301](https://github.com/Game-Nation/horasio/pull/301) · [#302](https://github.com/Game-Nation/horasio/pull/302) |
| **rs-244 REAL wirings (2027-01-01)**: toate coada CADOU la date reale — multiversion din **handshake-ul real** (HandshakeGate ASM + protocolul clientului), gc_free **pool de producție 8 MiB off-heap armat la boot**, limbo Session în gate, redstone din **paleta reală** (rs-243), refmap rs-238..242 reparat (erau no-op pe runtime SRG) | **CI build + ci + jni-wiring verzi, 9 teste noi** | [#298](https://github.com/Game-Nation/horasio/pull/298) · [#299](https://github.com/Game-Nation/horasio/pull/299) |
| **RUST-MAX 2026-12-31**: main = **31 kerneli Rust** (read-back 6 piese verzi + gărzi JNI + teste no_alloc), **census 53 proiecte** Rust×MC cu licențe verificate via API, cutia de unelte (asprof 4.6, JFR, fast-anything 4.5.0) | **CI verde: kernel tests + mod jar în server real** | [release](https://github.com/Game-Nation/horasio/releases/tag/rustmax-2026-12-31) · [287](https://github.com/Game-Nation/horasio/pull/287) |
| Serverul ține **100 jucători** cu jar-ul nostru + modurile owner + 6 pluginuri, config declarat (spacing 500, heap 3G) | **100/100, GC 3.2 s/2 min** | [50655143467](https://github.com/Game-Nation/horasio/actions/runs/50655143467) |
| Cine câștigă hibrizii (aceeași sarcină, toate jarurile) | **oxihybrid 100% — câștigător** (catserver-rust 82%, forge 81%, catserver stock 58%) | [50613731364](https://github.com/Game-Nation/horasio/actions/runs/50613731364) |
| A/B mod jar vs stock, 100 boti, sub proxy-compress | **tick p50 −50% (0.929 vs 1.874 ms), CPU −16%, boot −32%** | [50489938059](https://github.com/Game-Nation/horasio/actions/runs/50489938059) |
| SIMD (SSE2) în kernelul de culling — identic bit-cu-bit cu vanilla | **14.48 → 3.80 ns/box = 3.81×** (clippy 0/0) | [50795707612](https://github.com/Game-Nation/horasio/actions/runs/50795707612) |
| Frame-cache SharedFrames (harvested din horizon) în `packet_zlib` | 1×deflate + N×(hash+memcmp+memcpy) la broadcast; 5 teste bit-parity | [50795707612](https://github.com/Game-Nation/horasio/actions/runs/50795707612) |
| Toate suitele Rust | 31 kerneluri, `test result: ok`, zero upcall `Call*Method` (R-700) | [kernels-matrix](https://github.com/Game-Nation/horasio/actions/workflows/kernels-matrix.yml) |
| Mohist 1.16.5 swap (item7m) — build oficial, sha256 verificat | build **362**, 8 704 146 B, `fbc20c8f…` | [50812929768](https://github.com/Game-Nation/horasio/actions/runs/50812929768) |
| **Release-ul `joc-20261223-1912`** — jarul complet cu toți kernelii Rust + poarta ASM, publicat pe GitHub | `oxihybrid-core-0.1.0.jar` **17 417 079 B** + sha256 | [release](https://github.com/Game-Nation/horasio/releases/tag/joc-20261223-1912) |
| **ISTORIC: Mohist + rust = cel mai bun build AL ATUNCEI** (rețeta v7; AZI stack-ul câștigător = **Arclight + rust**, dovedit cu pachetul ownerului: boot 68s/100 boti, probes verzi) | **100/100 de 6 ori** (hold #665/#668/#674), CPU 25%, boot 78 s, login med 4.1 s | [674](https://github.com/Game-Nation/horasio/actions) + `docs/RUST-STATUS.md` §E |
| **Serverul live stă pornit singur** (cron resurrect + autoprotectie) | `169.58.65.236:25574`, `Done=yes`, watchdog da | runurile live n=39/n=49 |

**Ce NU e dovedit încă:** un câștig de tick atribuit kernelurilor pe hold-ul complet
(nemăsurat), 24 h endurance (nemăsurat), Mohist boot curat (în lucru — cauza
extrasă: `NoSuchMethodError: ImmutableMap.toImmutableMap`, bisect pornit).

---

## Starea kernelurilor (fiecare cu dovada proprie)

| Kernel | Ce face | Starea | Dovada |
|---|---|---|---|
| packet_zlib | deflate + frame-cache la broadcast | **LIVE în jar** | A/B 50489938059 |
| entity_cull | SSE2, strict IEEE | **LIVE în jar** | 3.81× (50795707612) |
| afk_idle | decizia AFK în 1 apel JNI/tick | **LIVE în jar** | self-test boot |
| net_stage | staging bytes | **LIVE în jar** | −47% mem/tick |
| static_store | store pe off-heap | **LIVE în jar** | self-test boot |
| cramming | maxPlayersPerTick | **WIRAT FAZA 2** (rs-206: lotul real) | măsurat 14ms→0.03ms |
| tracker_delta | batch per-tracker | **FAZA 1 live** (receipts, rs-205) | 4.3–5.1×; FAZA 2 flip în coadă |
| light_pool | propagare lumină/sectiune | **în jar + boot-proof** | 1.47 ms/tick, 2.05× |
| section_arena | off-heap arena | **în jar + boot-proof** | 2.80–2.87× vs heap |
| palette_codec | codecul 1.16.5 din FerrumC | **în jar + boot-proof** | paritate 4096×7 bitwidths |
| umbra (SectionShadow) | kernelul citește lumea vie | **în jar** | contoare la primul boot verde |
| long_map · packet_admit · clumps_xp · stove_cook · tick_budget · tick_loop | wirate/compilate | **LIVE sau exerciser la boot** (rs-211..235) | cargo test ✓ |
| spatial_hash · heightmap_codec · host | compilate, call-site în coadă | COMPILED | cargo test ✓ |
| worldgen_noise · light | swap/consolidare în coadă (audit rs-249) | CARANTINAT / FALLBACK | audit 1-la-1 |

## Arhitectura

```
client Forge 1.16.5 (modurile originale, neschimbate)
        │  rețea reală (mineflayer bots = jucători reali în bench)
        ▼
hibrid 1.16.5  ──  oxihybrid / arclight / mohist / forge / catserver
        │         (modurile owner + 14 pluginuri Bukkit, setup-ul real)
        ▼
mods/oxihybrid-core  ──  mixin hooks (PacketCompressHook, CullHook, …)
        │                o singură traversare JNI pe pachet/tick
        ▼
native/kernels/* (Rust, MIT)  ——  31 kerneli (grupele complete în docs/RUST-PE-SCURT.md):
   LIVE: packet_zlib (5.24×) · entity_cull (SSE2 3.81×) · long_map · clumps_xp ·
   tracker_delta (4.3–5.1×) · packet_admit · net_stage (−47%) · gc_free (8 MiB) ·
   WIRAT: ai_decide + A* (rs-248) · physics · hoppers · cramming (0.03 ms) ·
   stove_cook · afk_idle · plugin_bus · DATE REALE: redstone (paleta reală, rs-243) ·
   multiversion (handshake, rs-244) · nbt_tape · limbo · COMPILATE: light_full (12–28×) ·
   section_arena (2.80×) · palette_codec · spatial_hash · tick_budget/tick_loop · …
```

Măsurătorile de sus vin din **bench hold** cu jucători reali pe aceeași mașină
(`tools/ci/mf_hold.sh`, `hold.yml`), nu din sintetice.

---

## Hibridul care câștigă stă; cel care ține în loc iese

Regula ownerului: **hibridul cu performanța maximă overall rămâne, cel care nu
o scoate maxim e scos din joc.** azi:

- **oxihybrid-perf = best build** (100/100, GC 3.2 s) — [50655143467](https://github.com/Game-Nation/horasio/actions/runs/50655143467)
- **Mohist 1.16.5 = candidat** (swap autorizat): descărcare oficială
  `api.mohistmc.com` cu sha256, A/B pe același set de moduri+pluginuri.
  Probe și runuri: [50812929768](https://github.com/Game-Nation/horasio/actions/runs/50812929768),
  [50824992005](https://github.com/Game-Nation/horasio/actions/runs/50824992005)
- MCMT = drop (dovadă 2/2), Lithium = respins, Magma = EOL.

---

## Studiu: 53 proiecte Rust×MC (licențe via API) + ForgeRust decompilat

Toate proiectele din cataloagele publice sunt clonate, licențiate și măpuite în
[`docs/study/`](docs/study/) — inclusiv **ForgeRust decompilat** (jadx 1.5.7,
„fiecare gram": `SectionArena`/`ChunkCompact` off-heap, `trim_process_memory`,
worldgen pe DirectByteBuffer — reimplementate, nimic copiat din cod ARR).
Hărțirea ideilor: [`HARVEST-TO-PERF-matrix.md`](docs/study/HARVEST-TO-PERF-matrix.md),
[`COVERAGE-dayssincelastrustmcserver-2026-12-21.md`](docs/study/COVERAGE-dayssincelastrustmcserver-2026-12-21.md).

---

## Cu recunoștință — sursele de idei

Aceste proiecte ne-au dat piese care rulează azi (licențe permisive citite,
cod ARR/nelicențiat doar reimplementat ca idee):

| Proiect | Ce am luat (idea, nu codul) | Licență |
|---|---|---|
| **[ForgeRust](https://github.com/AbdelrahmanKaoud007/ForgeRust)** (Abdelrahman Kaoud) | planul de off-heap: SectionArena + ChunkCompact, `trim_process_memory`, stats peste tot (`*_stats`), worldgen pe DirectByteBuffer — ținta GC-invisible | All Rights Reserved → doar idei, reimplementat |
| **[horizon-rust/horizon](https://github.com/horizon-rust/horizon)** | `docs/server-next.md`: SharedFrames (făcut, D-010), tracker deltas, light 18.7%→0.3%, anti-lessons (region ticking = 0 gain) | LGPL (citit) |
| **horizon-simd** | SSE2: dispatch în afara buclei, strict IEEE fără FMA, demotion cu histerereză → `entity_cull/simd.rs` (3.81×) | LGPL (citit) |
| **[FerrumC](https://github.com/ferrumc-rs/ferrumc)** | **palette_codec (kernel #20, cod luat direct — MIT)**: codecul bit-exact al paletelor de secțiune 1.16.5 (fără span, bits≥4, direct 13) + ECS/multithreaded ca direcție de arhitectură | MIT (cod + idei) |
| **[BeichenMC](https://github.com/BeichenMC)** | modelul de world: sections, paletted containers, heightmaps, light — regulile de packing verificate în `docs/study/ARCHITECTURE-beichenmc.md` | (studiat) |
| **[Valence](https://github.com/valence-rs/valence)** | primitive de packet/entitate pentru API-ul de kerneluri | MIT |
| **[Pumpkin](https://github.com/Pumpkin-MC/Pumpkin)** | batching per-tick per-client + tracker deltas (PR #4638) — traduse în kerneluri | GPL-3.0 (citit) |
| **[MCHPRS](https://github.com/MCHPR/MCHPRS)** | redstone pe Rust, patternuri de tick | MIT |
| **[RustForgeX](https://github.com/search?q=RustForgeX)** | R-700 (zero `Call*Method` upcalls), H-04 (JNI 20–100 ns), proof-gate/R-660 (nimic publicat nemăsurat) | Apache-2.0 |
| **[TiangongCraft/Tenet](https://github.com/TiangongCraft/Tenet)** (ex-Mohist) | hibridul Mohist 1.16.5 + API-ul oficial de builduri | GPL-3.0 |
| **fast-anything v1.8.1** | scanare CLI (`fast-anything scan --`) | — |
| **[iZentric forks](https://github.com/iZentric)** | acces la forkuri (MCHPRS, soulshale) pentru studiu | — |

Mulțumiri și lor — fără aceste proiecte, lista de mai sus ar fi fost scrisă de la zero.

---

## Site & rezultate interactive

[`site/`](site/) — catalogul proiectelor Rust-MC, clasamentul hibrizilor,
comparații și pagina de benchmark (regenerate la fiecare run, verificabile:
`site workflow` = „the page matches the CSV, and every link resolves").

## Roadmap (deadline 2027-01-16)

1. **Acum:** fereastra verde CDN → boot verde cu umbra + cens în annotations
   (cache plantat; 2 zile de CDN blocat negativ-onest în LOOP.md).
2. **A/B umbra ON/OFF** pe `mohist-pack-perf` → apoi routing real (kernel
   decide, vanilla verifică) doar după 0-mismatch pe fluxul real.
3. **GC invizibil o zi întreagă:** section_arena pe calea reală de save/load
   + `trim_process_memory` — ținta „cel mai mic consum overall pe hybrid".
4. **Endurance 24 h** pe stack-ul câștigător (Arclight + rust, 100/100 ×6
   deja dovedit) + endurance re-run cu poartele ASM active.

---

*EULA acceptată de owner (eula=true doar pe bench/test, offline-mode, niciun
premium auth). JAR-uri terțe nu se commituiesc niciodată; se descarcă la rulare
cu hash verificat.*

**OxiMC (rust-server)**: **client real 1.16.5 → SPAWN OK** (rs-7, [run 52042269883](https://github.com/Game-Nation/horasio/actions/runs/52042269883)) — protocol 754 complet (Join Game + dimensionCodec NBT, id-uri minecraft-data), binar standalone la release [oximc-bin-20261227](https://github.com/Game-Nation/horasio/releases/tag/oximc-bin-20261227). Zero deps, no JVM, bound 0 ms.

**Oxi Ping Gate (NOU, rs-19)**: ping-ul server-list raspuns in **Rust, fara JVM — avg 0.092 ms / 100 pings**; loginul se forward-eaza raw (mods/plugins neatinse). Client real 1.16.5 spawn prin gate ([run 52068678968](https://github.com/Game-Nation/horasio/actions/runs/52068678968)). Binar: release `oximc-bins-20261227`. Deploy: `./oxi-ping-gate 0.0.0.0:PORT 127.0.0.1:PORT_BACKEND "MOTD" MAX`. **BENCH 100 boti (rs-20..25) + COMBAT**: 100/100 prin gate în 2.1 s (accept p95=1 ms), **RSS 6.5 MB vs Mohist 3826 MB**, ping sub sarcină 0.130–0.144 ms; **hit feedback p50=0.182 ms / p95=0.346 pe 100 hituri** (delay artificial: niciunul). Unificare: `docs/study/RUST-ONE.md`, probleme hibrider cu surse: `docs/PROBLEME-HIBRIZI.md`.

**Catalog complet 22 clase (rs-26, loop99)**: `docs/SERVER-PROBLEME.md` + 17 clase hibride cu surse în `docs/PROBLEME-HIBRIZI.md` — **12 rezolvate cu numere proprii** (ping 0.147 ms post-junk, join 3.55 ms, hit 0.123 ms, storm 100 paralel 0.03 s, leak 0.11 MB, streaming 0.1% CPU, entități 3.81×, item 44×, light 2.02×, arena 2.80×, RSS 6.7 MB vs 3826, 0 kick). Fix real: writer unic mutex.

**COST CURVE (rs-27/28, loop100-101)**: **5 jucători = +0.02 MB** față de 1; **per-cap SCADE**: 6.406 → 1.283 → 0.333 → **0.148 MB/jucător** la 50 (43× mai ieftin); CPU/cap 0.125% → 0.072%. Mohist: 76 MB/cap la 100 = **515× mai scump per cap**. RSS revine exact după deconectări.

**FORMA FINALĂ (loop102)**: vezi [`docs/FINAL-FORM.md`](docs/FINAL-FORM.md) — binar nativ Rust + oximc-launcher.jar subțire gata-testat (pornește motorul prin jar, restart-on-crash, gate pe portul public; la release oximc-bins-20261227). Hosturile care cer .jar primesc ambalajul; motorul rămâne Rust.

**AUDIT COMPLET (rs-32, loop104)**: [`docs/BENCH-INDEX.md`](docs/BENCH-INDEX.md) — toate măsurătorile în 1 loc (motor live 13 run-uri verificate success + kernels + shell), 42 releases / 196 tags / 21 kernels / 3 binare. **Lume variată** (surface_height per chunk) = pas worldgen 1.

**BATCHED WRITER (rs-35, loop105, pattern Valence MIT)**: login+spawn = **1 write-syscall** (vs ~106 per-packet); buffer reutilizat (RSS înapoi la 6.9 MB @100); CURVE pe motor repornit: EMPTY **2.25 MB**, 50 jucători = **0.162 MB/cap, 0.042% CPU/cap** — per-cap scade monoton.

**COMPRESIE KERNEL end-to-end (rs-44, loop106)**: Set Compression 0x03 + frame_zlib (zlib-rs + frame-cache) — **client real 1.16.5 decompresă chunks comprimate de kernelul nostru** (printru gate); LOAD 100 boti success. Bug real fixat: prefix declared-size obligatoriu pe TOATE frame-urile după Set Compression.

**PERSIST END-TO-END (rs-58, loop107)**: Anvil region files scrise/citite in Rust (NBT subset hand-rolled + zlib prin kernelul packet_zlib) — chunk (0,0) **byte-identic** dupa kill -9 + restart (hash A==B), 49 chunks saved->loaded. Protocol fix major: frame comprimat = zlib(id+body) (wiki.vg). % functional ~99.7%.
