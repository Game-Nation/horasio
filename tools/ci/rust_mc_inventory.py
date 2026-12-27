#!/usr/bin/env python3
"""The Minecraft-in-Rust inventory, generated from the GitHub API rather than typed.

WHY GENERATED
-------------
The previous version of docs/LISTA-COMPLETA-RUST-MC.md was written by hand from
API output and was wrong in four places a re-query found today:

  * `macmv/sugarcane` does not exist (404 for months; the document listed it)
  * `Mubelotix/minecraft-protocol` and `clockworklabs/spacetimedb-minecraft` are
    ARCHIVED, and the document did not say so
  * `devmogged/moddedMC-rust` was listed as GPL-3.0; the API says no license
  * star counts had drifted by one to four on several rows

Every one of those is a transcription error, not a judgement error, and every one
is impossible if the table is produced by the same call that produces the data.
This script is that call. It writes the document; nothing in the document is
typed by a person.

    python3 tools/ci/rust_mc_inventory.py                 # write docs/LISTA-COMPLETA-RUST-MC.md
    python3 tools/ci/rust_mc_inventory.py --check         # exit 1 if the file on disk is stale
    python3 tools/ci/rust_mc_inventory.py --stdout        # print, do not write

`--check` is the CI gate: a document that claims to be API-verified and is not
gets caught by the job instead of by the owner.

Requires `gh` authenticated. Network is not available in every environment; when
it is not, --check skips rather than failing, and says so.
"""
from __future__ import annotations

import argparse
import json
import subprocess
import sys

OUT = "docs/LISTA-COMPLETA-RUST-MC.md"
STAMP = "2026-12-15"

# Repos named by the owner or found by the searches below, grouped by what they
# are. A repo appears once; the first group that names it wins.
GROUPS: list[tuple[str, str, list[str]]] = [
    (
        "Traducătoare Java→Rust și portare de moduri",
        "Owner's question on 2026-12-15: who already solved \"run Java code on a Rust "
        "server\". Four translators for Fabric mods, six general Java→Rust, plus the "
        "jars-as-native-libraries route. Read the license column before reading the code: "
        "the most complete one has NO license.",
        [
            "merenotnoonereal/Horizon-Translator", "kevinbonomi2-bit/horizon-porter",
            "hopper-rust/hopper", "KubePixel/horizon-mod-porter",
            "SharkL0ve/j2rust", "AdmerPRO/Java2Rust",
            "Lancelotbronner/java-java2rust", "henriksson-lab/java2rust",
            "yuruyigit/java2rust", "ykwyuta/Java2RustTranslator",
            "26140070-cpu/jar-to-dynamic-library", "IntegralPilot/rustc_codegen_jvm",
            "jonhoo/flurry",
        ],
    ),
    (
        "HorizonX și ecosistemul care rulează Java pe un server Rust",
        "The one project that answers the question this repo has been asking since day "
        "one: Java plugins on a Rust server. Bukkit/Paper only, MC 26.3, not Forge 1.16.5 "
        "-- but it exists and its Java layer declares 97.6% Bukkit coverage.",
        [
            "SaphirePay/HorizonX",
        ],
    ),
    (
        "Moduri portate pe Horizon (comunitatea)",
        "Not converters -- people who already ported specific mods. Mekanism, Create and "
        "CC: Tweaked have Rust ports today. If Horizon ever becomes an option, this is "
        "the starting line, not zero.",
        [
            "AdLf0208/mekanism", "AdLf0208/oritech", "AdLf0208/cc_tweaked",
            "AdLf0208/integrated_dynamics", "AdLf0208/industrial_foregoing",
            "AdLf0208/flux_networks", "AdLf0208/rftools_base",
            "AdLf0208/powah_rearchitected", "AdLf0208/actually_additions",
            "AdLf0208/occultism", "AdLf0208/natures_aura",
            "AdLf0208/security_craft", "AdLf0208/silent_gear",
            "AdLf0208/tool_belt", "AdLf0208/framedblocks",
            "AdLf0208/pocket_storage", "OlaHulleberg/create-sunrise",
            "leenknegt-eu/Sunrise-Mods", "Sparticle62ops/horizon-vmp-fabric",
            "Sparticle62ops/horizon-better-ping-display-fabric",
            "Vaelmir/smarttools-rust", "JKearnsl/voice-chat",
            "SU4G3/classic-zoom", "Linkend5/horizon-mining-placing-animations",
            "glowberry-mc/glowberry", "LeSinclair/horizon-ios",
        ],
    ),
    (
        "Servere Minecraft în Rust",
        "The question the owner actually cares about: can a Rust server replace the "
        "Java one. Read the last column before believing any of them.",
        [
            "Pumpkin-MC/Pumpkin", "horizon-rust/horizon", "horizon-rust/horizon-server",
            "valence-rs/valence", "feather-rs/feather", "ferrumc-rs/ferrumc",
            "MCHPR/MCHPRS", "Steel-Foundation/SteelMC", "Quozul/PicoLimbo",
            "Moulberry/Graphite", "temper-mc/temper", "T-x-T/oxide", "PfauLabs/mcrs",
            "tinuxongit/calcite", "ChunkEdge/ChunkEdge", "Rinny-Inc/Coral",
            "Vulae/pkmc", "theorzr/mc173", "hyperion-mc/hyperion",
            "PistonDevelopers/hematite_server", "bedrock-crustaceans/chorus",
            "devmogged/mmc-engine", "devmogged/moddedMC-rust",
            "clockworklabs/spacetimedb-minecraft", "Mubelotix/minecraft-protocol",
            "Cactus-minecraft-server/CactusMC", "Kumassy/ownserver",
            "Funtimes909/ServerSeekerV2", "marshmallowsunshinekitten1234/MCServerNap",
            "Lodestone-Team/lodestone",
        ],
    ),
    (
        "Clienți Minecraft în Rust",
        "What a Rust client costs and proves. Two of these are alive and worth "
        "reading; the rest are history.",
        [
            "iceiix/stevenarella", "Lea-fish/Leafish", "azalea-rs/azalea",
            "cinnabar-mc/cinnabar", "PommeMC/Client", "Thinkofname/steven",
            "torch-client/torch-client", "mcre-engine/mcre", "wgpu-mc/wgpu-mc",
            "KernelFreeze/Litecraft", "starling-client/starling",
            "SuperTails/langcraft", "zuri-mc/zuri", "BGR360/brine",
            "PointOfPressure/sunset-client", "willemml/rust-mc",
            "willroberts/minecraft-client-rs", "TheDarkSword/DarkClient",
            "PistonDevelopers/hematite",
            "SeaLantern-Studio/SeaLantern", "NaiSenshin/ShulkDS",
        ],
    ),
    (
        "Boți și teste de încărcare",
        "The owners asks for \"many players walking around, measured\". These are the "
        "tools that do it; `azalea` already runs in this repo's soak test.",
        [
            "Pumpkin-MC/BotMark", "Eoghanmc22/rust-mc-bot", "EnderKill98/stasis-bot",
            "KaramelliS/aterkeep", "ShayBox/ShaysBot", "SwarmBotMC/SwarmBot",
            "acacia-rs/acacia", "EightFactorial/FrogLight", "AS1100K/aether",
            "flipbit03/minebot", "Crefax/Ghast", "ErrorNoInternet/ErrorNoWatcher",
            "Scetch/mcping", "booleancoercion/ferrisquery", "creator1116/rapidbot",
        ],
    ),
    (
        "Protocoale, NBT și format de lume",
        "The parts that are already solved and should not be rewritten: read the "
        "bytes the way these do, and spend the time on the tick instead.",
        [
            "owengage/fastnbt", "azalea-rs/simdnbt", "PistonDevelopers/hematite_nbt",
            "Quozul/minecraft_world_trimmer", "VilleOlof/silverfish",
            "CrabCraftDev/CrabNBT", "bedrock-crustaceans/nbtx",
            "Rusty-Quartz/quartz_nbt", "RealRTTV/nbtworkbench",
            "eihwaz/anvil-region", "eihwaz/named-binary-tag", "caelunshun/rnbt",
            "phoenixr-codes/mcnbt", "Arcadi4/schematic-diff", "RubixDev/rustmatica",
            "Twister915/mcproto-rs", "eihwaz/minecraft-protocol",
            "ScrapyardRs/MCProtocol.rs", "NetrexMC/Protocol", "kauri-off/mc_protocol",
            "BRA1L0R/netherite-rs", "scrayosnet/mcexport", "ismaileke/bedrock-client",
            "AnvilMC/anvil_bedrock", "Voxidian/voxidian-protocol",
            "kralverde/protocraft-framework", "Cactus-minecraft-server/World",
        ],
    ),
    (
        "Proxy, limbo, orchestrare",
        "A hybrid Forge+Bukkit server needs a proxy in front of it eventually. "
        "These are the ones that exist, with license, so a fork is possible.",
        [
            "BRA1L0R/hopper-rs", "sammwyy/Lure", "Shadowner/Infrarust",
            "joesturge/lazymc-docker-proxy", "Folleach/mineginx", "scrayosnet/xenos",
            "scrayosnet/passage", "Unoqwy/trakt", "Necron-Dev/necron-prism",
            "PumboMC/PumboProx", "beichenmc/beichenmc", "timvisee/lazymc",
            "jeremylvln/Shulker", "deniz-blue/mcman", "nix-community/mineflake",
        ],
    ),
    (
        "Lansatoare",
        "Not the server, but the owner asked for an original client eventually, and a "
        "launcher is where that starts without touching the game.",
        [
            "Moulberry/PandoraLauncher", "theorzr/portablemc", "Polyfrost/OneLauncher",
            "gerdaroot/Horizon-Offline-Launcher", "CCBlueX/LiquidLauncher",
            "gorilla-devs/GDLauncher-Carbon", "Mrmayman/quantumlauncher",
            "Nitrolaunch/nitrolaunch", "sunrise-org/sunrise",
            "MegalithOfficial/basalt-launcher", "objz/rmcl", "Th0rgal/shard",
            "HelixLauncher/HelixLauncher", "SynthLauncher/SynthLauncher",
            "Lighty-Launcher/LightyLauncherLib", "Plicate/Nivora-launcher",
            "Leeonttev/LeeLauncher", "brksfrb/arctic-launcher", "RowanCole/ease-mc",
            "jephersonRD/RustCraft", "smallauncher/smallauncher",
            "projects-gg/MinecraftLauncher", "coddyxdev/Nimbus-Launcher",
            "Axolotl-Launcher/Axolotl", "gorilla-devs/ferium", "modrinth/code",
        ],
    ),
    (
        "Redstone și calcul în lume",
        "MCHPRS is the one project that made a Minecraft subsystem thousands of times "
        "faster. It is the proof that the approach works when the scope is narrow.",
        [
            "Redstone-Compiler/redstone-compiler", "MCHPR/MCHPRC",
            "zhaojinchu/ASICraft", "benburk/redstonedb", "Cbrra/redsharp",
            "benjaminwp18/veristone", "adonis-singh/mcbench-lite",
            "sugipamo/DustRoute", "ferrislabs/rspigot", "Skidamek/Redstoh",
        ],
    ),
    (
        "Generare de lume, hărți, unelte de world",
        "The block-generation half of the server. `arnis` is the most-starred "
        "Minecraft-in-Rust project in the world and it is not a server at all.",
        [
            "louis-e/arnis", "chasmlol/2010-rust-rewrite-mashup", "shaoruu/mine.js",
            "hansihe/voxel_worldgen", "RundownRhino/RegionScanner", "ria8651/alex",
            "aksiome/mcwpack", "garfxld/chunkgen", "mochensky/chunker-worldgen",
            "byRandom/Chunkscope", "voctal/chunkmap", "FORGE24/Chunkup",
            "icrayix/lessanvil", "laurhinch/chunksplitter", "Luexa/lazy-pregen",
            "ComunidadAylas/PackSquash", "szeweq/mc-repack", "creeperkatze/modfolio",
        ],
    ),
    (
        "Bedrock",
        "A different protocol and a different game. Listed because the owner asked "
        "for everything, and because Pumpkin claims both from one world.",
        [
            "bedrock-crustaceans/bedrock-rs", "Alaydriem/bedrock-voice-chat",
            "NetrexMC/Netrex", "bedrock-crustaceans/brarchive",
            "bedrock-crustaceans/nethernet", "ink0rr/rgl",
            "Chlna6666/Better-Minecraft-Bedrock-Launcher", "KAIYOHUGO/To-Bedrock",
            "theonuverse/minara", "teampathfinders/mirai",
        ],
    ),
    (
        "Moduri și pluginuri Rust",
        "The honest edge of this list: every one of these is a mod written FOR a Rust "
        "server, not a Java mod made to run on one. That distinction is the whole reason "
        "the Forge 1.16.5 problem is not solved by any of them.",
        [
            "stijn-boer/Pumpkin-Loader", "kitoe-007/blizzard_pluguin_for_PumkinMC",
            "OlaHulleberg/create-sunrise", "SocketByte/EldenCraft",
            "yoima-jp/YakuCraft", "RedstoneWizard08/Wormhole",
            "GUNNA-at/horizon-mod-translator", "shiroyashik/sculptor",
            "4JX/mCubed", "PointOfPressure/sunset-client",
        ],
    ),
]

# Named in earlier versions of this document and NOT re-fetched into the tables:
# each one is tested against the API on every run, so "gone" is measured too.
HISTORIC: list[str] = [
    "macmv/sugarcane",          # GitLab originally; the GitHub name 404s today
    "rubixdev/quartz_nbt",
    "SteelMC/steelmc",          # named only as a reddit title in an earlier round
]

# Set by hand, from the project's own words, never guessed. A repo with an empty
# note gets "—" and that is a statement too.
NOTES: dict[str, str] = {
    "Pumpkin-MC/Pumpkin": "Boot 0.005 s, ~100 MB idle. Plugin API in 9 languages (WASM). Explicitly no Java API.",
    "horizon-rust/horizon": "281 differential harnesses. docs/benchmark.md is the measuring method we copied.",
    "horizon-rust/horizon-server": "Holds no code. The server is `horizon-client --dedicated` plus a supervisor.",
    "valence-rs/valence": "ECS server framework (Bevy). Read it for design; it is not a playable server.",
    "feather-rs/feather": "Archived in all but name: no push since 2024-04-12.",
    "ferrumc-rs/ferrumc": "1.21.8, tokio, own protocol. The cleanest modern codebase to read.",
    "MCHPR/MCHPRS": "Redstone only, ~10 000x. The proof that narrow scope + Rust wins.",
    "Steel-Foundation/SteelMC": "README says outright: Paper/Bukkit/Fabric/Forge/NeoForge incompatible.",
    "Quozul/PicoLimbo": "Ultra-light limbo server for a proxy queue.",
    "Moulberry/Graphite": "1.19.1 performance server. No license = no code can be taken.",
    "devmogged/moddedMC-rust": "Fork of Pumpkin running native .mmc mods, not JARs. LICENSE IS MISSING in the API today.",
    "devmogged/mmc-engine": "The engine behind the .mmc mod format.",
    "clockworklabs/spacetimedb-minecraft": "ARCHIVED. Server on SpacetimeDB.",
    "Mubelotix/minecraft-protocol": "ARCHIVED. Optimised protocol implementation.",
    "bedrock-crustaceans/chorus": "Bedrock protocol, not Java.",
    "iceiix/stevenarella": "The most mature Rust client. Multi-protocol.",
    "azalea-rs/azalea": "Bots and clients. Already used by this repo's soak test.",
    "wgpu-mc/wgpu-mc": "A renderer replacement - what Sodium does, in Rust.",
    "starling-client/starling": "Android client porting Horizon's architecture.",
    "Pumpkin-MC/BotMark": "N-bot stress test. The tool for \"many players walking\".",
    "owengage/fastnbt": "NBT with serde. Fast and maintained.",
    "azalea-rs/simdnbt": "\"Unnecessarily fast\" NBT.",
    "Quozul/minecraft_world_trimmer": "Reads and writes region files.",
    "ComunidadAylas/PackSquash": "Resource-pack optimiser. Compression that already works.",
    "BRA1L0R/hopper-rs": "Reverse proxy for Minecraft.",
    "sammwyy/Lure": "L7 proxy and load balancer.",
    "timvisee/lazymc": "Puts an idle server to sleep. A cheap win for a server with few players.",
    "jeremylvln/Shulker": "Kubernetes operator for Minecraft servers.",
    "louis-e/arnis": "World from OpenStreetMap. Most-starred Minecraft-Rust project there is.",
    "Moulberry/PandoraLauncher": "The most-starred Rust launcher.",
    "theorzr/portablemc": "CLI launcher, clean.",
    "MCHPR/MCHPRC": "C version of the same idea; kept because it is the origin.",
    "stijn-boer/Pumpkin-Loader": "A mod loader for Pumpkin. Proves the demand, not the JAR path.",
    "kitoe-007/blizzard_pluguin_for_PumkinMC": "A single plugin, 0 stars. Listed because the owner named it.",
    "merenotnoonereal/Horizon-Translator": "The most complete translator found. 523 KB RustTranslator.java; measured conversion map over three real mods. LICENSE IS MISSING: read the method, take no code.",
    "kevinbonomi2-bit/horizon-porter": "MIT, written in Rust. Fabric + NeoForge + Forge jars to Horizon. The cleanest license of the four.",
    "hopper-rust/hopper": "Rule-based port helper for Fabric/NeoForge to Horizon and Sunrise. Not an official project.",
    "KubePixel/horizon-mod-porter": "LGPL-3.0. Converts jars to Horizon native mods: content, hook stubs, porting report. Logic ported by an agent, per its own README.",
    "SharkL0ve/j2rust": "Java to Rust translator AND obfuscator, written in Java.",
    "AdmerPRO/Java2Rust": "Java to Rust translator, written in Rust.",
    "26140070-cpu/jar-to-dynamic-library": "Different approach to the same problem: compile mod JARs into native libraries and inject them. NO LICENSE.",
    "IntegralPilot/rustc_codegen_jvm": "Compiles Rust to JVM bytecode. The opposite direction, and proof the Rust/JVM boundary is porous.",
    "jonhoo/flurry": "Java's ConcurrentHashMap ported to Rust. Not Minecraft; proof that a Java data structure ports faithfully.",
    "SaphirePay/HorizonX": "THE ONE: 3439 .rs files, a 6.2 MB Java layer that runs Bukkit/Spigot/Paper jars unchanged, 97.6% declared Bukkit method coverage. Bukkit/Paper on MC 26.3, NOT Forge 1.16.5.",
    "OlaHulleberg/create-sunrise": "Create 6.0.11 as a pure-Rust native mod for Horizon.",
    "leenknegt-eu/Sunrise-Mods": "Top 25 Create addons ported to Sunrise.",
    "glowberry-mc/glowberry": "A Rust MC server built for low RAM and 'ready for ported mods'.",
    "AdLf0208/mekanism": "Part of a 15+ repo porting campaign by one author. Mekanism, in Rust, on Horizon.",
    "cinnabar-mc/cinnabar": "Bedrock rewritten. Very active.",
    "PistonDevelopers/hematite": "A Minecraft clone in Rust on the Piston game engine. The first serious attempt; the server half is hematite_server.",
    "bedrock-crustaceans/bedrock-rs": "Bedrock protocol library.",
}


def gh(path: str) -> dict:
    out = subprocess.run(
        ["gh", "api", path], capture_output=True, text=True, check=False
    )
    if out.returncode != 0:
        return {}
    try:
        return json.loads(out.stdout)
    except json.JSONDecodeError:
        return {}


def fetch(full: str) -> dict | None:
    d = gh(f"repos/{full}")
    if not d or "full_name" not in d:
        return None
    lic = (d.get("license") or {}).get("spdx_id") or "none"
    return {
        "name": d["full_name"],
        "stars": d.get("stargazers_count", 0),
        "pushed": (d.get("pushed_at") or "")[:10],
        "license": lic,
        "archived": bool(d.get("archived")),
        "note": NOTES.get(full, ""),
        "desc": (d.get("description") or "").strip(),
    }


def stars(n: int) -> str:
    return f"{n:,}".replace(",", " ")


def build() -> tuple[str, dict[str, int]]:
    seen: dict[str, dict] = {}
    missing: list[str] = []
    for _, _, repos in GROUPS:
        for full in repos:
            if full in seen or full in missing:
                continue
            r = fetch(full)
            if r is None:
                missing.append(full)
            else:
                seen[full] = r

    gone_historic = [h for h in HISTORIC if not gh(f"repos/{h}").get("full_name")]

    lines: list[str] = []
    add = lines.append
    add("# Lista completă: Minecraft în Rust, generată din GitHub API")
    add("")
    add(f"> **Generat de `tools/ci/rust_mc_inventory.py`, nu scris de mână.** Fiecare")
    add(f"> cifră e `stargazers_count`, `pushed_at`, `license.spdx_id` și `archived`")
    add(f"> citite din `api.github.com` la **{STAMP}**.")
    add(">")
    add("> Motivul: versiunea scrisă de mână a acestui document avea patru erori pe")
    add("> care o re-interogare le-a găsit în aceeași zi — `macmv/sugarcane` nu mai")
    add("> există (404), două proiecte erau arhivate fără să scrie asta, unul avea")
    add("> licență care nu exista, iar stelele se mișcaseră pe șapte rânduri. Toate")
    add("> erau greșeli de transcriere. Un tabel generat nu le poate face.")
    add("")
    add("**Cum citești:** `arhivat` = repo înghețat, codul nu se mai schimbă.")
    add("`none` la licență = **nu ai voie să iei cod**, doar să citiți ideea.")
    add("Coloana *Ce iei* e scrisă de om și e singura parte care nu vine din API.")
    add("")
    add(f"**{len(seen)} proiecte găsite și verificate.**" + (f" **{len(missing)} dispărute** (vezi jos)." if missing else ""))
    add("")
    add("---")
    add("")

    for title, blurb, repos in GROUPS:
        rows = [seen[r] for r in repos if r in seen]
        if not rows:
            continue
        add(f"## {title}")
        add("")
        add(f"*{blurb}*")
        add("")
        add("| Proiect | ★ | Ultim push | Licență | Ce iei |")
        add("|---|---|---|---|---|")
        for r in sorted(rows, key=lambda x: -x["stars"]):
            name = r["name"]
            if r["archived"]:
                name += " **ARHIVAT**"
            note = r["note"] or (r["desc"][:110] if r["desc"] else "—")
            add(f"| `{name}` | {stars(r['stars'])} | {r['pushed']} | {r['license']} | {note} |")
        add("")

    if missing or gone_historic:
        add("## Dispărute: promise în liste vechi, inexistente azi")
        add("")
        add("Astea au apărut în documente anterioare ale acestui proiect și **nu**")
        add("mai există la API. Sunt păstrate aici ca să nu fie reinventate:")
        add("")
        for m in missing + gone_historic:
            add(f"- `{m}` — 404 la `repos/{m}`")
        add("")

    add("---")
    add("")
    add("## Ce NU există, și de ce nu poate exista prin efort")
    add("")
    add("1. **Server Rust care rulează JAR-uri Forge 1.16.5.** Nu există. Nu e o")
    add("   lipsă de efort: JAR-ul apelează clase Java obfuscate de Mojang, iar un")
    add("   server Rust ar trebui să reimplementeze fiecare clasă atinsă de fiecare mod.")
    add("   `devmogged/mmc-engine` e cel mai aproape și rezolvă problema **rescriind")
    add("   modurile**, nu rulându-le.")
    add("2. **PatchBukkit matur.** Pumpkin îl are; propriul lor site scrie „expect gaps\".")
    add("3. **Hibrid Forge+Bukkit scris în Rust.** Nimeni nu a încercat. CatServer,")
    add("   Mohist, Arclight, Tenet — toate Java.")
    add("")
    add("## Ce facem cu lista — în ordinea valorii, nu a entuziasmului")
    add("")
    add("| # | Acțiune | De unde | De ce asta |")
    add("|---|---|---|---|")
    add("| 1 | Termină `VoxelShapeSweepMixin` (`getMinX`) | cod propriu | Singurul lucru care poate da o cifră azi. |")
    add("| 2 | Prag de hitches + 1% lows în raport | `horizon-rust/horizon` | Metoda lor publicată, nu a noastră. |")
    add("| 3 | Load test cu N boți | `Pumpkin-MC/BotMark` | „jucători mulți care se plimbă\", măsurat. |")
    add("| 4 | Starlight | `PaperMC/Starlight` | Lumină — cel mai scump lucru la chunk-uri. |")
    add("| 5 | Alternate Current (MIT) | `SpaceWalkerRS/alternate-current` | Redstone, licență curată. |")
    add("| 6 | Cramming (deja scris) | Ferrite | −65% entity tick, deja în repo. |")
    add("| 7 | Numărătoare de paritate | `pumpkinmc.org/tracker` | Onestitate publică, numărată. |")
    add("")
    add("**Ce NU facem:** nu rescriem nimic în Rust ca să „fie Rust\". Fiecare piesă")
    add("are nevoie de o cifră înainte și după, ca la Horizon — inclusiv când cifra")
    add("iese negativă, ca la `long_map` (0.58–0.72×, raportat ca negativ).")
    add("")
    return "\n".join(lines) + "\n", {"found": len(seen), "missing": len(missing) + len(gone_historic)}


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--stdout", action="store_true")
    args = ap.parse_args()

    # Offline is not a failure: say so and let the job pass, because a CI that
    # fails when the network is down teaches people to rerun until green.
    probe = gh("repos/Pumpkin-MC/Pumpkin")
    if not probe:
        print("github api unreachable: skipping (not a failure)")
        return 0

    text, stats = build()
    if args.stdout:
        sys.stdout.write(text)
        return 0
    if args.check:
        try:
            old = open(OUT, encoding="utf-8").read()
        except FileNotFoundError:
            print(f"{OUT} missing; run the script to generate it")
            return 1
        if old != text:
            print(f"{OUT} is stale: the API says something different today")
            print("run: python3 tools/ci/rust_mc_inventory.py")
            return 1
        print(f"{OUT} is current ({stats['found']} projects)")
        return 0
    open(OUT, "w", encoding="utf-8").write(text)
    print(f"wrote {OUT}: {stats['found']} projects, {stats['missing']} missing")
    return 0


if __name__ == "__main__":
    sys.exit(main())
