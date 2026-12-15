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
