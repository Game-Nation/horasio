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

### Exploratory Lithium compatibility/actions ABBA — recorded, not promoted

The successful synthetic profile job
[49835252873](https://github.com/iZentric/horasio/actions/runs/49835252873)
used `lithium-compat-actions-ab`, ABBA order, one hosted runner, 2G heap, a
restored stopped-world fixture and 30 synthetic bots. A was the existing
server; B added an unofficial Lithium Forge 0.6.6 pre-release and disabled
`mixin.collections.entity_filtering`. That is a **candidate bundle**, so the
comparison cannot attribute any effect to Lithium alone. The workflow warns of
instability and world-damage risk.

The initial recovery [49841948338](https://github.com/iZentric/horasio/actions/runs/49841948338)
exposed ambiguous fragments. Structured recovery
[49845494304](https://github.com/iZentric/horasio/actions/runs/49845494304)
parsed the original published receipt into four arm-labelled check annotations:
all four arm gates were `VALID`, with `valid arms: A=2 B=2`. Both B arms report
Lithium loaded, entity filtering disabled, and candidate SHA-256 prefix
`dac7f49678d3`; A arms report no Lithium candidate. The compact summaries are
from the hosted log extractor; the raw original and recovered artifacts still
return EOF on download, so no local raw-artifact reanalysis is claimed.

| Arm | Sample (bots / ticks / seconds) | Tick-method p50/p95/p99 (ms) | CPU (% host) | RSS (MB) | Whole-run GC pauses / total / max STW (ms) | Action probe confirmed/attempts; failed; no_target |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 1-A, VALID | 30 / 5,985 / 299.25 | 7.330 / 12.720 / 17.066 | 11 | 2,553 | 102 / 1,515.429 / 72.607 | 45/52; 5; 2 |
| 2-B, VALID | 30 / 5,984 / 299.22 | 5.235 / 10.001 / 13.001 | 10 | 2,560 | 86 / 1,375.384 / 91.175 | 51/53; 2; 2 |
| 3-B, VALID | 30 / 5,966 / 298.30 | 4.908 / 9.085 / 12.071 | 9 | 2,564 | 85 / 1,342.448 / 76.919 | 51/53; 2; 2 |
| 4-A, VALID | 30 / 5,967 / 298.35 | 7.517 / 12.736 / 16.973 | 10 | 2,575 | 101 / 1,508.442 / 71.593 | 51/52; 1; 3 |

Means across the two repeats per side (A = runs 1 and 4; B = runs 2 and 3):

| Metric | A | B | A→B |
| --- | ---: | ---: | ---: |
| Tick-method p50 / p95 / p99 (ms) | 7.424 / 12.728 / 17.020 | 5.072 / 9.543 / 12.536 | lower by 31.7% / 25.0% / 26.3% |
| CPU (% host) | 10.5 | 9.5 | −1.0 percentage point |
| RSS (MB) | 2,564 | 2,562 | −2 MB |
| Mean whole-run GC pauses / total (ms) | 101.5 / 1,511.936 | 85.5 / 1,358.916 | −15.8% pauses / −10.1% time |
| Worst full-run STW pause (ms) | 72.607 | 91.175 | +25.6% |

This is a **mixed, exploratory candidate-bundle result**: tick-method
percentiles and mean GC totals are lower, CPU is modestly lower and RSS is
nearly unchanged, but the worst STW pause increased. CPU/RSS are medians over
the steady resource samples; GC is whole-run (including startup/join), and the
tick percentiles are instrumented method durations—not whole-server-tick MSPT.
The action probe covers only targeted synthetic natural-block digs; it is not a
full mod/plugin functionality test. Two repeats over roughly five minutes on a
public subset do not establish production safety, full-pack behavior, capacity,
an unchanged Forge-client join, or 24-hour stability. **Do not promote the
Lithium bundle or record it as product best.** Product metrics and site
`best_history` remain NOT MEASURED / empty.

## Measured synthetic baseline — 30 bots, commit 5ebf9bf3 (NOT a product best)

Same identity as the owner ratchet: 30 synthetic bots, 4 shards, 150 s steady hold, hosted 4-core runner, Arclight/OxiHybrid bench copy, no Forge client, no owner pack.

| Run | Tick method p50 / p95 / p99 / max (ms) | Ticks per s | Median process CPU | RSS | Hold |
| --- | --- | --- | --- | --- | --- |
| [49907086009](https://github.com/iZentric/horasio/actions/runs/49907086009) (commit 42dcef41) | 9.214 / 30.698 / 59.448 / 696.7 | 19.72 | not in this readout | not in this readout | HELD all shards |
| [49908207330](https://github.com/iZentric/horasio/actions/runs/49908207330) (commit 5ebf9bf3) | 8.633 / 27.587 / 65.635 / 667.3 | 19.73 | 0.5 cores (14% of 4) | 2,673 MB | HELD all 7/8 bots for 150 s |

- Run-to-run spread between the two identical configs: about 10% at p50 and p95. Treat smaller changes as noise.
- GC maximum pause: NOT MEASURED in the readout yet (`gc.log` is in the artifact only).
- These values describe a synthetic 30-bot diagnostic, not 24-hour operation, not Forge-client compatibility, not the owner pack. No product best exists.

## Config A/B — view-distance 6 vs 4 at 30 bots (negative, not promoted)

Correction: the `*-perf` profile rows run `tools/ci/perf_profile.py --tier fast`, which already sets `view-distance=6`, `simulation-distance=6` and other tuning. The earlier "view-distance=8" assumption was wrong; the baseline is the fast tier, not stock.

Arms: baseline (no override, view-distance 6) and override `view-distance=4`. Only view-distance changes; the rest of the fast tier is identical. Same 30-bot workload, 4 shards, 148 s full-population window, hosted runner.

| Arm | Runs | p95 median (ms) | p95 range (ms) | p50 median (ms) | Median CPU (cores) |
| --- | --- | --- | --- | --- | --- |
| baseline (view 6) | 12 | ~33.8 | 17.7–42.7 | ~9.4 | 0.4–0.9 |
| view-distance 4 | 8 | ~26.0 | 20.5–43.5 | ~8.5 | 0.4–0.8 |

Pairwise p95 comparison gives AUC ~0.49, so the difference is consistent with noise. The spread between identical configs is larger than the apparent gain. Runs are listed in `docs/AGENT-MEMORY.md`. Verdict: no measured gain; keep view-distance 6; do not claim a gain.

## Kernel microbench — tracker_delta, Java vs Rust, same process (NOT a server result)

Run [49916298592] (commit d97b011c). 100 players, 400 entities, radius 48, 600 parity ticks, 150 timing ticks in alternating blocks. Parity: 0 mismatches. Timing: Java HashSet baseline 312,679 ns/tick, Rust 69,441 ns/tick, ratio 4.5x. Caveats: the Java baseline allocates per tick; JNI pinning is included; synthetic positions. Not a server measurement; not promoted.

Update, after warm-up (run [49916721562], commit 3c4082e0): Java non-allocating control 297,565 ns/tick; Java list variant 352,939 ns/tick; Rust 69,053 ns/tick; ratios 4.31x and 5.11x. Parity 0 mismatches. Still a same-function microbenchmark, not a server result.


## Bench output removed from git (cleanup 2026-12-04)
- Removed from the tree (not from history): bench/lineup/<date> outputs, bench/hold and bench/live run logs, vps-measure-*.log, server/boot.log, foxlaunch install.log, docs/PROJECT-*.json, *.pyc. Tools and manifests (plugins.json, modpack CUANTIC-1.7.7.json, *.py, *.md) are kept.
- Summary of the removed results: 30-bot synthetic baseline p50 8.6–9.2 ms, p95 27.6–30.7 ms, RSS 2,673 MB (runs 49907086009, 49908207330; synthetic, not product best). Full numbers stay in docs/AGENT-MEMORY.md and docs/NEXT.md.

## Real measured performance — summary of recorded runs (2026-12-21, no new run)

Every number below is copied from a run already recorded in this repo. Nothing new was measured in this entry.

| What | Run | Result | Limit |
| --- | --- | --- | --- |
| Owner-only set, 45 bots, staggered | [50679115741](https://github.com/iZentric/horasio/actions/runs/50679115741) | joined 45, dropped 0, tick mean 6.484 ms, CPU 57% of one core, RSS 2,346,532 KiB, max GC pause 56.8 ms | one 120 s window, synthetic bots |
| Owner-only set, 30 bots | [50679750406](https://github.com/iZentric/horasio/actions/runs/50679750406) | joined 30, dropped 0, max GC pause 76.1 ms | one window |
| 30-bot synthetic baseline, fast tier | [49908207330](https://github.com/iZentric/horasio/actions/runs/49908207330) | tick p50 8.633 ms, p95 27.587 ms, p99 65.635 ms, RSS 2,673 MB, 0.5 cores | p99 above the 50 ms bar; not the owner pack |
| tracker_delta kernel microbench | [49916721562](https://github.com/iZentric/horasio/actions/runs/49916721562) | Rust 69,053 ns/tick vs Java 297,565 ns/tick (4.31x) | microbench, not a server result |

- Not measured: the owner pack with an unchanged Forge client over 24 h, 2x players, Rust in the live tick path. Earlier joins with the core loaded: 0 (core now out of the server set).
- Not shown: any server-level gain against Paper or Fabric. The 4.31x is a kernel result only.
- Percent to playable with the owner set: the join path is measured (45/45); the 2x and 24 h targets are 0% measured.

## Matched vanilla control for the owner set — 45 bots (2026-12-21)

- Run [50900691171](https://github.com/Game-Nation/horasio/actions/runs/50900691171): owner-mods with mods_mode=none (vanilla Forge + plugins), 45 bots, staggered 500 ms, heap 2 GB, hold 120 s.
- Result: joined 45, still_connected 45, peak_held 45, dropped_during_hold 0.
- Tick, CPU and GC for this run are NOT recorded here: the annotations were empty, so they are not compared. The owner-set run 50679115741 has tick mean 6.484 ms, max GC 56.8 ms, but that is a different run and is not a matched pair.
- Conclusion limited to joins: the owner mod set does not reduce the join count at 45 bots. No performance difference is claimed.

## Matched pair: owner set vs vanilla control, 45 bots (2026-12-21, numbers from annotations)

| Arm | Run | Tick mean (ms) | CPU (one core) | RSS (KiB) | Max GC pause (ms) | GC pauses | Joined / dropped |
| --- | --- | --- | --- | --- | --- | --- | --- |
| owner set (minus-conn default) | [50679115741](https://github.com/iZentric/horasio/actions/runs/50679115741) | 6.484 | 57% | 2,346,532 | 56.8 | 40 | 45 / 0 |
| vanilla control (mods_mode=none) | [50900691171](https://github.com/Game-Nation/horasio/actions/runs/50900691171) | 6.95 / 6.88 / 6.14 (t=30/60/90 s) | 57% | 2,234,984 | 62.3 | 85 | 45 / 0 |

- Tick mean and CPU: equal within run-to-run noise. RSS: owner set +111,548 KiB (about +5%). Max GC pause: 56.8 vs 62.3 ms, inside the noise seen before.
- Windows differ (120 s hold in the owner-set run, 144 s window in the control). Treat as one pair, not a precise A/B. No gain is claimed for any arm; tick p99 and the 24 h run are still not measured.

## Replicates, owner set vs vanilla control, 45 bots (2026-12-21) — NEGATIVE for the owner set

| Arm | Run | Joined | Held at end | Dropped | Tick mean t30/t60/t90 (ms) | Max GC (ms) | RSS (KiB) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| owner set | [50679115741](https://github.com/iZentric/horasio/actions/runs/50679115741) | 45 | 45 | 0 | 6.48 mean | 56.8 | 2,346,532 |
| owner set | [50902117369](https://github.com/Game-Nation/horasio/actions/runs/50902117369) | 45 | 0 | 45 (keepAliveError) | 8.62 / 5.00 / 0.71 | 73.9 | 2,431,780 |
| owner set | [50902135985](https://github.com/Game-Nation/horasio/actions/runs/50902135985) | 45 | 0 | 45 (keepAliveError) | 5.75 / 2.80 / 0.48 | 68.3 | 2,276,440 |
| control | [50900691171](https://github.com/Game-Nation/horasio/actions/runs/50900691171) | 45 | 45 | 0 | 6.95 / 6.88 / 6.14 | 62.3 | 2,234,984 |
| control | [50902082110](https://github.com/Game-Nation/horasio/actions/runs/50902082110) | 45 | 45 | 0 | 7.89 / 8.42 / 9.51 | 51.2 | 2,208,576 |
| control | [50902100169](https://github.com/Game-Nation/horasio/actions/runs/50902100169) | 45 | 45 | 0 | 7.19 / 7.12 / 7.02 | 45.7 | 2,175,436 |

- Owner set held 45/45 in 1 of 3 runs. Control held 45/45 in 3 of 3 runs.
- Tick means in the failed owner runs fall toward 0 as bots drop, so they are not a steady-state tick figure.
- The owner set uses about 5–10% more RSS than control in these runs. Cause of the keepalive drops not isolated. No gain claimed.

## CORRECTION 2026-12-21 — the failed "owner set" replicates were the full 20-jar set

- Runs 50902117369 and 50902135985 used mods_mode=owner (all 20 jars, connectivity included). They are NOT the minus-conn baseline. The earlier table row labelled "owner set" for them was wrong.
- Their server stall detector reported 0 lines, max 0 ms behind: no server stall. The drops were keepAlive timeouts (45/45 both runs).
- Correct baseline arm mods_mode=minus-conn (19 jars): held 45/45 in 3 of 3 runs: [50679115741](https://github.com/iZentric/horasio/actions/runs/50679115741), [50903361760](https://github.com/Game-Nation/horasio/actions/runs/50903361760) (tick 6.78/7.71/7.01 ms, CPU 73%, RSS 2,428,428 KiB, max GC 78.2 ms), [50903378458](https://github.com/Game-Nation/horasio/actions/runs/50903378458) (tick 6.87/6.19/6.35 ms, CPU 50%, RSS 2,336,256 KiB, max GC 67.4 ms).
- Vanilla control held 45/45 in 3 of 3 runs.
- Finding: the connectivity jar (the one removed on 2026-12-17) is the one associated with keepAlive drops at 45 bots, in 2 of 2 runs. Single arm pair, not a root-cause proof. No gain claimed.

## Bisect by dependency group, 45 bots (2026-12-21) — connectivity remains the common factor

- minus-emote [50906394476], minus-road [50906411333], minus-supp [50906428178]: each dropped 45/45 with keepAliveError. These arms still contain connectivity, so removing one group does not fix the drops.
- minus-cgm [50906376800]: FAILED at the boot step. Not a load result; removing that group breaks boot.
- The 19-jar minus-conn arm, which removes connectivity, held 45/45 in 3 of 3 runs (see the earlier correction above).
- No gain claimed for any arm.

## Removing one more group on top of the connectivity-free baseline, 45 bots (2026-12-21) — no clear gain

| Arm | Run | Held | Tick t30/t60/t90 (ms) | CPU | RSS (KiB) | Max GC (ms) |
| --- | --- | --- | --- | --- | --- | --- |
| minus-conn (baseline, 3 runs) | 50679115741, 50903361760, 50903378458 | 45/45 each | 6.2–7.7 mean | 50–73% | 2.34–2.43 M | 67–78 |
| minus-conn-emote | [50908479970](https://github.com/Game-Nation/horasio/actions/runs/50908479970) | 45/45 | 6.48 / 5.98 / 5.17 | 46% | 2,457,476 | 91.5 |
| minus-conn-road | [50908497011](https://github.com/Game-Nation/horasio/actions/runs/50908497011) | 45/45 | 6.99 / 6.80 / 7.30 | 67% | 2,297,564 | 79.5 |
| minus-conn-supp | [50908514302](https://github.com/Game-Nation/horasio/actions/runs/50908514302) | 45/45 | 8.39 / 7.90 / 6.99 | 83% | 2,401,272 | 56.1 |

- All three held 45/45, so none of these groups causes keepAlive drops once connectivity is out.
- Tick and RSS sit inside the baseline spread. No arm is clearly better, so no further mod is removed on performance grounds. No gain claimed.

## Scale point: minus-conn at 60 bots (2026-12-21)

- Run [50909639297]: joined 60, held 60, dropped 0.
- Tick mean 18.49 / 13.09 / 13.04 ms at t=30/60/90 s (tps 20.0); CPU 103% of one core; RSS 2,454,264 KiB; max GC 79.9 ms.
- Compared with about 7 ms at 45 bots on the same arm, tick roughly doubles from 45 to 60 bots. Single run; the 2x-players target is far from this point.
- No gain claimed.

## Replicate of the 60-bot point (2026-12-21)

- [50910782994]: joined 60, held 60, dropped 0; tick 12.18 / 8.86 / 8.84 ms (t=30/60/90 s); CPU 78%; RSS 2,244,328 KiB; max GC 63.9 ms.
- Pair with [50909639297] (tick 18.49 / 13.09 / 13.04 ms, CPU 103%, RSS 2,454,264 KiB, max GC 79.9 ms): tick and CPU differ by about 30% between identical runs. The earlier "tick doubles from 45 to 60 bots" reading is NOT confirmed; the 60-bot tick is noisy. No gain claimed.

## Scale point: minus-conn at 90 bots (2026-12-21) — about 2x the 45-bot point

- Run [50911972249]: joined 90, held 90, dropped 0.
- Tick mean 16.06 / 13.07 / 11.95 ms at t=30/60/90 s (tps 20.0); CPU 108% of one core; RSS 2,346,872 KiB; max GC 85.9 ms.
- Single run, no p99 in the readout. Tick mean stays under 20 ms in this window; this is a capacity point, not the 24 h test. No gain claimed.

## Replicate of the 90-bot point (2026-12-21)

- [50913184983]: joined 90, held 90, dropped 0; tick 11.76 / 10.97 / 10.43 ms; CPU 73%; RSS 2,336,240 KiB; max GC 86.0 ms.
- Pair with [50911972249]: held 90/90 both; tick at t=90 within 1.5 ms; CPU differs by 35 points run to run.
- Still no p99 in the readout; 24 h not run. No gain claimed.

## First tick p99 for the connectivity-free set at 90 bots (2026-12-21)

- Run [50914407816] (after the probe build fix in e88b5d4a): joined 90, held 90, dropped 0.
- Tick windows of 600 ticks (30 s): p99 107.65 / 43.79 / 16.45 / 16.86 / 19.07 ms; p50 8.1–10.2 ms; max 262.9 / 70.6 / 53.7 / 45.4 / 45.4 ms.
- Window 1 includes the join burst and is above 50 ms. Steady windows 2–5 are 16–44 ms p99, under the 50 ms bar in this run. One run, no replicate. 24 h not run. No gain claimed.

## Soak, minus-conn at 90 bots, 26 minutes (2026-12-27)

- Run [52116025600]: joined 90, held 90, dropped 0 over 1500 s.
- 52 windows of 30 s (600 ticks each): p99 mean 27.4 ms, steady mean 24.7 ms (join window excluded), 50 of 52 windows under 50 ms; worst window 166.4 ms at join; one single-tick max of 668.6 ms.
- p50 mean 14.1 ms; CPU 67% of one core; RSS 2,405,208 KiB; GC 155 pauses, max 134.6 ms, share 0.096%.
- This is 26 minutes of a 24-hour target: 24 h stability is NOT established. No gain claimed.
