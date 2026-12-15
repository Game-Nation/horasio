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

## Scratch-size and refusal investigation

The output scratch was reduced from `2*n + 65536` to `2*n + 1024` bytes;
this saves 64,512 bytes per network thread **for the same maximum eligible
packet size**. Fresh-thread direct-buffer capacity measurements, baseline →
candidate: 256 bytes input: 66,048 → 1,536; 8,192: 81,920 → 17,408;
2,097,152: 4,259,840 → 4,195,328. These are buffer capacities, not peak RSS,
24-hour memory, or proof of a CPU/tick improvement. Heap input can also retain
a separate input buffer. Old direct buffers can await GC when resized.

An attempted tighter buffer exposed a corruption bug: after native deflate
returned incomplete, resetting that compressor could produce an invalid next
stream. A deterministic JNI test failed with `invalid block type` using the
baseline library and passed after replacing the compressor on refusal. This
rare failure path can allocate; successful warmed-up compression is still
allocation-tested. Native declines remain possible; Java fallback must run with
untouched Netty buffers. Never deploy this experiment based on these tests alone.

A locally supplied CatServer 1.16.5 SRG
`net.minecraft.network.NettyCompressionEncoder.encode` was used as a Java
oracle (not independently proven unmodified vanilla). 472 seeded cases compared
thresholds, consumed indices, intact fallback buffers and decoded payloads,
including heap/direct, random/patterned and 2 MiB boundary frames. Input SHA-256
`0a2293242805c93f7de4e869d92722cb223fa9d9cf012dbace91c8dc8a5567ab`;
396 native successes and 0 native declines in the final corpus. Different zlib
levels do **not** produce byte-identical streams; fallback output is compared
exactly. JNI test additionally forces a native refusal and verifies the next
frame with JDK Inflater. The local scratch build used flate2 1.1.11 and zlib-rs
0.6.9 with simplified offline path manifests, not the standard locked workspace
build. Source archive SHA-256 respectively:
`9c87c088c42fcf8f110e8a073e0ec0a80d395751ae84dee43ea23194ff380b2d`,
`3e0ede4c8cb9d8a050d1ab9d22a1cac11c8576beb894b7d0c546585959480c6e`.
Standalone Rust tests: 18 unit, 7 roundtrip, 4 allocation passed; one preexisting
unused-result warning. No live server, Forge join, bandwidth, full workload or
24-hour test was performed for this change.

Reproduce using separately supplied files (never commit game jars):

```sh
export ORACLE_RUNTIME_CLASSPATH=/path/to/server-srg.jar:/path/to/netty-runtime.jar
export RUSTNET_LIB=/absolute/path/to/liboxihybrid_packet_zlib.so
bash experiments/rustnet/test-oracle.sh
python3 tools/rea_vanilla.py --jar /path/to/server-srg.jar net.minecraft.network.NettyCompressionEncoder encode
```

The oracle field name `field_179300_b` and method names are SRG-specific. The
script does not obtain or verify the runtime and does not replace server tests.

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
