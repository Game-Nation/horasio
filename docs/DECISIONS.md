# Decizii — fiecare cu dată, motiv, dovadă

---

## D-001 · Versiunea: 1.16.5
**Data:** 4 dec. 2026 · **Stare:** acceptată

**Motiv:** 1.17+ cere OpenGL 3.2. PC-urile slabe nu mai pot intra deloc. E singurul argument fără contraargument în domeniul ăsta.

**Dovezi:**
- Farmer's Delight are branch `1.16.5` (MIT, `forge_version=36.1.0`) — verificat GitHub API.
- EssentialsX `2.22.0` rulează pe versiuni vechi Spigot/Paper — verificat GitHub API.

**Ce ar schimba decizia:** dacă majoritatea jucătorilor tăi au hardware care suportă 1.21, versiunea se reevaluează. Dar atunci dispare motivul principal.

---

## D-002 · Arhitectură: Java ca gazdă, Rust doar nuclee
**Data:** 4 dec. 2026 · **Stare:** acceptată

**Motiv:** serverele pure Rust (Pumpkin, FerrumC) nu rulează moduri Forge și pluginuri Bukkit. Un loader care rulează moduri Forge nemodificate *este* Forge. Deci: hibrid Java + nuclee native.

**Dovadă:** Ferrite (`VoiceLessQ/Ferrite`) face exact asta pe Fabric — README confirmă arhitectura. Codul lui nu rulează pe 1.16.5, dar arhitectura se refolosește.

---

## D-003 · Modul de test: Farmer's Delight
**Data:** 4 dec. 2026 · **Stare:** acceptată

**Motiv:**
- l-ai propus tu;
- există pe 1.16.5;
- MIT, deci putem face patch-uri legal;
- are `tile` (block entities care ticează) → produce hotspot real;
- are `mixin` propriu → testează conflictele cu hibridul;
- are `integration` (JEI, CraftTweaker) → testează că hibridul nu rupe integrările.

**Alternativa respinsă:** un mod mare de conținut (ex. Create). Prea mult pentru primul test — 30+ minute doar de boot, și un crash are prea multe cauze posibile.

---

## D-004 · Pluginul de test: EssentialsX
**Data:** 4 dec. 2026 · **Stare:** acceptată

**Motiv:** l-ai zis „essentials sau altceva”. EssentialsX e cel mai răspândit plugin Bukkit, atinge comenzi, permisiuni, teleportare, economie, chat, semne. Dacă merge el, merg majoritatea. Dacă nu, avem cel mai clar mesaj de eroare, devreme.

**Alternativa respinsă:** LuckPerms. Mai simplu, dar testează mai puțin din stratul Bukkit.

---

## D-005 · Baza: Tenet sau CatServer, ales prin test
**Data:** 4 dec. 2026 · **Stare:** deschisă

**Motiv:** ambele au branch 1.16.5 real. Nu alegem pe reputație — construim ambele, bootăm ambele cu modul + pluginul, măsurăm.

**Criteriu:** vezi `docs/MATRIX.md`. Câștigă cine trece primele 5 rânduri și are cel mai bun MSPT p99.

**Arclight respins ca bază:** branch `1.16` înghețat din 2024-05-01, ultima lansare 2023-10-22. Rămâne doar ca al treilea punct de comparație.

---

## D-006 · Rust: nimic până nu există profil
**Data:** 4 dec. 2026 · **Stare:** acceptată

**Motiv:** fără profil, un kernel Rust e o presupunere costisitoare. Traversarea JNI costă. Sub 2% din tick nu merită.

**Ordine obligatorie:** profil → clasificare → kernel → shadow mode → paritate → activare → măsurare. Dacă nu câștigă ≥10% pe bucket-ul lui, rămâne oprit și se notează de ce.

---

## D-007 · Unelte: doar fast-anything e în lanțul operațional
**Data:** 4 dec. 2026 · **Stare:** acceptată · **Dovadă:** `docs/TOOLING-TESTED.md`

**Testat efectiv în sandbox:**

| Unealtă | Rezultat |
|---|---|
| `@el4cteo/fast-anything@1.5.1` | ✅ instalat, scan funcțional, „✓ port it” pe cod real |
| `rea-agents@7.0.0` | ✅ pornește; provideri utili doar cu Ghidra/IDA |
| `craft-anything` | ❌ desktop-only, AppImage nu se descarcă, fără CLI de server |
| Rust/cargo | ❌ `sh.rustup.rs` și `static.rust-lang.org` blocate |
| Java/JDK, Docker | ❌ absente |

**Corectură de nume:** pachetul npm corect e **`@el4cteo/fast-anything`** (scoped). `fast-anything` simplu dă 404, deși README-ul proiectului sugerează altfel.

**Ce ar schimba decizia:** dacă apare un mediu cu Rust, pașii 3-7 din lanț devin posibili și se re-testează tot.

---

## D-008 · craft-anything iese din lanț
**Data:** 4 dec. 2026 · **Stare:** acceptată

**Motiv:** e aplicație desktop grafică (AppImage/deb/rpm), nightly, fără CLI de server. Nu profilează și nu portează cod. README-ul propriu o limitează la software pe care ai voie să-l examinezi și o descrie ca motor de reconstrucție, nu de performanță.

**Rămâne:** opțional, doar dacă apare nevoia unui dashboard vizual. Nu blochează nimic.

## D-009 — Conectoarele sunt infrastructura proiectului, nu decor
**Data:** 2026-12-04
**Decizie:** Fiecare din cele 12 aplicații conectate are un rol concret, nu unul demonstrativ.
**Repartizare:**
- **Linear** (`EvoKode`, proiect `OxiHybrid`) — sursa de adevăr pentru muncă: EVO-5 bake-off, EVO-6 paritate clienți, EVO-7 matrice compatibilitate, EVO-8 profilare, EVO-9 shadow mode.
- **Google Sheets** (`1F-iwbbUC7Rp5qRC8ZD6J0c3COPC0tJHJnLdhDdIZELc`) — 5 tab-uri: Compatibilitate, Bake-off baza, Hot paths, Kernel-uri, Decizii. Se completează la fiecare rulare.
- **Supabase** (`evo-relay`, `ruqczjnrcbnusynvkims`) — `oxihybrid_runs` (o linie per soak) și `oxihybrid_kernels` (starea fiecărui kernel + contorul de paritate). Aici ajung numerele, nu în text.
- **Notion** — documentația narativă, pentru citit de om.
- **Google Docs** — caietul de măsurători, cu regulile de raportare RSS/heap.
- **Google Slides** — prezentarea de arhitectură, 6 slide-uri.
- **Google Drive / Dropbox** — arhivă de artefacte (log-uri spark, jare de test).
- **Google Calendar** — sesiunile de test programate, cu blocantul notat în descriere.
- **WordPress** (`zentric4.wordpress.com`) — anunțuri publice pentru jucători, în română.
- **Vercel** — găzduire pentru pagina de status publică (proiectul `evo-relay` există deja).
- **Figma** — **blocat**: conexiunea nu are scope pentru echipe (`Invalid scope`). Nu blochează proiectul.
**Motiv:** Un proiect cu 7 pași și măsurători repetate are nevoie de un loc unde numerele se acumulează singure. Textul în markdown nu se poate interoga.

## D-010 — Libertate maximă de performanță Rust (ordonanța ownerului)
**Data:** 2026-12-21
**Decizie:** Ownerul acordă libertate maximă: performanța vine din Rust, de oriunde (horizon, Pumpkin, Paper, MCHPRS, furat și reimplementat), fără a se păstra implementarea „ca vanilla". Nu se scrie de la zero, nu se taie din funcționalități.
**Ce rămâne obligatoriu (neschimbat):** clienții reali 1.16.5 se conectează (wire-ul protocolului rămâne vanilla), modurile + pluginurile ownerului rămân 10 ce funcționale (nu neapărat stabile), zero moduri/pluginuri de performanță, zero tăieri de server pentru a arăta bine în TPS, EULA/offline-mode neschimbate.
**Ce se deblochează:** optimizări interne care schimbă ordinea/interiorul fără să schimbe contractul de rețea — cache de frame comprimat (SharedFrames), batch per-tick per-client (Pumpkin #4638), tracking-cadence interioare, run-ahead pe lucru pur, regiuni de tick — acolo unde măsurătoarea le dă câștig (anti-lesiuni: region-ticking/crowd = 0 câștig la Pumpkin, NU se repetă fără măsurătoare proprie).
**Primul efect concret:** `packet_zlib` primește frame-cache transparent în `packetDeflate` (harvest horizon server-next.md §5 + §5.3) — comprimă o dată, aceleași bytes la N jucători; lovitura se decide prin memcmp, nu prin hash.

## D-011 (2026-12-22) — HIBRIDUL UNIC + DECIZIA GC ACUM

**Lista hibrizilor care EXISTA pentru stack-ul ownerului (MC 1.16.5, Forge + Bukkit, modurile owner + 14 pluginuri), doar cei cu performanta maxima:**

| Hibrid | Exista? | dovada masurata (NOI) | Verdict |
|---|---|---|---|
| **Mohist 1.16.5** (build 362, API oficial) | DA — boot cu fix v7 `-javaagent -cp guava31+failureaccess` | **100/100 tinuti x2 (51076272492, 51082628982), GC 2.72s, CPU 1.3, boot 74s, 7 pluginuri, 0 erori** | **ALES — UNICUL cu 100% cu moduri+pluginuri** |
| Arclight | DA | plafon **60/100**, GC 6.44s, CPU 1.9, shards held 0-1 | iesit (pierde la toate) |
| Oxihybrid (propriul nostru) | DA | 100/100 DOAR fara pluginuri; **cu 6 pluginuri = 7/100 (colaps)** | iesit (nu duce stack-ul ownerului) |
| CatServer / catserver-rust | DA | WHO-WON vechi: 82% < oxihybrid | iesit |
| Magma 1.16.5 | DA dar **EOL + AGPL** | citit-only, mort | iesit |
| Tenet 1.16.5 | DA dar build sursa **mort** (3x gradlew :mcp esec) | imposibil de masurat | iesit |
| Crucible / Thermos / Kettle / Cardboard / Banner | exista pe alte versiuni / nechestionate 1.16.5 | zero masuratori pe stack-ul nostru | iesit (fara dovada maxima) |
| Forge pur / stock / Paper / Fabric | nu sunt hibrizi Forge+Bukkit sau fara mods owner | 81% / 58% / nu ruleaza mods | iesit |

**DECIZIE 1 = hibridul unic: MOHIST.** Toate celelante ies imediat (cei prosti = masurat mai slab, morti, sau fara dovada 100%).

**DECIZIE 2 = GC: EXTRACTOR (off-heap in Rust), NU "GC in Rust".** Motiv tehnic: JVM-ul detine heap-ul si GC-ul lui NU poate fi inlocuit — dar GC-ul DEVINE INVISIBLE daca heap-ul nu mai are ce colecta. Calea castigatoare (dovedita de ForgeRust v1.0.0, reimplementata curat MIT): **extractor = mutam datele mari/statice OFF-HEAP in magazine Rust** (lang, retete, structuri, sprite, sectiuni chunk, retele) + **supervizor de memorie** (trim/uncommit la presiune) — Java doar citeste prin DirectByteBuffer, R-700 = zero upcalls. Rezultatul tinta: GC ~0 pause peste o zi, exact ce cere ownerul ("sa nu existe gc"). PRIMUL SLICE: kernel `gc_watch` (esantionare presiune + raport) + extractor magazin static.

### D-011 completare (2026-12-22, verificat): SETUL COMPLET de servere 1.16.5 care ruleaza MODURI + PLUGINURI (nu doar "hibridi" branding)

Verificare gh api (4 cautari, 1 apel): **CrucibleMC/Crucible = GPL-3.0, ACTIV 2026-11-01** (fork Thermos, CraftBukkit+Forge, candidatul 1.16.5 nechestionat) · **KettleFoundation/Kettle = GPL-3.0, MOART 2021-03** · Cardboard = doar mirror-e NO-LIC (si e Fabric, nu Forge) · Banner = NO-LIC / irelevant.

| # | Server | license | status | masurat pe stack-ul nostru |
|---|---|---|---|---|
| 1 | **Mohist 1.16.5** | GPL-3.0 (rulezim, nu copiem) | viu, build 362 oficial | **100/100 x2, GC 2.72s, CPU 1.3 = ALES** |
| 2 | Crucible 1.16.5 | GPL-3.0 | **viu 2026-11** | neara - rezerva unica, A/B doar daca Mohist cade |
| 3 | Arclight | GPL | viu | 60/100, GC 6.4s - iesit |
| 4 | CatServer | GPL | viu | 82% vechi - iesit |
| 5 | Tenet | GPL | build mort (3x :mcp) | imposibil - iesit |
| 6 | Magma 1.16.5 | AGPL | EOL | citit-only - iesit |
| 7 | Kettle | GPL-3.0 | mort 2021 | iesit |
| 8 | Cardboard / Banner / Sponge (plugins Bukkit nu Sponge) | NO-LIC / alt loader | - | iesit (fara mods Forge sau licenta) |

**Set complet = 8; unul singur cu dovada maxima: MOHIST.** Rezerva = Crucible (singurul viu netestat). Restul ies imediat. Consum mic (CPU 1.3, GC 2.7s) + modurile gameplay + 7 pluginuri de test = deja integrat in best-build; urmatorul pas integrat = extractorul Rust peste Mohist (D-011 §GC).

## D-012 (2026-12-22) — RASPUNSUL FINAL ABSOLUT: UN SINGUR HIBRID, MOHIST

Regula absoluta a ownerului (depinde de istoria proiectului): **NU mai comparam hibrizi NICIODATA.** Istoria masurata decide:
- **MOHIST = CASTIGATORUL UNIC, DEFINITIV** — singurul din istoria proiectului care a tinut **100/100 cu modurile owner + pluginuri** (51076272492 + 51082628982), GC 2.72s, CPU 1.3, boot 74s.
- SCOSI DEFINITIV (performanta mai mica / timp pierdut): Arclight (60/100), Oxihybrid (7/100 cu pluginuri), CatServer (82% vechi; testul #18 51103501284 CANCELAT - nu mai comparam), Magma (EOL), Tenet (mort), Kettle (mort), Crucible (doar rezerva de urgenta, netestata), Cardboard/Banner/Sponge (alt loader / fara licenta).
- **TOT ce inseamna optimizare rust = se integreaza PE MOHIST, maxim, fara sa rupa 100/100**: (1) bisect mixin ChunkListReuse (scos in 4e89a16, A/B redispatchat), (2) extractor GC off-heap (D-011), (3) restul kernel-urilor (net_stage, afk, frame-cache...) pe calea dovedita.
- Orice hibrid care ne pierde timpul = SCOS DIN START. Un singur castigator, merge inainte.

## D-013 (2026-12-22): Two-tier mod policy (owner rule, verbatim intent)
- **GAMEPLAY mods (sacred):** additional-guns, cfm, cgm, emotecraft, mapperbase,
  modernlife, obfuscate, pamhc2foodcore, Pizzaland, player-animation-lib,
  roadstuff, selene, supplementaries, vehicle-mod, voicechat — NEVER removed,
  never replaced; if one crashes it is reported (owner rule 2026-12-04 stands).
- **PERFORMANCE/VISUAL mods (conditional):** connectivity, ferritecore, lazydfu,
  modernfix (and any future perf-class jar) — each must beat or complement the
  Rust kernels in an A/B on the same hold; one that holds the server back is
  REMOVED with its number shown (owner authorization 2026-12-20 + this rule).
  Performance belongs to Rust first (owner: "performanța doar din Rust").
- MCMT remains the only historically dropped mod (2/2 evidence).
