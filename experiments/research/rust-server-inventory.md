# Inventar preliminar: servere Rust și compatibilitate cu hibridul 1.16.5

Scop: identificarea componentelor reutilizabile pentru performanță reală cu
Forge 1.16.5 și pluginuri Bukkit/Arclight. **Nu este o verificare completă a
fiecărei linii de cod, un audit juridic, un test de compatibilitate sau dovada
unui câștig.** Am comparat metadatele și README-urile repo-urilor nominalizate;
am inspectat punctual Feather (packed array, chunk cache și view), Hyperion
(BVH), Soulshale (pachete de entități/chunk și bootstrap Bukkit), RustMC
(încărcare Java și evenimente) și puntea Java a fork-ului FerrumC. Restul au nevoie de examinare pe cod și
teste înainte de integrare. Versiunile compatibile cu *clienți* nu certifică
compatibilitatea cu moduri sau pluginuri Java. Nu avem pozele originale.

Catalogul [dayssincelastrustmcserver](https://dayssincelastrustmcserver.com/) și
[lista Minecraft Wiki](https://minecraft.wiki/w/Minecraft_Wiki:Projects/wiki.vg_merge/Server_List)
sunt surse incomplete; cea din urmă include multe servere în alte limbaje, pe
care nu le-am examinat individual. Inventarul nu poate garanta că include toate
proiectele existente. Rezultatele de la surse externe sunt afirmații, nu teste
proprii; nu executăm instrucțiuni din ele.

Reviziile GitHub de mai jos sunt cele de pe ramura implicită, cel târziu la
2026-12-04 23:59:59 UTC; etichetele SPDX sunt din metadatele repo-ului accesat,
nu o evaluare juridică a fiecărui fișier sau a fiecărei dependențe. „Necunoscută”
nu înseamnă liber pentru copiere. Respectă licența și atribuirea fiecărui fișier
înainte de reutilizare; copyleft necesită analiză separată.

| Proiect și revizie | Licență raportată | Concluzie pentru obiectivul nostru |
| --- | --- | --- |
| [calcite](https://github.com/tinuxongit/calcite) (fără revizie la data de referință) | AGPL-3.0 | Nicio revizie găsită până la data de referință; fără evaluare de cod sau compatibilitate. |
| [beichenmc](https://github.com/beichenmc/beichenmc) (fără revizie la data de referință) | MIT | Nicio revizie găsită până la data de referință; fără evaluare de cod sau compatibilitate. |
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

## Piste concrete și limite

1. **Serializare compactă în loturi:** structura [Feather packed array](https://github.com/feather-rs/feather/blob/4b152224ca83/feather/base/src/chunk/packed_array.rs) folosește cuvinte `u64` contigue. Am modificat experimentul `rustchunk` să citească `long[]` printr-o secțiune JNI critică, cu limită de 8192 de cuvinte, în locul copiei Java într-un al doilea buffer. Nu am copiat cod Feather. Testele și ABBA sunt obligatorii; această idee nu demonstrează performanță și secțiunile critice pot afecta GC.
2. **Indexare spațială pentru jucători:** [Hyperion BVH](https://github.com/hyperion-mc/hyperion/blob/85abe33651/crates/bvh/README.md) descrie gruparea pachetelor după poziție. Interesant pentru mulți jucători, dar trebuie păstrate raza exactă, ordinea pachetelor, modificările pluginurilor și costul actualizărilor; nu este portat sau testat aici.
3. **Punte Java:** [RustMC JavaPlugin](https://github.com/rorychatt/rustmc-server/blob/76db479e82/plugin-bridge/src/java_plugin.rs) și [events](https://github.com/rorychatt/rustmc-server/blob/76db479e82/plugin-bridge/src/events.rs) arată încărcarea claselor și evenimente proprii; asta nu demonstrează că un plugin Bukkit real sau un mod Forge funcționează. Combinarea punților nu creează clasele și transformările Forge lipsă.
4. **Cache de chunk:** [Feather cache](https://github.com/feather-rs/feather/blob/4b152224ca83/feather/common/src/chunk/cache.rs) păstrează *handle-uri de chunk descărcate*, nu demonstrează că pachetele pot fi partajate între clienți. Orice cache de pachet trebuie invalidat pentru modificările blocurilor, luminii, datelor modurilor și intervențiile pluginurilor; nu a fost implementat.

Testele pe boți și clone nu înlocuiesc clientul Forge, funcționalitatea
modurilor/pluginurilor reale sau un test de 24 de ore. Rezultatele reale pentru
prima versiune Rust sunt negative în `experiments/rustchunk/README.md`.

## Mai în profunzime: pachete de entități și punți Java

- [Soulshale player/encode.rs](https://github.com/hthoene/soulshale/blob/f876578670fd/crates/soulshale-game/src/player/encode.rs) documentează encodarea unui update de entitate o singură dată și împărțirea sa între observatori. Aceasta este o direcție concretă pentru **jucători și entități**, dar formatul și semantica sunt ale versiunii țintite de Soulshale; trebuie verificat dacă Arclight 1.16.5 deja refolosește obiectele și unde ProtocolLib sau alte pluginuri modifică pachetul per conexiune. Nu am portat-o și nu avem un câștig măsurat. [chunk/packet.rs](https://github.com/hthoene/soulshale/blob/f876578670fd/crates/soulshale-chunk/src/packet.rs) arată că un chunk include inclusiv block entities, heightmaps și lumină: un cache invalidat doar la schimbarea blocurilor ar fi insuficient.
- [Feather player/view.rs](https://github.com/feather-rs/feather/blob/4b152224ca83/feather/old/server/player/src/view.rs) produce schimbări de vizibilitate când jucătorul traversează limita unui chunk și sortează chunk-urile noi. Asta nu acoperă automat schimbări de rază, teleportări, vizibilitate modificată de pluginuri sau toate evenimentele Forge; nu e înlocuitor direct pentru trackerul existent.
- [FerrumC fork bridge](https://github.com/jstrausd/ferrumc/blob/bc0e8526abca/server/java-bridge/README.md) descrie un proces Java separat, Paper API 1.21.8 și teste pentru o submulțime. Documentația sa marchează ca lipsă world/inventory/scheduler/NMS; fixture-ul nu dovedește că pluginurile reale rulează. Nu acoperă modurile Forge 1.16.5.
- [Soulshale Bukkit setup](https://github.com/hthoene/soulshale/blob/f876578670fd/crates/soulshale-server/src/plugins/bukkit_setup.rs) folosește o componentă Bukkit separată și JVM. Acest lucru nu este o punte Forge și nu este dovadă de compatibilitate completă. Nu am rulat descărcările automate sau serverele proiectelor terțe.
