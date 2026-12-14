# RustNet: experimental Forge packet compression

This isolated experiment replaces the **complete outbound compression frame**
in Arclight 1.16.5 with `packet_zlib` / `flate2` / `zlib-rs` through JNI. It
keeps the JVM and the existing mod/plugin APIs; this is not a Rust rewrite of
the Minecraft engine. It runs on the Netty thread handling each connection and
uses thread-local Rust compressors; it does not parallelize world ticks.

The Java bridge preserves the packet threshold and length prefix, reuses direct
buffers, and falls back to vanilla before changing Netty buffers when native
compression is unavailable or refuses. The output uses compression level 1,
not the JDK's default, so bandwidth differs. Scratch space can reach over 4 MiB
per network thread for a maximum-size eligible packet. This jar is intentionally
not installed in the existing server or production package.

## Measured result

[`49385212683`](../../bench/profile/rustnet-ab-49385212683.txt) tested 30
synthetic moving bots, cloned temporary world, 10 base mod jars and 14 plugin
jars, A/B/B/A on one four-core hosted runner. Both Rust runs held 30 bots and
processed **32,693 / 34,914** frames; no native declines were recorded.
Tick-method p95 was **24.230 / 26.446 ms** without Rust and **25.413 / 25.190
ms** with it. There is no demonstrated gameplay improvement in that run.

[`49389076631`](../../bench/profile/rustnet-ab-49389076631.txt) repeated the
comparison with 1-in-64 sampled complete encoder wall time (all packets,
including small packets and the join period). The observed average was
**11.160 / 14.093 µs** without the Rust bridge and **2.531 / 2.169 µs** with it.
Those are two samples of a shared runner, not CPU time, not measurements of
only compressed packets, and not a claim of a production speedup. The
histogram's coarse p95 upper bound was 256 / 512 ns vs 512 / 512 ns. Tick-method
p95 was **29.586 / 31.257 ms** without and **31.795 / 32.050 ms** with Rust;
this does **not** establish improved game ticks. Rust processed **43,550 /
41,462** frames without native declines. Workloads are similar, not identical;
compressed bytes and network bandwidth were not compared against the JDK.

Tests in the hosted workflow exercise Java/JDK inflation of Rust-compressed
frames, heap/direct buffers, threshold fallback, overlapping JNI buffer views,
and four concurrent callers. The real-server runs used synthetic Mineflayer
clients, not the owner's Forge clients or the complete owner modpack. They are
short tests, not a 24-hour soak, and jar presence does not prove that every mod
and plugin behaves correctly. The experiment is not ready for production or a
live world; no real server was modified.

Run `bash experiments/rustnet/build.sh` on a disposable Linux x86-64 machine
with a JDK, Rust and network access. To reproduce on the hosted isolated server,
use `steady-profile.yml` with `mode=rustnet-ab`. The workflow installs the jar
only inside throwaway test arms and records its hash and native call counts.
