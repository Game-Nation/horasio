#!/usr/bin/env bash
# Hosted, disposable Linux x86-64 experiment. Does not install to any server.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"
out="$root/build/rustnet"
mkdir -p "$out/classes/META-INF" "$out/classes/natives" "$out/stub/net/minecraftforge/fml/common" "$out/stub-classes" "$out/test"
cat > "$out/stub/net/minecraftforge/fml/common/Mod.java" <<'STUB'
package net.minecraftforge.fml.common;
import java.lang.annotation.*;
@Retention(RetentionPolicy.RUNTIME) @Target(ElementType.TYPE)
public @interface Mod { String value(); }
STUB
javac --release 8 -d "$out/stub-classes" "$out/stub/net/minecraftforge/fml/common/Mod.java"
curl -fsSL --retry 3 -o "$out/netty.jar" https://repo.maven.apache.org/maven2/io/netty/netty-all/4.1.25.Final/netty-all-4.1.25.Final.jar
bash tools/ci/fetch_mixin_jar.sh '' "$out/mixin.jar"
cargo test --manifest-path native/Cargo.toml -p oxihybrid-packet-zlib
cargo build --manifest-path native/Cargo.toml -p oxihybrid-packet-zlib --release
cp native/target/release/liboxihybrid_packet_zlib.so "$out/classes/natives/"
nm -D "$out/classes/natives/liboxihybrid_packet_zlib.so" | grep 'Java_ro_oxihybrid_rustnet_NativeCodec_deflate'
javac --release 8 -proc:none -cp "$out/stub-classes:$out/netty.jar:$out/mixin.jar" -d "$out/classes" experiments/rustnet/src/ro/oxihybrid/rustnet/*.java
javac --release 8 -proc:none -cp "$out/classes:$out/netty.jar" -d "$out/test" experiments/rustnet/test/ro/oxihybrid/rustnet/*.java
java -Drustnet.test.library="$out/classes/natives/liboxihybrid_packet_zlib.so" -cp "$out/classes:$out/test:$out/netty.jar" ro.oxihybrid.rustnet.FrameEncoderTest
cp -r experiments/rustnet/resources/. "$out/classes/"
printf 'Manifest-Version: 1.0\nMixinConfigs: rustnet.mixins.json\n\n' > "$out/manifest"
jar cfm "$out/rustnet.jar" "$out/manifest" -C "$out/classes" .
sha256sum "$out/rustnet.jar"
