# Project ledger — preliminary

Catalog de lucru, nu audit complet. Licențele sunt metadate pentru reviziile indicate, nu permisiuni generale. Reviziile, fișierele și obligațiile fiecărei reutilizări trebuie verificate. Nu copia cod AGPL, fără licență sau ARR.

| Proiect și revizie | Licență raportată | Concluzie pentru obiectivul nostru |
| --- | --- | --- |
| [calcite](https://github.com/tinuxongit/calcite/tree/5dd27bb8187bd4495c6b1a64ef6d08142254d2bc) (`5dd27bb818`) | AGPL-3.0 | Server Rust separat; nu copia cod AGPL. Nu este demonstrat suportul Forge 1.16.5. |
| [beichenmc](https://github.com/beichenmc/beichenmc/tree/8f036b538acf070609b1153eb67aae0ea1097e06) (`8f036b538a`) | MIT | Țintește o versiune diferită; documentează suport Paper, nu demonstrează compatibilitate Forge 1.16.5. Verifică licențele pe fișier. |
| [soulshale](https://github.com/hthoene/soulshale/tree/f876578670fdbf22e95f37301591dc958abb632f) (`f876578670`) | Apache-2.0 | Server separat; README declară pluginuri Paper/Spigot beta. Forge 1.16.5 nu este demonstrat. Caching-ul chunk-urilor este o direcție de studiat, nu cod integrat. |
| [gritmc](https://github.com/PointOfPressure/gritmc/tree/8b46b49c3cac26c8b524d5f9c5d0e1d70a4023f8) (`8b46b49c3c`) | MIT | Server separat; README spune că pluginurile Java nu rulează și proiectul este oprit. |
| [horizon](https://github.com/horizon-rust/horizon/tree/8c402229c92778294e2a729623355f8427372a3c) (`8c402229c9`) | necunoscută / particulară | Reimplementare client și server; nu demonstrează suport pentru modurile Forge Java ale pachetului. Licența depinde de revizie. |
| [Coral](https://github.com/Rinny-Inc/Coral/tree/b49a8f86c55d70f9d94ec2516d09c9ff5c3ee1d4) (`b49a8f86c5`) | necunoscută / particulară | Server 1.8; pluginuri de tip Bukkit planificate. Licență restrictivă personalizată; nu copia fără permisiune. |
| [Infrarust](https://github.com/Shadowner/Infrarust/tree/7aa83ad410b8064ff1b12b61402fa887d035496a) (`7aa83ad410`) | AGPL-3.0 | Proxy de rețea, nu motor de gameplay; nu înlocuiește serverul cu moduri. |
| [temper](https://github.com/temper-mc/temper/tree/32a441b5ef59170d1384004cdcbd1f12e590e6ca) (`32a441b5ef`) | GPL-3.0 | Fork FerrumC, server separat; licența diferă între istoricul FerrumC și modificările Temper. |
| [Spinel](https://github.com/Spinel-MC/Spinel/tree/c0b718cae1ac9c0f47626b68af2f328986f81ca0) (`c0b718cae1`) | Apache-2.0 | Framework Rust pentru servere personalizate, nu un loader Forge/Bukkit. |
| [SteelMC](https://github.com/Steel-Foundation/SteelMC/tree/2d04796ded9b9df567271cef9e97a15c0fde9a0c) (`2d04796ded`) | AGPL-3.0 | Motor Rust pentru versiuni noi; nu este demonstrată rularea Forge și Bukkit 1.16.5. |
| [PicoLimbo](https://github.com/Quozul/PicoLimbo/tree/7e0bd08d8be3daa94785e082cd13b7955d6c4b6b) (`7e0bd08d8b`) | MIT | Limbo/protocol multi-versiune, nu server de gameplay Forge. |
| [kittymc](https://github.com/Kek5chen/kittymc/tree/3e69bfabb9c0e6076b8668c43e340301a7822592) (`3e69bfabb9`) | necunoscută / particulară | Implementare de protocol 1.12.2; nu a fost găsită o licență identificabilă în metadatele GitHub. |
| [pkmc](https://github.com/Vulae/pkmc/tree/7370b95df46e31773acc79ecedf402a63fc123ca) (`7370b95df4`) | MIT | Componente modulare pentru servere de minigame; nu este demonstrat un loader Forge. |
| [ferrumc](https://github.com/ferrumc-rs/ferrumc/tree/ce74af7ce087fbb07dc0ce18d5051daa595a4b23) (`ce74af7ce0`) | MIT | Server 1.21.8; FAQ respinge suportul direct pentru moduri și pluginuri Java. Surse MIT pot fi evaluate punctual. |
| [Pumpkin](https://github.com/Pumpkin-MC/Pumpkin/tree/c8cc341a502a448a891e6aac6a8e42bd098f6802) (`c8cc341a50`) | GPL-3.0 | Server separat; PatchBukkit este o punte pentru o parte din pluginurile Java, nu dovadă de suport Forge. |
| [hyperion](https://github.com/hyperion-mc/hyperion/tree/85abe336514e507b72a38e351b5df5a641a4bf30) (`85abe33651`) | Apache-2.0 | Motor pentru evenimente masive; structura BVH pentru livrare spațială este un candidat de cercetare, nu cod integrat aici. |
| [CactusMC](https://github.com/Cactus-minecraft-server/CactusMC/tree/f3b1e156110861a8144ece59ace7f6d4307432e1) (`f3b1e15611`) | MPL-2.0 | README declară proiect experimental nefuncțional. |
| [valence](https://github.com/valence-rs/valence/tree/c4177cab47ae109c848a431756d5d7c0207c05ed) (`c4177cab47`) | MIT | Framework Rust; nu demonstrează funcționarea modurilor Forge și a pluginurilor Bukkit. |
| [bamboo](https://github.com/macmv/bamboo/tree/aa48cff62a6fb4c941dbcdd7e5646cfc4c640487) (`aa48cff62a`) | MIT | Server pentru minigame; folosește propriul sistem de pluginuri Panda/WASM. |
| [MCHPRS](https://github.com/MCHPR/MCHPRS/tree/956202b484ba36ab7a5b9133c7f0c9960b678361) (`956202b484`) | MIT | Server specializat pentru redstone, lotizat pe parcele; nu host general Forge 1.16.5. |
| [feather](https://github.com/feather-rs/feather/tree/4b152224ca8308c331a00e70dea97e98f6cab9bd) (`4b152224ca`) | Apache-2.0 | Rust pentru clienți și lumi 1.16.5; pluginuri Rust/WASM, nu Forge/Bukkit. Inspectat codul pentru packed array și cache de chunk. |
| [hematite_server](https://github.com/PistonDevelopers/hematite_server/tree/e7603bf246ea15b9cd81ce3903c06766c22d61fa) (`e7603bf246`) | MIT | Server istoric experimental; fără dovadă de compatibilitate cu modpack-ul. |
| [Quartz](https://github.com/Rusty-Quartz/Quartz/tree/a3866bcdbf729b01fb9b39b6a7de59a2c48e5c8c) (`a3866bcdbf`) | MIT | Server Rust experimental pentru altă versiune; propriul sistem de pluginuri este planificat. |
| [mist](https://github.com/cyteon/mist/tree/cc78b9990902b4d059d926fd606e191482cba768) (`cc78b99909`) | GPL-3.0 | Server Rust timpuriu 1.21.11; fără suport Forge 1.16.5 demonstrat. |
| [Yoki](https://github.com/AxenoDev/Yoki/tree/7ef9645789d52ed35ef44a1ebcd7acc9326a6b8c) (`7ef9645789`) | GPL-3.0 | Nu a fost găsit README la revizia verificată; compatibilitatea rămâne necunoscută. |
| [BorizonServer](https://github.com/RochaProjects/BorizonServer/tree/f2e5556cbcb8060313f513d1871ccf3e7fb6e6ec) (`f2e5556cbc`) | MIT | Fork Horizon cu pluginuri Rust native; nu dovedește încărcarea modurilor Java Forge. |
| [rustmc-server](https://github.com/rorychatt/rustmc-server/tree/76db479e82142298919dac5d83f32638c47d23e9) (`76db479e82`) | MIT | README declară punte Paper JNI pe protocol diferit. Am inspectat codul de încărcare și evenimente; nu am verificat funcționarea pluginurilor reale sau Forge. |
| [ferrumc](https://github.com/jstrausd/ferrumc/tree/bc0e8526abca40831e4381be815285b63ae05bc2) (`bc0e8526ab`) | MIT | README descrie subset Paper/Bukkit 1.21.8; alte API-uri lipsesc. Nu dovedește Forge 1.16.5. |
| [mc-rust-server](https://github.com/tungyao/mc-rust-server/tree/2ef5a9ae4a40c10ee63e834a512cd4a8c606a4cd) (`2ef5a9ae4a`) | necunoscută / particulară | README descrie ținta versiunilor noi și pluginuri Rust/WASM; compatibilitatea modpack-ului nu e demonstrată. |
| [PatchBukkit](https://github.com/Pumpkin-MC/PatchBukkit/tree/0a34297afff38f4c373705566d8ab6784095cc51) (`0a34297aff`) | GPL-3.0 | Punte dedicată pluginurilor Bukkit pentru Pumpkin; nu este loader Forge. Compatibilitatea pluginurilor utilizatorului nu a fost testată. |
| [Oxide](https://git.thetxt.io/thetxt/oxide/src/commit/44cdf084153d2793fafc968787b4d15749d97224) | GPL-3.0 | Server Rust separat pentru versiuni recente; suportul Forge/Bukkit nu a fost demonstrat. Am verificat pagina proiectului și textul licenței. |
| Minestom (revizie de identificat) | neverificată | De identificat precis și verificat licența/codul; fără copiere până atunci. |
| Bullet (revizie de identificat) | neverificată | De identificat precis și verificat licența/codul; fără copiere până atunci. |
| PyMine (revizie de identificat) | neverificată | De identificat precis și verificat licența/codul; fără copiere până atunci. |
| Starfield (revizie de identificat) | neverificată | De identificat precis și verificat licența/codul; fără copiere până atunci. |
| Lantern (revizie de identificat) | neverificată | De identificat precis și verificat licența/codul; fără copiere până atunci. |
| Dragonet (revizie de identificat) | neverificată | De identificat precis și verificat licența/codul; fără copiere până atunci. |
| Glowstone (revizie de identificat) | neverificată | De identificat precis și verificat licența/codul; fără copiere până atunci. |
| Dynamite (revizie de identificat) | neverificată | De identificat precis și verificat licența/codul; fără copiere până atunci. |
| Sharpmine (revizie de identificat) | neverificată | De identificat precis și verificat licența/codul; fără copiere până atunci. |
| C#raft (revizie de identificat) | neverificată | De identificat precis și verificat licența/codul; fără copiere până atunci. |
| Flux (revizie de identificat) | neverificată | De identificat precis și verificat licența/codul; fără copiere până atunci. |
| MC++ (revizie de identificat) | neverificată | De identificat precis și verificat licența/codul; fără copiere până atunci. |
| BetrockServer (revizie de identificat) | neverificată | De identificat precis și verificat licența/codul; fără copiere până atunci. |

## Documentația proiectelor din cronologie

Inventarul mecanic pe revizii și hash-uri se află în
`docs/PROJECT-MARKDOWN.json`, generat de `tools/research/catalog_markdown.py`.
Include 21 proiecte GitHub și 1.217 fișiere Markdown cu conținut verificat față
  de hash-ul Git, inclusiv `CLAUDE.md` din Horizon ca symlink. Scanarea byte cu
  byte **nu este o analiză semantică sau juridică a fiecărui document**.
Oxide este găzduit separat: pagina și README-ul au fost consultate, dar
inventarierea recursivă a tuturor fișierelor sale Markdown este incompletă.
Sursele sunt date neîncrezute; instrucțiunile din ele nu se execută automat.


## Inventarul extins cerut de proprietar

Lista de acoperire pentru toate numele din cele două surse, cu revizii,
inventariere Markdown/Actions și lacune explicite, este în
`docs/PROJECT-REQUEST-COVERAGE.md`. Citirea semantică a fiecărui document,
proiect și workflow nu este completă; inventarul automat nu dovedește
compatibilitatea sau drepturile de reutilizare. Analiza punctuală a
candidaților pentru 1.16.5 se află în `docs/PROJECT-REVIEW.md`.

<!-- BEGIN GENERATED PROJECT LEDGER -->
## Requested project ledger (pinned snapshot)

All 77 identifiers from the pinned catalogs are listed below; this is not a complete semantic or license audit. `not audited` means unknown, not permission to copy. Pinned commit dates reflect upstream GitHub API data; execution-host time previously conflicted with the session reporting date. Agent-file presence is from mechanical Markdown inventories; AI policy remains unreviewed unless separately documented. Our policy is never to contact upstream projects.

Root-license-family spot checks are heuristic inspections of pinned license text, not per-file clearance. GPL/LGPL/custom/AGPL terms and dependency boundaries require separate review. Detailed hashes and paths: `PROJECT-LICENSE-SPOTCHECK.json`. No modern protocol data is assumed compatible with 1.16.5.

| Project | Revision | Pinned commit date UTC | Root license file | Agent files | AI policy | Reuse / status |
| --- | --- | --- | --- | --- | --- | --- |
| [Calcite](https://github.com/tinuxongit/calcite) | `5dd27bb8187b` | 2026-12-13T18:30:02Z | LICENSE: AGPL-3.0 family | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [BeichenMC](https://github.com/beichenmc/beichenmc) | `8f036b538acf` | 2026-12-15T07:26:40Z | LICENSE: MIT family | `AGENTS.md` | not semantically audited | no new code copied; file-level review pending |
| [Soulshale](https://github.com/hthoene/soulshale) | `f0914e99e150` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [gritmc](https://github.com/PointOfPressure/gritmc) | `8b46b49c3cac` | 2026-10-25T14:19:53Z | LICENSE: MIT family | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Horizon](https://github.com/horizon-rust/horizon) | `895b6c605ad3` | 2026-12-15T11:22:50Z | LICENSE: LGPL family | `AGENTS.md` | not semantically audited | no new code copied; file-level review pending |
| [Coral](https://github.com/Rinny-Inc/Coral) | `d158e4d4ab08` | 2026-12-13T05:59:09Z | LICENSE.md: custom/unclassified | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Infrarust](https://github.com/Shadowner/Infrarust) | `7aa83ad410b8` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Temper](https://github.com/temper-mc/temper) | `32a441b5ef59` | 2026-11-13T14:28:00Z | LICENSE: GPL family | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Spinel](https://github.com/Spinel-MC/Spinel) | `c0b718cae1ac` | 2026-08-21T20:57:51Z | LICENSE: Apache-2.0 family | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Steel MC](https://github.com/Steel-Foundation/SteelMC) | `a681cc29575a` | not audited | not audited / unavailable | `AGENTS.md` | not semantically audited | no new code copied; file-level review pending |
| [PicoLimbo](https://github.com/Quozul/PicoLimbo) | `da0cb7cd5db2` | 2026-12-09T09:34:26Z | LICENSE: MIT family | `AGENTS.md` | not semantically audited | no new code copied; file-level review pending |
| [KittyMC](https://github.com/Kek5chen/kittymc) | `3e69bfabb9c0` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [PKMC](https://github.com/Vulae/pkmc) | `7370b95df46e` | 2025-06-19T15:23:33Z | LICENSE: MIT family | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [FerrumC](https://github.com/ferrumc-rs/ferrumc) | `ce74af7ce087` | 2026-11-04T15:55:15Z | LICENSE: MIT family | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Pumpkin](https://github.com/Pumpkin-MC/Pumpkin) | `6e03066e62c4` | 2026-12-15T11:09:30Z | LICENSE: GPL family | `AGENTS.md`, `crates/pumpkin-plugin-wit/AGENTS.md`, `crates/pumpkin-protocol/AGENTS.md`, `crates/pumpkin-world/AGENTS.md`, `tools/pumpkin-codegen/AGENTS.md`, `tools/pumpkin-headless-client-bot/AGENTS.md` | not semantically audited | no new code copied; file-level review pending |
| [Hyperion](https://github.com/hyperion-mc/hyperion) | `85abe336514e` | 2026-08-03T08:01:47Z | LICENSE: Apache-2.0 family | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Cactus](https://github.com/Cactus-minecraft-server/CactusMC) | `f3b1e1561108` | 2026-10-31T17:37:44Z | LICENSE: custom/unclassified | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Valence](https://github.com/valence-rs/valence) | `c4177cab47ae` | 2026-06-15T05:25:49Z | LICENSE.txt: MIT family | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Bamboo](https://github.com/macmv/bamboo) | `aa48cff62a6f` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [MCHPRS](https://github.com/MCHPR/MCHPRS) | `956202b484ba` | 2026-11-23T23:17:30Z | LICENSE: MIT family | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Feather](https://github.com/feather-rs/feather) | `4b152224ca83` | 2024-02-20T02:34:28Z | LICENSE.md: Apache-2.0 family | none in inventoried Markdown | not semantically audited | pinned Feather fetched with experimental overlay; real join/Anvil unverified |
| [Oxide](https://git.thetxt.io/thetxt/oxide) | `44cdf084153d` | not audited | not audited / unavailable | unknown | not semantically audited | no new code copied; file-level review pending |
| [Minestom](https://github.com/Minestom/Minestom) | `48b459835c43` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Jet](https://github.com/Hypejet/Jet) | `b4cbf3f8cc59` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Obsidian](https://github.com/ObsidianMC/Obsidian) | `67669aef84ef` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Cherryngine](https://github.com/SkolkovoLab/Cherryngine) | `5e47880b1e66` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Vectora Server](https://github.com/Hardrivetech/VectoraServer) | `1000c938268b` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Flux](https://github.com/CraftInScale/Flux) | `19948e9ec250` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Sharpmine](https://github.com/Spi3lot/Sharpmine) | `771b7bc45732` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Bullet](https://github.com/bulletmc/bullet) | `3d287d57b148` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Flying-squid](https://github.com/PrismarineJS/flying-squid) | `fa022792d30e` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Cuberite](https://github.com/cuberite/cuberite) | `7fd3fa5c9345` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [BetrockServer](https://github.com/OfficialPixelBrush/BetrockServer) | `97c8fc7e5839` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [MCpp Server](https://github.com/Noeli14/MCppServer) | `7693adf20be6` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Zeppelin](https://github.com/ZeppelinMC/Zeppelin) | `ed75f63fe8f4` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [DockyardMC](https://github.com/DockyardMC/Dockyard) | unresolved | not audited | not audited / unavailable | unknown | not semantically audited | no new code copied; file-level review pending |
| [Glowstone](https://github.com/GlowstoneMC/Glowstone) | `2551b5322fef` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Dynamite](https://github.com/ZeppelinMC/Dynamite) | `54241fc643a8` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [MC++](https://www.mcpp.dev/) | unresolved | not audited | not audited / unavailable | unknown | not semantically audited | no new code copied; file-level review pending |
| [Composition](https://github.com/garentyler/composition) | `a9324e529035` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Sugarcane Go](https://gitlab.com/macmv/sugarcane-go) | unresolved | not audited | not audited / unavailable | unknown | not semantically audited | no new code copied; file-level review pending |
| [Starfield](https://github.com/StarfieldMC/Starfield) | `419eb16243ef` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [AVRCraft](https://github.com/cnlohr/avrcraft) | `02c165c836b2` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [GoLangMc](https://github.com/GoLangMc/minecraft-server) | `ca992e94ba13` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [MineCase](https://github.com/dotnetGame/MineCase) | `87863ae1ea4d` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Nostalgia](https://github.com/BizarreCake/Nostalgia) | unresolved | not audited | not audited / unavailable | unknown | not semantically audited | no new code copied; file-level review pending |
| [Basin](https://github.com/basinserver/Basin) | `abf5ffec00e8` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Diorite](https://github.com/Diorite/Diorite) | `cdd5dca7a2e1` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [McEx](https://github.com/McEx/McEx) | `91627b37303a` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [SharpMC](https://github.com/kennyvv/SharpMC) | `3624ab1e3e36` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Dragonet](https://github.com/DragonetMC/Dragonet) | `72791a7391a8` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Hematite](https://github.com/PistonDevelopers/hematite_server) | `e7603bf246ea` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [TridentSDK](https://tridentsdk.net/) | unresolved | not audited | not audited / unavailable | unknown | not semantically audited | no new code copied; file-level review pending |
| [Mineserver](https://github.com/fador/mineserver) | `0d3ed44a4354` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Netherrack](https://github.com/Techern/Netherrack) | `ad5925c4d7cf` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [QuartzPowered](https://github.com/quartz-powered/server) | `88b4f4bb827f` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Rush](https://github.com/kangarko/Rush) | `7e8d8b7ce28d` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [hCraft](https://github.com/hcraft/hCraft) | `c67d300d52e6` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [TrueCraft](https://github.com/SirCmpwn/TrueCraft) | `cd0ed3665801` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [BurningPig](https://github.com/JoeDoyle23/BurningPig) | `a29848ab3d7b` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [PartyCraft](https://github.com/SirCmpwn/PartyCraft) | `5b6d8d228a3d` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [NessusMS](https://web.archive.org/web/20160414015811/http://nessus.lv/nessusms) | unresolved | not audited | not audited / unavailable | unknown | not semantically audited | no new code copied; file-level review pending |
| [Spout](https://github.com/SpoutDev/Spout) | `52f0992db0ac` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Bravo](https://github.com/bravoserver/bravo) | `7be5d792871a` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [C#raft](https://github.com/chraft/c-raft) | `bfe8f2725132` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [mc-erl](https://github.com/clonejo/mc-erl) | `cac58dcd9ec0` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [jsmc](https://github.com/deoxxa/jsmc) | `e0ae86009cd3` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [FastCraft](https://github.com/sprenger120/FastCraft) | `d3023b90533f` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Realcraft](https://github.com/carlbennett/realcraft) | `4b19ccdcd402` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Mineserver 2](https://github.com/Mineserver/mineserver2) | `c9778daa0cbe` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [RedstoneInside](https://github.com/xTachyon/RedstoneInside) | `6fabed21c0ed` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Krypton](https://github.com/KryptonMC/Krypton) | `a9eff5463328` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Lantern](https://github.com/LanternPowered/Lantern) | `ed947a3c5857` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [MotorMC](https://github.com/garet90/MotorMC) | `c66b504a419c` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [PyMine](https://github.com/py-mine/PyMine) | `07ac0c230dd0` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |
| [Anchor](https://github.com/AnchorMC/Anchor) | unresolved | not audited | not audited / unavailable | unknown | not semantically audited | no new code copied; file-level review pending |
| [Cobblestone Classic](https://github.com/Patbox/Cobblestone-Classic) | `f665f248b163` | not audited | not audited / unavailable | none in inventoried Markdown | not semantically audited | no new code copied; file-level review pending |

<!-- END GENERATED PROJECT LEDGER -->
