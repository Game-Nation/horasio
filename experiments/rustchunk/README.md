# Rust packet-word experiment (isolated, unproven)

This is an **experimental candidate**, not a replacement Minecraft server and
not a measured speedup. It intercepts the 1.16.5 SRG
`PacketBuffer.func_186865_a(long[])` method at its head, and attempts to write a
whole packet array. The second experimental revision reads the Java `long[]`
through a bounded JNI critical section and converts words directly into a
reusable off-heap buffer; Java writes the VarInt and copies the bytes to Netty.
The critical section may impede GC and the JVM is permitted to copy the array.
JNI, copying, direct memory and Mixin overhead may make this slower.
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

## First revision: no demonstrated gameplay gain

The first revision used an extra Java-to-direct-buffer copy; its results do not
measure the new critical-section candidate. The isolated five-minute ABBA run
[`49475874348`](https://github.com/iZentric/horasio/actions/runs/49475874348)
used the same stopped fixture, 30 synthetic moving bots and server-air action
probe in both arms. All four population and action gates passed; B also passed
runtime packet-byte parity on startup. The sampled **tick-method** timings were:

| arm | p50 ms | p95 ms | p99 ms | Rust arrays (whole run) |
| --- | ---: | ---: | ---: | ---: |
| A1 original | 6.460 | 11.408 | 16.012 | 0 |
| B2 Rust | 6.947 | 12.211 | 18.052 | 151,060 |
| B3 Rust | 7.220 | 12.526 | 18.021 | 185,340 |
| A4 original | 6.537 | 12.041 | 17.150 | 0 |

The mean of the two p95s rose from **11.7245 ms to 12.3685 ms** (about
**5.5% worse**), not a performance improvement. Counters include startup and
shutdown and do not prove how much work occurred in the sampled window. This
is one hosted-runner comparison, not whole-tick MSPT, 24 hours, a real Forge
client or proof all owner mods/plugins work. Server-reported air at each
bot's target does not prove which bot changed it. Do not deploy the candidate.

The short debug run [`49475841842`](https://github.com/iZentric/horasio/actions/runs/49475841842)
passed runtime parity and activated native encoding but held only 29 of 30
bots, so it is invalid for gameplay timing. The earlier debug run
[`49474545081`](https://github.com/iZentric/horasio/actions/runs/49474545081)
used a previous revision without the runtime-parity gate and was not an A/B.

## Second revision: pending gameplay comparison

The bounded critical-section candidate is independent code inspired by the
contiguous packed-word representation in [Feather's chunk storage](https://github.com/feather-rs/feather/blob/4b152224ca83/feather/base/src/chunk/packed_array.rs); no Feather code is copied.
It removes the Java-side long-array-to-direct-buffer staging copy. The section
covers at most 8192 words and performs no JVM calls before releasing the pin.
A unit test uses `-Xcheck:jni` and the existing runtime parity gate is required.
Activation or passing tests alone is not evidence of a performance improvement.
