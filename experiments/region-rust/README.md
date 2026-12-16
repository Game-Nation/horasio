# Experimental Rust region-file zlib encoder — isolated only

**Not production-ready. No measured gameplay improvement has been demonstrated.**
Do not install this agent on a real server or world. It does not replace the
Minecraft engine, port mods, or preserve a proven complete mod/plugin contract.

The opt-in `region-rust-*` workflow instruments the actual 1.16.5
`RegionFileVersion` class, replacing the `DeflaterOutputStream` constructor
method reference in its static initializer with a Java buffering adapter. The
adapter calls the existing Rust `packet_zlib` JNI kernel to encode the raw chunk
NBT as a zlib stream. Minecraft still serializes NBT, writes the region header,
allocates sectors, reads the world, runs its simulation and hosts Forge/Bukkit.
No Minecraft class or user mod is ported wholesale. The zlib-rs kernel uses
level 1; default Java compression differs, so disk bytes and space can differ.

The adapter buffers up to 2 MiB per stream and falls back to Java for larger
inputs or native refusal, discarding partial native output. It uses fresh heap
and direct allocations for every chunk; its costs and memory behavior have not
been optimized. More importantly, no actual saved-world restart/readback or
full modded NBT behavioral verification has been done. Synthetic stream tests
check Java Inflater round trips under concurrency and the oversized Java fallback;
they do not prove the full storage or gameplay contract. The JVM shutdown hook's
counter races the server's own save hook, so its final count is a snapshot, not a
complete count of chunks saved at shutdown. No VPS or production world was used.

## Controlled result: 49414541624

[Hosted ABBA run](https://github.com/iZentric/horasio/actions/runs/49414541624),
full evidence `bench/profile/region-rust-ab-49414541624.txt`. Fixture cloned
from a stopped temporary server; 30 synthetic moving bots, 10 supplied baseline
mod jars and 14 plugin jars, Java 11 and 2G, two samples per arm. Both arms
issued and acknowledged three `save-all flush` commands at 35/60/85 seconds
from bot launch. This is an intentionally save-heavy short test, not typical
workload evidence. All four runs passed the sampled population gate. B applied
the Rust bridge; its shutdown snapshot logged 850 and 831 native streams, zero
fallbacks. Compression continued during shutdown, so those are not totals.

Tick-method duration in milliseconds:

| Arm | p50 | p95 | p99 |
| --- | ---: | ---: | ---: |
| A1 Java | 11.620 | 28.008 | 37.399 |
| B2 Rust | 13.969 | 31.410 | 43.258 |
| B3 Rust | 15.036 | 32.756 | 46.767 |
| A4 Java | 14.840 | 34.638 | 46.347 |

The average p95 is 31.323 ms for Java and 32.083 ms for Rust (about 2.4%
higher), with large run-to-run variation. There is **no demonstrated gain**;
this is not a whole-tick MSPT measurement, CPU or disk throughput benchmark,
24-hour test, real Forge-client test, or complete modpack compatibility test.
The 30-player snapshots do not prove uninterrupted connections. The earlier
run `49410134473` lacked live compression despite configuring autosave and is
invalid for an A/B; `49410009167` failed compilation before server testing.

Run only against an isolated disposable fixture with
`gh workflow run steady-profile.yml --ref <current-branch> -f mode=region-rust-ab`.
The experiment is separate from production mods and disabled by default.
