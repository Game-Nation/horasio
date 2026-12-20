# RustForgeX design notes (read 2026-12-20)

Source: https://github.com/JLSkyzer/RustForgeX (Apache-2.0, NOTICE file required on redistribution; pushed 2026-12-11). Read via GitHub API: ARCHITECTURE.md and docs/decisions/ (ADR-001..030 listed). Target there is Forge 1.20.1 / Java 17, not our 1.16.5. Their BENCHMARKS status: "no benchmark run yet, so no gain announced". We claim none from it either.

## Ideas we take (reimplemented in our own words, no code copied)
1. Java stays authoritative. Native only where the transform is proven equivalent; when proof is missing, do nothing (their rule, ARCHITECTURE "Principe directeur").
2. Batch the Java to native boundary per tick, never per element (R-700). Budget: fewer than 50 crossings per tick at steady state. Our LIGHT-04 measurement was 55 ns per call; this rule matters more for kernels called in loops.
3. C ABI with status-returning functions: 0 = success, negative = error code. No Rust-layout structs cross the boundary; only integers and versioned buffers.
4. Version handshake first: an ABI-version call before any other call; mismatch = refuse all calls.
5. Every native entry point wrapped in catch_unwind, so no Rust panic reaches the JVM. We already use export_name on JNI exports; check each one has this wrapper.
6. Opaque handles with a generation number, never raw pointers. Freed handles are never revalidated.
7. Startup state machine: INIT, PROBE, LOAD_NATIVE, HANDSHAKE, CONFIGURE, READY, with DEGRADED (native missing) and DISABLED (ABI mismatch or altered binary) as safe states.

## Ideas we do not take
- Their analysis and decision layers (bytecode analysis, workload.db) are a different product; we do not need them to reach 2x players.

## Next step for us
Check our native JNI exports (native/kernels/*/src/jni.rs, 26 exports) against points 3, 5, 6 and 7. Measure the per-tick crossing count for each kernel in one owner-mods run before changing anything.
