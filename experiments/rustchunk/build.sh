#!/usr/bin/env bash
# Disposable Linux x86_64 experiment; no installation to an existing server.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"
out="$root/build/rustchunk"
mkdir -p "$out/classes/natives" "$out/stub/net/minecraftforge/fml/common" "$out/stub-classes" "$out/test"
cat > "$out/stub/net/minecraftforge/fml/common/Mod.java" <<'STUB'
package net.minecraftforge.fml.common;
import java.lang.annotation.*;
@Retention(RetentionPolicy.RUNTIME) @Target(ElementType.TYPE)
public @interface Mod { String value(); }
STUB
javac --release 8 -d "$out/stub-classes" "$out/stub/net/minecraftforge/fml/common/Mod.java"
netty_path=io/netty/netty-all/4.1.25.Final/netty-all-4.1.25.Final.jar
for base in https://libraries.minecraft.net https://maven.minecraftforge.net https://repo.maven.apache.org/maven2; do
  if curl -fsSL --retry 2 --max-time 60 -o "$out/netty.jar.part" "$base/$netty_path"; then mv "$out/netty.jar.part" "$out/netty.jar"; break; fi
done
test -s "$out/netty.jar"; unzip -t "$out/netty.jar" >/dev/null
bash tools/ci/fetch_mixin_jar.sh '' "$out/mixin.jar"
cargo test --manifest-path native/Cargo.toml -p oxihybrid-packet-zlib
cargo build --manifest-path native/Cargo.toml -p oxihybrid-packet-zlib --release
cp native/target/release/liboxihybrid_packet_zlib.so "$out/classes/natives/"
nm -D "$out/classes/natives/liboxihybrid_packet_zlib.so" | grep 'Java_ro_oxihybrid_rustchunk_NativeWords_encodeArray'
javac --release 8 -proc:none -cp "$out/stub-classes:$out/netty.jar:$out/mixin.jar" -d "$out/classes" $(find experiments/rustchunk/src -name '*.java')
javac --release 8 -proc:none -cp "$out/classes:$out/netty.jar" -d "$out/test" experiments/rustchunk/test/ro/oxihybrid/rustchunk/*.java
java -Xcheck:jni -Drustchunk.test.library="$out/classes/natives/liboxihybrid_packet_zlib.so" -cp "$out/classes:$out/test:$out/netty.jar" ro.oxihybrid.rustchunk.WordWriterTest
cp -r experiments/rustchunk/resources/. "$out/classes/"
printf 'Manifest-Version: 1.0\nMixinConfigs: rustchunk.mixins.json\n\n' > "$out/manifest"
jar cfm "$out/rustchunk.jar" "$out/manifest" -C "$out/classes" .
sha256sum "$out/rustchunk.jar"
