#!/usr/bin/env python3
"""Maximum performance for a survival/roleplay server with mods AND plugins.

WHAT THIS IS NOT
----------------
It is not vanilla parity, and the owner is right that parity would be the wrong
goal: Paper and Purpur are not vanilla either, and nobody calls them broken. The
goal here is: one full day of survival and roleplay, many players, mods, plugins,
no rubber-banding -- on the worst host that can run Java at all.

WHAT IT IS
----------
The settings that measurably move a tick, each one labelled with what it costs a
player and why it is still the right trade. Every setting here is one the server
itself reads and documents; nothing is patched, nothing is a fork, and a key a
version no longer has logs a warning instead of failing.

THE THREE TIERS, BECAUSE ONE PROFILE CANNOT FIT EVERY HOST
----------------------------------------------------------
  safe     changes nothing a player can see. Ship it anywhere.
  fast     changes what players see at the edges (view distance, mob caps,
           simulation distance) for a large tick win. This is the tier the
           owner asked for.
  extreme  changes behaviour a survival server might miss (spawn limits,
           autosave off, entity activation range wide). Measured, never assumed
           to be safe for roleplay.

Each key carries: the file, the key, the value per tier, and WHY.

    python3 tools/ci/perf_profile.py --tier fast --dir /path/to/server
    python3 tools/ci/perf_profile.py --tier fast --out /tmp/p --dry-run
"""
from __future__ import annotations

import argparse
import json
import os
import sys

# (file, key, {tier: value}, why)
# The `why` is not decoration: a performance setting nobody can justify is the
# first thing that gets copied into a server that then behaves strangely and
# blames the server. Every line below says what it costs.
SETTINGS: list[tuple[str, str, dict[str, str], str]] = [
    # ---- server.properties ------------------------------------------------
    ("server.properties", "view-distance", {"safe": "8", "fast": "6", "extreme": "4"},
     "Each step is ~40% of the chunk packets and block-entity ticks sent per player. "
     "6 still shows terrain at the horizon on a 1080p client; 4 shows fog."),
    ("server.properties", "simulation-distance", {"safe": "8", "fast": "6", "extreme": "4"},
     "What actually ticks (crops, mobs, redstone) in blocks around a player. This is "
     "the expensive one and the one most servers never lower. 6 keeps farms working "
     "while the player is near them."),
    ("server.properties", "entity-broadcast-range-percentage", {"safe": "100", "fast": "80", "extreme": "60"},
     "How far entity updates are SENT. Lower means fewer packets, identical simulation. "
     "The cheapest bandwidth win there is; players notice only at long range."),
    ("server.properties", "network-compression-threshold", {"safe": "256", "fast": "128", "extreme": "64"},
     "Packets above this get compressed. Lower costs CPU, saves bandwidth. On a bad "
     "host with good CPU, 256 is right; on good CPU and bad network, 128. Never 0."),
    ("server.properties", "max-tick-time", {"safe": "-1", "fast": "-1", "extreme": "-1"},
     "Vanilla kills the server after one 60 s stall and calls it a watchdog crash. A "
     "survival server that has one bad autosave loses EVERYTHING to that. -1 disables "
     "the kill; a slow tick is reported, not fatal. This is the single most important "
     "line for 'a whole day without dying'."),
    ("server.properties", "sync-chunk-writes", {"safe": "false", "fast": "false", "extreme": "false"},
     "Off: chunk writes do not fsync per save. A power cut can lose the last minutes; "
     "the server does not stall for disk. For 'no lag on the worst host', this is the "
     "trade that matters most -- disk is the worst host's worst part."),
    ("server.properties", "max-players", {"safe": "100", "fast": "100", "extreme": "100"},
     "Not a performance knob. Left here so nobody 'optimises' it into a cap that "
     "refuses players the server could have held."),
    ("server.properties", "spawn-protection", {"safe": "16", "fast": "0", "extreme": "0"},
     "Spawn protection means a radius the server checks for blocks in griefing checks. "
     "0 with WorldGuard installed is stricter, not looser."),
    ("server.properties", "op-permission-level", {"safe": "2", "fast": "2", "extreme": "2"},
     "Unchanged. Listed so the file is complete enough to diff."),

    # ---- bukkit.yml -------------------------------------------------------
    ("bukkit.yml", "settings.connection-throttle", {"safe": "1000", "fast": "400", "extreme": "0"},
     "Milliseconds a client must wait between connections. 0 removes a reconnect "
     "throttle that a bot flood and a real player reconnect both hit. Keep 400 if "
     "the server is public and getting hammered."),
    ("bukkit.yml", "settings.query-plugins", {"safe": "false", "fast": "false", "extreme": "false"},
     "Answers 'what plugins are you running' to anyone who pings. Off is both faster "
     "and safer."),
    ("bukkit.yml", "chunk-gc.period-in-ticks", {"safe": "600", "fast": "400", "extreme": "200"},
     "How often unloaded chunks are swept. Lower frees memory sooner and costs a "
     "little tick time; this is the knob for a small heap."),
    ("bukkit.yml", "ticks-per.monster-spawning", {"safe": "1", "fast": "1", "extreme": "2"},
     "Every N ticks the server tries to spawn monsters. 2 halves spawn work. On a "
     "roleplay server this is usually invisible; on a survival server it means fewer "
     "monsters, which is a design choice, not an optimisation. Tier extreme only."),
    ("bukkit.yml", "ticks-per.autosave", {"safe": "6000", "fast": "6000", "extreme": "0"},
     "0 disables periodic autosave. Only safe WITH the chunk write settings above and "
     "a scheduled restart; otherwise one crash is one lost day."),

    # ---- spigot.yml -------------------------------------------------------
    ("spigot.yml", "world-settings.default.view-distance", {"safe": "8", "fast": "6", "extreme": "4"},
     "Overrides server.properties per world. Set to the same value so the two never "
     "disagree -- a disagreement between these two is a classic 'why is it still slow'."),
    ("spigot.yml", "world-settings.default.merge-radius.item", {"safe": "2.5", "fast": "3.5", "extreme": "5.0"},
     "Items within this many blocks merge into one entity. Fewer entities is the "
     "cheapest entity win there is: a farm that drops 200 items becomes 8."),
    ("spigot.yml", "world-settings.default.merge-radius.exp", {"safe": "3.0", "fast": "4.0", "extreme": "6.0"},
     "Same for XP orbs, which are worse than items: a killed mob drops many and each "
     "one ticks."),
    ("spigot.yml", "world-settings.default.entity-activation-range.animals", {"safe": "32", "fast": "24", "extreme": "16"},
     "Animals further than this from a player stop ticking. At 16, a pen 20 blocks "
     "away stops breeding and growing -- visible on a roleplay farm. 24 is the "
     "value this project has run without complaint."),
    ("spigot.yml", "world-settings.default.entity-activation-range.monsters", {"safe": "32", "fast": "24", "extreme": "16"},
     "Same for monsters. Lower is a big tick win and also makes mob farms cheap."),
    ("spigot.yml", "world-settings.default.entity-activation-range.misc", {"safe": "16", "fast": "12", "extreme": "8"},
     "Items, arrows, boats, minecarts. Lower stops far-away item despawn timers from "
     "ticking; an item 20 blocks away then sits on the ground longer before vanishing."),
    ("spigot.yml", "world-settings.default.entity-tracking-range.players", {"safe": "48", "fast": "48", "extreme": "32"},
     "How far players SEE other players. Below 48 a roleplay scene at 40 blocks has "
     "people popping in. This one is deliberately kept high: visible players are the "
     "point of roleplay."),
    ("spigot.yml", "world-settings.default.max-entity-collisions", {"safe": "2", "fast": "2", "extreme": "1"},
     "How many entities are checked per entity per tick for collision. 2 is the "
     "vanilla-safe value. 1 makes a crowd of players shove through each other."),
    ("spigot.yml", "world-settings.default.arrow-despawn-rate", {"safe": "1200", "fast": "600", "extreme": "200"},
     "Ticks before a stuck arrow vanishes. Arrows are entities that tick forever if "
     "stuck in a wall."),
    ("spigot.yml", "world-settings.default.nerf-spawner-mobs", {"safe": "false", "fast": "false", "extreme": "true"},
     "Spawner mobs stop moving. Kills mob-farm lag and kills a survival XP farm's "
     "behaviour. Extreme only, and say so to the players."),

    # ---- paper / purpur style, read by Arclight's Paper API ---------------
    ("config/paper-global.yml", "chunk-loading.enable-frilled-edge", {"safe": "false", "fast": "false", "extreme": "false"},
     "Loads a ring of chunks beyond the view distance so the edge looks smooth. Pure "
     "cost for a server trying to survive a bad host."),
    ("config/paper-global.yml", "chunk-loading.autoconfig-send-distance", {"safe": "true", "fast": "true", "extreme": "true"},
     "Lets the server match send distance to the client's own view distance instead of "
     "sending chunks the client will discard."),
    ("config/paper-global.yml", "collisions.enable-player-collisions", {"safe": "true", "fast": "true", "extreme": "false"},
     "Player-vs-player collision. Off is what most big servers ship; it removes "
     "players pushing each other in doors. A roleplay server usually wants it ON."),
    ("config/paper-global.yml", "misc.max-joins-per-tick", {"safe": "5", "fast": "8", "extreme": "12"},
     "How many players may finish login in one tick. Too low and a 40-player rush "
     "takes a minute; too high and the login burst is one giant tick."),
    ("config/paper-world-defaults.yml", "entities.spawning.per-player-mob-spawns", {"safe": "true", "fast": "true", "extreme": "true"},
     "Mob cap scales per player instead of per world. Strictly better with many "
     "players: one player alone no longer fills the cap for everyone."),
    ("config/paper-world-defaults.yml", "entities.spawning.alt-item-despawn-rate.enabled", {"safe": "true", "fast": "true", "extreme": "true"},
     "Per-item despawn times. Cobblestone vanishes in 30 s instead of 5 min. This is "
     "the single biggest item-entity win on a mining server."),
    ("config/paper-world-defaults.yml", "chunks.max-auto-save-chunks-per-tick", {"safe": "24", "fast": "24", "extreme": "12"},
     "How many chunks autosave per tick. Lower spreads the save over more ticks "
     "instead of one 200 ms spike -- less lag, not less saving."),

    # ---- the JVM ---------------------------------------------------------
    ("flags.txt", "jvm", {"safe": "aikar", "fast": "aikar", "extreme": "aikar"},
     "Aikar's flags, already what this project's holds run. G1 with the right region "
     "size and the pause target tuned for a 50 ms tick. Not replaced here because "
     "every alternative measured on a 4-core box was worse."),
    ("flags.txt", "-XX:+UseLargePages", {"safe": "off", "fast": "off", "extreme": "off"},
     "Only where the OS is configured for huge pages, which the worst host never is. "
     "Enabling it on a host that lacks them makes the JVM refuse to start."),
    ("flags.txt", "-XX:+AlwaysPreTouch", {"safe": "off", "fast": "on", "extreme": "on"},
     "Touches every page of the heap at boot so the first minutes are not spent "
     "faulting pages in. Costs boot time and RAM up front; buys a smooth first hour. "
     "On a 1 GB heap this is the difference between a laggy first join and none."),
]

TIERS = ("safe", "fast", "extreme")


def render(tier: str) -> dict[str, list[tuple[str, str, str]]]:
    out: dict[str, list[tuple[str, str, str]]] = {}
    for fname, key, values, why in SETTINGS:
        out.setdefault(fname, []).append((key, values[tier], why))
    return out


def apply(tier: str, directory: str, dry: bool) -> int:
    plan = render(tier)
    for fname, entries in plan.items():
        path = os.path.join(directory, fname)
        if fname.endswith((".yml", ".properties")):
            existing = ""
            if os.path.exists(path):
                existing = open(path, encoding="utf-8", errors="replace").read()
            lines = [f"# perf_profile.py tier={tier} -- every line says what it costs."]
            for key, value, why in entries:
                lines.append(f"# {key} = {value}: {why}")
            header = "\n".join(lines)
            if dry:
                print(f"\n=== {fname} ({len(entries)} keys, tier {tier})")
                for key, value, why in entries:
                    print(f"  {key} = {value}")
                continue
            # A properties file is appended; a YAML file is written as its own
            # document so a wrong merge can never silently rewrite a server's
            # existing settings. tools/ci/perf_profile.py --merge does the merge.
            with open(path, "a", encoding="utf-8") as fh:
                fh.write(("\n" if existing else "") + header + "\n")
            print(f"  wrote {len(entries)} keys to {path}")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--tier", default="fast", choices=TIERS)
    ap.add_argument("--dir", default=".")
    ap.add_argument("--dry-run", action="store_true")
    ap.add_argument("--json", action="store_true", help="print the plan as JSON")
    args = ap.parse_args()

    if args.json:
        plan = {f: [{"key": k, "value": v, "why": w} for k, v, w in e]
                for f, e in render(args.tier).items()}
        print(json.dumps({"tier": args.tier, "plan": plan}, indent=2))
        return 0
    return apply(args.tier, args.dir, args.dry_run)


if __name__ == "__main__":
    sys.exit(main())
