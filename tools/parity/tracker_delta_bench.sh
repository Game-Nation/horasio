#!/usr/bin/env bash
# Build the tracker_delta cdylib, run the Java-vs-Rust parity and timing bench.
# Run on CI (needs cargo and a JDK). Output goes to stdout and to bench/results.
set -uo pipefail
cd "$(dirname "$0")/../.."
cargo build --release --manifest-path native/Cargo.toml -p oxihybrid-tracker-delta || exit 1
LIB=$(ls native/target/release/liboxihybrid_tracker_delta.so 2>/dev/null || true)
[ -n "$LIB" ] || { echo "VERDICT INVALID: no .so produced"; exit 1; }
OUT="$RUNNER_TEMP/tracker-delta-classes"; [ -n "${RUNNER_TEMP:-}" ] || OUT="build/tracker-delta-classes"
mkdir -p "$OUT"
javac -d "$OUT" tools/parity/ro/oxihybrid/tracker/NativeTracker.java tools/parity/TrackerDeltaBench.java || exit 1
java -Doxi.lib="$PWD/$LIB" -cp "$OUT" TrackerDeltaBench
