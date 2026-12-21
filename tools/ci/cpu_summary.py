#!/usr/bin/env python3
"""Top CPU leaf frames and top game-code frames from a JFR recording.

Reads `jfr print --events jdk.ExecutionSample` text. Each sample has a stack
(top frame first). Prints the share of samples whose leaf frame is each method,
and the share whose first frame in net.minecraft / net.minecraftforge / com.
(game and mod code) is each method. Shares of sampled stacks, not host CPU.
Usage: cpu_summary.py <jfr-file> [N]
"""
import re
import subprocess
import sys
from collections import Counter

GAME = re.compile(r"^(net\.minecraft|net\.minecraftforge|org\.bukkit|org\.spigotmc|io\.papermc|org\.bukkit)")
FRAME = re.compile(r"^\s*([\w.$<>+/ ]+?)\((?:.*?)\)\s*(?:line:.*)?$")


def frames_of(block):
    m = re.search(r"stackTrace = \[(.*?)\n\s*\]", block, re.S)
    if not m:
        return []
    out = []
    for line in m.group(1).splitlines():
        s = line.strip()
        if not s or s.startswith("truncated"):
            continue
        fm = FRAME.match(s)
        if fm:
            out.append(fm.group(1).strip())
    return out


def main():
    path = sys.argv[1]
    top = int(sys.argv[2]) if len(sys.argv) > 2 else 12
    out = subprocess.run(["jfr", "print", "--events", "jdk.ExecutionSample", path],
                         capture_output=True, text=True).stdout
    leaf, game, total = Counter(), Counter(), 0
    for block in out.split("\njdk.ExecutionSample")[1:]:
        fr = frames_of(block)
        if not fr:
            continue
        total += 1
        leaf[fr[0]] += 1
        for f in fr:
            if GAME.match(f):
                game[f] += 1
                break
    if not total:
        print("no ExecutionSample events found")
        return
    print(f"execution samples: {total}")
    print("top leaf frames:")
    for f, n in leaf.most_common(top):
        print(f"  {100*n/total:5.1f}%  {f}")
    print("top game/mod frames (first in net.minecraft/forge/bukkit):")
    for f, n in game.most_common(top):
        print(f"  {100*n/total:5.1f}%  {f}")


if __name__ == "__main__":
    main()
