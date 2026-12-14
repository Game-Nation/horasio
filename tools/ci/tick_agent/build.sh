#!/usr/bin/env bash
set -euo pipefail
root=$(cd "$(dirname "$0")" && pwd)
out=${1:?absolute output directory required}
mkdir -p "$out/classes" "$out/test"
exports=(--add-exports java.base/jdk.internal.org.objectweb.asm=ALL-UNNAMED)
javac "${exports[@]}" -d "$out/classes" "$root"/src/ro/oxihybrid/bench/*.java
printf 'Premain-Class: ro.oxihybrid.bench.TickAgent\n\n' > "$out/manifest"
jar cfm "$out/tick-agent.jar" "$out/manifest" -C "$out/classes" .
javac -d "$out/test" "$root/test/net/minecraft/server/MinecraftServer.java"
rm -f "$out/test-ticks.csv"
java "${exports[@]}" -javaagent:"$out/tick-agent.jar"="$out/test-ticks.csv" -cp "$out/test" net.minecraft.server.MinecraftServer
python3 - "$out/test-ticks.csv" <<'PY'
import csv, sys
with open(sys.argv[1]) as f:
    rows = list(csv.DictReader(f))
assert len(rows) == 12, f'expected 12 transformed ticks, got {len(rows)}'
assert all(int(r['duration_ns']) >= 1_000_000 for r in rows), rows
print('tick agent test: 12 instrumented method calls passed')
PY
