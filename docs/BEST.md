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

### One-flag G1 follow-up — `ParallelRefProcEnabled`

Hosted [run 49806090258](https://github.com/iZentric/horasio/actions/runs/49806090258)
at `9cfc4ccc54b94623be9d630ea467e6b8d0d48c1e` completed the single-flag ABBA
at 2G and 3G. A was plain G1 with the JDK 11 effective default
`ParallelRefProcEnabled=true` (`{default}`); B was plain G1 with only
`-XX:-ParallelRefProcEnabled` (`false`, `{command line}`). Per-heap recovery
[49809624091](https://github.com/iZentric/horasio/actions/runs/49809624091) and
[49809633484](https://github.com/iZentric/horasio/actions/runs/49809633484)
confirmed all four arms in each heap. All eight arms proved loopback-only,
`TICK_AGENT_MATCHED=1`, clean agent close with zero drops, 4/4 `HELD all`
shards, CPU/RSS, parseable GC JSON, and 118.65–119.15 seconds of sampled full
population (30 synthetic bots). Runner receipts consistently report plugin
fetch `fetched=0 already=6 failed=0 bad_hash=1`; treat this strictly as the
available public subset, not a hash-clean or complete owner pack.

Means below average the two repeats per arm. CPU percentages are the average
of per-run server-process medians (each rounded in the receipt); RSS and
p50/p95 are averaged across repeats. `Worst STW` is the largest full-run GC
pause across the two logs, not a mean. Compare only within a heap: the jobs
captured distinct fixture hashes (`9fbbc6ab…` for 2G and `726ebd27…` for 3G),
while each heap used its own same fixture across all four arms.

| Experiment / heap | A → B | CPU (% host) | RSS (MB) | Tick-method p50 / p95 (ms) | Mean pauses / GC total (ms) | Worst full-run STW (ms) | Decision |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| `g1-refproc-public-subset` / 2G | plain G1 default true → same plain G1, explicit false | 17.5 → 18.0 | 2,048 → 2,045 | 10.093 / 23.971 → 10.404 / 25.835 | 52 / 1,871.668 → 51 / 1,840.357 | 233.952 → 173.856 | Mixed: tick-method p95 +7.8%; worst pause lower. No setting promoted. |
| `g1-refproc-public-subset` / 3G | plain G1 default true → same plain G1, explicit false | 18.0 → 18.0 | 2,516 → 2,640 | 11.489 / 25.086 → 11.506 / 25.790 | 43.5 / 1,648.262 → 44.5 / 1,699.404 | 153.401 → 161.434 | Mixed: p95 +2.8%, RSS +4.9%, worst pause slightly higher. No setting promoted. |

Disabling reference processing did not produce a clear, repeatable gain at
both heap sizes. These are short synthetic diagnostics on the public
mod/plugin subset, not the owner's complete pack, a real Forge-client join,
Forge 36.2.42, a full-server-tick measurement, 24-hour soak or capacity proof.
The one-flag ABBA criteria are met; broader PERF-01 and the product best remain
unresolved. Keep product metrics NOT MEASURED and site `best_history` empty.

Only a change with a clear, repeatable improvement and no metric regression
beyond measured run-to-run noise may be retained. Record no-gain or mixed
results in `docs/AGENT-MEMORY.md`; the next unblocked experiment must start in
the same turn. Keep qualifying product-best history separate from exploratory
partial-pack measurements on the status site.

### One-flag G1 heap-region-size ABBA — no setting promoted

**Scope:** public synthetic subset only; A = plain G1 with JDK 11 ergonomic
`G1HeapRegionSize` (1 MiB), B = same plain G1 with only
`-XX:G1HeapRegionSize=8M` (8 MiB). Each heap is a separate same-runner ABBA
stratum with its own restored stopped-world fixture; do not compare absolute
values across heap sizes. The test is diagnostic, not an owner-pack result.

- 2G four-arm validity gates passed in
  [run 49824337114](https://github.com/iZentric/horasio/actions/runs/49824337114)
  at commit `880b97a50f5d4ebf5c2007dc871e112c51739726`; recovery
  [49828433872](https://github.com/iZentric/horasio/actions/runs/49828433872)
  summarizes all arms. Fixture manifest SHA-256:
  `b5b60a7756b4f2506c38cad2f695ed266132aeb5cc8f05e4f5f5cdc8ebb2e300`.
- The 3G matrix job passed all four arm gates in
  [run 49820640933](https://github.com/iZentric/horasio/actions/runs/49820640933)
  at commit `1cc9fbf386189f43a5a316029738ef8023cd77ab`; overall run conclusion
  is failure because its sibling 2G job was invalid. Use only the 3G job's
  recovered receipt [49823964335](https://github.com/iZentric/horasio/actions/runs/49823964335).
  Fixture manifest SHA-256:
  `c88141666186d0300a86ec1d5226e1f88208de0b856973237ab59ea91c7d7308`.
- Same-commit isolated 3G retry
  [49828632159](https://github.com/iZentric/horasio/actions/runs/49828632159)
  failed its gate because B arm 2 held 3/4 shards; recovery
  [49832873142](https://github.com/iZentric/horasio/actions/runs/49832873142)
  confirms it is invalid. It is not included in the table.

Values average the two A or two B repeats in each stratum. CPU is the mean of
per-run server-process median host percentages (rounded in receipts); RSS and
tick-method p50/p95 are the means of the repeat values. Mean pause count and GC
time average the whole-run logs, including boot/join/shutdown. Worst STW is the
largest pause across the two logs.

| Heap | A ergonomic → B 8 MiB | CPU (% host) | RSS (MB) | Tick-method p50 / p95 (ms) | Mean pause count / GC total (ms) | Worst full-run STW (ms) |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 2G | plain G1 → plain G1 + region=8M | 17.5 → 18.5 | 2,095.5 → 2,035 | 10.312 / 25.016 → 10.608 / 25.184 | 46.5 / 1,764.664 → 51.5 / 2,014.097 | 189.638 → 185.740 |
| 3G | plain G1 → plain G1 + region=8M | 11.5 → 12.0 | 2,703 → 2,669.5 | 7.304 / 13.214 → 7.451 / 13.272 | 46.5 / 1,463.347 → 44.5 / 1,327.838 | 116.341 → 203.985 |

The change is mixed. At 2G, p50 rose 2.9%, p95 0.7%, CPU 1 percentage point,
and total GC time 14.1%; RSS fell 2.9% and the worst pause fell 2.1%. At 3G,
p50 rose 2.0%, p95 0.4%, and CPU 0.5 percentage point; RSS fell 1.2% and mean
GC time fell 9.3%, but the worst pause rose 75.3%. Only two repeats per arm
were measured, and p95 deltas are within likely run noise. **Do not promote the
8 MiB region setting or change the default.** The receipts also retain
`fetched=0 already=6 failed=0 bad_hash=1`; this is not a complete or
hash-verified owner pack.

A subsequent fresh profile,
[49833300708](https://github.com/iZentric/horasio/actions/runs/49833300708),
passed its JFR gate with 30/30 synthetic bots and 1,296 Server-thread samples.
Its top self-sample shares were `AbstractBlockState.func_204520` 3.32%,
`VoxelShapeSpliterator.func_234878` 3.16%, `HashMap.remove` 2.85%,
`Long2ObjectOpenHashMap.find` 2.55%, and `HashMap.getNode` 2.47%. These are
CPU sample shares, not tick time/MSPT. The top state/shape methods are Java
object operations; this does not justify a Rust rewrite or establish a faster
build. Keep product metrics NOT MEASURED and site `best_history` empty.

### Exploratory Lithium compatibility/actions ABBA — excluded from measured results

The successful profile job [49835252873](https://github.com/iZentric/horasio/actions/runs/49835252873)
used `lithium-compat-actions-ab`: A was the existing synthetic server; B added
an unofficial Lithium Forge 0.6.6 pre-release and disabled
`mixin.collections.entity_filtering`. It is explicitly an instability/world-
damage-risk experiment on a public synthetic subset, not production validation.

The original check annotations expose only `run-1-A` and `run-2-B` snapshots.
For those fragments, A reported 30 bots, 5,985 completed ticks over 5.2 min,
tick-method p50/p95/p99 7.330/12.720/17.066 ms, CPU 11% of four host cores,
RSS 2,553 MB, and 102 whole-run GC pauses / 1,515.429 ms. The single visible B
fragment reported 30 bots, 5,984 ticks, p50/p95/p99 5.235/10.001/13.001 ms,
CPU 10%, RSS 2,560 MB, and 86 pauses / 1,375.384 ms. These are tick-method
instrumentation and whole-run GC diagnostics, not whole-tick MSPT or the four
ABBA-arm means.

Recovery [49841948338](https://github.com/iZentric/horasio/actions/runs/49841948338)
reports `valid arms: A=2 B=2`, but its visible `run 2 arm B` fragment repeats
the original `run-1-A` values (including p50 7.330 ms and GC 102 / 1,515.429 ms)
and does not expose the complete, correctly associated four-arm metrics. The
original and recovered artifact downloads, plus local log retrieval, returned
EOF. Thus the valid-arm count cannot be reconciled with per-arm results here.
**Exclude this run from any A/B mean, effect estimate, tuning decision, or
product-best claim.** Revisit only if a complete, arm-associated receipt becomes
available. This synthetic run does not establish whole-tick MSPT, full-pack
behavior, capacity, an unchanged Forge-client join, or 24-hour stability.
