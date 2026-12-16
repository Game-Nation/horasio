#!/usr/bin/env bash
# Local-only: supply a mapped runtime, Netty classes and compiled Rust JNI library.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
: "${ORACLE_RUNTIME_CLASSPATH:?Classpath containing the supplied SRG Minecraft and Netty jars}"
: "${RUSTNET_LIB:?Absolute path to the packet_zlib native library}"
[[ "$RUSTNET_LIB" = /* && -f "$RUSTNET_LIB" ]] || { echo 'RUSTNET_LIB must be an existing absolute path' >&2; exit 2; }
scratch=$(mktemp -d "${TMPDIR:-/tmp}/rustnet-oracle.XXXXXXXX")
trap 'rm -rf -- "$scratch"' EXIT
javac --release 8 -cp "$ORACLE_RUNTIME_CLASSPATH" -d "$scratch" \
  "$root/experiments/rustnet/src/ro/oxihybrid/rustnet/NativeCodec.java" \
  "$root/experiments/rustnet/src/ro/oxihybrid/rustnet/FrameEncoder.java" \
  "$root/experiments/rustnet/test/ro/oxihybrid/rustnet/FrameEncoderTest.java" \
  "$root/experiments/rustnet/test/ro/oxihybrid/rustnet/VanillaCompressionOracleTest.java" \
  "$root/experiments/rustnet/test/ro/oxihybrid/rustnet/ScratchCapacityTest.java"
for test in FrameEncoderTest VanillaCompressionOracleTest; do
  java -Xcheck:jni -Xms128m -Xmx512m -Drustnet.test.library="$RUSTNET_LIB" \
    -cp "$scratch:$ORACLE_RUNTIME_CLASSPATH" "ro.oxihybrid.rustnet.$test"
done
for size in 256 8192 2097152; do
  java -Xcheck:jni -Xms128m -Xmx512m -Drustnet.test.library="$RUSTNET_LIB" \
    -cp "$scratch:$ORACLE_RUNTIME_CLASSPATH" ro.oxihybrid.rustnet.ScratchCapacityTest "$size"
done
