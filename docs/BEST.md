# Performance ratchet — best measured values

This file is the source of truth for best measured numbers and the commit that
produced them. Never fill a cell from an estimate or from a run with a different
pack, world, host class, bot population or measurement method.

## Product benchmark: no qualifying best yet

**Status: NOT ESTABLISHED.** No comparable measurement is available for the
product definition: a normal Forge 1.16.5 client with the owner's original,
unchanged client mod JARs; the owner's server mods and all 14 Bukkit plugins;
and the same 30-bot workload, stopped world fixture and host class across A/B
arms. No production-best commit or run URL is recorded. No tagged release is
verified to meet this full product definition; do not call an existing tag the
working best without the required join, mod/plugin and measurement evidence.

| Metric | Product best | Producing commit | Run URL |
| --- | ---: | --- | --- |
| CPU (% of host) | NOT MEASURED | — | — |
| Server process RSS | NOT MEASURED | — | — |
| Tick p50 | NOT MEASURED | — | — |
| Tick p95 | NOT MEASURED | — | — |
| Maximum stop-the-world GC pause | NOT MEASURED | — | — |

The synthetic OxiHybrid process-sampler smoke [49770084121](https://github.com/iZentric/horasio/actions/runs/49770084121)
is deliberately excluded: it had no full owner pack, tick p50/p95, maximum GC
pause, matched A/B or confirmed product workload. Historical partial-pack and
instrumented-method results are not product bests either.

**Blocking the product benchmark:** four exact mod JARs are absent, four
same-name JARs have nonmatching hashes, and no compatible Forge 36.2.42 hybrid
runtime is verified. See `docs/NEXT.md` → OWNER NEEDS and
`docs/PRIVATE-HYBRID-CANDIDATE.md`. Public CI artifacts/caches are not a private
pack store. These blockers do not stop independent, explicitly exploratory
configuration tests.

## Controlled exploratory benchmark (not a product score)

The first unblocked experiment is the tracked `steady-profile.yml` `g1-matrix`
workflow: plain G1 versus the named Aikar G1 flag profile, with 2G and 3G as
separate matched strata. Each stratum uses 30 seeded moving Mineflayer bots,
a captured/restored stopped-world fixture, the same public-available mod/plugin
subset, and one GitHub-hosted `ubuntu-latest` runner for its A/B arms. This
subset is not the owner's complete pack and must never be promoted to the
product table above.

The tick instrument records `MinecraftServer.func_71217_p(BooleanSupplier)`;
report it as tick-method p50/p95 from the continuously confirmed 30-bot window.
CPU is the server-process median as percent of the runner's reported cores; RAM
is process RSS, not heap reservation or whole-host memory. The GC maximum is
parsed from the full run log and includes boot/join/shutdown, not just the hold
window. Each heap stratum is compared only with its own matched arms; do not
compare absolute values between two different matrix runners.

Current exploratory result: **PENDING** (no run link or numbers yet).

| Benchmark ID / stratum | Control | Candidate | Arms / metrics | Decision | Commit | Run URL |
| --- | --- | --- | --- | --- | --- | --- |
| `g1-matrix-public-subset` / 2G | plain G1 | Aikar G1 | pending | NOT RUN | — | — |
| `g1-matrix-public-subset` / 3G | plain G1 | Aikar G1 | pending | NOT RUN | — | — |

Only a change with a clear, repeatable improvement and no metric regression
beyond measured run-to-run noise may be retained. A no-gain or invalid result
must be logged in `docs/AGENT-MEMORY.md`; the next unblocked experiment must
start in the same turn. Keep qualifying product-best history separate from
exploratory partial-pack measurements on the status site.
