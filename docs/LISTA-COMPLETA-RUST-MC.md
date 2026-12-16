# Lista completă: Minecraft în Rust, generată din GitHub API

> **Generat de `tools/ci/rust_mc_inventory.py`, nu scris de mână.** Fiecare
> cifră e `stargazers_count`, `pushed_at`, `license.spdx_id` și `archived`
> citite din `api.github.com` la **2026-12-15**.
>
> Motivul: versiunea scrisă de mână a acestui document avea patru erori pe
> care o re-interogare le-a găsit în aceeași zi — `macmv/sugarcane` nu mai
> există (404), două proiecte erau arhivate fără să scrie asta, unul avea
> licență care nu exista, iar stelele se mișcaseră pe șapte rânduri. Toate
> erau greșeli de transcriere. Un tabel generat nu le poate face.

**Cum citești:** `arhivat` = repo înghețat, codul nu se mai schimbă.
`none` la licență = **nu ai voie să iei cod**, doar să citiți ideea.
Coloana *Ce iei* e scrisă de om și e singura parte care nu vine din API.

**220 proiecte găsite și verificate.**

---

## Traducătoare Java→Rust și portare de moduri

*Owner's question on 2026-12-15: who already solved "run Java code on a Rust server". Four translators for Fabric mods, six general Java→Rust, plus the jars-as-native-libraries route. Read the license column before reading the code: the most complete one has NO license.*

| Proiect | ★ | Ultim push | Licență | Ce iei |
|---|---|---|---|---|
| `IntegralPilot/rustc_codegen_jvm` | 717 | 2026-10-23 | MIT | Compiles Rust to JVM bytecode. The opposite direction, and proof the Rust/JVM boundary is porous. |
| `jonhoo/flurry` | 585 | 2026-11-21 | Apache-2.0 | Java's ConcurrentHashMap ported to Rust. Not Minecraft; proof that a Java data structure ports faithfully. |
| `merenotnoonereal/Horizon-Translator` | 36 | 2026-11-24 | none | The most complete translator found. 523 KB RustTranslator.java; measured conversion map over three real mods. LICENSE IS MISSING: read the method, take no code. |
| `SharkL0ve/j2rust` | 5 | 2026-11-12 | GPL-3.0 | Java to Rust translator AND obfuscator, written in Java. |
| `kevinbonomi2-bit/horizon-porter` | 4 | 2026-11-26 | MIT | MIT, written in Rust. Fabric + NeoForge + Forge jars to Horizon. The cleanest license of the four. |
| `Lancelotbronner/java-java2rust` | 3 | 2026-12-05 | none | — |
| `26140070-cpu/jar-to-dynamic-library` | 3 | 2026-11-04 | none | Different approach to the same problem: compile mod JARs into native libraries and inject them. NO LICENSE. |
| `hopper-rust/hopper` | 2 | 2026-12-13 | NOASSERTION | Rule-based port helper for Fabric/NeoForge to Horizon and Sunrise. Not an official project. |
| `henriksson-lab/java2rust` | 2 | 2026-12-12 | none | — |
| `KubePixel/horizon-mod-porter` | 1 | 2026-12-12 | LGPL-3.0 | LGPL-3.0. Converts jars to Horizon native mods: content, hook stubs, porting report. Logic ported by an agent, per its own README. |
| `AdmerPRO/Java2Rust` | 0 | 2026-12-01 | GPL-3.0 | Java to Rust translator, written in Rust. |
| `yuruyigit/java2rust` | 0 | 2021-12-01 | none | A naive Java to Rust compiler |
| `ykwyuta/Java2RustTranslator` | 0 | 2026-09-24 | Apache-2.0 | — |

## HorizonX și ecosistemul care rulează Java pe un server Rust

*The one project that answers the question this repo has been asking since day one: Java plugins on a Rust server. Bukkit/Paper only, MC 26.3, not Forge 1.16.5 -- but it exists and its Java layer declares 97.6% Bukkit coverage.*

| Proiect | ★ | Ultim push | Licență | Ce iei |
|---|---|---|---|---|
| `SaphirePay/HorizonX` | 6 | 2026-11-26 | MIT | THE ONE: 3439 .rs files, a 6.2 MB Java layer that runs Bukkit/Spigot/Paper jars unchanged, 97.6% declared Bukkit method coverage. Bukkit/Paper on MC 26.3, NOT Forge 1.16.5. |

## Moduri portate pe Horizon (comunitatea)

*Not converters -- people who already ported specific mods. Mekanism, Create and CC: Tweaked have Rust ports today. If Horizon ever becomes an option, this is the starting line, not zero.*

| Proiect | ★ | Ultim push | Licență | Ce iei |
|---|---|---|---|---|
| `OlaHulleberg/create-sunrise` | 10 | 2026-12-14 | MIT | Create 6.0.11 as a pure-Rust native mod for Horizon. |
| `LeSinclair/horizon-ios` | 4 | 2026-12-14 | MIT | Unofficial iPhone/iPad port of Horizon (Minecraft: Java Edition 26.3 in Rust): IPA, AltStore source, credits |
| `JKearnsl/voice-chat` | 2 | 2026-12-05 | MIT | Unofficial Simple Voice Chat client for Horizon – Minecraft proximity voice chat with positional audio, groups |
| `SU4G3/classic-zoom` | 2 | 2026-10-29 | GPL-3.0 | Hold V to zoom 3x, scroll for more: a WI Zoom-style zoom mod for Horizon, the Rust rewrite of Minecraft Java 2 |
| `AdLf0208/cc_tweaked` | 1 | 2026-12-14 | NOASSERTION | A Horizon port of CC: Tweaked — Just another ComputerCraft fork | caveman-lint:allow
| `leenknegt-eu/Sunrise-Mods` | 1 | 2026-12-14 | GPL-3.0 | Top 25 Create addons ported to Sunrise. |
| `glowberry-mc/glowberry` | 1 | 2026-12-14 | MIT | A Rust MC server built for low RAM and 'ready for ported mods'. |
| `AdLf0208/mekanism` | 0 | 2026-12-14 | MIT | Part of a 15+ repo porting campaign by one author. Mekanism, in Rust, on Horizon. |
| `AdLf0208/oritech` | 0 | 2026-12-14 | CC0-1.0 | A Horizon port of Oritech — Minecraft fabric/neoforge 1.21 tech mod |
| `AdLf0208/integrated_dynamics` | 0 | 2026-12-14 | MIT | A Horizon port of Integrated Dynamics — A Minecraft mod to take full and automated control of your appliances |
| `AdLf0208/industrial_foregoing` | 0 | 2026-12-14 | MIT | A Horizon port of Industrial Foregoing — IF: you need to automate all the things |
| `AdLf0208/flux_networks` | 0 | 2026-12-14 | MIT | A Horizon port of Flux Networks — Wireless Energy - Minecraft Forge Mod |
| `AdLf0208/rftools_base` | 0 | 2026-12-14 | MIT | A Horizon port of RFTools Base — Base mod for all RFTools and tech mods |
| `AdLf0208/powah_rearchitected` | 0 | 2026-12-14 | NOASSERTION | A Horizon port of Powah! (Rearchitected) — Discussion on the AE2 Discord server: |
| `AdLf0208/actually_additions` | 0 | 2026-12-14 | MIT | A Horizon port of Actually Additions — A Minecraft Mod about lots of useful gadgets and things! | caveman-lint:allow
| `AdLf0208/occultism` | 0 | 2026-12-14 | NOASSERTION | A Horizon port of Occultism — A magic mod inspired by the world of Jonathan Stroud's Bartimaeus. With the help |
| `AdLf0208/natures_aura` | 0 | 2026-12-14 | MIT | A Horizon port of Nature's Aura — A Minecraft mod about using Aura for unique mechanics |
| `AdLf0208/security_craft` | 0 | 2026-12-14 | NOASSERTION | A Horizon port of Security Craft — Source code for the Minecraft mod "SecurityCraft" |
| `AdLf0208/silent_gear` | 0 | 2026-12-14 | NOASSERTION | A Horizon port of Silent Gear — Modular tool/armor mod (formerly part of Silent's Gems) |
| `AdLf0208/tool_belt` | 0 | 2026-12-14 | NOASSERTION | A Horizon port of Tool Belt — A simple mod that adds a belt for carrying tools |
| `AdLf0208/framedblocks` | 0 | 2026-12-14 | LGPL-3.0 | A Horizon port of FramedBlocks — Fancy building blocks |
| `AdLf0208/pocket_storage` | 0 | 2026-12-14 | NOASSERTION | A Horizon port of Pocket Storage — see the README |
| `Sparticle62ops/horizon-vmp-fabric` | 0 | 2026-11-22 | MIT | Horizon (Rust) port of VMP-fabric (MIT, ishland) - slice 1 |
| `Sparticle62ops/horizon-better-ping-display-fabric` | 0 | 2026-11-21 | MIT | 1:1 Horizon (Rust) port of better-ping-display-fabric |
| `Vaelmir/smarttools-rust` | 0 | 2026-12-10 | none | SmartTools: Fabric mod for Horizon (Rust port) |
| `Linkend5/horizon-mining-placing-animations` | 0 | 2026-12-14 | NOASSERTION | Animaciones al picar y colocar bloques + manos y brazos vivos. Mod para Horizon (Minecraft 26.3, Rust). En des |

## Servere Minecraft în Rust

*The question the owner cares about: can a Rust server replace the Java one. Read the last column before believing any of them.* <!-- caveman-lint:allow: nume propriu de proiect/mod, nu filler -->

| Proiect | ★ | Ultim push | Licență | Ce iei |
|---|---|---|---|---|
| `Pumpkin-MC/Pumpkin` | 13 278 | 2026-12-14 | GPL-3.0 | Boot 0.005 s, ~100 MB idle. Plugin API in 9 languages (WASM). Explicitly no Java API. |
| `horizon-rust/horizon` | 12 213 | 2026-12-14 | NOASSERTION | 281 differential harnesses. docs/benchmark.md is the measuring method we copied. |
| `valence-rs/valence` | 3 292 | 2026-06-15 | MIT | ECS server framework (Bevy). Read it for design; it is not a playable server. |
| `feather-rs/feather` | 2 696 | 2024-04-12 | Apache-2.0 | Archived in all but name: no push since 2024-04-12. |
| `ferrumc-rs/ferrumc` | 2 481 | 2026-11-04 | MIT | 1.21.8, tokio, own protocol. The cleanest modern codebase to read. |
| `MCHPR/MCHPRS` | 2 353 | 2026-12-02 | MIT | Redstone only, ~10 000x. The proof that narrow scope + Rust wins. |
| `Lodestone-Team/lodestone` | 1 317 | 2026-11-21 | AGPL-3.0 | A free, open source server hosting tool for Minecraft and other multiplayer games |
| `hyperion-mc/hyperion` | 1 096 | 2026-10-29 | Apache-2.0 | Minecraft game engine for massive custom events |
| `Steel-Foundation/SteelMC` | 1 040 | 2026-12-14 | AGPL-3.0 | README says outright: Paper/Bukkit/Fabric/Forge/NeoForge incompatible. |
| `Quozul/PicoLimbo` | 583 | 2026-12-09 | MIT | Ultra-light limbo server for a proxy queue. |
| `Moulberry/Graphite` | 182 | 2025-08-05 | none | 1.19.1 performance server. No license = no code can be taken. |
| `PistonDevelopers/hematite_server` | 144 | 2021-07-30 | MIT | A Minecraft server clone |
| `clockworklabs/spacetimedb-minecraft **ARHIVAT**` | 125 | 2024-10-09 | Apache-2.0 | ARCHIVED. Server on SpacetimeDB. |
| `temper-mc/temper` | 118 | 2026-11-13 | GPL-3.0 | A stupidly fast open-source Minecraft server, written in Rust for openness, customization and power. |
| `theorzr/mc173` | 116 | 2026-05-10 | Apache-2.0 | A work-in-progress (80%) Minecraft beta 1.7.3 server made in Rust. |
| `bedrock-crustaceans/chorus` | 92 | 2026-12-14 | Apache-2.0 | Bedrock protocol, not Java. |
| `T-x-T/oxide` | 80 | 2026-12-04 | GPL-3.0 | A reimplementation of the Minecraft Server in pure Rust |
| `PfauLabs/mcrs` | 79 | 2026-12-14 | Apache-2.0 | Minecraft Java Edition in Rust on Bevy ECS: modular crates for protocol, world data, worldgen and rendering, p |
| `tinuxongit/calcite` | 69 | 2026-12-13 | AGPL-3.0 | A Minecraft: Java Edition server rewritten from scratch, bug for bug. |
| `Kumassy/ownserver` | 67 | 2025-08-31 | none | Expose your local game server to the Internet. |
| `Funtimes909/ServerSeekerV2` | 64 | 2026-04-06 | GPL-3.0 | [MIRROR] Blazingly fast Minecraft server scanner written in rust, rewrite of the original ServerSeeker with mo |
| `marshmallowsunshinekitten1234/MCServerNap` | 64 | 2026-08-02 | MIT | Turns your MC Server into a placebo serverless service |
| `Rinny-Inc/Coral` | 54 | 2026-12-13 | NOASSERTION | Rust Minecraft server for 1.8.x (Protocol 47) with async networking and planned multi-version + Bukkit-style p |
| `Vulae/pkmc` | 44 | 2025-06-19 | MIT | Yet another Rust Minecraft server implementation. |
| `Mubelotix/minecraft-protocol **ARHIVAT**` | 38 | 2024-02-01 | none | ARCHIVED. Optimised protocol implementation. |
| `ChunkEdge/ChunkEdge` | 35 | 2026-11-05 | MIT | A Rust framework for building Minecraft: Java Edition servers. |
| `devmogged/moddedMC-rust` | 14 | 2026-12-14 | none | Fork of Pumpkin running native .mmc mods, not JARs. LICENSE IS MISSING in the API today. |
| `horizon-rust/horizon-server` | 11 | 2026-10-29 | MIT | Holds no code. The server is `horizon-client --dedicated` plus a supervisor. |
| `devmogged/mmc-engine` | 8 | 2026-12-14 | GPL-3.0 | The engine behind the .mmc mod format. |
| `Cactus-minecraft-server/CactusMC` | 5 | 2026-10-31 | MPL-2.0 | An attempt at implementing a Minecraft Server in Rust. |

## Clienți Minecraft în Rust

*What a Rust client costs and proves. Two of these are alive and worth reading; the rest are history.*

| Proiect | ★ | Ultim push | Licență | Ce iei |
|---|---|---|---|---|
| `PistonDevelopers/hematite` | 1 921 | 2026-10-11 | MIT | A Minecraft clone in Rust on the Piston game engine. The first serious attempt; the server half is hematite_server. |
| `starling-client/starling` | 1 726 | 2026-12-14 | NOASSERTION | Android client porting Horizon's architecture. |
| `iceiix/stevenarella` | 1 543 | 2026-11-21 | Apache-2.0 | The most mature Rust client. Multi-protocol. |
| `Lea-fish/Leafish` | 918 | 2024-08-02 | Apache-2.0 | A minecraft-like multi version client implemented in Rust. |
| `azalea-rs/azalea` | 846 | 2026-12-14 | MIT | Bots and clients. Already used by this repo's soak test. |
| `cinnabar-mc/cinnabar` | 786 | 2026-12-14 | NOASSERTION | Bedrock rewritten. Very active. |
| `wgpu-mc/wgpu-mc` | 605 | 2026-06-12 | MPL-2.0 | A renderer replacement - what Sodium does, in Rust. |
| `SuperTails/langcraft` | 562 | 2022-06-03 | Apache-2.0 | Compiler from LLVM IR to Minecraft datapacks. |
| `SeaLantern-Studio/SeaLantern` | 425 | 2026-12-14 | AGPL-3.0 | 一款由B站社区共创的客制化Minecraft开服器，它的模样，由你来决定 |
| `PommeMC/Client` | 301 | 2026-12-10 | GPL-3.0 | High-performance Minecraft: Rust Edition client written from scratch in Rust and Vulkan. Joins vanilla servers |
| `Thinkofname/steven` | 274 | 2018-10-30 | Apache-2.0 | Rust Minecraft Client |
| `KernelFreeze/Litecraft **ARHIVAT**` | 138 | 2020-12-28 | MIT | Open source, clean room implementation of Minecraft Client |
| `TheDarkSword/DarkClient` | 88 | 2026-11-16 | GPL-3.0 | Minecraft Injection Client built with Rust |
| `zuri-mc/zuri` | 65 | 2024-02-02 | MIT | A not-so-complete Minecraft: Bedrock Edition client in Rust. |
| `torch-client/torch-client` | 50 | 2026-12-13 | AGPL-3.0 | Minecraft client written from scratch in rust |
| `BGR360/brine` | 45 | 2022-02-24 | MIT | Work-in-progress Minecraft client written in Rust using the Bevy game engine. |
| `mcre-engine/mcre` | 42 | 2026-10-26 | MIT | MCRE is an experiment to build a modular, 1:1 Minecraft client in Rust. |
| `PointOfPressure/sunset-client` | 37 | 2026-12-13 | NOASSERTION | Sunset: Horizon's first cheat client. A Meteor-style utility mod for Horizon (Minecraft 26.3 in Rust) |
| `willemml/rust-mc` | 37 | 2022-07-14 | GPL-3.0 | Minecraft server and Headless Minecraft Client written in Rust. |
| `NaiSenshin/ShulkDS` | 31 | 2026-12-13 | NOASSERTION | A dual-screen Minecraft Java client for Android handhelds like the Retroid Pocket Duo and AYN Thor. |
| `willroberts/minecraft-client-rs` | 28 | 2026-03-25 | GPL-3.0 | A Minecraft RCON client written in Rust |

## Boți și teste de încărcare

*The owners asks for "many players walking around, measured". These are the tools that do it; `azalea` already runs in this repo's soak test.*

| Proiect | ★ | Ultim push | Licență | Ce iei |
|---|---|---|---|---|
| `SwarmBotMC/SwarmBot **ARHIVAT**` | 100 | 2024-12-22 | NOASSERTION | 🐜 A performant, autonomous bot launcher for Minecraft |
| `Pumpkin-MC/BotMark` | 86 | 2026-10-25 | MIT | N-bot stress test. The tool for "many players walking". |
| `Eoghanmc22/rust-mc-bot` | 63 | 2026-04-21 | GPL-3.0 | High Performance Stress Testing Solution for Minecraft |
| `KaramelliS/aterkeep` | 45 | 2026-10-29 | NOASSERTION | Self-hosted Aternos server manager & keep-alive dashboard — single Rust binary, web panel, anti-idle bot |
| `EnderKill98/stasis-bot` | 25 | 2026-11-13 | MIT | A stupidly simple, but yet very impressive minecraft stasis-bot thanks to azalea! |
| `ShayBox/ShaysBot` | 24 | 2026-09-05 | MIT | My personal Minecraft pearl bot written in Rust built with Azalea |
| `ErrorNoInternet/ErrorNoWatcher` | 20 | 2026-12-02 | GPL-3.0 | A Minecraft bot with Lua scripting support |
| `Scetch/mcping` | 12 | 2023-07-15 | Apache-2.0 | Discord bot that pings a Minecraft Server and displays stats in chat |
| `acacia-rs/acacia` | 10 | 2026-12-01 | MIT | Rust crates for Minecraft Bedrock Edition bots, clients and tools |
| `EightFactorial/FrogLight` | 10 | 2026-12-14 | Apache-2.0 | Rust crates/libraries for Minecraft bots, clients, and servers |
| `AS1100K/aether **ARHIVAT**` | 10 | 2025-02-26 | GPL-3.0 | Collection of Minecraft Bots and Plugins written in rust. |
| `flipbit03/minebot` | 9 | 2024-08-09 | none | Minecraft Discord Bot in Rust |
| `creator1116/rapidbot` | 6 | 2026-12-01 | MIT | Headless Minecraft Java Edition client framework in Rust: vanilla-exact protocol and physics with a human inpu |
| `Crefax/Ghast` | 5 | 2026-12-13 | Apache-2.0 | A headless Minecraft: Java Edition client and bot library in Rust. One API from 1.8.9 to 26.4, with vanilla-ex |
| `booleancoercion/ferrisquery` | 3 | 2026-01-16 | MIT | A simple discord bot that will query your minecraft server and allow administrators to run commands without ha |

## Protocoale, NBT și format de lume

*The parts that are already solved and should not be rewritten: read the bytes the way these do, and spend the time on the tick instead.*

| Proiect | ★ | Ultim push | Licență | Ce iei |
|---|---|---|---|---|
| `owengage/fastnbt` | 287 | 2026-10-10 | MIT | NBT with serde. Fast and maintained. |
| `Twister915/mcproto-rs` | 115 | 2021-05-26 | Apache-2.0 | Minecraft Protocol in Rust |
| `PistonDevelopers/hematite_nbt` | 97 | 2022-08-12 | MIT | A full-featured Rust crate for working with Minecraft's Named Binary Tag (NBT) file format, including Serde su |
| `RealRTTV/nbtworkbench` | 79 | 2026-09-02 | MPL-2.0 | A modern NBT Editor written in Rust. |
| `azalea-rs/simdnbt` | 65 | 2026-12-12 | MIT | "Unnecessarily fast" NBT. |
| `Quozul/minecraft_world_trimmer` | 46 | 2024-12-06 | MIT | Reads and writes region files. |
| `ismaileke/bedrock-client` | 33 | 2026-11-08 | MIT | Bedrock Client written in Rust |
| `Rusty-Quartz/quartz_nbt` | 29 | 2024-03-19 | MIT | Provides support for encoding and decoding Minecraft's NBT format. This crate supports both zlib and gz compre |
| `eihwaz/minecraft-protocol` | 26 | 2022-02-05 | MIT | Library for decoding and encoding Minecraft packets |
| `ScrapyardRs/MCProtocol.rs` | 20 | 2023-03-01 | GPL-3.0 | The minecraft protocol defined in Rust-Lang. |
| `VilleOlof/silverfish` | 15 | 2025-08-20 | MIT | Easily edit Minecraft worlds with a simple, fast and powerful API. |
| `CrabCraftDev/CrabNBT` | 15 | 2026-09-17 | GPL-3.0 | 📜 Up-to-date Rust crate for easy and intuitive working with NBT data. |
| `RubixDev/rustmatica` | 13 | 2025-02-04 | GPL-3.0 | A Rust crate for working with Minecraft litematica files |
| `scrayosnet/mcexport` | 12 | 2026-11-28 | MIT | Minecraft Server Prometheus Exporter |
| `eihwaz/anvil-region` | 11 | 2022-01-15 | MIT | Region file format storage for chunks |
| `BRA1L0R/netherite-rs` | 10 | 2026-01-27 | GPL-3.0 | Tokio implementation of the Minecraft Protocol with derive macros |
| `eihwaz/named-binary-tag` | 9 | 2023-09-18 | MIT | Tag based binary format designed to carry large amounts of binary data |
| `Arcadi4/schematic-diff` | 9 | 2026-12-13 | MIT | git diff extension for Minecraft schematic & NBT files |
| `kauri-off/mc_protocol` | 9 | 2026-11-26 | MIT | A Rust library for working with the Minecraft Java Edition network protocol. |
| `bedrock-crustaceans/nbtx` | 8 | 2026-12-14 | Apache-2.0 | NBT implementation in pure Rust |
| `NetrexMC/Protocol` | 8 | 2023-12-31 | none | Minecraft Protocol Library |
| `kralverde/protocraft-framework` | 8 | 2026-04-13 | Apache-2.0 | A framework for implementing the java minecraft protocol for all versions |
| `caelunshun/rnbt` | 6 | 2023-11-26 | Apache-2.0 | Rust library for parsing and serializing Named Binary Tag (NBT) data |
| `Voxidian/voxidian-protocol` | 6 | 2025-05-20 | LGPL-3.0 | Minecraft network protocol datastructures and implementations in Rust. |
| `AnvilMC/anvil_bedrock` | 5 | 2021-04-16 | Apache-2.0 | An implementation of minecraft bedrock protocol in Rust |
| `phoenixr-codes/mcnbt` | 4 | 2024-12-03 | MIT | Read and write NBT |
| `Cactus-minecraft-server/World` | 4 | 2026-01-14 | MPL-2.0 | [CactusMC] Module component responsible for world generation. |

## Proxy, limbo, orchestrare

*A hybrid Forge+Bukkit server needs a proxy in front of it eventually. These are the ones that exist, with license, so a fork is possible.*

| Proiect | ★ | Ultim push | Licență | Ce iei |
|---|---|---|---|---|
| `timvisee/lazymc` | 892 | 2026-12-13 | GPL-3.0 | Puts an idle server to sleep. A cheap win for a server with few players. |
| `jeremylvln/Shulker` | 413 | 2026-12-10 | AGPL-3.0 | Kubernetes operator for Minecraft servers. |
| `deniz-blue/mcman` | 334 | 2026-12-10 | GPL-3.0 | Powerful Minecraft Server Manager CLI. Easily install jars (server, plugins & mods) and write config files. Do |
| `Shadowner/Infrarust` | 247 | 2026-11-26 | AGPL-3.0 | High-Performance Minecraft Reverse Proxy in Rust |
| `BRA1L0R/hopper-rs` | 202 | 2023-07-29 | MIT | Reverse proxy for Minecraft. |
| `sammwyy/Lure` | 160 | 2024-01-30 | MIT | L7 proxy and load balancer. |
| `joesturge/lazymc-docker-proxy` | 93 | 2026-11-20 | GPL-3.0 | Put your Minecraft containers to rest when idle. |
| `nix-community/mineflake` | 81 | 2024-09-14 | MIT | Declarative Minecraft server in NixOS [unmaintained] |
| `Folleach/mineginx` | 30 | 2026-03-09 | Apache-2.0 | A minecraft proxy like nginx |
| `scrayosnet/xenos` | 27 | 2026-12-14 | MIT | Minecraft Profile Information Proxy |
| `scrayosnet/passage` | 17 | 2026-12-13 | MIT | Minecraft Server Transfer Router to connect your Minecraft servers to the internet without any proxy or state. |
| `Unoqwy/trakt` | 14 | 2024-08-22 | MIT | Reliable reverse proxy and load balancer for Minecraft: Bedrock Edition servers |
| `PumboMC/PumboProx` | 11 | 2026-12-03 | GPL-3.0 | A fast, modern proxy for Pumpkin servers, with WebAssembly plugins. |
| `beichenmc/beichenmc` | 10 | 2026-12-14 | MIT | A fast, MIT-licensed Minecraft: Java Edition 26.4 server built from scratch in Rust — with native datapacks, P |
| `Necron-Dev/necron-prism` | 9 | 2026-12-12 | NOASSERTION | A Rust traffic reporting Minecraft reverse proxy |

## Lansatoare

*Not the server, but the owner asked for an original client eventually, and a launcher is where that starts without touching the game.*

| Proiect | ★ | Ultim push | Licență | Ce iei |
|---|---|---|---|---|
| `modrinth/code` | 2 603 | 2026-12-14 | NOASSERTION | The Modrinth monorepo containing all code which powers Modrinth! |
| `gorilla-devs/ferium` | 1 441 | 2026-05-16 | MPL-2.0 | Fast and multi-source CLI program for managing Minecraft mods and modpacks from Modrinth, CurseForge, and GitH |
| `Axolotl-Launcher/Axolotl` | 981 | 2026-12-14 | NOASSERTION | 开源，跨平台的下一代启动器 |
| `Moulberry/PandoraLauncher` | 964 | 2026-12-14 | MIT | The most-starred Rust launcher. |
| `theorzr/portablemc` | 571 | 2026-12-13 | Apache-2.0 | CLI launcher, clean. |
| `Polyfrost/OneLauncher` | 421 | 2026-12-14 | GPL-3.0 | The repository for the OneClient launcher |
| `gerdaroot/Horizon-Offline-Launcher` | 380 | 2026-11-15 | MIT | Horizon Offline Rust Minecraft Launcher without License |
| `CCBlueX/LiquidLauncher` | 297 | 2026-12-14 | GPL-3.0 | A custom Minecraft launcher for LiquidBounce |
| `gorilla-devs/GDLauncher-Carbon` | 248 | 2026-12-13 | NOASSERTION | GDLauncher Carbon is a simple, yet powerful Minecraft custom launcher with a strong focus on the user experien |
| `Mrmayman/quantumlauncher` | 198 | 2026-12-12 | GPL-3.0 | A simple, powerful Minecraft launcher |
| `Nitrolaunch/nitrolaunch` | 173 | 2026-12-10 | GPL-3.0 | The supercharged Minecraft launcher and server manager |
| `sunrise-org/sunrise` | 171 | 2026-12-12 | NOASSERTION | Minecraft: Java Edition rewritten in Rust, checked against vanilla with differential harnesses. Sunrise: Forge |
| `MegalithOfficial/basalt-launcher` | 106 | 2026-12-13 | GPL-3.0 | A open source Minecraft launcher written in rust. Modrinth and CurseForge, mod loaders, and imports from other |
| `objz/rmcl` | 100 | 2026-12-03 | GPL-3.0 | A minecraft TUI/CLI launcher written in Rust |
| `Th0rgal/shard` | 85 | 2026-10-21 | MIT | Minecraft launcher with deduplicated mod storage. Content-addressed library stores mods once, shares across pr |
| `HelixLauncher/HelixLauncher` | 68 | 2026-08-14 | MPL-2.0 | A Minecraft launcher built on Rust |
| `SynthLauncher/SynthLauncher` | 51 | 2026-10-17 | GPL-3.0 | The official repository for SynthLauncher |
| `Lighty-Launcher/LightyLauncherLib` | 47 | 2026-12-03 | MIT | A modern Minecraft launcher library for Rust supporting multiple mod loaders |
| `Plicate/Nivora-launcher` | 47 | 2026-12-06 | GPL-3.0 | just launcher for  Minecraft | caveman-lint:allow
| `Leeonttev/LeeLauncher` | 43 | 2026-12-03 | GPL-3.0 | Лаунчер Minecraft |
| `brksfrb/arctic-launcher` | 41 | 2026-12-14 | GPL-3.0 | A fast, lightweight Minecraft launcher for Windows, macOS and Linux: Microsoft or offline accounts (no Microso |
| `RowanCole/ease-mc` | 36 | 2026-09-25 | none | A lightweight Minecraft launcher optimized for Chinese networks and beginners. Built-in full performance optim |
| `jephersonRD/RustCraft` | 32 | 2026-11-10 | none | Lanzador offline para Horizon, la reescritura de Minecraft Java Edition en Rust. Interfaz egui, cuentas offlin |
| `smallauncher/smallauncher` | 29 | 2025-04-24 | Unlicense | minimal cli minecraft(java) launcher |
| `projects-gg/MinecraftLauncher` | 10 | 2026-12-14 | GPL-3.0 | Open-source Minecraft launcher from projects.gg for Windows, macOS and Linux, with instances, mod loaders, Mod |
| `coddyxdev/Nimbus-Launcher` | 10 | 2026-10-12 | MIT | Open source Minecraft launcher for Windows: Microsoft account sign-in, mod management, instances and signed au |

## Redstone și calcul în lume

*MCHPRS is the one project that made a Minecraft subsystem thousands of times faster. It is the proof that the approach works when the scope is narrow.*

| Proiect | ★ | Ultim push | Licență | Ce iei |
|---|---|---|---|---|
| `Redstone-Compiler/redstone-compiler` | 24 | 2026-12-13 | MIT | Minecraft Redstone Compiler |
| `MCHPR/MCHPRC` | 19 | 2020-07-07 | MIT | C version of the same idea; kept because it is the origin. |
| `Skidamek/Redstoh` | 10 | 2025-09-08 | NOASSERTION | PoC peer-2-peer Minecraft mod that "just works". | caveman-lint:allow
| `zhaojinchu/ASICraft` | 7 | 2026-12-11 | MIT | Rust compiler from SystemVerilog to vanilla Minecraft redstone circuits, with a browser playground |
| `benburk/redstonedb` | 6 | 2026-12-14 | MIT | Share and test high quality redstone circuits |
| `Cbrra/redsharp` | 5 | 2025-02-14 | Apache-2.0 | A redstone programming language. |
| `benjaminwp18/veristone` | 5 | 2026-07-04 | none | Verilog place-and-route tool for Minecraft redstone |
| `adonis-singh/mcbench-lite` | 3 | 2026-12-07 | MIT | Chat with an AI model that builds in a Minecraft world, shown in a 3D viewer. Bench several models on one prom |
| `sugipamo/DustRoute` | 2 | 2026-10-06 | Apache-2.0 | Converts a logic circuit diagram into a Minecraft redstone circuit layout. |
| `ferrislabs/rspigot` | 1 | 2026-12-09 | Apache-2.0 | A Spigot compatible Minecraft server written in Rust: vanilla worldgen, mob AI, redstone, out-of-process plugi |

## Generare de lume, hărți, unelte de world

*The block-generation half of the server. `arnis` is the most-starred Minecraft-in-Rust project in the world and it is not a server at all.*

| Proiect | ★ | Ultim push | Licență | Ce iei |
|---|---|---|---|---|
| `louis-e/arnis` | 19 072 | 2026-12-13 | Apache-2.0 | World from OpenStreetMap. Most-starred Minecraft-Rust project there is. |
| `chasmlol/2010-rust-rewrite-mashup` | 954 | 2026-10-02 | Apache-2.0 | MW2, Skate 3 and Minecraft in one Rust game: IW4L's MW2 rewrite with Skate 3 mode and a real Minecraft world m |
| `ComunidadAylas/PackSquash` | 871 | 2026-12-14 | AGPL-3.0 | Resource-pack optimiser. Compression that already works. |
| `shaoruu/mine.js` | 330 | 2024-03-23 | MIT | :mount_fuji: A voxel world built with JS/TS/RS. (formerly mc.js) (maybe mine.ts? or even mine.rs?) |
| `hansihe/voxel_worldgen` | 71 | 2016-03-27 | none | A voxel world generator written in Rust |
| `RundownRhino/RegionScanner` | 35 | 2026-01-05 | GPL-3.0 | A CLI program to create Just Enough Resources world-gen.json files by scanning Minecraft region files. | caveman-lint:allow
| `ria8651/alex` | 32 | 2024-09-30 | Apache-2.0 | Rendering whole minecraft worlds (wip) |
| `creeperkatze/modfolio` | 32 | 2026-11-24 | AGPL-3.0 | Flex your minecraft modding stats anywhere |
| `aksiome/mcwpack` | 18 | 2026-11-16 | GPL-3.0 | 📦 Minecraft Java Edition world optimizer. This tool is used to automatically clean and package a minecraft wor |
| `FORGE24/Chunkup` | 15 | 2026-08-22 | Apache-2.0 | From the ground up reconstruction of Minecraft's chunk system | Rust + GPU (CUDA/OpenCL) powered | Ultimate Pe |
| `szeweq/mc-repack` | 14 | 2026-08-19 | MIT | A Minecraft mod repacking tool to optimize size and loading speed of mods. |
| `garfxld/chunkgen` | 4 | 2026-11-19 | Apache-2.0 | Minecraft world generation library |
| `mochensky/chunker-worldgen` | 4 | 2026-10-12 | Apache-2.0 | A bit-exact Rust reimplementation of Minecraft: Java Edition world generation. |
| `byRandom/Chunkscope` | 4 | 2026-11-25 | Apache-2.0 | Minecraft seed explorer written in Rust |
| `voctal/chunkmap` | 3 | 2026-03-22 | MIT | A tool to render a top-down view of the loaded chunks in your Minecraft worlds. |
| `icrayix/lessanvil` | 2 | 2024-12-04 | MIT | Small CLI for reducing a Minecraft: Java Edition's world size by removing unused chunks. |
| `laurhinch/chunksplitter` | 1 | 2026-03-18 | MIT | Split a Minecraft Bedrock Edition world into a version-control-friendly directory tree, then merge it back int |
| `Luexa/lazy-pregen` | 1 | 2019-04-16 | Apache-2.0 | Hacky 1.13 Minecraft Server wrapper to pregenerate chunks. |

## Bedrock

*A different protocol and a different game. Listed because the owner asked for everything, and because Pumpkin claims both from one world.*

| Proiect | ★ | Ultim push | Licență | Ce iei |
|---|---|---|---|---|
| `bedrock-crustaceans/bedrock-rs` | 194 | 2026-12-14 | Apache-2.0 | Bedrock protocol library. |
| `Alaydriem/bedrock-voice-chat` | 121 | 2026-12-14 | NOASSERTION | Voice Chat for Minecraft Bedrock Edition |
| `NetrexMC/Netrex` | 67 | 2023-09-23 | Apache-2.0 | A powerful minecraft bedrock software written in Rust and Typescript with a powerful Typescript plugin API. |
| `bedrock-crustaceans/brarchive` | 37 | 2026-11-03 | Apache-2.0 | Library for Bedrock Archives in Rust |
| `KAIYOHUGO/To-Bedrock` | 30 | 2026-12-11 | MIT | 🟦 Java Crowdin Translation For Bedrock. to bedrock is a tool to convert java translation to bedrock addon, wri |
| `Chlna6666/Better-Minecraft-Bedrock-Launcher` | 29 | 2026-12-12 | NOASSERTION | — |
| `ink0rr/rgl` | 24 | 2026-11-17 | MIT | Fast and efficient Bedrock Addon Compiler |
| `theonuverse/minara` | 24 | 2026-04-17 | MIT | Minecraft Bedrock Server on Android using Termux |
| `bedrock-crustaceans/nethernet` | 15 | 2026-12-14 | Apache-2.0 | Sans-I/O NetherNet library with tokio & Bevy support |
| `teampathfinders/mirai` | 15 | 2026-04-22 | Apache-2.0 | Robust dedicated server software for Minecraft: Bedrock Edition |

## Moduri și pluginuri Rust

*The honest edge of this list: every one of these is a mod written FOR a Rust server, not a Java mod made to run on one. That distinction is the whole reason the Forge 1.16.5 problem is not solved by any of them.*

| Proiect | ★ | Ultim push | Licență | Ce iei |
|---|---|---|---|---|
| `shiroyashik/sculptor` | 73 | 2026-12-14 | GPL-3.0 | Unofficial backend for minecraft mod Figura |
| `4JX/mCubed` | 69 | 2023-03-17 | none | A GUI Minecraft mod manager |
| `PointOfPressure/sunset-client` | 37 | 2026-12-13 | NOASSERTION | Sunset: Horizon's first cheat client. A Meteor-style utility mod for Horizon (Minecraft 26.3 in Rust) |
| `SocketByte/EldenCraft` | 24 | 2026-10-21 | MIT | ⛏️ EldenCraft is the most advanced Minecraft + Elden Ring mod available, including full progression systems, t |
| `yoima-jp/YakuCraft` | 11 | 2026-12-01 | MIT | Windows 向けの Minecraft Mod 翻訳アプリ |
| `OlaHulleberg/create-sunrise` | 10 | 2026-12-14 | MIT | Create 6.0.11 as a pure-Rust native mod for Horizon. |
| `RedstoneWizard08/Wormhole` | 10 | 2024-11-13 | MIT | A centralized multi-game mod and modpack manager and launcher, supporting Steam, Epic Games, and the Private D |
| `GUNNA-at/horizon-mod-translator` | 10 | 2026-11-14 | MIT | Universal NeoForge mod translator for Horizon, the Rust rewrite of Minecraft: drop in a mod or a whole modpack |
| `stijn-boer/Pumpkin-Loader` | 1 | 2026-08-02 | GPL-3.0 | A mod loader for Pumpkin. Proves the demand, not the JAR path. |
| `kitoe-007/blizzard_pluguin_for_PumkinMC` | 0 | 2026-12-05 | none | A single plugin, 0 stars. Listed because the owner named it. |

## Dispărute: promise în liste vechi, inexistente azi

Astea au apărut în documente anterioare ale acestui proiect și **nu**
mai există la API. Sunt păstrate aici ca să nu fie reinventate:

- `macmv/sugarcane` — 404 la `repos/macmv/sugarcane`
- `rubixdev/quartz_nbt` — 404 la `repos/rubixdev/quartz_nbt`
- `SteelMC/steelmc` — 404 la `repos/SteelMC/steelmc`

---

## Ce NU există, și de ce nu poate exista prin efort

1. **Server Rust care rulează JAR-uri Forge 1.16.5.** Nu există. Nu e o
   lipsă de efort: JAR-ul apelează clase Java obfuscate de Mojang, iar un
   server Rust ar trebui să reimplementeze fiecare clasă atinsă de fiecare mod.
   `devmogged/mmc-engine` e cel mai aproape și rezolvă problema **rescriind
   modurile**, nu rulându-le.
2. **PatchBukkit matur.** Pumpkin îl are; propriul lor site scrie „expect gaps".
3. **Hibrid Forge+Bukkit scris în Rust.** Nimeni nu a încercat. CatServer,
   Mohist, Arclight, Tenet — toate Java.

## Ce facem cu lista — în ordinea valorii, nu a entuziasmului

| # | Acțiune | De unde | De ce asta |
|---|---|---|---|
| 1 | Termină `VoxelShapeSweepMixin` (`getMinX`) | cod propriu | Singurul lucru care poate da o cifră azi. |
| 2 | Prag de hitches + 1% lows în raport | `horizon-rust/horizon` | Metoda lor publicată, nu a noastră. |
| 3 | Load test cu N boți | `Pumpkin-MC/BotMark` | „jucători mulți care se plimbă", măsurat. |
| 4 | Starlight | `PaperMC/Starlight` | Lumină — cel mai scump lucru la chunk-uri. |
| 5 | Alternate Current (MIT) | `SpaceWalkerRS/alternate-current` | Redstone, licență curată. |
| 6 | Cramming (deja scris) | Ferrite | −65% entity tick, deja în repo. |
| 7 | Numărătoare de paritate | `pumpkinmc.org/tracker` | Onestitate publică, numărată. |

**Ce NU facem:** nu rescriem nimic în Rust ca să „fie Rust". Fiecare piesă
are nevoie de o cifră înainte și după, ca la Horizon — inclusiv când cifra
iese negativă, ca la `long_map` (0.58–0.72×, raportat ca negativ).

