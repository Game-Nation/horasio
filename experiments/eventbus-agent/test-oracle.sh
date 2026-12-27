#!/usr/bin/env bash
# Actual locally supplied Forge EventBus + synthetic classes. Never starts game.
set -euo pipefail
: "${EVENTBUS_JAR:?path to separately supplied EventBus JAR required}"
: "${ORACLE_RUNTIME_CLASSPATH:?local Forge/EventBus runtime classpath required}"
root="$(cd "$(dirname "$0")/../.." && pwd)"
test -f "$EVENTBUS_JAR"
scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
bash "$root/experiments/eventbus-agent/build.sh" "$scratch/agent.jar"
mkdir -p "$scratch/classes"
javac --release 8 -cp "$EVENTBUS_JAR" -d "$scratch/classes" "$root/experiments/eventbus-agent/test/fixtures/ClientOuter.java" "$root/experiments/eventbus-agent/test/EventBusNameOracle.java" "$root/experiments/eventbus-agent/test/EventBusDispatchOracle.java" "$root/experiments/eventbus-agent/test/EventBusRegisterOracle.java"
sha="$(python3 - "$EVENTBUS_JAR" <<'PY'
import hashlib,sys,zipfile
with zipfile.ZipFile(sys.argv[1]) as z:
    entries = [x for x in z.infolist() if x.filename == 'net/minecraftforge/eventbus/ASMEventHandler.class']
    if len(entries) != 1: raise SystemExit('EventBus class missing or duplicated')
    print(hashlib.sha256(z.read(entries[0])).hexdigest())
PY
)"
# Put the selected oracle first; otherwise duplicate EventBus JARs can mask it.
cp="$scratch/classes:$EVENTBUS_JAR:$ORACLE_RUNTIME_CLASSPATH"
flags=(--add-exports=java.base/jdk.internal.org.objectweb.asm=ALL-UNNAMED -Doxi.eventbus.fix=true "-javaagent:$scratch/agent.jar")
java -cp "$cp" EventBusNameOracle "$scratch/classes" blocked > "$scratch/baseline.out"
grep -qx SYNTHETIC_OUTER_BLOCKED_AS_EXPECTED "$scratch/baseline.out"
java "${flags[@]}" "-Doxi.eventbus.classSha256=$sha" -cp "$cp" EventBusNameOracle "$scratch/classes" pass > "$scratch/fixed.out" 2> "$scratch/fixed.err"
grep -qx SYNTHETIC_NESTED_NAME_OK "$scratch/fixed.out"
grep -q 'OXI_EVENTBUS: applied to matching target' "$scratch/fixed.err"
java "${flags[@]}" -Doxi.eventbus.classSha256=0000000000000000000000000000000000000000000000000000000000000000 -cp "$cp" EventBusNameOracle "$scratch/classes" blocked > "$scratch/wrong.out" 2> "$scratch/wrong.err"
grep -qx SYNTHETIC_OUTER_BLOCKED_AS_EXPECTED "$scratch/wrong.out"
grep -q 'OXI_EVENTBUS: NOT APPLIED target SHA-256 differs' "$scratch/wrong.err"
java -cp "$cp" EventBusNameOracle "$scratch/classes" plain > "$scratch/plain-baseline.out"
java "${flags[@]}" "-Doxi.eventbus.classSha256=$sha" -cp "$cp" EventBusNameOracle "$scratch/classes" plain > "$scratch/plain-fixed.out" 2> "$scratch/plain.err"
grep -q 'OXI_EVENTBUS: applied to matching target' "$scratch/plain.err"
cmp "$scratch/plain-baseline.out" "$scratch/plain-fixed.out"
java -cp "$cp" EventBusDispatchOracle "$scratch/classes" blocked > "$scratch/dispatch-base.out"
grep -qx SYNTHETIC_EVENT_WRAPPER_BLOCKED_AS_EXPECTED "$scratch/dispatch-base.out"
java "${flags[@]}" "-Doxi.eventbus.classSha256=$sha" -cp "$cp" EventBusDispatchOracle "$scratch/classes" pass > "$scratch/dispatch-patched.out" 2> "$scratch/dispatch-patched.err"
grep -qx SYNTHETIC_EVENT_WRAPPER_INVOKED_ONCE "$scratch/dispatch-patched.out"
grep -q 'OXI_EVENTBUS: applied to matching target' "$scratch/dispatch-patched.err"
java -cp "$cp" EventBusRegisterOracle "$scratch/classes" blocked > "$scratch/bus-base.out"
grep -qx SYNTHETIC_EVENT_BUS_BLOCKED_AS_EXPECTED "$scratch/bus-base.out"
java "${flags[@]}" "-Doxi.eventbus.classSha256=$sha" -cp "$cp" EventBusRegisterOracle "$scratch/classes" pass > "$scratch/bus-fixed.out" 2> "$scratch/bus-fixed.err"
grep -qx SYNTHETIC_REGISTER_POST_UNREGISTER_OK "$scratch/bus-fixed.out"
grep -q 'OXI_EVENTBUS: applied to matching target' "$scratch/bus-fixed.err"
printf 'EventBus 4.0 oracle: baseline blocked, transform passed, wrong hash refused, ordinary name matched; synthetic wrapper and register/post/unregister passed. class_sha256=%s\n' "$sha"
echo 'Synthetic listeners only: no game server, actual mod/client, or compatibility claim.'
