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

## VarInt write and read oracles

`VarIntOracle.java` and `VarIntReadOracle.java` reflectively invoke the supplied
runtime's mapped `PacketBuffer` methods. Confirm the names using
`tools/rea_vanilla.py`: mappings vary. `varint.py` compares byte-exact writes;
`varint_read.py` compares read values, error categories and consumed bytes,
including malformed and noncanonical inputs. The Rust probes call the real
`net_stage` functions. See `docs/VARINT-PARITY.md` for the local receipt and
commands. The oracle is tied to the supplied runtime, whose independent
upstream provenance is not established here. No JNI, full packet, actual
network connection, Forge compatibility or performance improvement is proven.
