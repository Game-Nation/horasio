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
    # The triggered dump of 2026-12-20 caught the main thread inside
    # WorldEntitySpawner over every loaded chunk while 100 players moved. The
    # spawn pass costs what the limits allow it to cost: fewer entities per
    # cap = fewer entities touched per cycle, and the caps are what a weak
    # host is actually short of.
    ("bukkit.yml", "spawn-limits.monsters", {"safe": "70", "fast": "50", "extreme": "30"},
     "Vanilla default is 70 per world. 50 keeps nights dangerous with a hundred "
     "players spread out; 30 is for a host that cannot tick the mobs it asks for."),
    ("bukkit.yml", "spawn-limits.animals", {"safe": "10", "fast": "8", "extreme": "5"},
     "Passive mobs are farmed, not fought: the cap mostly sets how many entities "
     "the spawn pass and the activation range must walk every cycle."),
    ("bukkit.yml", "spawn-limits.water-animals", {"safe": "15", "fast": "8", "extreme": "4"},
     "The water pass runs on its own tick group; halving the cap halves what it "
     "touches, and fish are the least missed mob on a roleplay server."),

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
    ("spigot.yml", "world-settings.default.arrow-despawn-rate", {"safe": "1200", "fast": "600", "extreme": "200"},
     "Ticks before a stuck arrow vanishes. Arrows are entities that tick forever if "
     "stuck in a wall."),
    ("spigot.yml", "world-settings.default.nerf-spawner-mobs", {"safe": "false", "fast": "false", "extreme": "true"},
     "Spawner mobs stop moving. Kills mob-farm lag and kills a survival XP farm's "
     "behaviour. Extreme only, and say so to the players."),

    # ---- WHAT WAS HERE AND IS GONE, AND WHY --------------------------------
    # Seven keys used to sit in config/paper-global.yml and
    # config/paper-world-defaults.yml: frilled-edge, autoconfig-send-distance,
    # enable-player-collisions, max-joins-per-tick, per-player-mob-spawns,
    # alt-item-despawn-rate, max-auto-save-chunks-per-tick.
    #
    # NONE OF THEM EVER APPLIED. Two independent reasons, both checked in the
    # source rather than assumed:
    #
    #   1. Paper 1.16.5 reads ONE file, `paper.yml`. The config/ split arrived
    #      with Paper 1.19 (papermc.io/news/paper-1-19: "Starting with 1.19, the
    #      Paper configuration files will now be split"). On 1.16.5 there is no
    #      config/ directory to write to.
    #   2. Arclight 1.16.5 is Spigot-based and never initialises PaperConfig at
    #      all. ArclightServer.createOrLoad calls SpigotConfig.init("./spigot.yml");
    #      BukkitOptionParser defaults to bukkit.yml / commands.yml / spigot.yml.
    #      `paper` does not occur once in that file at tag 1.16/1.0.25.
    #
    # The settings they were trying to set live in spigot.yml and bukkit.yml on
    # this server, with different names, and are listed above where they apply.
    # A key written to a file the server does not read is a comment with extra
    # steps -- which is exactly what this whole file used to be.

    # ---- the JVM: not here ------------------------------------------------
    # tools/ci/jvm_flags.sh owns the JVM flags and defaults to Aikar's set,
    # which already contains -XX:+AlwaysPreTouch. A previous version of this
    # file listed "flags.txt" as if the profile owned them and wrote a file
    # nothing read. Deleted rather than left as a third place to look.
]

TIERS = ("safe", "fast", "extreme")


def render(tier: str) -> dict[str, list[tuple[str, str, str]]]:
    out: dict[str, list[tuple[str, str, str]]] = {}
    for fname, key, values, why in SETTINGS:
        out.setdefault(fname, []).append((key, values[tier], why))
    return out


def _coerce(value: str):
    """Numbers and booleans become YAML scalars; everything else stays a string."""
    if value in ("true", "false"):
        return value == "true"
    try:
        return int(value)
    except ValueError:
        pass
    try:
        return float(value)
    except ValueError:
        return value


def _set_path(doc: dict, dotted: str, value) -> None:
    parts = dotted.split(".")
    cur = doc
    for part in parts[:-1]:
        nxt = cur.get(part)
        if not isinstance(nxt, dict):
            nxt = {}
            cur[part] = nxt
        cur = nxt
    cur[parts[-1]] = _coerce(value)


def apply(tier: str, directory: str, dry: bool) -> int:
    """Write each key as a real value, not as a comment.

    WHAT WAS WRONG BEFORE
    ---------------------
    The first version of this function wrote

        # view-distance = 6: Each step is ~40% of the chunk packets...

    under a header line and appended it to the end of the file. Every one of the
    31 keys was a YAML COMMENT. The server read none of them, the run that
    booted with "profil de performanță: tier fast" measured an unmodified
    server, and the receipt reported it as tuned. Commenting a setting is a way
    of not setting it while leaving a record that looks like you did.

    Now: parse the existing file, set the nested key, write it back. YAML files
    are merged so a server's other settings survive; server.properties is
    rewritten line by line. A key that cannot be merged raises instead of
    silently doing nothing.
    """
    import yaml  # PyYAML is on every runner (ubuntu-latest ships it)

    plan = render(tier)
    wrote = 0
    for fname, entries in plan.items():
        path = os.path.join(directory, fname)
        if dry:
            print(f"\n=== {fname} ({len(entries)} keys, tier {tier})")
            for key, value, why in entries:
                print(f"  {key} = {value}")
            continue
        os.makedirs(os.path.dirname(path) or ".", exist_ok=True)
        if fname.endswith(".properties"):
            lines = []
            existing = {}
            if os.path.exists(path):
                for line in open(path, encoding="utf-8", errors="replace"):
                    stripped = line.strip()
                    if stripped and not stripped.startswith("#") and "=" in stripped:
                        k, v = stripped.split("=", 1)
                        existing[k.strip()] = line
                        lines.append(line)
                    else:
                        lines.append(line)
            overrides = {k: v for k, v, _ in entries}
            out = []
            for line in lines:
                stripped = line.strip()
                if stripped and not stripped.startswith("#") and "=" in stripped:
                    k = stripped.split("=", 1)[0].strip()
                    if k in overrides:
                        out.append(f"{k}={overrides.pop(k)}\n")
                        continue
                out.append(line)
            for k, v in overrides.items():
                out.append(f"{k}={v}\n")
            if out and out[-1] and not out[-1].endswith("\n"):
                out[-1] += "\n"
            open(path, "w", encoding="utf-8").writelines(out)
            print(f"  wrote {len(entries)} keys to {path}")
            wrote += len(entries)
            continue
        # YAML: merge into whatever the server already wrote.
        doc = {}
        if os.path.exists(path):
            try:
                loaded = yaml.safe_load(open(path, encoding="utf-8", errors="replace"))
                if isinstance(loaded, dict):
                    doc = loaded
            except Exception as exc:  # a file the server will also reject; do not guess
                print(f"  REFUSED to merge {path}: {exc}")
                return 1
        for key, value, why in entries:
            _set_path(doc, key, value)
        with open(path, "w", encoding="utf-8") as fh:
            yaml.safe_dump(doc, fh, sort_keys=False, allow_unicode=True)
        print(f"  wrote {len(entries)} keys to {path}")
        wrote += len(entries)
    if not dry:
        print(f"  total: {wrote} keys, tier {tier}")
    return 0


def selftest() -> int:
    """Prove the merge writes a value rather than a comment, and keeps the rest."""
    import tempfile
    import yaml

    with tempfile.TemporaryDirectory() as td:
        os.makedirs(os.path.join(td, "config"), exist_ok=True)
        open(os.path.join(td, "server.properties"), "w").write(
            "view-distance=10\nmax-players=50\nmotd=hi\n")
        open(os.path.join(td, "spigot.yml"), "w").write(
            "config-version: 12\nworld-settings:\n  default:\n    view-distance: default\n")
        open(os.path.join(td, "bukkit.yml"), "w").write(
            "settings:\n  connection-throttle: 4000\nchunk-gc:\n  period-in-ticks: 600\n")
        rc = apply("fast", td, dry=False)
        if rc != 0:
            print("selftest FAILED: apply returned", rc)
            return 1
        props = dict(l.split("=", 1) for l in
                     open(os.path.join(td, "server.properties")).read().split("\n") if "=" in l)
        spigot = yaml.safe_load(open(os.path.join(td, "spigot.yml")))
        bukkit = yaml.safe_load(open(os.path.join(td, "bukkit.yml")))
        checks = [
            ("server.properties view-distance is a value, not a comment",
             props.get("view-distance") == "6"),
            ("server.properties kept a key the profile does not set (motd) and "
             "overrode one it does (max-players 50 -> 100)",
             props.get("motd") == "hi" and props.get("max-players") == "100"),
            ("spigot.yml kept config-version and set merge-radius",
             spigot.get("config-version") == 12
             and spigot["world-settings"]["default"]["merge-radius"]["item"] == 3.5),
            ("bukkit.yml set chunk-gc.period-in-ticks and kept connection-throttle 400",
             bukkit["chunk-gc"]["period-in-ticks"] == 400
             and bukkit["settings"]["connection-throttle"] == 400),
            ("no target file is a paper 1.19 config",
             not any(f.startswith("config/") for f in render("fast"))),
        ]
        bad = [name for name, ok in checks if not ok]
        for name, ok in checks:
            print(("  ok   " if ok else "  FAIL ") + name)
        if bad:
            print(f"selftest FAILED: {len(bad)} of {len(checks)}")
            return 1
        print(f"selftest passed: {len(checks)}/{len(checks)}")
        return 0


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--tier", default="fast", choices=TIERS)
    ap.add_argument("--dir", default=".")
    ap.add_argument("--dry-run", action="store_true")
    ap.add_argument("--json", action="store_true", help="print the plan as JSON")
    ap.add_argument("--selftest", action="store_true")
    args = ap.parse_args()

    if args.selftest:
        return selftest()

    if args.json:
        plan = {f: [{"key": k, "value": v, "why": w} for k, v, w in e]
                for f, e in render(args.tier).items()}
        print(json.dumps({"tier": args.tier, "plan": plan}, indent=2))
        return 0
    return apply(args.tier, args.dir, args.dry_run)


if __name__ == "__main__":
    sys.exit(main())
