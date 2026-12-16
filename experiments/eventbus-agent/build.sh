#!/usr/bin/env bash
# Build an experimental agent only; never launches a game or modifies a mod.
set -euo pipefail
[ "$#" -eq 1 ] || { echo 'usage: build.sh /new/path/agent.jar' >&2; exit 2; }
root="$(cd "$(dirname "$0")" && pwd)"
out="$1"
helper="${out}.bootstrap.jar"
[ ! -e "$out" ] && [ ! -L "$out" ] && [ ! -e "$helper" ] && [ ! -L "$helper" ] || { echo 'refusing to overwrite output' >&2; exit 1; }
test -d "$(dirname "$out")"
scratch="$(mktemp -d "$(dirname "$out")/.eventbus-build-XXXXXX")"
trap 'rm -rf "$scratch"' EXIT
mkdir -p "$scratch/classes" "$scratch/agent/ro/oxihybrid/compat" "$scratch/helper/ro/oxihybrid/compat"
javac -source 11 -target 11 --add-exports java.base/jdk.internal.org.objectweb.asm=ALL-UNNAMED \
  -d "$scratch/classes" "$root/src/ro/oxihybrid/compat/SafeName.java" "$root/src/ro/oxihybrid/compat/EventBusAgent.java"
cp "$scratch/classes/ro/oxihybrid/compat/"EventBusAgent*.class "$scratch/agent/ro/oxihybrid/compat/"
cp "$scratch/classes/ro/oxihybrid/compat/SafeName.class" "$scratch/helper/ro/oxihybrid/compat/"
printf 'Manifest-Version: 1.0\nPremain-Class: ro.oxihybrid.compat.EventBusAgent\n\n' > "$scratch/manifest"
jar cfm "$scratch/agent.jar" "$scratch/manifest" -C "$scratch/agent" .
jar cf "$scratch/bootstrap.jar" -C "$scratch/helper" .
# Hardlinks are exclusive and the scratch directory is on the same filesystem.
ln "$scratch/agent.jar" "$out" || { echo 'Could not create agent without overwrite' >&2; exit 1; }
if ! ln "$scratch/bootstrap.jar" "$helper"; then
  echo 'Could not create helper without overwrite; incomplete agent left for inspection' >&2; exit 1
fi
echo 'Experimental opt-in agent and bootstrap helper built; not installed or enabled.'
