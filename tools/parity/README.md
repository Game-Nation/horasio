# PacketBuffer 1.16.5 oracle

**NOT RUN.** `PacketWordsOracle.java` calls the supplied 1.16.5 runtime's
`net.minecraft.network.PacketBuffer.func_186865_a(long[])`; no game code is
included. Supply an *unmodified*, mapped server classpath with Netty. The Rust
probe calls the helper used by RustChunk's JNI encoder; it separately writes the
VarInt prefix. This does not exercise JNI, Forge mods or a live server.

At the explicitly authorized final test, compile the Java file into a scratch
folder, build the `oxihybrid-packet-zlib` `words_probe` Cargo example, then run
`packet_words.py --java-classpath <scratch-and-local-runtime> --rust-probe <path>`.
Never commit the jar, class files, runtime data, or generated Minecraft sources.
