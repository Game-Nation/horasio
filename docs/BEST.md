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
a captured/restored stopped-world fixture, the same publicly available
mod/plugin subset, and one GitHub-hosted `ubuntu-latest` runner for its A/B
arms. This
subset is not the owner's complete pack and must never be promoted to the
product table above.

The tick instrument records `MinecraftServer.func_71217_p(BooleanSupplier)`;
report it as tick-method p50/p95 from the continuously confirmed 30-bot window.
CPU is the server-process median as percent of the runner's reported cores; RAM
is process RSS, not heap reservation or whole-host memory. The GC maximum is
parsed from the full run log and includes boot/join/shutdown, not just the hold
window. Each heap stratum is compared only with its own matched arms; do not
compare absolute values between two different matrix runners.

Current exploratory result: **MEASURED, not a product score**. G1 matrix
[49780563481](https://github.com/iZentric/horasio/actions/runs/49780563481)
completed successfully at `72781d073f901519e635d23064e1af33d4707cb6`; its 2G and
3G jobs each completed the same-runner, four-arm ABBA. Recovery runs
[49783744662](https://github.com/iZentric/horasio/actions/runs/49783744662)
and [49783744797](https://github.com/iZentric/horasio/actions/runs/49783744797)
reported all four arms per heap. Every arm confirmed all 30 synthetic bots for
about 118–119 seconds; the instrumented tick-method sample counts were 2,362–
2,387 completed ticks. JDK was Temurin 11.0.33.1. The two heap jobs captured
different fixtures (`ee71aa7c…` for 2G and `2dd4fb94…` for 3G), so do not
compare absolute metrics across heap strata.

Numbers below average the two repeats within each arm; `max STW` is the worst
observed pause across that arm's two complete GC logs. CPU is server-process
median percent of the four-core runner; RSS is reported process MB. Tick values
are instrumented tick-method durations, not a full server-tick decomposition.

| Benchmark / heap | Control → candidate | CPU (% host) | RSS (MB) | Tick-method p50 / p95 (ms) | Worst full-run STW pause (ms) | Decision | Commit / run |
| --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| `g1-matrix-public-subset` / 2G | plain G1 → Aikar G1 | 13.5 → 13.5 | 2,101.5 → 2,550 | 7.356 / 17.782 → 7.234 / 17.564 | 199.729 → 69.719 | Mixed; Aikar p95 is only 1.2% lower while RSS is 21.3% higher; no setting promoted. | `72781d0` · [49780563481](https://github.com/iZentric/horasio/actions/runs/49780563481) |
| `g1-matrix-public-subset` / 3G | plain G1 → Aikar G1 | 14.5 → 13.5 | 2,695 → 3,624 | 9.029 / 20.165 → 8.590 / 19.064 | 184.347 → 129.230 | Mixed; p95 is 5.5% lower and CPU 1 percentage point lower, but RSS is 34.5% higher; no setting promoted. | `72781d0` · [49780563481](https://github.com/iZentric/horasio/actions/runs/49780563481) |

The next configuration experiment was the separate 2G Aikar-G1 versus
Shenandoah comparison, [49784182625](https://github.com/iZentric/horasio/actions/runs/49784182625),
on `a0695e2fa5ffe035a8c33db9f2619380eea255cd`. Recovery run
[49787630415](https://github.com/iZentric/horasio/actions/runs/49787630415)
reported four valid 30-bot ABBA arms. Per-arm values below average the two
repeats; maximum pause is the worst of the two parsed whole-run GC logs.

| Benchmark / heap | Collector | CPU (% host) | RSS (MB) | Tick-method p50 / p95 (ms) | Mean whole-run GC pauses / total (ms) | Worst full-run STW pause (ms) |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `gc-ab-public-subset` / 2G | Aikar G1 (control) | 12.0 | 2,561 | 6.311 / 15.001 | 57 / 1,261.324 | 118.849 |
| `gc-ab-public-subset` / 2G | Shenandoah (candidate) | 13.5 | 2,553.5 | 7.404 / 18.322 | 72 / 219.758 | 48.905 |

Shenandoah reduced GC time and the worst observed pause, but its tick-method
p95 was 22.1% slower and server CPU was 1.5 percentage points higher; it is not
retained. Both experiments are short synthetic public-subset diagnostics with
one runner and two repeats per arm. The owner-pack/Forge 36.2.42 product
benchmark is still blocked; no product best, capacity gain or stability claim
follows. The status site's product-only `best_history` remains empty.

Only a change with a clear, repeatable improvement and no metric regression
beyond measured run-to-run noise may be retained. Record no-gain or mixed
results in `docs/AGENT-MEMORY.md`; the next unblocked experiment must start in
the same turn. Keep qualifying product-best history separate from exploratory
partial-pack measurements on the status site.
