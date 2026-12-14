# Lista completă: tot ce există Minecraft-în-Rust (verificat pe GitHub API)

> **Cum a fost făcută:** fiecare rând e citit din `api.github.com` la
> **14 decembrie 2026**, cu `gh api search/repositories`. Nu e din memorie.
> Stele, dată ultim push, licență — toate reale.
>
> Owner: „verifică fiecare proiect, dă-mi lista întreagă, nu sări peste nimic."
>
> **Regula de citire:** coloana *„Ce iei"* spune ce e **utilizabil** la noi.
> Dacă scrie `—`, proiectul e fie mort, fie altă versiune, fie nu se aplică.

---

## 0. Descoperirea care schimbă planul

### `devmogged/moddedMC-rust` + `devmogged/mmc-engine`

| | |
|---|---|
| Stele | 14 (moddedMC-rust), 8 (mmc-engine) |
| Creată | **2026-11-17** (moddedMC), **2026-12-04** (engine) |
| Ultim push | 2026-12-14 (azi) |
| Licență | GPL-3.0 |
| Bază | **fork Pumpkin**, ramura `moddedmc` |

**Ce face:** server Rust pentru MC Java 26.3 care rulează **moduri scrise de ei**
(format `.mmc`, cod nativ). Are și un **convertor Fabric** pentru „un subset
limitat de JAR-uri". Playerul instalează un singur companion Fabric.

**De ce nu rezolvă problema noastră:**
- Modurile noastre sunt **JAR-uri Forge 1.16.5**, nu `.mmc` compilate pentru
  ABI-ul lor. Convertorul acceptă explicit doar „un subset limitat".
- E MC **26.3**, nu 1.16.5. `Create` merge; `OptiFine`, `JEI`, `Thermal` — nu.
- Nu există Bukkit/Paper. **Niciun plugin.**

**Dar e important pentru altceva:** e **dovada publică** că
„server Rust + moduri" e posibil *dacă rescrii modurile*. Exact ce spuneam.
Dacă vreodată owner-ul acceptă să piardă modurile 1.16.5, **asta e calea** —
și au deja benchmark: **97 ms vs 10.05 s** la pornire.

---

## 1. Servere Minecraft în Rust — toate, cu cifre

| Proiect | ★ | Ultim push | Licență | Ce iei |
|---|---|---|---|---|
| `Pumpkin-MC/Pumpkin` | 13 278 | 2026-12-14 | GPL-3.0 | **Boot 5 ms, ~100 MB idle.** Plugin API în 9 limbaje (WASM). Arhitectură paralelă de la primul commit. |
| `horizon-rust/horizon` | 12 209 | 2026-12-14 | LGPL-3.0 | **281 harness-uri diferențiale** = metoda de paritate. `docs/benchmark.md` = metoda de măsurare. |
| `horizon-rust/horizon-server` | **11** | 2026-10-29 | MIT | Repo doar de download. Serverul = `horizon-client --dedicated` + supervisor. **Nu are cod.** |
| `valence-rs/valence` | 3 292 | 2026-06-15 | MIT | Framework de server pe ECS (Bevy). Bun de citit pentru design, nu de rulat. |
| `feather-rs/feather` | 2 696 | **2024-04-12** | Apache-2.0 | **Mort de 20 luni.** Nu se folosește. |
| `ferrumc-rs/ferrumc` | 2 481 | 2026-11-04 | MIT | Server Rust 1.21.8, tokio, protocol propriu. |
| `MCHPR/MCHPRS` | 2 353 | 2026-12-02 | MIT | **Redstone 10 000× mai rapid.** Doar redstone, nu gameplay. |
| `Steel-Foundation/SteelMC` | 1 040 | 2026-12-14 | AGPL-3.0 | README spune explicit: **„Paper, Bukkit, Fabric, Forge, NeoForge — incompatible"**. Generare de chunk-uri. |
| `Quozul/PicoLimbo` | 583 | 2026-12-09 | MIT | Limbo server, ultra-light. Pentru coadă/proxy. |
| `Moulberry/Graphite` | 182 | 2025-08-05 | none | 1.19.1, performanță. Fără licență = **nu poți lua cod**. |
| `temper-mc/temper` | 118 | 2026-11-13 | GPL-3.0 | Server „stupidly fast" pentru open-source. |
| `T-x-T/oxide` | 80 | 2026-12-04 | GPL-3.0 | Reimplementare pură Rust. |
| `PfauLabs/mcrs` | 79 | 2026-12-14 | Apache-2.0 | MC Java pe **Bevy ECS** — crate-uri modulare. |
| `tinuxongit/calcite` | 69 | 2026-12-13 | AGPL-3.0 | „bug for bug" cu vanilla — interesant pentru paritate. |
| `ChunkEdge/ChunkEdge` | 35 | 2026-11-05 | MIT | Framework de server. |
| `Rinny-Inc/Coral` | 54 | 2026-12-13 | none | 1.8.x, protocol 47, async. |
| `Vulae/pkmc` | 44 | 2025-06-19 | MIT | Server Rust generic. |
| `Mubelotix/minecraft-protocol` | 38 | 2024-02-01 | none | Protocol optimizat. |
| `theorzr/mc173` | 116 | 2026-05-10 | Apache-2.0 | **Beta 1.7.3** — altă epocă, dar cod de protocol curat. |
| `hyperion-mc/hyperion` | 1 096 | 2026-10-29 | Apache-2.0 | Engine pentru **evenimente de masă** (ECS flecs). Nu server complet. |
| `clockworklabs/spacetimedb-minecraft` | 125 | 2024-10-09 | Apache-2.0 | Server pe SpacetimeDB. |
| `PistonDevelopers/hematite_server` | 144 | **2021-07-30** | MIT | Mort. Doar istoric. |
| `bedrock-crustaceans/chorus` | 92 | 2026-12-14 | Apache-2.0 | Bedrock, nu Java. |
| `devmogged/mmc-engine` | 8 | 2026-12-14 | GPL-3.0 | **Fork Pumpkin care rulează moduri `.mmc`.** Vezi §0. |

**Total servere Java funcționale azi: ~14.** Niciunul nu are Bukkit. Niciunul nu e 1.16.5.

---

## 2. Clienți Minecraft în Rust

| Proiect | ★ | Ultim push | Licență | Ce iei |
|---|---|---|---|---|
| `iceiix/stevenarella` | 1 543 | 2026-11-21 | Apache-2.0 | Client multi-protocol. Cel mai matur client Rust. |
| `Lea-fish/Leafish` | 918 | 2024-08-02 | Apache-2.0 | Multiclient. Stagnant. |
| `azalea-rs/azalea` | 846 | 2026-12-14 | MIT | **Boți și clienți.** Foarte bun — îl folosim deja la teste. |
| `cinnabar-mc/cinnabar` | 785 | 2026-12-14 | NOASSERTION | Bedrock rescris. |
| `PommeMC/Client` | 301 | 2026-12-10 | GPL-3.0 | Client nou, „high-performance". |
| `Thinkofname/steven` | 274 | 2018-10-30 | Apache-2.0 | Strămoșul lui stevenarella. |
| `torch-client/torch-client` | 50 | 2026-12-13 | AGPL-3.0 | Client de la zero. |
| `mcre-engine/mcre` | 42 | 2026-10-26 | MIT | Client 1:1 modular. |
| `wgpu-mc/wgpu-mc` | 605 | 2026-06-12 | MPL-2.0 | **Renderer înlocuitor** — asta e ce face Sodium, dar în Rust. |
| `KernelFreeze/Litecraft` | 138 | 2020-12-28 | MIT | Clean-room. Mort. |

**Relevant pentru noi:** `azalea` (boți pentru soak test) și `wgpu-mc` (dacă
vreodată facem client propriu, cum cere owner-ul: „client original").

---

## 3. Boți, protocoale, NBT, unelte — cele care chiar ajută

| Proiect | ★ | Licență | Ce iei |
|---|---|---|---|
| `azalea-rs/azalea` | 846 | MIT | Boți compleți. **Testat deja în soak.** |
| `Pumpkin-MC/BotMark` | 86 | MIT | **Stress test cu N boți** — exact ce ne trebuie pentru „jucători mulți". |
| `owengage/fastnbt` | 287 | MIT | NBT rapid (serde). |
| `azalea-rs/simdnbt` | 65 | MIT | NBT „unnecessarily fast". |
| `PistonDevelopers/hematite_nbt` | 97 | MIT | NBT matur. |
| `Quozul/minecraft_world_trimmer` | 46 | MIT | Citește/scrie region files — util la chunk-uri. |
| `VilleOlof/silverfish` | 15 | MIT | Editare world-uri cu API. |
| `CrabCraftDev/CrabNBT` | 15 | GPL-3.0 | NBT modern. |
| `bedrock-crustaceans/nbtx` | 8 | Apache-2.0 | NBT pur. |
| `ComunidadAylas/PackSquash` | 871 | AGPL-3.0 | **Optimizator resource pack** — compresie. |
| `BRA1L0R/hopper-rs` | 202 | MIT | **Reverse proxy** pentru MC. |
| `sammwyy/Lure` | 160 | MIT | Proxy L7 + load balancer. |
| `Quozul/PicoLimbo` | 583 | MIT | Limbo. |
| `timvisee/lazymc` | 892 | GPL-3.0 | Server „adormit" când e gol. |
| `deniz-blue/mcman` | 334 | GPL-3.0 | Manager de servere CLI. |
| `jeremylvln/Shulker` | 413 | AGPL-3.0 | Operator Kubernetes. |
| `louis-e/arnis` | 19 072 | Apache-2.0 | **Lume din OpenStreetMap** — cel mai popular MC-Rust din lume. Nu e server, dar arată ce înseamnă Rust serios. |
| `modrinth/code` | 2 603 | NOASSERTION | Monorepo Modrinth (Rust). |
| `gorilla-devs/ferium` | 1 441 | MPL-2.0 | Manager de moduri. |
| `theorzr/portablemc` | 571 | Apache-2.0 | Lansator CLI. |

---

## 4. Proiecte pe care mi le-ai dat — verificate unul câte unul

| Ce ai dat | Verdict | Dovezi |
|---|---|---|
| `ruffle-rs/ruffle` | **19 084 ★.** Nu e Minecraft. | Referință de maturitate Rust (emulator Flash). Nu se aplică. |
| `horizon-rust/horizon` | **12 209 ★.** MC 26.3, client+server, LGPL-3.0. | Nu primește moduri Forge 1.16.5. Luăm **metoda**: 281 harness-uri, `docs/benchmark.md`, praguri de hitches. |
| `playhorizon.dev` | Site real. | Cifre publicate onest: 242 vs 470 hitches/min, 209 vs 126 FPS, 0.8 vs 2.0 GB, **și unde pierd** (59.7 s vs 46.9 s la încărcat teren). Asta e standardul de raportare. |
| `horizon-rust/horizon-server` | **11 ★**, 29 oct. „This repo holds no code." | Nu e server separat; e `horizon-client --dedicated`. |
| `playhorizon.dev/docs` | Docs reale. | `docs/benchmark.md` = metoda. `docs/telemetry.md` = ce trimit și cum ștergi. |
| `Pumpkin-MC/Pumpkin` | **13 278 ★**, GPL-3.0, azi. | Boot 5 ms, ~100 MB, 9 limbaje de plugin. **Fără Java API** (`#129`: „no plans to support any Java API in Rust"). |
| `pumpkinmc.org` | Site real. | Tabelul lor onest: Bukkit/Paper = „Early, through PatchBukkit. Expect gaps." |
| `pumpkinmc.org/tracker` | Tracker de paritate vanilla. | Metodă: numără ce lipsește. |
| `pumpkinmc.org/stats` | Stats publice. | — |
| `docs.pumpkinmc.org` | Docs reale. | `plugin-dev/*` pentru 9 limbaje. |
| `stijn-boer/Pumpkin-Loader` | Loader de moduri pentru Pumpkin. | Semn că lumea încearcă — dar tot moduri Rust, nu JAR. |
| `kitoe-007/blizzard_pluguin_for_PumkinMC` | 0 ★. Plugin. | Irelevant. |
| **`devmogged/moddedMC-rust`** | **14 ★, creat 2026-11-17, activ azi.** | Singurul care rezolvă „Rust + moduri". Format `.mmc`, nu JAR. Vezi §0. |
| `SteelMC` (reddit r/rust) | 1 040 ★, AGPL-3.0. | Generare de chunk-uri. Explicit incompatibil cu Forge/Bukkit. |
| Reddit „all project on minecraft server in rust" | Confirmă lista. | Apare Sugarcane (1.8–1.18, GitLab, mort), FerrumC, Horizon, MCHPRS. |
| GitHub topics rust/optimization/rewrite-it-in-rust/performance/agent-skills/ai-agents/mcp-server/reimplementation/voxel/Minecraft | **Paginile pe care le-ai lipit sunt listinguri de topic**, nu proiecte MC. | Din ele am extras doar ce era MC. Restul (n8n, gin, tauri, polars…) nu are legătură. |
| `iZentric/fast-anything` (fork-ul tău) | Real. | Deja folosit: workflow-ul `fast-anything` din CI. |
| `iZentric/horizon` (fork-ul tău) | Real. | Poate primi PR-uri upstream la Horizon dacă găsim ceva. |

---

## 5. Moduri Java de performanță — astea se aplică la noi

| Proiect | ★ | Ultim push | Licență | Ce iei |
|---|---|---|---|---|
| `CaffeineMC/lithium` | 2 205 | 2026-12-10 | **LGPL-3.0** | Algoritmi de tick. **Portabil.** |
| `CaffeineMC/sodium` | 5 888 | 2026-12-13 | NOASSERTION | Randare client. Nu se aplică pe server. |
| `PaperMC/Starlight` | 1 251 | 2024-03-08 | NOASSERTION | Motor de lumină. **1.16.5 are nevoie.** |
| `embeddedt/ModernFix` | 261 | 2026-11-28 | NOASSERTION | **1.16 & 1.18+.** E deja în modpack. |
| `SpaceWalkerRS/alternate-current` | 261 | 2026-12-07 | **MIT** | Redstone ~30×. Licență curată. |
| `Wesley1808/ServerCore` | 121 | 2026-12-08 | none | Optimizări server. **Fără licență = nu copiem cod**, doar idei. |
| `Lucastra169/Canary` | **0 ★** | 2022-12-11 | LGPL-3.0 | **Fork Lithium pentru Forge.** 0 stele, mort din 2022. Nu e ce credeam. |
| `KryptonMC/Krypton` | 247 | 2023-09-27 | Apache-2.0 | Kotlin, nu Rust. Mort. |

---

## 6. Ce NU există — și de ce nu poate exista

1. **Server Rust care rulează JAR-uri Forge 1.16.5.** Nu există. Nu e o
   lipsă de efort: JAR-ul apelează clase Java obfuscate de Mojang. Un server
   Rust ar trebui să reimplementeze **fiecare** clasă atinsă de fiecare mod.
2. **PatchBukkit matur.** Pumpkin îl are, dar propriul lor site zice „expect gaps".
   Nu e pentru producție în 1 lună.
3. **Hibrid Forge+Bukkit scris în Rust.** Nimeni nu a încercat. CatServer,
   Mohist, Arclight, Tenet — **toate Java**.

---

## 7. Ce facem cu lista asta — concret, în ordinea valorii

| # | Acțiune | Sursă | De ce |
|---|---|---|---|
| 1 | **Termină `VoxelShapeSweepMixin`** (`getMinX`) | cod propriu | Singurul lucru care poate da cifră azi. |
| 2 | **BotMark-style load test** | `Pumpkin-MC/BotMark` | „jucători mulți care se plimbă" — măsurat, nu povestit. |
| 3 | **Prag de hitches + 1% lows** în raport | `playhorizon.dev/benchmarks` | Metoda lor, nu a noastră. |
| 4 | **Alternate Current** (MIT) | `SpaceWalkerRS/alternate-current` | Redstone 30×, licență curată, 1.16.5. |
| 5 | **Starlight** | `PaperMC/Starlight` | Lumină — cel mai scump lucru la chunk-uri. |
| 6 | **Cramming** (deja scris) | Ferrite | −65% entity tick. |
| 7 | **Numărătoare de paritate** ca la Pumpkin tracker | `pumpkinmc.org/tracker` | Onestitate publică. |

**Ce NU facem:** nu rescriem nimic în Rust ca să „fie Rust". Fiecare piesă
trebuie să aibă **o cifră** înainte și după, ca la Horizon.

---

*Verificat: 2026-12-14. Sursa: `api.github.com`. Fiecare cifră de stele e
`stargazers_count` la acea dată. Licențele sunt `license.spdx_id` din API
(`NOASSERTION` = există licență dar GitHub nu o recunoaște automat).*
