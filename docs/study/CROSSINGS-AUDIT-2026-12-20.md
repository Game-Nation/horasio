# JNI crossing audit (static, 2026-12-20)

Rule we take from RustForgeX (R-700): cross the Java/native boundary per batch and per tick, never per element. Target fewer than 50 crossings per tick.

This is a code read, not a measurement. No run was made. Numbers below are call-site facts, not per-tick counts.

## Findings
| Call site | Crossing rule | Verdict |
|---|---|---|
| SweepKernelHook.observe | batched; MIN_BATCH = 64 | OK by design |
| NativeCull.cull(count) | one call per batch; skips counts under MIN_BATCH | OK by design |
| CallEconomy -> NativePerf.randomTickOrRefuse | one call per tick batch | OK by design, per-tick count still to measure |
| NativePerf.tickStep (tick_begin + park_nanos) | 2 crossings per tick | OK, 2 per tick |
| PacketAdmit.admit (native admit0) | no Java caller found in mods/oxihybrid-core | not on the live path; dead for now |
| NativeLibrary.packetDeflate via PacketCompressHook | called in the compress path | SUSPECT: may be one crossing per outbound packet. Needs a measured count |
| NativeLongMap, NativeProbe, NativeSelfTest | not checked for per-element use | still to check |

## Next step (one measurement)
Add a counter to NativeLibrary.packetDeflate (AtomicLong, read at the end of a run), run owner-mods once, and compare the count with packets sent per second. If packetDeflate crosses once per packet at 100 players, batch it per flush, the RustForgeX way.
