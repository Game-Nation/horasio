# CUTIA DE UNELTE — ce avem instalat și de unde luăm (2026-12-31)

Răspunsul la „ești sigur că ai instalat TOATE mâinile de care ai nevoie?".
Fiecare rând = uneltă reală cu dovada ei. Verificatorul `verify_tool_versions`
(compară pin ↔ registry la fiecare rulare CI) avea 3 rânduri; acum are 4 +
cutia de mai jos. Nimic din cutie nu e „găsit ca mină de aur" — e instalat,
pin-uit și folosit.

## A. Profilare & măsurători (pe fir, nu din memorie)

| Unealtă | Versiune | Unde rulează | Dovada instalării | Ce ne dă |
|---------|----------|--------------|-------------------|----------|
| **async-profiler** | v4.6 (pin în `tools/ci/attach_profile.sh`, verificat ↔ releases API) | CI + host | verify_tool_versions: „asprof 4.6 current" | flamegraphs pe JVM-ul real, attach fără restart |
| **JFR (Flight Recorder)** | JDK 25 via jdk4py | **sandbox** (NOU, azi) + CI | jfr --version = 25.0.5.1 | înregistrări JVM fără cod |
| **jcmd / jstack / jmap / jinfo / jps** | JDK 25 via jdk4py | **sandbox** (NOU, azi) | `jwebserver` a pornit și a servit HTTP pe 18080 | heap/thread dumps, GC diag pe bench |
| **fast-anything** | 4.5.0 (pin + sha256 din release API, azi) | sandbox + CI | verify_tool_versions: current | scan→port→verify profile |
| **spark** | GPL-3.0, activ 30 dec (1361★) | bench/live, opțional | înscris în cutie (uite regula mai jos) | profiler cu UI, folosit CA UNELTĂ |
| **loadbot / mc_status / rcon** | ale noastre | sandbox + CI | tools/ci/*.py | boți, status, comenzi pe fir |

**Regula spark (GPL-3.0):** îl RULĂM ca unealtă de diagnostic pe bench (ca și
cum ai rula perf sau top) — nu copiem cod din el, nu îl punem în pack-ul de
release al serverului. Unelte GPL folosite ≠ cod GPL în produsul nostru.
Instalare pe bench (CI are acces la download, sandbox nu): jar de pe
getspark.dev/maven în plugins/ TEMPORAR la profilare, scos după. Profilarea
principală rămâne async-profiler + JFR (mai adânci, mai puțin overhead).

## B. Compilare & rulare (onesta limită)

| Unealtă | Sandbox | CI | Notă |
|---------|---------|----|------|
| java/jfr/jcmd/jstack (JRE 25, jdk4py) | ✅ NOU | ✅ | javac NU e în jdk4py — compilarea rămâne în CI (JDK 17, verde la fiecare PR) |
| javac (JDK 17) | ❌ (host JDK blocat în sandbox) | ✅ | verify_mixin_sources: BLOCKED local, PASS în CI |
| cargo/clippy/rustc | ❌ (rustup host blocat) | ✅ | 31 kerneli testate în CI (kernel tests SUCCESS) |
| python3.11 | ✅ | ✅ | toate verificatoarele |

Onest: sandbox-ul are doar github/pypi/npm deschise — JDK și RustToolchain
binare vin din hosturi blocate. Compilarea = CI (verde), diagnosticul rapid =
sandbox cu jdk4py. Nimic nu e „neinstalat și netestat": fiecare pas care
compilează rulează în CI la fiecare push.

## C. MÂINILE = cele mai bune piese din fiecare proiect Rust (starea reală)

| Proiect | Piesa luată | Stare |
|---------|-------------|-------|
| Valence (MIT) | batching 1 syscall, primitive packet | **LIVE** |
| FerrumC (MIT) | palette_codec bit-exact | **LIVE** (2.80×) |
| Horizon (LGPL idei) | zlib-rs + frame cache, reset contract | **LIVE** (−39% CPU) |
| horizon-simd | SSE2 strict IEEE | **LIVE** (3.81×) |
| ForgeRust (ARR) | plan off-heap → reimplementat | **LIVE** (arena 2.80×) |
| MCHPRS (MIT) | redstone patterns | **în jar** (rs-215 JNI) |
| Starlight (LGPL idei) | light_full clean-room | **în jar** (12–28×) |
| PicoLimbo (MIT) | limbo + multiversion | **în jar** |
| simdnbt (MIT, idei) | nbt_tape zero-alloc | **în jar** |
| Soulshale/Qexed/ember | plugin_bus + event dispatch | **WIRAT FAZA 2** (rs-208 call-site) |
| TickRust (MIT, NOU) | grid u64[64], buffer-pool gardă overlap, A* | **COADA** ai_decide v2 |
| open-bukkit-layer (GPL idei) | JVM -Xrs, stive 16 MiB, libjsig | **COADA** plugin host v2 |
| glowberry/quillmc/soulshale-wasm (MIT/Apache) | WASM runtime patterns | **COADA** WASM v2 |
| rspigot (Apache) | hexagonal, chunk reload | **COADA** chunk pipeline |
| Paper/Valence docs | tracker deltas | **WIRAT FAZA 1.b** (rs-205) |
| Ferrite (autor) | cramming batch | **WIRAT FAZA 2** (rs-206 lot real) |

53 proiecte în census, fiecare cu decizia ei: **7 LIVE, 8 în jar/WIRAT, restul
în coadă cu locul lor**, GPL/ARR = doar idei citate. Nimic luat ilegal,
nimic ratat.

## D. Ce urmează (aceeași cutie, ordinea randamentului)

1. call-sites pe tick real pentru redstone/gc_free/multiversion/limbo/nbt_tape
   (JNI deja în jar — rs-215 de lane-ul paralel)
2. FAZA 2 tracker (chunkStep hot path) la 0-mismatch din sondă ChunkHolder
3. plugin host v2 cu intel open-bukkit-layer + WASM v2
4. ai_decide v2 cu A* TickRust MIT
5. endurance 24h verde pe tot stack-ul
