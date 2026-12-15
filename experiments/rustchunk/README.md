# Rust packet-word experiment (isolated, unproven)

This is an **experimental candidate**, not a replacement Minecraft server and
not a measured speedup. It intercepts the 1.16.5 SRG
`PacketBuffer.func_186865_a(long[])` method at its head, and attempts to write a
whole packet array. A Rust JNI kernel converts native-endian words in reusable
direct memory to big-endian bytes. Java still copies the `long[]` into that
memory, writes the VarInt length, and copies the result to Netty. JNI, two
copies, thread-local direct memory and Mixin overhead may make this slower.
The connection between this method and the prior JFR `setLong` samples is a
hypothesis, not yet measured.

Only arrays of 64–8192 words, big-endian writable buffers with *already
sufficient* space and a successfully loaded native library are candidates. All
other cases leave the buffer untouched and execute the original method. No
fallback occurs once output writing begins. Shutdown counters record successful
arrays, words and declines, not calls during a specific timing interval.
Before enabling the hook, a startup check compares the original runtime
PacketBuffer method with the injected candidate on heap/direct buffers and
multiple boundary lengths. Separately, the Java oracle checks VarInt and
big-endian encoding against Netty. These tests do not cover every custom or
modded buffer, exception, call path or concurrent world interaction. No full Forge/plugin, client,
world reload or 24-hour compatibility is established.

`experiments/rustchunk/build.sh` builds and tests on Linux with Java 11, Rust
and network dependencies. The `steady-profile` workflow's `rustchunk-debug` and
`rustchunk-ab` modes place it **only in a disposable cloned-world fixture**.
Both arms have the same action probe and operator-enabled synthetic bots;
AB uses five-minute holds and gates population, server-reported air updates
and native activation. This tests tick-method duration, not whole-tick MSPT.
Do not use on a real world or VPS.
