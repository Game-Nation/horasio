# MCMT / Arclight compatibility bridge — experiment only

This is not a Rust engine or a deployable optimization. It is an opt-in test
of MCMT v0.22.87's Java parallel entity tick against Arclight 1.0.25, using a
throwaway server and fixture. MCMT's upstream warns that mods and vanilla
behavior may break. The instrumentation changes when Bukkit callbacks and
server tasks run; neither concurrent world state nor mod/plugin correctness has
been proven. Never use this on a live or valuable world.

The unmodified MCMT test `49425390861` failed to hold any of 30 bots. The
entity-only test `49427236578` showed the server thread waiting in MCMT's
`postTick` Phaser while workers were waiting for Arclight's main-thread async
catcher. This is a sampled thread dump, not a proof that it explains every
failure.

The experimental agent in `tools/ci/tick_agent` attempts to break that cycle by
pumping the Arclight main-thread queue during the MCMT barrier, forwarding
synchronous Bukkit events to that queue, and replacing a `CompletableFuture`
managed wait with a timed latch wait. Other threads and async Bukkit events
retain their original path. World, tile entity, chunk and environment
parallelism are disabled in this trial. Per-access async-catcher warning and
debug logging is disabled in both A and B; the BLOCK behavior remains enabled.
This changes execution ordering and is not a full compatibility solution.

## Result

[ABBA run 49433686249](https://github.com/iZentric/horasio/actions/runs/49433686249),
receipt `bench/profile/mcmt-pump-ab-49433686249.txt`, 30 synthetic walking bots,
a stopped cloned world, 10 baseline mod jars, 14 plugin jars, 2G, Java 11,
about 2 minutes per arm, two samples each. Population and bridge gates passed;
they do not prove uninterrupted connections or complete mod/plugin behavior.

| Arm | tick-method p50 ms | p95 ms | p99 ms |
| --- | ---: | ---: | ---: |
| A1 baseline | 11.698 | 24.958 | 34.528 |
| B2 parallel | 18.073 | 74.093 | 116.713 |
| B3 parallel | 28.124 | 68.976 | 121.405 |
| A4 baseline | 11.342 | 25.722 | 35.649 |

Average p95 increased from 25.340 to 71.535 ms (~182% higher). This candidate
is a regression on this workload, not an optimization. The B shutdown snapshots
reported 55,489 / 101,396 forwarded events and 587,809 / 882,850 catcher
waits across the whole run, including startup; they are not per-tick timings.
This measures one instrumented tick method, not complete tick MSPT, and is not
24 hours, a real Forge-client test or proof of full mod/plugin compatibility.

The two-worker event/async-wait shim has a synthetic 100-iteration test, but
real entities, plugin callbacks, concurrency and persistence are not covered by
that unit test. The old MCMT pre-release is pinned to the first-observed
SHA-256 in CI, not independently signed/verified against an upstream digest.
