# Minecraft + Rust project search (2026-12-19)

Method: `gh search repos` for "minecraft rust forge", "minecraft rust server", "minecraft rust neoforge",
"minecraft rust mod jni", "minecraft rust fabric", "forgerust", "rust minecraft mod", "minecraft native rust jni forge",
"minecraft server rust performance", "minecraft protocol rust", "minecraft chunk rust". Licences from the GitHub API.
Result: very few repos; most hits are unrelated (door-code brute forcer, interview assistant).

| repo | licence (GitHub API) | stars | updated | what it is | use |
|---|---|---|---|---|---|
| AbdelrahmanKaoud007/ForgeRust | none | 4 | 2026-12-18 | Forge/NeoForge JNI + Rust mod (architecture) | idea only (JNI, fail-closed Java path) |
| iZentric/ForgeRust (fork) | All Rights Reserved (per earlier read) | - | - | fork of the above | idea only |
| yalcinkayammar00-coder/ForgeRust | none | 0 | 2026-10-09 | "App for Developers" (not Minecraft) | none |
| Yukino-chyan/ForgeRust | none | 0 | 2026-07-01 | AI interview assistant (not Minecraft) | none |
| topi-banana/rust_minecraft_mod_example | none | 1 | 2026-05-13 | example Rust Minecraft mod | idea only |
| vibegod69420/MinecraftRustServer | none | 1 | 2026-12-11 | Rust Minecraft server (no details read) | idea only |
| Lutziano888/Minecraft-Rust-Server-Panel | none | 0 | 2026-11-07 | panel for a Rust server | none |
| Zeropainter2386/cpm-horizon | none | 0 | 2026-12-05 | player models for Horizon (Rust MC) | none |

Licence rule: no licence = all rights reserved, so no code is copied from these; only ideas.
Permissive Rust MC projects already in docs/study (MIT/Apache, copy allowed with NOTICE):
horizon-server (MIT), feather (Apache-2.0), ferrumc (MIT), valence (MIT), hyperion (Apache-2.0), pkmc (MIT), picolimbo (MIT), spinel (Apache-2.0), bamboo (MIT), mchprs (MIT), gritmc (MIT), beichenmc (MIT).

Finding: no open-source Rust implementation of a Forge 1.16.5 server or a Forge-mod JNI bridge that we can copy. The
only Forge-with-Rust code is ForgeRust, and it is not licensed. Plan: port ideas from the MIT/Apache projects
(chunk/packet paths) behind a flag, measured on our server.
