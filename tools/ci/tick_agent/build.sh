#!/usr/bin/env bash
set -euo pipefail
root=$(cd "$(dirname "$0")" && pwd)
out=${1:?absolute output directory required}
mkdir -p "$out/classes" "$out/test"
exports=(--add-exports java.base/jdk.internal.org.objectweb.asm=ALL-UNNAMED)
javac "${exports[@]}" -d "$out/classes" "$root"/src/ro/oxihybrid/bench/*.java "$root"/../../../experiments/rustnet/src/ro/oxihybrid/rustnet/NativeCodec.java
printf 'Premain-Class: ro.oxihybrid.bench.TickAgent\n\n' > "$out/manifest"
jar cfm "$out/tick-agent.jar" "$out/manifest" -C "$out/classes" .
javac -d "$out/test" $(find "$root/test" -name '*.java')
rm -f "$out/test-ticks.csv"
java "${exports[@]}" -javaagent:"$out/tick-agent.jar"="$out/test-ticks.csv" -cp "$out/test" net.minecraft.server.MinecraftServer | tee "$out/test-log"
grep -q '^NET_AGENT matched=1' "$out/test-log"
grep -q '^NET_AGENT sampled=2 ' "$out/test-log"
python3 - "$out/test-ticks.csv" <<'PY'
import csv, sys
with open(sys.argv[1]) as f:
    rows = list(csv.DictReader(f))
assert len(rows) == 12, f'expected 12 transformed ticks, got {len(rows)}'
assert all(int(r['duration_ns']) >= 1_000_000 for r in rows), rows
print('tick agent test: 12 instrumented method calls passed')
PY

java "${exports[@]}" -Doxibench.mcmtPump=true -javaagent:"$out/tick-agent.jar"="$out/test-pump.csv" -cp "$out/test" ro.oxihybrid.bench.McmtBridgeTest | tee "$out/pump-test-log"
grep -q '^MCMT_PUMP replaced=1' "$out/pump-test-log"
grep -q '^MCMT_EVENT replaced=1' "$out/pump-test-log"
grep -q '^MCMT_ASYNC replaced=1' "$out/pump-test-log"
grep -q '^MCMT_PUMP_TEST 100 worker events and async waits dispatched on server thread' "$out/pump-test-log"
