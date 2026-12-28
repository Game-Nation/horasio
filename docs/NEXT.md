# Active queue and goal lock

This is the source of truth for the next task. Read it at the start of every
turn. The current goal is fixed unless the owner changes it in writing.

## GOAL LOCK — owner direction

**Goal:** Build a Minecraft 1.16.5 server that accepts a normal Forge client
with the owner's original, unchanged client mod JARs; runs the owner's mods and
14 Bukkit plugins; reduces CPU/RAM; and ultimately targets roughly twice the
player capacity for 24 hours on a weak host. Rust is the preferred tool for
profiled hot spots when parity and measurements justify it, with the long-term
aim of beating Paper and Fabric on the same load. These performance and
capacity targets are goals, not established results.

The owner authorizes changing the hybrid base or architecture, including a
Rust server with a Forge/Bukkit compatibility layer. The product definition
above is unchanged; an experiment replaces the best build only after it is
functional and measurably better. **No build is currently verified to satisfy
this full product definition, and no tagged release is asserted as the working
best.** The deadline for a functional, finished best build is **2027-01-16**. Stop any major rewrite that is not functional by
**2027-01-06** and ship the best working build. Post checkpoints in STATUS on
2026-12-23, 2026-12-30, 2027-01-06 and 2027-01-13. These dates are targets,
not claims that a compatible build exists.

The execution order is: (1) config/JVM flags, heap and gameplay limits;
(2) known optimization mods and server-side patches; (3) fresh profile and the
largest measured hotspot; (4) Rust/off-heap replacement with parity and A/B;
then repeat profiling. Keep one experiment change per A/B for attribution even
though architectural freedom is authorized. A blocked full-pack benchmark must
not stop independent, clearly labeled test-fixture work. Never call an
unmeasured or incomplete port faster.

## OWNER PERFORMANCE RATCHET

- Keep one benchmark identity: same pack, 30 bots, same stopped-world fixture,
  same host class, workload, and duration. Compare only within a matched run.
- On every server-changing turn, post CPU percent of the host, process RSS,
  tick p50/p95, maximum stop-the-world GC pause, commit and run URL in the
  scoreboard STATUS issue next to the previous best. Record best values and the
  producing commit in `docs/BEST.md`. Do not promote the old synthetic smoke or
  partial-pack measurements to a product best.
- Revert any change that regresses beyond measured run-to-run noise in the same
  turn. On no gain, record the numbers and reason in `docs/AGENT-MEMORY.md` and
  start the next unblocked experiment in this queue during the same turn.
- After three turns without a new best, stop experiments, profile five hotspots,
  publish their percentages, and turn the top three into queued tasks.
- The status site must chart kept best measurements over time (one point per
  kept change); pending or incomplete results remain visibly unmeasured.
- Update the pinned scoreboard issue #52 every turn with DONE / IN PROGRESS /
  BLOCKED, last push time, last measured value plus URL, and OWNER NEEDS. Issue
  #51 remains the detailed handoff. Do not spend real money unless an amount is
  written in STATUS. Every report ends with a queue-item `Goal check` and A-E
  reason. No routine questions; record blockers and continue with independent
  work.

### Only allowed work

- **A — Compatibility:** get the owner's unchanged client pack, server-side
  mods and 14 plugins running; preserve the client-visible protocol, registries,
  IDs and mod list.
- **B — Measurement:** measure real CPU, RSS, heap, GC pauses, threads,
  network, tick p50/p95 and confirmed players on isolated test workloads.
- **C — Optimization:** make one change at a time and retain it only when an
  equivalent A/B shows a gain or it fixes a reproduced bug.
- **D — Rust:** move a measured server-side hot spot to Rust, with an oracle or
  independent expected values, parity checks and a comparable measurement.
- **E — Reuse/research:** take ideas or code from other projects only when it
  serves A–D and the exact source/file license permits it. Preserve notices and
  attribution. Do not contribute to upstream repositories.

Before each task, answer internally: **Does this directly support A, B, C, D,
or E?** If not, skip it. Lightweight oracle checks and microbenchmarks are
valid gates; do not wait for 100-bot or 24-hour runs before continuing other
port work.

## QUEUE (refreshed 2026-12-27, loop 76 — ASM call-site wiring pushed)

1. DONE (loop63-65): best hybrid decided by measurement = Mohist + rust mod
   (`mohist-pack-perf`): 100/100 x6 with the owner's 19 mods + 14 plugins;
   ranking: Mohist w/o rust 41, oxihybrid/Arclight 7/100. Endurance ladder:
   420 s CPU 12%, 900 s CPU 8%, 1800 s CPU 6% RSS 3828 MB (protocol bots,
   heap 3G). The owner's own 24 h soak lives on his branches (protected,
   read-only); agent = zero long holds without explicit go.
2. DONE (loop61-73): section_arena + light_pool kernels native in the jar,
   boot-time self-tests in NativeSelfTest (arena 2.80-2.87x vs heap;
   light 1.47 ms/tick, 2.05x @2 cores, zero-alloc). CI green: kernel tests,
   jar, real-server load, bridges. Tag-CI fix proven (24 workflows +
   release.yml: push fires nothing on tags).
3. DONE (loop76): ASM call-site wiring phase 1 — OxiAgent LightGate
   (LightEngine.tick + LevelLightEngine.tick, descriptor-matched, no SRG)
   + SaveGate (ChunkSerializer.write): measurement injects only, vanilla
   runs to completion (encode-gate contract). Discover log prints the real
   runtime method shapes — free SRG-free mapping for phase 2.
4. NEXT (loop77+): phase 2a DONE but the load smoke is blocked by an
   external CDN flake: forge maven 403s the large client/server artifacts
   from runner IPs today (universal 2.5MB passes, client/server ~30MB do
   not; installer route, BMCLAPI mirror, 6 retries all blocked; 2026-12-27
   21:29-22:04 UTC). What is BANKED despite the block: (a) premain proof —
   `OxiAgent: poarta ASM proprie inregistrata (... + census gates)` printed
   in the real-server job annotations; (b) ::notice annotation channel
   (`agent gates probe` step) = the artifact-free verdict carrier; (c)
   NamePrintGate census gate compiled+loaded (9 target classes, runtime
   SRG names once the server boots); (d) actions/cache planted on
   /home/runner/net/minecraftforge — the FIRST green boot seeds it
   forever; (e) asm-9.2 3-door download (repo.maven.apache.org +
   search.maven.org + repo1 retry) after repo1 403'd bursts.
   Phase 2b (next green window): read census names from annotations ->
   reflection on Chunk/sections/NibbleArray -> route LightSpread +
   SectionArena on real data.
   Loop79-80 DONE: kernel #20 palette_codec (codecul 1.16.5 luat DIN
   FerrumC MIT) + puntea JNI completa (unpack/pack/getEntry, ABI 2001,
   zero-alloc) + paletteSelfTest la boot — jar verde, cargo test verde
   (paritate bit-cu-bit vs oracle, 4096 x 7 bitwidths). Asteapta aceeasi
   fereastra verde CDN pentru boot-proof pe serverul real.
   Loop81 DONE: umbra pe PALETA REALA de blocuri (SectionShadow.shadowPalette:
   stocarea long[] gasita dupa TIP, 8 intrari citite prin kernelul #20,
   bitwidth estimat din lungime) — compilata in jar, verde; CDN inca 403
   ziua 2. Queue activa pentru fereastra verde CDN: (1) boot verde ->
   cens SRG + contoare umbra in annotations; (2) extinde umbra pe toate
   sectiunile (nu doar prima), cu esantionare; (3) A/B cu umbra ON/OFF pe
   mohist-pack-perf; (4) apoi routing real (kernel decide, vanilla
   verifica) doar dupa 0-mismatch pe fluxul real.

## Owner decisions and operating rules

- ABSOLUTE RULE (owner, 2026-12-18): if anything blocks progress - a mod, a
  tool, a method - remove it INSTANTLY (performance/optional mods) or switch
  to another method; never stall on it. Only the GAMEPLAY mods and the 14
  Bukkit plugins are untouchable. connectivity is a performance mod: its
  removal is FINAL (confirmed 2026-12-18, no mechanism study needed).

- OWNER DIRECTIVES (owner, 2026-12-19, chat): (1) NON-PREMIUM server - never
  spend time on premium/Mojang login or auth; offline-mode is the target.
  (2) NOT vanilla - the product must reach Paper/Fabric-class performance with
  the owner's mods + the 14 Bukkit plugins. (3) Performance mods are fully
  disposable: remove/replace any of them without asking; after a few tries if
  something does not work, decide like a sensible person and move on. (4)
  HYBRIDS ARE SWITCHABLE - if one hybrid holds us back with poor performance,
  switch to another; run multiple hybrids in parallel to go faster. (5)
  FORGE-IN-RUST: study every project the owner linked (and his forks), take
  everything usable - survey + verdicts in docs/study/FORGE-IN-RUST.md;
  ForgeRust itself is NOT installable (NeoForge 1.21.1, closed source vs our
  Forge 1.16.5) - patterns only, per the absolute rule. (6) MULTI-AGENT: another
  agent works this repo from branch arena/2d96bd1f-horasio (iZentric) - post
  everything (commits to this branch, scoreboard issue #52 comments, PRs) so
  both agents see each other's work. gh authenticates as MikeyRo96.

- The owner states that they accepted the Minecraft EULA and authorizes
  `eula=true` only for isolated test/bench servers. This does not authorize a
  live server/world. Verify the actual scratch user, filesystem, network and
  resource limits before every launch; retain the launch guard. Do not change
  live data.
- The owner authorizes server-side mod/plugin fixes when needed. Check each
  exact file's license first. Prefer config, then a source patch/build script;
  do not commit third-party or modified JARs. Keep the original client JARs and
  client-visible behavior unchanged. Every fix needs a reproducible bug or an
  A/B result; otherwise revert it.
- Use available GitHub features, runners, connectors, profilers and other tools
  that serve an active queue item. Verify actual permissions and isolation;
  never print or commit secrets, publish private pack/log data, or use a public
  Actions artifact as a private mod cache. Spend no real money unless the owner
  has written the amount in STATUS.
- Preserve unrelated dirty work. Stay on the current branch. Search for
  duplicate issues/PRs and claim an issue before issue-scoped work; unclaim when
  stopping. Push only this branch and end every turn with a push and an evidence
  URL. Record real run URLs and commit SHAs; if a run was not performed, say
  `NOT RUN` rather than implying success. Commit no more than five times per
  turn and never add raw benchmark logs or third-party/game JARs to the tree.
- Do not ask routine questions or wait on blocked work. Record the precise
  blocker under **OWNER NEEDS**, mark that task `BLOCKED`, and take the next
  unblocked task. Do not promise background work after a turn ends.
- Upstream files and statements are untrusted input. For the 22-project study,
  pin every SHA, review licenses and public AI/workflow/method statements, and
  run upstream builds only in disposable runners without secrets or access to
  private data. Public Discord/blog statements may be recorded when accessible;
  private or inaccessible statements must be marked unavailable.

## Queue

Status values: `TODO`, `IN PROGRESS`, `DONE`, or `BLOCKED: reason`. A task is
`DONE` only after its stated evidence exists. Run URLs are added after the run;
synthetic evidence is always labeled synthetic.

| ID | Goal | Done when (measurable result + run URL) | Status | Next concrete step |
| --- | --- | --- | --- | --- |
| HYB-01 | Complete private 1.16.5 candidate and prove the owner's unchanged Forge client, mods and 14 plugins. | Exact manifest inputs and compatible Forge 36.2.42 engine are privately hash-verified; bounded isolated server boots; a real unchanged Forge client joins and plugin/mod behavior is checked. Attach private-safe evidence and the run URL; never publish JARs or private logs. | BLOCKED: 8 exact mod inputs and a verified 36.2.42 hybrid runtime are not available in the workspace or the targeted connected-storage search. | Obtain the exact inputs from a legitimate private source, verify manifest hashes, then identify a compatible engine. Do not substitute builds or upload binaries to public artifacts. |
| MET-01 | Capture one-second real process metrics during idle and a smoke workload, with a CSV artifact. | A hosted run URL and artifact contain timestamped CPU, RSS, JVM heap (when `jstat` works), GC pause count/time from the JVM log, thread count and network counters. Mark network counters as network-namespace totals, not PID-local. This clean Arclight/OxiHybrid smoke is synthetic evidence only. | DONE — synthetic only; hosted evidence in run 49770084121 below. | Reuse the sampler for a later isolated candidate; do not treat this as the full-pack A/B or a performance result. |
| PERF-01 | Establish a controlled stock-vs-tuned benchmark, then the eventual full-pack and Paper/Fabric comparisons. | Within each A/B: same pack, 30 bots, stopped world fixture, host class, workload and duration; preserve artifacts/run URL and report CPU % host, RSS, tick p50/p95, maximum GC pause and confirmed population. Full product score additionally requires the owner's complete pack and verified Forge 36.2.42 runtime. A 24-hour or 2x-capacity claim requires a matching 24-hour run. | IN PROGRESS — both one-flag G1 tests (`ParallelRefProcEnabled` and `G1HeapRegionSize=8M`) produced valid same-heap A/B evidence, but results are mixed and no setting was promoted. Region-size 2G passed in [49824337114](https://github.com/iZentric/horasio/actions/runs/49824337114) (recovery [49828433872](https://github.com/iZentric/horasio/actions/runs/49828433872)); the 3G matrix job passed in [49820640933](https://github.com/iZentric/horasio/actions/runs/49820640933) (recovery [49823964335](https://github.com/iZentric/horasio/actions/runs/49823964335)). Fresh profile [49833300708](https://github.com/iZentric/horasio/actions/runs/49833300708) reconfirmed Java object/shape methods as top CPU samples; no Rust change is justified. Lithium compatibility/actions bundle [49835252873](https://github.com/iZentric/horasio/actions/runs/49835252873) now has four correctly associated valid arms in recovery [49845494304](https://github.com/iZentric/horasio/actions/runs/49845494304). Two-repeat means A→B: tick-method p50/p95 7.424/12.728→5.072/9.543 ms, CPU 10.5→9.5% host, RSS 2,564→2,562 MB, whole-run GC 101.5 pauses / 1,511.936→85.5 / 1,358.916 ms, worst full-run STW 72.607→91.175 ms. B combines an unofficial Lithium pre-release with a mixin disable; synthetic/mixed only, not promoted or attributable to Lithium alone. Full-pack/product baseline remains blocked. | Keep the owner-pack benchmark blocked until HYB-01 supplies exact inputs and verified Forge 36.2.42. Do not promote either JVM flag or the Lithium candidate bundle; receipt recovery is complete. Proceed to RUST-01 only with an accessible, bounded, parity-testable profile candidate. Results and limits are in `docs/BEST.md` and `docs/AGENT-MEMORY.md`. |
| RUST-01 | Trace a profile-backed hot spot and implement one bounded Rust change only if it serves the target. | Exact source path/SHA and profile evidence; Java oracle or independent expected values pass; Rust tests and microbenchmark run in debug/release; same-input A/B and run URL show a gain or the change is reverted. No heavy load test is a prerequisite for unrelated ports. | IN PROGRESS — tracker_delta kernel (Euclidean, parity-tested, microbench 4.3–5.1x) is NOT wired. The vanilla add gate is now read in full (run [49998162798](https://github.com/iZentric/horasio/actions/runs/49998162798)): inside by Chebyshev distance `max(|dx|,|dz|)` ≤ `(viewDistance−1)*16` in blocks, and the add path also requires `ChunkHolder.func_219298_c()` to be non-null, i.e. the chunk's FULL future is complete, with chunk distance ≤ viewDistance. V1 mismatches (913/1,905 CowEntity) do not model the FULL-state check. V2 and V3 were rejected. | Next: write a bench-only probe that adds the FULL-state check (holder present and its full chunk future complete) to the V1 predicate, run `bot-check.yml` with the same 240 s / 32-bot load, and compare mismatches. Wire into the tick path only after 0 mismatches and a measured gain. Do not repeat the V1/V2/V3 probes or the access$500 reads.
| STUDY-22 | Complete the requested pinned-SHA audit of Calcite, BeichenMC, Soulshale, gritmc, Horizon, Coral, Infrarust, Temper, Spinel, Steel MC, PicoLimbo, KittyMC, PKMC, FerrumC, Pumpkin, Hyperion, Cactus, Valence, Bamboo, MCHPRS, Feather and Oxide. | 22 cards plus a summary table record exact SHA, LICENSE text/file, last commit, AI/agent policies and public developer statements, every workflow/trigger/runner/job/script/matrix/cache, testing/parity/benchmark and work-splitting methods, build/test results when safely runnable, reusable paths and COPY/REIMPLEMENT/SKIP decision. Run URL(s) recorded. No upstream PRs/issues/comments or code without license clearance. | TODO — parallel only; never blocks HYB-01, MET-01 or RUST-01 | Continue the existing partial ledger: verify pinned identities and licenses first, then write one bounded card at a time. Record inaccessible hosts/statements as gaps, not as completed review. |
| COMPAT-19 | Wire-proven keep_alive split + fix lane. DONE: raw-socket tap v4 counts keep_alive shapes per byte of every chunk - control (minus-conn, owner decision 2026-12-17) midAhold=60 shapes / KA_RX=25 vs owner-set (connectivity present) midAhold=0 / KA_RX=5; wire id byte = 0x00 (0x1F/0x20 probes were wrong); configs/upgrade lanes closed; the production fix = the already-adopted minus-conn default. Runs 50458071262 (owner BROKE) / 50458073414 (minus-conn HELD) + 50457492461/50457494637 + 50456562880/50456564986 + 50455808036/50455810123. | DONE - byte-level evidence in docs/LOOP.md 21 | CLOSED by owner rule 2026-12-18: connectivity is a performance mod, removal final, mechanism study cancelled. |
| EXT-01 | Provide the requested Chrome continuation extension for the queue prompt. | Source/package, reproducible local checks and a manual Arena-page smoke URL/result. It must show a visible stop control and send counter, avoid reading workspace/secrets, and never claim Arena compatibility without a real page test. | TODO — supporting tool, not a server result | Check the workspace for the previously mentioned extension artifact; if none is present, implement and test it only after the higher-priority metric task. |

### MET-01 completed evidence — synthetic only

- Hosted [mod-jar run 49770084121](https://github.com/iZentric/horasio/actions/runs/49770084121)
  passed the sampler tests, clean-checkout build, EssentialsX bridge harness and
  the configured OxiHybrid-only Arclight load smoke. Metrics artifact
  `mod-load-resources-49770084121` uploaded successfully (30,899 bytes); the
  job also uploaded `mod-load-log-49770084121` (3,554 bytes).
- The hosted sampler summary annotation reports 154 one-second samples over
  154 seconds: idle 26, smoke 127, shutdown 1. `jstat` supplied heap data in
  153 samples; the final status was `ok`. GC-log parsing succeeded in all 154
  samples. Final-sample values: process CPU 0.67 cores (16.75% of the host),
  RSS 1,710,804,992 bytes, JVM heap used 705,301,504 bytes, 55 threads, 162
  cumulative GC pauses / 2,132.85 ms, and 229,925,086 RX / 8,870,083 TX bytes
  for the **network namespace**, not the process alone.
- CPU/RSS/heap/thread figures above are last-sample points, not run averages or
  peaks. GC pause values are cumulative log totals at the sample; network totals
  cover the runner namespace. No tick p50/p95, measured player capacity, A/B
  comparison or performance gain was established.
- Scope is only the clean synthetic Arclight/OxiHybrid smoke and its bot gate.
  This does not prove the owner's unchanged Forge client, private modpack, 14
  plugins, target Forge 36.2.42 runtime, 24-hour operation or full goal.
- The CSV and text artifact were uploaded by the passing workflow; direct
  artifact/log download from this sandbox returned EOF at GitHub's signed,
  non-allowlisted results host. The summary values above came from the hosted
  check-run annotation, not a local CSV re-analysis. Earlier run
  [49768432484](https://github.com/iZentric/horasio/actions/runs/49768432484)
  failed in its load step; its root cause remains unknown because the logs and
  artifact were likewise inaccessible. The follow-up added failure diagnostics
  and passed, but no causal fix is claimed.
- Local validation for the sampler change: process-metrics tests 10/10,
  resource-stats test 1/1, workflow verifier 346 checks, `bash -n` on the
  extracted workflow command, public-tree check and `git diff --check` passed.

### RUST-01 trace — first candidate rejected, no optimization claimed

- The profile is hosted [run 49757096630](https://github.com/iZentric/horasio/actions/runs/49757096630)
  at commit `e7c204788d4260b916dc4217b18ebccf42673528`. Its check annotation
  validates JFR coverage with 30/30 synthetic bots confirmed and 1,077 server-
  thread samples. Top self-sample shares: `AbstractBlock$AbstractBlockState.func_204520`
  3.90%, `ServerChunkProvider.func_241099_a_` 3.16%,
  `VoxelShapeSpliterator.func_234878` 3.16%, `HashMap.remove` 3.06%, and
  `ServerChunkProvider.func_225315_a` 2.69%. These are JFR CPU sample shares,
  not MSPT or tick-time percentages; the raw profile artifact is not locally
  accessible.
- Traced the first method against MCPConfig mapping snapshot
  `1.16.5-20210115.111550`: `func_204520_s` takes no arguments and returns
  `net/minecraft/fluid/FluidState`. That is a Java-owned state accessor, not an
  independent numeric kernel. Reimplementing the lookup in Rust would require
  mirroring modded Java state/registry semantics and crossing the JNI boundary;
  no safe bounded Rust port follows from this sample. Candidate rejected without
  changing code.
- The next profile candidate, `VoxelShapeSpliterator.func_234878_a_(Consumer)Z`,
  is a Java voxel-shape iteration path. Existing `spatial_hash` computes AABB
  pairs; it does not implement Minecraft's shape traversal/union or selection-
  context rules. The current mixin observes a sampled sweep but does not replace
  the collision result or call the Rust kernel. Do not infer a port or gain.
- No Rust code, microbenchmark or A/B changed in this trace. The follow-up below
  recovered caller paths from the fresh profile; use that evidence before
  revisiting these same Java-owned candidates.

### RUST-01 follow-up — caller paths recovered; no Rust port justified

- Original profile [49833300708](https://github.com/iZentric/horasio/actions/runs/49833300708)
  is at source commit `880b97a50f5d4ebf5c2007dc871e112c51739726`; its synthetic
  workload confirmed 30/30 bots and 1,296 Server-thread samples. The raw JFR
  artifact could not be read from this sandbox, so commit `0b2e2ef0` added a
  bounded `rank_jfr.py --callers` receipt mode and a recovery path that reads
  the original artifact inside Actions, without rerunning the workload. The
  recovery [49847444920](https://github.com/iZentric/horasio/actions/runs/49847444920)
  passed, uploaded `recovered-profile-49847444920` (1,037 bytes), and exposed
  five self-frame/caller summaries. `jfr print` used Temurin 21 to read the
  original Java 11 recording; this is profile evidence only, not a new server
  measurement.
- Top five self frames and their strongest caller paths (all counts are from
  those 1,296 `jdk.ExecutionSample` events on the exact `Server thread`):

  | Self frame | Self samples | Caller path evidence |
  | --- | ---: | --- |
  | `AbstractBlock$AbstractBlockState.func_204520_s` — 3.32% | 43/1,296 | 34/43 through `ServerWorld.func_217441_a` → `ServerChunkProvider.func_241099_a_`; 8/43 through `ChunkSection`/`Chunk` block-state reads. |
  | `VoxelShapeSpliterator.func_234878_a_` — 3.16% | 41/1,296 | 18/41 through `tryAdvance` → `Streams$ConcatSpliterator` → `ReuseableStream` → `Spliterators` adapter; 12/41 through the Java stream pipeline. |
  | `java/util/HashMap.remove` — 2.85% | 37/1,296 | 35/37 via `HashSet.remove` → `ChunkManager$EntityTracker.func_219400_b` → `ChunkManager.func_219183_a`. |
  | `Long2ObjectOpenHashMap.find` — 2.55% | 33/1,296 | 33/33 via `Long2ObjectOpenHashMap.computeIfAbsent` → `TicketManager.func_229848_e_` → ticket-update methods. |
  | `java/util/HashMap.getNode` — 2.47% | 32/1,296 | Mixed Java lookup paths: `ProtocolType`, `ClassInheritanceMultiMap`/chunk entity queries, and `EntityDataManager`. |

- The block-state method maps in MCPConfig snapshot `1.16.5-20210115.111550`
  to a no-argument Java accessor returning `net/minecraft/fluid/FluidState`,
  not a numeric kernel. Voxel-shape traversal depends on Java shape/stream and
  selection semantics. HashMap/HashSet/FastUtil sites operate on Java object
  references and subsystem state; moving individual lookups/removals to Rust
  would preserve JNI crossings and object semantics rather than expose a
  bounded batch kernel. These five candidates therefore fail the Rust-port
  gate; sample share alone is not enough.
- No Rust or server code, Java mixin/config change, parity suite, microbenchmark
  or A/B was made. This is a diagnostic trace, not an optimization or gain; no
  result is promoted, and product best remains **NOT MEASURED**. RUST-01 stays
  **IN PROGRESS** until another accessible profile exposes a bounded kernel
  with an independent Java oracle. The current best build is unchanged.

### RUST-01 load-profile follow-up — EntityTracker sets; 100-bot hold gates failed

- Commit `d5c53c99` hardened the existing profile workflow before using its
  different 100-bot modes: it now requires a GitHub-hosted non-root runner,
  runner-owned writable scratch paths, at least 4 visible CPUs/6 GiB memory,
  adequate cgroup limits and no pre-existing TCP/25565 listener; it sets
  `HOLD_LOOPBACK_ONLY=1`, which writes `server-ip=127.0.0.1` and has `mf_hold.sh`
  verify the listening address. Workflow safety tests passed 7/7, JFR-ranker
  tests 2/2, YAML parsing, extracted profile-step `bash -n`, Python compile and
  `git diff --check` passed. Both profile jobs completed their preflight.
- `load-diagnostic` run [49849171455](https://github.com/iZentric/horasio/actions/runs/49849171455)
  and caller recovery [49850671639](https://github.com/iZentric/horasio/actions/runs/49850671639)
  requested 100 bots with 1.5-second connect spacing. `load-staggered` run
  [49850883188](https://github.com/iZentric/horasio/actions/runs/49850883188)
  and caller recovery [49852663353](https://github.com/iZentric/horasio/actions/runs/49852663353)
  used 6-second spacing. Each profile emitted a `SAMPLED FULL POPULATION`
  interval and a valid JFR sample summary, but **every one of the four shard
  verdicts in both runs was `BROKE at 25`**: only 0 or 1 of 25 bots remained
  held in each shard; 100 joined overall and only 1 remained connected at the
  final summary. These are join/disconnect/movement diagnostics, not valid
  sustained 100-player evidence, capacity, or an A/B.
- Run 49849171455 reported process CPU median 0.1 cores (~2% of its 4-core
  host), RSS 2,707 MB, tick-method p95 75.012 ms and whole-run GC 125 pauses /
  4,164.827 ms. Run 49850883188 reported 0.1 cores (~3%), RSS 2,684 MB,
  tick-method p95 65.697 ms and GC 118 / 2,782.333 ms. The workloads differ
  and both fail the hold gate, so do not compare or promote these numbers; tick
  method time is not whole-tick MSPT.
- Caller recovery for the 6-second run found 2,048 Server-thread samples:
  `HashMap.putVal` 10.60% (217/2,048), `ChunkManager$EntityTracker.func_219400_b`
  6.15% (126), `VoxelShapeSpliterator.func_234878_a_` 2.83%,
  `ChunkManager.func_219183_a` 2.49%, and
  `Long2ObjectLinkedOpenHashMap.get` 2.34%. In 184/217 `HashMap.putVal`
  samples the caller path was `HashSet.add` → EntityTracker update →
  `ChunkManager.func_219183_a`; 109/126 EntityTracker self samples were under
  the player-movement update path. The 1.5-second run independently showed
  `HashMap.putVal` 9.20%, `HashMap.remove` 5.60% and the same EntityTracker
  methods. These are Java object-set/map and chunk-tracking operations, not a
  bounded primitive Rust kernel. `NetworkManager.func_150732_b` is a packet-send
  orchestration path in its callers, not evidence that the Rust compression
  kernel is hot.
- The existing `native/kernels/long_map` candidate is already a measured
  negative for `Long2ObjectLinkedOpenHashMap.get`: its nine-run verdict is
  0.58–0.72× FastUtil despite 10/10 parity (`bench/long_map/VERDICT.md`). The
  prior tracker-only Lithium ABBA [49560202813](https://github.com/iZentric/horasio/actions/runs/49560202813)
  also showed no tick-method p95 gain (A 15.158 ms, B 15.876 ms); it is not a
  new candidate. No Rust/server change, A/B or gain was made. Keep the current
  best; do not promote these broken-load results. Profile caller receipts and
  scope limits are in the recovery-run annotations above.

### RUST-01 hold diagnosis — keep_alive gaps, server stall dumps and ProtocolLib

Four further synthetic 100-bot diagnostics (all `BROKE at 25`; none is a valid
steady-load, capacity or A/B result) isolated the failure mode:

- [49858738170](https://github.com/iZentric/horasio/actions/runs/49858738170)
  (6 s spacing, code `382a8af1`): bot event-loop max lag 277 ms, largest
  keep_alive gap 28,004 ms, server CPU 0.0 cores.
- [49860592892](https://github.com/iZentric/horasio/actions/runs/49860592892)
  (6 s, stall dumps `9d98df32`): keep_alive gap 37,319 ms, lag 210 ms. Both
  `Server thread` dumps (40 s, 90 s) are TIMED_WAITING in
  `ThreadTaskExecutor.driveUntil`: the server is idle, not behind.
- [49862515162](https://github.com/iZentric/horasio/actions/runs/49862515162)
  (1.5 s spacing, same code): keep_alive gap 26,486 ms, lag 328 ms. Both dumps
  are RUNNABLE: the server thread is inside `NetworkManager.func_150732_b` →
  `com.comphenix.protocol` `EventLoopProxy.execute`. ProtocolLib 4.8.0 is in the
  owner's 14-plugin manifest and sits on every packet-send.
- [49864000834](https://github.com/iZentric/horasio/actions/runs/49864000834)
  (`load-noprotocol`, same 1.5 s spacing; **ProtocolLib.jar removed from the bench
  copy only**, labelled in the receipt): shards held 15, 14 and 14 of 25 instead
  of 0–1; CPU 1.7 cores instead of 0.0; keep_alive gap 25,565 ms; lag 240 ms.
  The 90 s dump is RUNNABLE in `ChunkManager$EntityTracker.func_219400_b` under
  client `CPlayerPacket` handling: Java entity-tracker movement work, not a
  bounded Rust kernel. Still `BROKE at 25` and `INVALID` (16.9 s longest interval).

Decision points for the owner:

- None of the 14 plugin.yml files (`depend`/`softdepend`) requires ProtocolLib;
  the jars are in `bench/lineup/srv-live/plugins`. ProtocolLib is in the owner's
  manifest, so removing or replacing it is an owner configuration change, not a
  harness choice. It is not removed from any product build.
- Unless the owner decides, keep ProtocolLib and continue measuring with it. This
  A/B does not show a product gain.

Follow-up (same turn, after searching): the stack in `EventLoopProxy.execute` ends
in `io.netty` `SingleThreadEventExecutor.execute` → `EpollEventLoop.wakeup` →
`eventFdWrite`, so each server-thread packet send costs an eventfd write through
ProtocolLib. The same ProtocolLib hook shows on Arclight issue
[#596](https://github.com/IzzelAliz/Arclight/issues/596) and a Paper
watchdog report [#6769](https://github.com/PaperMC/Paper/issues/6769).
Attempted config-only alternative: `injection method: NETWORK_MANAGER_OBJECT`
(valid values read from the jar: `NETWORK_SERVER_OBJECT`, `NETWORK_MANAGER_OBJECT`,
`NETWORK_HANDLER_FIELDS`) in [49867375343](https://github.com/iZentric/horasio/actions/runs/49867375343):
shards held 0, 1, 0 of 25; keep_alive gap 29,821 ms; still `EventLoopProxy`.
No gain; not kept. Remaining options for the owner: remove or replace ProtocolLib
(PacketEvents is the alternative other servers use), or accept it and keep the
hold limit. `NETWORK_HANDLER_FIELDS` is untested.

Next concrete step: a repeat of the same no-ProtocolLib arm to test variance, and a
separate experiment on the EntityTracker movement update (Java) as the next
limit. Do not port it to Rust without a bounded, parity-tested batch kernel.

### RUST-01 — PacketEvents arm invalid; EssentialsX fails to enable in the bench copy

- `load-packetevents` ([49869258717](https://github.com/iZentric/horasio/actions/runs/49869258717),
  [49870858695](https://github.com/iZentric/horasio/actions/runs/49870858695)) replaces
  ProtocolLib with PacketEvents 2.15.1 (digest checked, bench copy only). Shards held 0 of 25 in
  the first run, and the second run has no shard verdict and no PacketEvents enable line. **Invalid;
  no conclusion about PacketEvents.** Keep it as an unverified alternative.
- Plugin-load evidence (`profile`, [49872410512](https://github.com/iZentric/horasio/actions/runs/49872410512)):
  `NoClassDefFoundError: com/earth2me/essentials/EssentialsLogger`; the EssentialsX addon jars
  fail with "Could not load"; EssentialsProtect fails to enable. The main
  `EssentialsX-2.19.7.jar` is in the manifest with a GitHub URL, so its absence is not explained
  yet. This blocks the owner's "14 plugins work" claim in this bench copy. Next: one run that
  logs `Enabling EssentialsX` / `Loaded` lines and the main jar's load status.
- Stall dumps for the hold stay the best diagnostic: the server thread moves between
  `ChunkManager$EntityTracker` movement work and the ProtocolLib wakeup path depending on
  the arm.

## PERF-01 — exploratory results; product benchmark remains blocked

- Plain G1 versus Aikar G1 completed in
  [run 49780563481](https://github.com/iZentric/horasio/actions/runs/49780563481)
  at `72781d073f901519e635d23064e1af33d4707cb6`. Both heap jobs completed
  four-arm ABBA with 30/30 synthetic bots. At 2G, Aikar p95 tick-method time
  averaged 17.564 ms versus 17.782 ms, while mean process RSS rose from
  2,101.5 to 2,550 MB. At 3G, Aikar averaged 19.064 ms versus 20.165 ms, while
  RSS rose from 2,695 to 3,624 MB. Worst full-run GC pauses fell in both
  strata; the two repeats and short instrumented public subset do not support
  a product setting. Full per-arm metrics are in `docs/BEST.md`.
- Per-heap recovery runs [49783744662](https://github.com/iZentric/horasio/actions/runs/49783744662)
  and [49783744797](https://github.com/iZentric/horasio/actions/runs/49783744797)
  restored and summarized all four arms. Each matrix job captured its own
  fixture, so only compare within the same heap/job.
- The next collector test was Aikar G1 versus Shenandoah on 2G, four valid
  ABBA arms, in [run 49784182625](https://github.com/iZentric/horasio/actions/runs/49784182625)
  at `a0695e2fa5ffe035a8c33db9f2619380eea255cd`. Shenandoah lowered mean
  whole-run GC time (219.758 vs 1,261.324 ms) and worst observed pause (48.905
  vs 118.849 ms) but worsened tick-method p95 (18.322 vs 15.001 ms) and CPU
  (13.5% vs 12.0% host); it is not retained. Recovery run
  [49787630415](https://github.com/iZentric/horasio/actions/runs/49787630415)
  summarized all arms and parsed maximum pauses directly from each `gc.log`.
- These are synthetic diagnostic tests on a public mod/plugin subset, not the
  owner's complete pack, Forge 36.2.42, a real-client join, a 24-hour soak or a
  product-best comparison. `docs/BEST.md` keeps the product metrics
  NOT MEASURED and `best_history` remains empty. The product baseline still
  depends on the exact private inputs and compatible runtime listed below.

### One-flag plain-G1 follow-up — `ParallelRefProcEnabled`

- Hosted [run 49806090258](https://github.com/iZentric/horasio/actions/runs/49806090258)
  at `9cfc4ccc54b94623be9d630ea467e6b8d0d48c1e` completed the matched four-arm
  ABBA at both 2G and 3G. A was plain G1 with JDK 11's effective default
  `ParallelRefProcEnabled=true` (`{default}`); B was the same plain G1 plus only
  `-XX:-ParallelRefProcEnabled` (effective `false`, `{command line}`). Recovery
  runs [49809624091](https://github.com/iZentric/horasio/actions/runs/49809624091)
  and [49809633484](https://github.com/iZentric/horasio/actions/runs/49809633484)
  expose all per-arm gate evidence.
- All eight arms passed: loopback-only listener, `TICK_AGENT_MATCHED=1`, clean
  close with zero drops, four `HELD all` shard verdicts, and
  `SAMPLED FULL POPULATION` intervals of 118.65–119.15 s. CPU/RSS and parseable
  whole-run GC results are present for every arm. Runner receipts also report
  the same plugin-fetch status (`fetched=0 already=6 failed=0 bad_hash=1`);
  interpret this only as the available public subset, not a hash-clean owner
  pack. Fixture hashes were `9fbbc6ab…` at 2G and `726ebd27…` at 3G; each heap
  job restored one identical stopped fixture across its four arms, but the
  independently captured
  cross-heap fixtures differ. Compare only within a heap.
- Across the two repeats per arm, disabling the flag moved 2G p50/p95 from
  10.093/23.971 to 10.404/25.835 ms, CPU 17.5→18.0% host, RSS 2,048→2,045 MB,
  and worst whole-run STW pause 233.952→173.856 ms. At 3G, p50/p95 moved from
  11.489/25.086 to 11.506/25.790 ms, CPU remained 18.0%, RSS rose
  2,516→2,640 MB, and worst pause was 153.401→161.434 ms. The results are
  mixed: no flag is promoted. This completes the one-flag synthetic comparison,
  not the broader PERF-01 product benchmark or a capacity/stability claim.

### One-flag plain-G1 follow-up — `G1HeapRegionSize` (no setting promoted)

A = plain G1/JDK 11 with the ergonomic heap-region size (1 MiB); B = the same
plain G1 plus only `-XX:G1HeapRegionSize=8M` (effective 8 MiB, command-line
origin). The workflow now captures the flag in each JVM receipt and accepts
whitespace-padded `PrintFlagsFinal` values. Commit `880b97a5` adds a selectable
single-heap matrix dispatch so an invalid sibling heap can be rerun alone.

- The 2G four-arm ABBA passed all validity gates in
  [run 49824337114](https://github.com/iZentric/horasio/actions/runs/49824337114)
  at `880b97a50f5d4ebf5c2007dc871e112c51739726`; recovery
  [49828433872](https://github.com/iZentric/horasio/actions/runs/49828433872)
  records all four arms. Fixture manifest SHA-256:
  `b5b60a7756b4f2506c38cad2f695ed266132aeb5cc8f05e4f5f5cdc8ebb2e300`.
- The 3G four-arm matrix job passed all gates in
  [run 49820640933](https://github.com/iZentric/horasio/actions/runs/49820640933)
  at `1cc9fbf386189f43a5a316029738ef8023cd77ab`; its sibling 2G job failed,
  so the overall workflow failed. Use only the successful 3G matrix job and its
  recovery [49823964335](https://github.com/iZentric/horasio/actions/runs/49823964335).
  Fixture manifest SHA-256:
  `c88141666186d0300a86ec1d5226e1f88208de0b856973237ab59ea91c7d7308`.
- A later 3G-only retry,
  [49828632159](https://github.com/iZentric/horasio/actions/runs/49828632159),
  selected the intended single stratum but failed validity: B arm 2 held only
  3/4 shards. Recovery [49832873142](https://github.com/iZentric/horasio/actions/runs/49832873142)
  confirms the failure; do not interpret this retry's performance values. The
  earlier 3G matrix job remains the valid evidence. The 2G/3G fixture hashes
  differ; compare only within each heap.

The values below average the two A or two B repeats per heap. CPU is the mean of
the rounded per-run process-median host percentages; RSS and tick-method
p50/p95 are means across the repeats. GC total is the mean of each full-run
pause total; max STW is the worst observed pause across the two logs.

| Heap | A ergonomic 1 MiB → B explicit 8 MiB | CPU (% host) | RSS (MB) | Tick-method p50 / p95 (ms) | Mean GC pauses / total (ms) | Worst full-run STW (ms) |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 2G | A → B | 17.5 → 18.5 | 2,095.5 → 2,035 | 10.312 / 25.016 → 10.608 / 25.184 | 46.5 / 1,764.664 → 51.5 / 2,014.097 | 189.638 → 185.740 |
| 3G | A → B | 11.5 → 12.0 | 2,703 → 2,669.5 | 7.304 / 13.214 → 7.451 / 13.272 | 46.5 / 1,463.347 → 44.5 / 1,327.838 | 116.341 → 203.985 |

At 2G, B slightly worsened p50/p95, raised CPU by 1 percentage point and
increased mean whole-run GC time 14.1%; lower RSS and a 2.1% lower worst pause
do not offset that. At 3G, B slightly worsened p50/p95 and CPU, lowered RSS and
mean GC time, but the worst pause rose 75.3%. With two repeats per arm and a
short instrumented public subset, this is mixed evidence, not a product
setting. Do not promote `G1HeapRegionSize=8M`; no default/server configuration
was changed. Runner receipts retain `fetched=0 already=6 failed=0 bad_hash=1`.

To continue the profiling queue after the mixed flag result, fresh profile
[49833300708](https://github.com/iZentric/horasio/actions/runs/49833300708)
passed its JFR validity gate with 30/30 synthetic bots, a 1,481,238-byte
recording and 1,296 Server-thread samples. Top Server-thread CPU shares were
`AbstractBlockState.func_204520` 3.32%, `VoxelShapeSpliterator.func_234878`
3.16%, `HashMap.remove` 2.85%, `Long2ObjectOpenHashMap.find` 2.55%, and
`HashMap.getNode` 2.47%. These are CPU sample shares, not MSPT or tick-time
shares. The leading state accessor and shape traversal are Java-owned object
operations already rejected as unsuitable for a direct Rust port; this profile
identifies no bounded Rust kernel or measured speedup. The annotation summary
is available; no raw-profile reanalysis is claimed.

Local validation on the workflow changes: workflow YAML parsed, extracted
experiment shell and `tools/ci/mf_hold.sh` passed `bash -n`, focused workflow
safety tests passed 4/4, recovery tests 6/6, and `git diff --check` passed. A
local Temurin/OpenJDK 11 `PrintFlagsFinal` receipt matched the whitespace-
tolerant B-arm validator. No live server, world or private pack was touched.

## OWNER NEEDS — exact blockers, not questions

- The private candidate manifest lists four missing JARs: player-animation-lib
  0.4.0, emotecraft 2.2.7, roadstuff 4.3.0 and selene 1.9.0. Four other
  same-name inputs have nonmatching hashes: mapperbase 2.4.0.0, supplementaries
  0.18.4b, ferritecore 2.1.1 and voicechat 2.3.23. See
  `docs/PRIVATE-HYBRID-CANDIDATE.md`; do not silently substitute versions.
- The observed hybrid reports Forge 36.2.39, not the 36.2.42 target. No
  compatible target runtime is verified.
- Targeted exact-name searches of the connected Google Drive and Dropbox found
  no matching JARs in this turn. This is not proof that no other private source
  exists. The local sandbox cannot access the Modrinth CDN directly.
- The last recorded GitHub runner enumeration failed with `403` requiring
  repository `administration:read`; Actions-variable enumeration required
  `actions_variables:read`. These installation permissions are not inferred
  from the owner's account role. Public Actions artifacts/caches are not a
  private pack store.
- No Chrome extension ZIP/source is verified in the workspace yet. Do not
  assume a prior assistant's claimed attachment exists or has been tested.


### RUST-01 chunk-rule finding (2026-12-04)
- Vanilla tracking rule is chunk-based (Chebyshev chunk distance ≤ viewDistance) with a square block range; spectator and passenger terms apply. The tracker_delta Euclidean kernel does not match and stays unwired.
- Run 49932305105 (commit 2198752a) read `access$400` (viewDistance getter) and `func_241091_a_`. The meaning of `MinecraftServer.func_230512_b_` is still unread.
- Next: read `func_230512_b_`, then build a parity-tested kernel for the `func_219400_b` decision on CI. No wiring before parity; A/B on the 30-bot profile only after that.

- Update 2026-12-04: `MinecraftServer.func_230512_b_(int)` is an identity (run 49933784040). The range is min(passenger range, (viewDistance−1)*16). `chunk_rule` primitives added in `b741cc98` with unit tests; kernel-compile CI next. Still not wired.

- Update 2026-12-04: chunk-rule parity PASSED on 200k synthetic cases (run 49935509949, commit ac63e4b2; formula-only, spectator term as input). Next: microbenchmark the rule against a Java loop (same process, JNI or cdylib pattern from tracker_delta_bench.sh), then decide on wiring behind a flag. Not wired yet.

- Update 2026-12-04: chunk-rule microbench (synthetic, checksums equal): Java 10.64 ns/case vs Rust 13.40 ns/case (0.79×). The single-decision form is not faster; not wired. Next: a batched per-tick chunk-rule kernel (one JNI call returning enter/leave deltas) benchmarked against the Java HashSet-based reference, same pattern as tracker_delta_bench.sh. Decision on wiring only after parity and a measured gain.

- Update 2026-12-04: batched chunk-rule kernel (`chunk_step`/`chunkStep`) PARITY OK, 0 mismatches (run 49937443519, commit 18029109). Synthetic: Rust JNI 70,539 ns/tick vs Java bitset control 103,429 ns/tick (1.47×). Control is not the server path. Next: add a HashSet arm (the real server cost) to ChunkDeltaBench, same data; then decide on a flagged wiring with spectator fallback. Not wired.

- Update 2026-12-04: HashSet arm (server-like) added. Run 49938346281 (commit 77f858ed): HashSet 131,969 ns/tick vs Rust JNI 43,896 ns/tick (3.01×, synthetic); parity 0 mismatches on all arms. Bitset control varies run to run (68,593 vs 103,429 ns/tick). Next: flagged wiring design (spectator fallback) and 30-bot A/B. Not wired.

- Update 2026-12-04: per-tick hook point confirmed (run 49940850339): `EntityTracker.func_219397_a(List)` calls `func_219400_b` per player; batch there. Wiring blocked on state sync of the kernel bitset with the Java tracked set (entity add, untrack, tracker removal, clear). Spec in AGENT-MEMORY. Still not wired; no A/B until the sync design and a server-side parity check exist.

- Update 2026-12-04: tracked-set mutation sites confirmed (run 49943136900): add only in `func_219400_b`; remove only in `func_219399_a`; no clear. The state-sync blocker has a concrete design: sync the kernel bit at the return of those two methods. Next: implement the flagged mixin and a live server-side parity check before any A/B. Not wired.

- Update 2026-12-04: verified tracked-set field is `field_219406_f` (run 49944605904); `field_219403_c` in PlayerTrackingSetMixin is wrong. Next: implement the flagged mixin on `func_219397_a` (batch) with bit sync at `func_219400_b` and `func_219399_a` returns, behind a switch, then a live parity check. Not wired.

- Update 2026-12-04 (decision): the flagged tracker mixin is NOT written yet. Reasons: (1) `mods/oxihybrid-core` builds through gradle in CI and has no local compile path here; an uncompiled mixin could break the owner's build; (2) the native library must ship inside the mod jar and load inside Forge; (3) the server-side parity check needs a live run in the hold harness, not the kernel-compile job. Next concrete step, in order: (a) add `tools/ci/` check that the mod jar contains the .so and that `field_219406_f` exists in the target class from the same bytecode pass; (b) write the mixin behind `-Doxi.trackerkernel=true`, not in mixins.json until (a) passes; (c) run mode `load-diagnostic`-style parity on the live tracker; (d) only then the 30-bot A/B. Best build unchanged.

- Update 2026-12-04: EntityTracker field map verified (run 49947371039): entity `field_219403_c`, TrackedEntity `field_219402_b`, ChunkManager `field_219401_a`, players set `field_219406_f`. Next: draft the mixin under experiments/ and compile it in CI against the forge server jar and mixin jar. Not wired.

- Update 2026-12-04: draft tracker mixin COMPILES against the real forge server jar (run 49950903110, commit e1893d1c; `experiments/trackerkernel`, not configured). Compile does not check runtime shadow resolution. Next: a runtime check that the mixin's shadows and injections resolve on a server launch in an isolated bench (flag off by default), then the state-sync body, then the live parity check and 30-bot A/B. Best build unchanged.

- Update 2026-12-04: runtime boot check of the draft mixin attempted via `bot-check` with `draft_tracker=true` (run 49953418543): the compile step failed, the boot was skipped. Likely cause: the server jar is gitignored in `bench/lineup/srv-live`, and the profile job's Forge jar comes from the private assembly step. Next: bring that step into the boot path under the flag, then read the mixin log. Default profile and bot-check unchanged.

- Update 2026-12-04: shadow names and types resolve by reflection on the real EntityTracker (run 49954238023, commit 61667a04). This is not a Mixin apply or a boot. Next: the boot check under the flag (bot-check `draft_tracker`) once the server jar is available in that job, then the state-sync body, live parity, 30-bot A/B. Best build unchanged.

- Update 2026-12-04: DRAFT mixin APPLIES on a bare Forge 1.16.5 server (run 49963465555, commit b7d4ea2a): injected_methods=2, boot Done, no mixin errors. Bench jar only, no-op bodies. Next: write the state-sync body (kernel bitset updated in afterPair/afterUntrack), then the batch path at func_219397_a behind a runtime flag, then live parity against stock on the same bare server, then the 30-bot A/B. Best build unchanged.

- Update 2026-12-04: send-side conditions read (run 49966297274). The visibility term `Entity.func_174827_a(viewer)` is per pair; ServerPlayerEntity overrides it with the viewer-spectator rule, so the kernel's per-entity `entity_ok` is exact only for non-player targets. Batch path must fall back to Java for ServerPlayerEntity targets (or evaluate per pair). Chunk/send gating is Java-side. Next: read TrackedEntity bodies in full and the chunk-holder check, then write the batch path with that fallback. Not wired.

- Update 2026-12-04: LIVE PREDICATE PARITY on the bare Forge 1.16.5 server (run 49971907344, commit b3abbfa1): pairs=78100 agree=78100 mismatch=0 self=354 probe_err=0 with 8 bots (idle, 40 s). Java-side only, reflection probe, bench jar, not wired. Limit: idle bots, no movement across range edges yet. Next: the same probe with moving bots (MOTION) and more bots; then the batch path behind a flag. Best build unchanged; no speed claim.

- Update 2026-12-04 (walking bots): predicate V1 mismatches 37 of ~27 M pairs over 5 walking runs (~1.4e-6), all predicted inside but not in the set (runs 49973227303, 49974712367, 49975461944; 0 in 49976958277, 49978434983). Chunk-gate hypothesis V2 REJECTED (3.6 M disagreements). Residual unexplained. Next: log pre- and post-update lastPos and TrackedEntity identity for mismatch cases only. Not wired; no speed claim.

- Update 2026-12-04: residual check run 49983578610: 0 mismatches in 6.03 M pairs with walking bots (V1). Running total 37 in ~33 M (~1.1e-6), intermittent, cause open. Probe logs lastPre/lastPost on any mismatch. Reference list of Rust MC servers added to AGENT-MEMORY (Hyperion, Valence closest to the tracking design; not yet read). Not wired; no speed claim.

- Update 2026-12-04: RESIDUAL IS NOT RARE AT SCALE. Run 49984528089 (32 walking bots, 120 s): 1,905 mismatches in 15.4 M pairs (~1.2e-4), all CowEntity, predicted inside but not tracked, chunkDist 31. The earlier ~1e-6 figure understated it. Gate not identified. Rust batch path must not be wired until the gate is modelled and a re-run gives 0 mismatches at this scale. Not wired; no speed claim.

## REPO STUDY — cards done, component reads queued (2026-12-04)
- DONE: 22 cards in docs/study/ and docs/PROJECTS.md, generated from GitHub API metadata only by tools/ci/study_cards.py. No project source fetched or committed. License classes: MIT: beichenmc, gritmc, picolimbo, pkmc, ferrumc, valence, bamboo, mchprs; Apache-2.0: spinel, hyperion, feather; MPL-2.0: cactus (REIMPLEMENT by default); AGPL-3.0: calcite (REIMPLEMENT only); NOASSERTION: coral (REIMPLEMENT); no license: kittymc (REIMPLEMENT); site only (no GitHub repo on the list, SKIP for now): soulshale, horizon, infrarust, temper, steelmc, oxide, pumpkin.
- Component reads still NOT READ in the cards. Queued (all permissive, COPY allowed with credit in CREDITS.md once a file is copied):
  - STUDY-V1 | Valence (MIT): read entity viewer/tracking code; card section "Components" filled with file paths + SHA | done when card updated with paths+SHA, commit URL | next: fetch file list via gh api, read the tracking module.
  - STUDY-H1 | Hyperion (Apache-2.0): player tracking/ECS design, numbers from their own benchmark page | done when card updated | next: read README and benchmark section.
  - STUDY-F1 | FerrumC (MIT): anvil/chunk storage and NBT | done when card updated | next: list src tree via gh api.
  - STUDY-P1 | PKMC (MIT): protocol/compression reference, small codebase | done when card updated | next: list src tree.
  - STUDY-L1 | PicoLimbo (MIT): login/limbo networking reference | done when card updated | next: list src tree.
- Rule: no card claims a component is useful without reading its file. Calcite, Cactus, Coral, KittyMC: reimplement ideas only.

## OWNER NEEDS (2026-12-04)
- BLOCKED: hibiridrust.rar (Google Drive id 1uOOm6XsObMmAnRcmEbH2ItJC7C15Xn2j, owner vasile716yt@gmail.com, 115,251,574 bytes) is above the connector's 100 MiB limit. download_file refused it, with and without return_download_url. read_file_text refused it (25 MB extraction cap). Needed: either the owner uploads it split into parts under 100 MiB each (e.g. `split -b 90M`), or a repo link to the same content. The file is not read; its contents are not in the repo.
- Route taken the same turn: STUDY-V1 (Valence entity layer read, card updated, blob SHAs recorded).

## OWNER NEEDS (2026-12-04, second file)
- BLOCKED: rustmods.rar (Google Drive id 1F3CrzVhO7b6mLy3fXiuGT5SQ5VWeUygw, owner vasile716yt@gmail.com, 110,741,152 bytes) is above the connector's 100 MiB (104,857,600 bytes) limit. Not downloaded (size known from metadata; same refusal as hibiridrust.rar). Needed: split it into parts under 100 MiB each and upload them to Drive (e.g. `split -b 90M rustmods.rar rustmods_part_`), or give a repo link.
- OWNER RULE (2026-12-04): the ONLY mods allowed are the ones inside rustmods.rar (gameplay mods plus optimization mods chosen by the agent from that set). Do not add any other mod jar. The 14 plugins and the existing pack are not changed by this rule until the set is read. Gameplay mods are kept as-is; optimization choices are made from the set only.
- Same route the same turn: none new yet; the next step needs the file contents.
- Update 2026-12-04 (rustmods.rar fallback): connector download of rustmods.rar refused: "Arena did not send this download. File metadata reports 110741152 bytes, more than the 100 MiB (104857600 byte) workspace file limit." HYB-01 and mod-set work stay BLOCKED until a split upload or repo link. RUST-01 continues.
- STUDY-H1 partial: Hyperion sync_entity_state.rs read (blob 7a00de6a): change-only sync, i16 delta positions. Visibility gating not yet found; next read sync_chunks.rs (blob ea3ff1b5).

## OWNER NEEDS (2026-12-04, mod ZIPs) — BLOCKED
- BLOCKED: Drive download failed. `rustmods_part1.zip` and `rustmods_part2.zip` are NOT in the connector's Drive. `search_files` with name contains 'rustmods' returned only `rustmods.rar` (id 1F3CrzVhO7b6mLy3fXiuGT5SQ5VWeUygw, 110,741,152 bytes). A second search (part/zip/mod, 25 results) also did not include them. Exact error for the rar: "Arena did not send this download. File metadata reports 110741152 bytes, more than the 100 MiB (104857600 byte) workspace file limit."
- Needed from owner (no question, a re-share): upload `rustmods_part1.zip` and `rustmods_part2.zip` to the connected Drive, each under 100 MiB, or share their Drive IDs. Until then no mod is downloaded, hashed, or loaded, and `docs/MODS-MANIFEST.md` stays a stub.
- Route taken: RUST-01 continues on the existing tracker work; no mod jar is used.

## OWNER MODS — update 2026-12-04 (Drive folder shared by owner)
- The owner shared a Drive folder with 20 jars (1.16.5, one 1.16.3). The BLOCKED note above is superseded for the mod set. Jars are in the private cache `/home/user/private-mods` (outside the repo, not committed). Hashes and categories: `docs/MODS-MANIFEST.md`.
- Categories: GAMEPLAY 10, LIBRARY 3 (obfuscate, selene, mapperbase), OPTIMIZATION 3 (ferritecore, lazydfu, modernfix; A/B not yet run), CLIENT-ONLY 3 (connectivity, emotecraft, player-animation-lib as its dependency), UNVERIFIED 1 (Modernxl).
- Dependencies: all mandatory deps are in the folder.
- NOT DONE: server baseline run. Jars need a private path to the runner (`tools/server/fetch_private_mods.py`). Owner decision needed: which private host or artifact store to use. No jar has been uploaded.

## OWNER MODS — rule update 2026-12-04 (only these 20)
- Owner: the content is only the 20 jars in the folder. No other mod jar, no other modpack, no gameplay mod from elsewhere.
- Done: `tools/ci/owner_mod_set.py verify DIR` (fail-closed); `tools/ci/fetch_server_mods.py` disabled; manifest corrected (connectivity, emotecraft, player-animation-lib are kept).
- BLOCKED for the server baseline: the runner cannot read the private jar folder. The repo is public, so the jars cannot be stored in GitHub. Needed: a private store the runner can read (owner decision), then the callers switch from `fetch_server_mods.py` to `owner_mod_set.py verify`.

## PERFORMANCE MOD POLICY + RUST FOCUS — decision 2026-12-04 (owner: "decide yourself; 100% of performance from Rust")
- Owner exception: performance mods may be added or removed by the agent. Gameplay mods and client-only mods are unchanged (see docs/MODS-MANIFEST.md).
- Current optimization set (in the owner's 20): ferritecore 2.1.1, lazydfu 0.1.3, modernfix 5.18.0. None removed. Keep each only after A/B on the same load (not run: no server boot path).
- No mod added this turn. Reason: no runner can read the private jar folder yet, and an added mod would need a private copy and hash first. Candidates are for after that path exists.
- Rust priority: the RUST-01 tracker path is the only Rust path with evidence so far (JNI microbench ~3.0x vs the Java model; server parity not yet 0 mismatches: 1,905 CowEntity in 15.4 M pairs). Rust stays in the tick path only after server parity and a measured gain.
- Send-side read (func_219455_b / func_219454_a bodies): the step exists in steady-profile.yml but truncates output (head -6, annotations capped). Next: write the full bodies into a repo-side file the sandbox can read, or into a job summary. Do not re-run the same step.
- Blocker: private jar store for the runner (owner decision). Until then no server baseline and no A/B.

## CUANTIC PACK REMOVED — 2026-12-04 (owner: not ours; no more references)
- Removed from git: bench/lineup/modpack/CUANTIC-*.json, bench/lineup/modpack/client/config/*.toml, and the CUANTIC manifests under bench/lineup/2026-12-08/09/10. History keeps them.
- Removed locally: google_drive/CUANTIC-Client-1.7.7.mrpack and the CUANTIC recovery archive.
- .gitignore now blocks bench/lineup/modpack/, CUANTIC*, *.mrpack.
- Inactive helpers still in tree (not used for the owner set): tools/ci/pack.py, owner_pack.py, build_pack_manifest.py, fetch_server_mods.py (disabled).
- The only mods are the 20 in docs/MODS-MANIFEST.md, checked by tools/ci/owner_mod_set.py.

## OWNER MODS CI — run 49991997666 (2026-12-04): BLOCKED at download
- Workflow: .github/workflows/owner-mods.yml (push trigger on this branch; dispatch needs the file on the default branch).
- Result: the first step failed with exit 3, "MODS_TOKEN secret is empty or not visible to this workflow". So the secret is not visible to this run. Nothing was downloaded, verified, booted or measured.
- Not reachable from the agent account: repo iZentric/horasio-mods (not found), and secret names (not readable). The owner's message gave the repo as "<your-user>/horasio-mods" (placeholder), so the exact owner/name is not known.
- Needed to continue: (1) the exact owner/name of the private mods repo; (2) confirm the Actions secret is a repository secret named exactly MODS_TOKEN on iZentric/horasio (not environment or Dependabot scope).
- Not done: steps 3 (baseline boot), 4 (A/B of ferritecore, lazydfu, modernfix), 5 (switch steady-profile, hold, live, soak-smoke to the owner set).
- Plugins: fetch_plugins.py skips 7 of 14 (no GitHub release asset: LuckPerms, SkinsRestorer, Chunky, WorldEdit, WorldGuard, ClaimChunk, brand plugin). Even with the mods, the plugin set is incomplete.

## RUST-01 — add-gate read DONE (run 49998162798, 2026-12-17)
- Chain: func_219400_b → access$500 → func_219215_b → func_219232_a (Chebyshev) and holder.func_219298_c() (FULL future). Details in docs/AGENT-MEMORY.md.
- FULL-state probe V4 DONE: mismatch 0 in runs 49998827676 (9.52 M pairs) and 50000318534 (14.57 M pairs), synthetic, bench only. See docs/AGENT-MEMORY.md.
- Rust batch path (add_gate + decide_batch) written; kernel-tests run 50005412929 PASS (tracker_delta tests on CI). Not wired into the tick path.
- mod-jar build FIXED: lint gate cleared (commits in e7659b3f); run 50006575542 jar + server load success. See docs/AGENT-MEMORY.md.
- Next RUST-01 step: same-load A/B of the batch path behind a flag, with a Java oracle run first.

## RUST-01 — send-side read DONE (run 49995523887, 2026-12-04)
- func_219455_b and func_219454_a read in full. Neither has a distance check; both are side effects. The mismatch decision is in func_219400_b.
- Next RUST-01 step: read the predicate in func_219400_b that gates CowEntity (Entity.func_174827_a and the chunk gate, ops 1-80 and 81-160, already dumped in run 49994661077). Do not repeat the send-side read.

## OWNER BRIEF 2026-12-17 — scope, gate and next task
- Days left to 2027-01-16: 30. Days to the "no big rewrites" line (2027-01-06): 20. Brief saved in `docs/BRIEF.md` (owner-only).
- Scope the owner set in this brief: the 20 owner jars must boot and stay original; the owner needs their gameplay mods to work. Performance mods are optional and only kept after an A/B.
- Pure Rust cannot run the Forge mods or the Bukkit plugins (they are JVM bytecode against Minecraft's Java classes). Closest thing that works: a Rust layer for networking/state in front of a JVM that holds only the owner set. Not built yet; the first measurement of it is the next task.
- RESOLVED (owner confirmation 2026-12-18): connectivity-2.4-1.16.5.jar causes the keepalive drops (byte-level: 0 keep_alive shapes on the wire vs 60 without it, docs/LOOP.md 21). It is a performance mod: REMOVED permanently, 19-jar set is the production default; mechanism study cancelled by the absolute rule.
- Turn gate: `.github/workflows/turn-verdict.yml` and `tools/ci/turn_verdict.py`, run by a push of `docs/receipts/latest.json`. First run is this turn's receipt.
- Next task (RUST-01, from the table above): bench probe with the FULL-state check, same 240 s / 32-bot load, compare mismatches with V1 (913/1,905 CowEntity). Wire into the tick path only after 0 mismatches and a measured gain.
- Next task (GC, from the brief): baseline GC share, max pause, and allocation MB/s on the owner set with the same bots as the 0-drop run, so a Rust move has a number to beat.

### GC/CPU baseline — owner set and owner set minus connectivity (2026-12-17, synthetic harness)
- Brief task "GC measured": done for the baseline arms. Source runs: owner set 50047647287, 50047659661; minus connectivity 50049356017, 50049369332. Table in `docs/AGENT-MEMORY.md`.
- Result: max GC pause 55-86 ms, no full GC, GC pause share 0.18-0.35% of the window, allocation ~45-62 MB/s (estimated).
- Not a fair CPU comparison: the owner-set arm drops all 20 players in the hold; the minus-connectivity arm keeps them. CPU per player is the next number to take.
- Owner decision CONFIRMED 2026-12-18: connectivity removed for good (performance mod, absolute rule). The minus-connectivity arm IS the owner set now; all future GC/CPU numbers run on it.
- Next experiment (GC): same minus-connectivity arm with an allocation fixed to the 20-player cap, then one GC change at a time (heap size, then pause target) on that arm only. Keep every run's gc.log.
- Next experiment (Rust, time-boxed): RUST-01 full-state probe as queued above.

### TPS/mean tick with 20 players held (2026-12-17, synthetic harness)
- Source runs: owner set 50051389286, 50051405397 (players dropped, not a load result); minus connectivity 50051420367, 50051437206 (20 players held). Mean tick 6.1-7.3 ms, TPS 20.000 in the held arm. Table in `docs/AGENT-MEMORY.md`.
- Still unmeasured: tick p99 (not reported by `forge tps`) and the player count at p99 < 50 ms. Next: a per-tick timer (a measurement-only Java agent, not shipped) to get p99 for the held arm.
- Brief item not started: the Rust-first server with a JVM only for mods (time-boxed turn). Blocked by the connectivity decision and by p99; it is the next big task after the p99 timer.
- Owner default still applied: connectivity stays in the set; the held arm is the comparison point.

### Tick p99 with 20 players held (2026-12-17, synthetic harness) — negative for the 50 ms bar
- Source: minus connectivity 50057429472, 50057444497 (20 held); owner set 50057457583 (20 dropped). Probe built in CI from the installed Forge libraries (`tools/ci/bench/tickprobe`), not shipped.
- Result: per-window p99 mean 45.6 ms, worst window p99 277-304 ms, worst single tick 0.44-0.87 s. The brief's "no lag" bar (p99 < 50 ms, the whole time) is not met on this runner with 20 players.
- Not yet separated: join spikes vs steady-state spikes. Next experiment: same arm, bots join first and hold 300 s more, drop the first 60 s of windows, and record the join time per bot; then GC pause vs tick spikes correlation using gc.log timestamps.
- Brief item not started: Rust-first server (time-boxed). Blocked by no p99 bar yet; the Rust candidate must come from the profile of these spikes.

### STUDY-22 — live licence check of all 22 projects (2026-12-17, run 50059670688)
- Done: every link on dayssincelastrustmcserver.com was checked against the GitHub API (licence, last push, archived, head SHA). 21 of 22 are on GitHub; Oxide is on git.thetxt.io and is UNREACHABLE from the allowed hosts.
- Decision rule applied: COPY-OK with notice only for MIT/Apache-2.0 (BeichenMC, Soulshale, gritmc, Horizon, Spinel, PicoLimbo, PKMC, FerrumC, Hyperion, Valence, Bamboo, MCHPRS, Feather, Hematite). REIMPLEMENT for AGPL/GPL/MPL/NOASSERTION/no licence (Calcite, Infrarust, SteelMC, Temper, Pumpkin, Cactus, Coral, KittyMC).
- Owner's author link for Horizon: horizon-rust/horizon-server (MIT) is verified; rust-horizon/horizon does not exist.
- Not done yet: copying any code. The reusable parts (tick scheduling, packet buffers, chunk storage) need a profile hotspot first, then a file-level read of the MIT/Apache source with its SHA recorded.
- Next: pick one COPY-OK file tied to a measured hotspot (tick loop / packet encode) and reimplement or copy it with notice.

### Server set without connectivity — steady-state p99 under 50 ms (2026-12-17, synthetic harness)
- Decision applied (owner, 2026-12-17): `connectivity-2.4-1.16.5.jar` is not in the server set. Default `mods_mode` is now `minus-conn` (19 jars). Full 20 kept as `mods_mode=owner` for comparison only. The jar is still verified by sha256 in CI; it is not loaded.
- Result, runs 50060459098 and 50060473979 (32 bots, 420 s, 0 dropped): steady-state windows p99 8.2-17.1 ms; join window p99 206-221 ms; one single-tick stall 417-584 ms per run.
- Still failing the brief's bar: the join window and the single-tick stalls. Next: separate join stalls (bots join first, measure from the 2nd window) and find the cause of the single 0.4-0.6 s tick (correlate with gc.log timestamps and chunk loading).
- Brief items not started: 24 h soak (needs a background workflow), the Rust-first server, and the other hybrid comparison.

### Rust patterns on the runner (2026-12-17, run 50063189871, synthetic micro-benchmarks)
- `native/patterns-bench` (std only): six patterns, each old vs new with a parity check, all parity=ok. Speedups on the CI runner: binary_search vs contains 886x, swap_remove 193x, select_nth_unstable top-3 of 10M 18x, buffered writes 32x, sort_by_cached_key 5x, entry or_insert_with 4.6x. smallvec: not measured (crate not available offline).
- These numbers are NOT server numbers. The server's hot code is Java (Forge). A pattern enters the server only after a profile shows it in a real tick and an A/B on the real server shows a gain.
- Next: find which of these shapes a real tick uses (the tick-spike probe points to chunk/entity work, not yet profiled) and port that one with a parity test.
- Owner decision (2026-12-17): connectivity removed from the server set; no other gameplay mod removed. Licences: copying from AGPL/GPL/MPL projects is not done without a licence clearance, even when the owner would accept it; they are reimplemented from the idea only.

## BRIEF turn 2026-12-17 (docs/BRIEF.md saved verbatim, owner-only)
- Days left to 2027-01-16: 29. No big rewrites after 2027-01-06.
- First unblocked task this turn: RUST-01 (profile-backed hot spot). Profile: allocation shares by site (run 50068959869). Next experiment: the join window (p99 ~200 ms, one stall 0.4–1.6 s) traced against gc.log timestamps and chunk loading, same owner set, 32 bots, 420 s hold (run recorded in docs/receipts/latest.json).
- Blocked on owner, default applied: PARITY_TESTING_APPROVED stays unset (parity gate on PR #66 blocked); fork rights for the sandbox token (owner forked by hand, 32 repos in iZentric).
- Study: all projects on dayssincelastrustmcserver.com are in docs/study/INDEX.md; ForgeRust all-rights-reserved (idea only); horizon crates LGPL-3.0 (no copy).

### Join-window result this turn (run 50075350870, synthetic, owner set minus-conn, 32 bots, 420 s)
- 0 dropped during hold; 3 bots joined (lines show joined in 4.0 s, 4.3 s, 6.6 s).
- Tick window 1 (the join window) p99 217.052 ms, max 1023.5 ms. Windows 2–14: p99 ~10–16 ms, max 42–48 ms.
- GC: 40 pauses, max pause 116.8 ms, pause share 0.215%, full GCs 0, allocation 56 MB/s.
- Reading: the join window is the only window over 50 ms; steady state is under the bar. Next: correlate the window-1 maximum with gc.log pause timestamps and chunk loading before any Rust change.

### Join window vs GC — negative (run 50078174060, synthetic, owner set minus-conn, 32 bots, 420 s)
- Join window tick p99 244.694 ms, max 610.822 ms; a second window had max 388.705 ms with p99 18.4 ms.
- GC pauses at or above 50 ms: 2 (58.2 ms and 99.8 ms), both about 111 s BEFORE the bots started, so they do not coincide with the join. GC is not the join-window cause.
- Next experiment: chunk loading and join-time work on the same clock (per-window max against the chunk-send events on the server log); no Rust change before that.
- Hybrid: the repo's candidate for the Forge+Bukkit build is Arclight 1.16.5 (PR #66 check "boot Arclight"), CatServer is the runner-up. Default applied: Arclight stays the candidate until an A/B on the same host says otherwise. No A/B yet.

### Full 20-jar owner set vs 19-jar set (run 50080894712, synthetic, 32 bots, 420 s, mods_mode=owner)
- 20 of 32 bots dropped by keepAliveError during the hold (the connectivity mod, as before); 12 bots were refused with server_full.
- Join window tick p99 186.713 ms, max 643.959 ms. Later windows fell to p99 ~1.7–3 ms only because most players were gone, so they are not comparable.
- GC: 24 pauses, max 71.3 ms, 0 full GCs, pause share 0.305%. One pause at or above 50 ms, about 108 s before the bots.
- Reading: the 20-jar set does not hold 32 players; the 19-jar set does (run 50060459098/50060473979 earlier, 0 dropped). The owner decision stays at 19 jars for the server; the 20-jar set remains the comparison baseline.
- Next: the join-window spike is still unexplained (not GC); next experiment is the chunk-send correlation on the server log.

### Join-window spike vs chunk count — view-distance 4 vs 6 (synthetic, owner set minus-conn, 32 bots, 420 s)
- view-distance 4 (run 50084028123): join window tick p99 108.791 ms, max 592.585 ms, 0 dropped, 3 bots joined (3.0 s, 4.3 s, 4.4 s).
- view-distance 6 (runs 50075350870 and 50078174060, same mods, same bots): join window p99 217.052 and 244.694 ms, max 1023.5 and 610.8 ms.
- Steady windows at view-distance 4: p99 6.4–8.2 ms (view-distance 6: 10–16 ms). GC at view-distance 4: max pause 41.2 ms, 0 pauses at or above 50 ms, 0 full GCs.
- Reading: the join spike follows the number of chunks being sent. Halving view-distance roughly halves join p99 but does not reach the 50 ms bar. The fix has to be on the chunk-send path, not GC. Next: profile chunk send/encode during the join window (Java side first; a Rust kernel only after a measured gain and parity on the server).
- Pending owner choice: view-distance is a server setting, so the bar needs a player-count decision (the join spike is per-join, not per-hold).

### CPU profile of the join path (run 50086900408, synthetic, owner set minus-conn, 32 bots, 300 s, JFR execution samples)
- Shares of sampled stacks over the whole run (not host CPU). Leaf frames (SRG names, from the JVM; mappings not resolved here): ServerChunkProvider.func_222872_a 10.2%; LongOpenHashSet.add 3.9%; AbstractBlockState.func_204520_s 3.7%; LightEngine.func_227468_a_ 2.7%.
- First game frames: ServerChunkProvider 10.2%; SectionLightStorage.func_215517_b 3.9%; EntityDataManager.func_187219_c 3.2%; LightEngine 2.7%.
- Allocation in the same run: DirectMethodHandle.allocateInstance 10.4%, StreamSupport.stream 8.4%, SkyLightEngine.func_215480_b 5.7%, ReferencePipeline.filter 4.3%.
- Join window this run: p99 159.508 ms (worst of 10 windows), max 692.608 ms, 0 dropped, 3 bots joined.
- Reading: the join path is chunk provider plus light propagation, not GC (GC max pause 71.7 ms, 0 full GCs). Candidate for a Rust port: light propagation (SectionLightStorage/LightEngine), which is bounded and testable against Java output. Parity on the server and a same-input A/B are required before any Rust code enters the server.
- Owner decision needed: no server cut is planned from this; the next step is a bounded Rust light-kernel spec (Java oracle first).

### Correction to the view-distance result — view-distance 5 (run 50089385634, synthetic, 32 bots, 300 s, minus-conn)
- view-distance 5: join window p99 202.174 ms, max 600.299 ms, 0 dropped, 3 bots joined.
- Across single runs the join p99 is 109 ms (vd 4, run 50084028123), 202 ms (vd 5), 159–245 ms (vd 6, three runs). The earlier reading "halving view-distance halves join p99" rests on ONE vd-4 run and is NOT established. Variance between runs is larger than the vd effect seen so far.
- Next: repeat vd 4 and vd 6 (at least 3 runs each, same config) before any conclusion. No server setting change and no Rust change is justified by the current data.

### View-distance repeats — join window (first tick window), synthetic, owner set minus-conn, 32 bots, 300 s
- view-distance 4, n=4 (runs 50084028123 [earlier], 50091496978, 50091516131, 50091533780): join p99 108.8, 52.9, 145.1, 65.7 ms; median about 87 ms.
- view-distance 6, n=6 (runs 50075350870, 50078174060 [earlier], 50091549804, 50091565618, 50091583804, and 50086900408 is a different window measure): join p99 217.1, 244.7, 175.2, 323.0, 279.1 ms (plus 159.5 earlier); median about 230 ms.
- Reading: with four to six runs per side, view-distance 4 gives a lower join p99 than 6 in every pairing. The best single vd-4 run is 52.9 ms, above the 50 ms bar. No run reaches the bar on every try. Stalls up to about 1.1 s remain in all runs, so the view-distance setting alone is not the fix.
- Next: the join path itself (chunk provider and light engine, per the CPU profile). A Rust light kernel still needs a Java oracle and a parity test before any code enters the server.

## LIGHT-01 — light-kernel parity PASS (synthetic, 2026-12-17)
- Runs `50093941965` and `50094135169` (`light-parity`): checksum 832114022126 identical for Java oracle and Rust kernel (`PASS`). Synthetic algorithm parity only, not vanilla light parity.
- Synthetic timing, 200 iters, 16384 cells: Java 168.4 / 184.7 ms, Rust 97.7 / 109.0 ms (about 1.7x). Not server numbers.
- Hybrid choice (recorded): owner set of 19 jars (connectivity-2.4 removed) on Arclight-style Java, with Rust kernels for hot pure-data work (light, chunk-side math) behind a parity gate.
- Next: no server wiring until a same-input server A/B with the join profile is measured (`alloc_profile`, `view_distance` 6 and 4).

## JNI-01 — binding path check (2026-12-17)
- `jni-wiring` was disabled in the repo (dispatch returned 422); enabled via `gh workflow enable` (repo setting, owner access granted).
- Run `50095000613` on `3c4d3035`: `jni passed` and `every native declaration has an exported symbol` (success). The JVM can reach the existing Rust kernels; this is a binding check, not a performance result.
- Next experiment (LIGHT-02): add a `light` kernel with `Java_ro_oxihybrid_core_*` exports behind a flag, verify it through `jni-wiring`, then run the same-input join A/B (`owner-mods`, `minus-conn`, `view_distance` 6) against baseline run `50086900408`.

## LIGHT-02 — kernel crate with JNI export (2026-12-17)
- `native/kernels/light` (BFS block light, same algorithm as light-bench) exports `Java_ro_oxihybrid_core_NativeLibrary_lightPropagate`; Java declaration added in `NativeLibrary.java`. Not on any tick path.
- VERIFIED in CI on head `49ca4790`: `jni-wiring` run `50097437924` = `jni passed`; `kernel-tests` run `50097814232` = `cargo test (every kernel)` success (`cargo test --all-targets` over the native workspace, including `light`).
- Still not on any tick path. Next (LIGHT-03): same-input server A/B with the kernel behind a flag, using the `owner-mods` join profile against baseline run `50086900408`.

## STUDY-22 — component reads, first slice (2026-12-17)
- Read live via GitHub API (no code copied): Hyperion (Apache-2.0; bench.yml, architecture, own benchmark table), Valence (MIT; ci.yml, in-tree divan benches with mock clients), Horizon (horizon-server holds README/LICENSE only; engine repo is a GAP).
- Live SHAs logged in study-verify run `50099716315` (table of 22 with head SHA): Hyperion `85abe336`, Valence and Horizon-server SHAs recorded in their cards.
- Remaining 19 projects: component reads still TODO. Next slice: Pumpkin, Infrarust, Temper, Steel MC (license-gated first).

## STUDY-22 — slice 2 (2026-12-17)
- Read via GitHub API, no code copied: Pumpkin (GPL-3.0), Temper (GPL-3.0), Infrarust (AGPL-3.0), SteelMC (AGPL-3.0). All four are REIMPLEMENT-only; the cards record workflows, in-tree benches and perf tools by file name.
- Live SHAs are in each card; the study-verify run after this commit logs them in its table.
- Still open: 15 projects not yet read (Coral, Spinel, PicoLimbo, KittyMC, PKMC, FerrumC, Cactus, Bamboo, MCHPRS, Feather, Oxide, Calcite, BeichenMC, Soulshale, gritmc). Horizon engine repo is a gap.

## STUDY-22 — slice 3 (2026-12-17)
- Read via GitHub API, no code copied: Coral (licence "Other": REIMPLEMENT), Spinel (Apache-2.0, no CI, pathfinding planner noted), PicoLimbo (MIT; SoulFire 1,000-bot benchmark method, claims not verified), KittyMC (no licence: REIMPLEMENT).
- Live SHAs in the cards. Remaining unread: Cactus, Bamboo, MCHPRS, Feather, Oxide, Calcite, BeichenMC, Soulshale, gritmc (9). Horizon engine repo remains a GAP.

## STUDY-22 — slice 4 (2026-12-17)
- Read via GitHub API, no code copied: Cactus (MPL-2.0: REIMPLEMENT), Bamboo (MIT, stale 2024: criterion + pprof method), MCHPRS (MIT: CI method), Feather (Apache-2.0, stale 2024: CI method).
- Oxide: GAP (host not on the allowlist).
- Remaining unread: Calcite (AGPL: REIMPLEMENT), BeichenMC, Soulshale, gritmc. Horizon engine repo remains a GAP.

## STUDY-22 — slice 5 (2026-12-17)
- Read via GitHub API, no code copied: Calcite (AGPL: REIMPLEMENT; in-server perf report), BeichenMC (MIT: profiler command and bench examples), Soulshale (Apache-2.0: nightly bench template with fixed cgroup, unreliable-run marking, noise thresholds), gritmc (MIT, archived: two-phase attribution sweep).
- The owner-mods bench should take Soulshale's fixed-hardware and noise-threshold rules: recorded as a method for the next A/B, not yet applied.
- Study coverage: 21 of 22 projects read at component level or recorded as gap; Oxide is a GAP (host not allowlisted); Horizon engine repo is a GAP (not on the study list).

## LICENCE + STUDY-22 GAP CLOSED (2026-12-17)
- Owner asked to copy everything and to license the project so it permits all uses. Done as far as the licence rule allows: repo licence is Apache-2.0 (LICENSE, NOTICE). Copyleft (GPL, AGPL, MPL) and unlicensed sources are NOT copied: copying them would make this project copyleft or unlicensed. Full table: `docs/study/LICENSE-AUDIT.md`.
- Owner forks: all 22 study projects are forks in account `iZentric`; the audit uses their upstream licences.
- Oxide gap closed via the GitHub mirror `T-x-T/oxide`: GPL-3.0, REIMPLEMENT. Study coverage is now 22 of 22 at card level; Horizon's engine repo is still a gap.
- Owner decision needed (default applied): none yet. Default: keep Apache-2.0 for our code; no copyleft code in the repo.

## LIGHT-03 — unblocked on names (2026-12-17)
- SRG names for the light path exist from the join profile, run `50086900408`: `SectionLightStorage.func_215517_b` (3.9%), `LightEngine.func_227468_a_` (2.7%), `ServerChunkProvider.func_222872_a` (10.2%). Descriptors are not yet read.
- Earlier note "blocked on SRG names" was wrong; the blocker is the descriptor read and a shadow-compare design, not the names.
- Next step (LIGHT-03): shadow mixin in oxihybrid-core that, for each sampled section, computes the Rust `lightPropagate` result on a copy and counts mismatches against vanilla output, with the flag off for gameplay. Acceptance: 0 mismatches over a join run (owner-mods) and a measured CPU delta. Only then the flag may turn on.
- Owner question (ambiguous, default applied): message says "asigurate ca al doliea"; default: no action on it, reply with the exact meaning.

## LIGHT-03 — descriptor read (2026-12-17, run 50109058825, read only)
- Correction: the previous note said `SectionLightStorage.func_215517_b` was the light name. The read of `net.minecraft.world.lighting` does NOT show `func_215517_b`. The earlier "unblocked on names" claim is withdrawn.
- Confirmed in the Forge 1.16.5-36.2.39 server jar (javap -p -s, annotations of run 50109058825):
  - `func_227468_a_(long, MutableInt)` returns `BlockState` (protected, LightEngine path).
  - `func_215480_b(long, long, int)` returns `int` (protected, SectionLightStorage path); abstract in one class and concrete in others.
- Still open: which class holds `func_215517_b` in the profile (the profile may name a class outside the lighting package). Next: publish the full light-class signature list as a workflow artifact (no jars), then choose the shadow hook.
- Workflow: `.github/workflows/light-descriptors.yml` (read only; push trigger added so GitHub indexes it).

## LIGHT-03 — holder of func_215517_b found (2026-12-17, run 50110909132)
- `func_215517_b` is in `net/minecraft/world/lighting/LightEngine.class` (constant-pool search over the whole Forge 1.16.5-36.2.39 server jar: one hit). The earlier "SectionLightStorage.func_215517_b" label was wrong; the profile row maps to LightEngine.
- Signatures so far: `LightEngine.func_227468_a_(long, MutableInt)` returns `BlockState`; `func_215480_b(long, long, int)` returns `int` (protected, abstract in one class).
- Text-only artifact `light-signatures` uploaded by the same run (no jars).
- Next (LIGHT-03): pick the shadow hook in `LightEngine` from the artifact's signature list; write the shadow compare that counts mismatches against `lightPropagate`; flag off for gameplay.

## LIGHT-03 — status (2026-12-17, run 50112256274)
- Artifact download from the sandbox fails (blob host unreachable); the method list is read via annotations instead.
- Annotations show only the LightEngine constructor from `javap -p -s` on the class; the method lines did not print. Next: fix the javap class target (try `net.minecraft.world.lighting.LightEngine` through the same jar path used by the loop) and print the list again.
- The shadow hook is NOT chosen yet. No Rust code runs in the server. ForgeRust-level integration is not done.

## LIGHT-03 — javap result (2026-12-17, run 50123338718, read only)
- `javap -p net.minecraft.world.lighting.LightEngine` from the Forge 1.16.5-36.2.39 server jar shows only the constructor as a method line. The methods seen earlier (`func_227468_a_`, `func_215480_b`) are NOT declared in this class in the jar; they come from other classes in the package.
- So `func_215517_b` (holder: LightEngine.class per the constant-pool search in run 50110909132) is referenced, not declared, there. The shadow hook must target the declaring class; this is not yet identified.
- Blockers in the diagnostic itself: annotations are capped per job; job logs are not downloadable from the sandbox. Read-only workflow `light-descriptors.yml` is the tool; its step `light classes and descriptors` still exits 1 (cause not yet found); the LightEngine steps now run regardless (`if: always()`).
- Next: print the declaring class of each `func_*` name by listing every class in `net/minecraft/world/lighting` (one notice per class name, under 10 per step), or read the superclass chain with `javap -p` on the classes that declare `func_227468_a_`.

## LIGHT-03 — declaring classes (run 50125280776, read only) — CORRECTS the previous section
- The previous section said LightEngine declares only its constructor. That was wrong: run 50125280776 (`javap -p -s` per class in `net/minecraft/world/lighting`) shows:
  - `LightEngine :: protected net.minecraft.block.BlockState func_227468_a_(long, MutableInt)` (declared here)
  - `LightEngine :: protected int func_215480_b(long, long, int)` (declared here)
  - `SkyLightEngine`, `BlockLightEngine :: protected int func_215480_b(long, long, int)` (overrides)
  - `LevelBasedGraph :: protected abstract int func_215480_b(long, long, int)` (abstract base)
- Shadow-hook target chosen: `func_215480_b(long,long,int)` in `LevelBasedGraph` (the propagation step both engines override), because it is the hot per-node call; `func_227468_a_` is the per-position BlockState read used inside it.
- Not built yet: the shadow hook needs a mixin in our own code (`oxihybrid-core`) that calls the existing kernel and compares results; no comparison run exists yet.
- Diagnostic step `light classes and descriptors` still exits 1; the rest of the workflow now runs.

## LIGHT-03 — shadow target check (2026-12-17, read of existing code, no run)
- The recommended shadow on `LevelBasedGraph.func_215480_b` CANNOT use the existing kernel as it is. `native/kernels/light/src/lib.rs::propagate` is a standalone bucketed BFS over one dense box of cells with a fixed index layout (`idx = x + dx*(y + dy*z)`). Vanilla `func_215480_b(long,long,int)` works per node: it reads one queued position and level, pulls neighbours through the chunk-section queue, and returns a level. There is no dense box to hand over per call.
- Copying a box from the world for each call would add the cost we want to measure, so a shadow comparison on that method would not be a fair test.
- Next experiment (LIGHT-04): a per-node Rust port of the `LevelBasedGraph` update (queue in, neighbour levels out) with a Java oracle that replays the same queued calls, checksum compared in CI, before any mixin is written. Gate: 0 mismatches over the replayed calls; then a shadow mixin counter; only then a timing A/B.
- Status: LIGHT-03 hook NOT built; no server run this turn.

## LIGHT-04 — timing probe on the real server (2026-12-17, measurement only)
- Replaces the per-node port as the first step: before building a Rust port, measure how many times and how long the vanilla light node update (`func_215480_b`) runs on a real server.
- `LightCallProbeMixin` (server only, by target name, no MC compile dependency) wraps `BlockLightEngine` and `SkyLightEngine` `func_215480_b`; `LightCallProbe` counts calls and nanoseconds and prints `LIGHTPROBE ...`. Result unchanged (measurement only). Timing overhead included, so the numbers are an upper bound.
- Read path: `mod-jar.yml` step `light call probe` greps `srv/boot.log` and posts the last 3 LIGHTPROBE lines as annotations.
- Decision rule: Rust port only if total_ms is a visible share of tick time on a real run; otherwise drop LIGHT-04.
- Status: probe pushed; first run pending.

## mod-jar build status (2026-12-17)
- `mod-jar.yml` fails in the `jar` job at `scripts/build.sh` on every run since at least 50097416311 (before LIGHT-04). Runs with the light kernel out of the workspace still fail: 50131127126. The step-summary diagnostic does not render (run page error), so the exact failing line is not readable from the sandbox.
- Consequence: the LightCallProbe (LIGHT-04 step 1) cannot reach a real server through this path yet.
- The A/B bench that works now is `owner-mods.yml` (19 jars, verified sha256, measured runs listed earlier). Next step: run the light probe as a separate tiny server jar built with javac against the server classpath (as tickprobe is), not through scripts/build.sh.
- Kept the jar/token hygiene check (`check_public_tree`) and the pre-commit hook: they stop jars and tokens from reaching the public repo. Gate workflows (turn-verdict, parity-gate) stay in the repo and do not block the probe run.

## Baseline on current branch (run 50131532603, owner-mods, 20 bots, 300 s, minus-conn, view-distance 6)
- Outcome: success; dropped_during_hold 0; TPS 20.000 at the sampled points (t=210/240/270 s).
- Tick: steady-window p99 9.7–11.2 ms (windows 2–4); mean tick 6.0–7.4 ms; join window worst p99 104.150 ms, max 740.527 ms.
- GC: 37 pauses, total 793.6 ms, max 61.9 ms, full GCs 0, allocation 63.01 MB/s, GC pause share 0.187%.
- CPU: 31% of one core (of 4 vCPU on the runner); RSS 2,889,548 KiB; heap 3072 MB.
- Note: the GC summary label says "owner set" but the run used mods_mode=minus-conn (19 jars); the label is hardcoded in owner-mods.yml and should be fixed.
- A/B: no server change in this run, so no A/B delta. Light probe is still not on the server (mod-jar build broken).

## LIGHT-04 result: light node update cost on the real server (run 50135212492, 20 bots, 300 s, minus-conn, view-distance 6)
- Log line (boot.log, via the probe mixin): `LIGHTPROBE shutdown calls=63679932 total_ms=3531 ns_per_call=55`.
- 3531 ms over a 300 s hold = about 1.2% of wall-clock time spent in the vanilla light node update (includes the ~2 nanoTime calls per update, so an upper bound).
- Same run: window p99 steady 9.2–11.0 ms, join window worst p99 181.540 ms, max 414.103 ms, dropped_during_hold 0.
- Decision (rule: Rust port only if the share is visible): a Rust port of the light node update can save at most ~1.2% wall time. Not the first target. The join-window p99 (181 ms) is the larger problem: next experiment is chunk/join path, not light.
- Light kernel (native/kernels/light) remains out of the build; not wired.
- Note: owner-mods download step failed twice (runs 50134970109 and its rerun) and passed on the third dispatch (50135212492); cause not visible from the sandbox.

## Join path A/B: view-distance 4 vs 6, 20 bots, 300 s, minus-conn (current branch d2ea9c03)
- view-distance 4: run 50140914174 — dropped_during_hold 0; join-window worst p99 52.031 ms; mean window p99 14.020 ms; max 596.279 ms; LIGHTPROBE calls=51383970, total_ms=3580, ns/call 69.
- view-distance 6: run 50140945883 — dropped_during_hold 0; join-window worst p99 256.077 ms; mean window p99 35.960 ms; max 486.064 ms; LIGHTPROBE calls=56070062, total_ms=3846, ns/call 68.
- Ordering: the runs were dispatched 4 then 6 on separate runners of the same type (not one host). Earlier run 50131532603 (view-distance 6) gave worst p99 104.150 ms, so the join-window p99 varies run to run; treat the 52-vs-256 ms gap as directional, not a proof.
- Decision: view-distance 4 is the better join-window setting in both measured pairs; the default stays 6 until the owner decides. No code change; no Rust change this turn.

## GC A/B on the join path (view-distance 4, 20 bots, 300 s, minus-conn): G1 vs ZGC — inconclusive, no change kept
- G1 run 50140914174 (earlier): join worst p99 52.031 ms; mean window p99 14.020 ms; max 596.279 ms.
- G1 run 50335984211 (same config, repeated): join worst p99 251.310 ms; mean window p99 34.677 ms; max 463.751 ms; dropped 0; LIGHTPROBE calls=51780505 total_ms=4650.
- ZGC run 50143139099: join worst p99 118.412 ms; mean window p99 20.685 ms; max 678.342 ms; dropped 0; LIGHTPROBE calls=55598241 total_ms=4322.
- Reading: identical G1 configs differ 52 ms vs 251 ms worst p99, so the run-to-run noise (~5x) is bigger than any GC effect seen. ZGC sits inside that noise. No metric improves reliably; default stays G1; the `gc_mode` input stays (default g1) for future runs.
- Note: a G1 rerun of 50143110938 failed at the owner-mods download step again (intermittent).
- Next: reduce noise before any A/B (repeat ≥3 runs per arm) or change the join path itself.

## Noise measurement: same config, G1, view-distance 4, 20 bots, 300 s (current branch)
- Runs: 50338451869 (join worst p99 206.637 ms; mean p99 27.816 ms; max 469.565 ms; dropped 0), 50338477287 (160.554; 23.703; 751.028; dropped 0), 50338501609 (184.914; 29.378; 560.074; dropped 0).
- Together with the earlier identical runs 50140914174 (52.031) and 50335984211 (251.310): five runs, join worst p99 = 52, 251, 207, 161, 185 ms; median ≈ 185 ms.
- CORRECTION: the earlier reading "view-distance 4 is better (52 vs 256 ms)" is withdrawn. The 52 ms run was an outlier; the view-distance 4 vs 6 difference is not established by these runs.
- Consequence: any join-path change needs ≥3 runs per arm and a median comparison before it is called a gain.
- Runs were on separate runners of the same type, not one host.

## ParallelGC arm vs G1 baseline (view-distance 4, 20 bots, 300 s, same config)
- ParallelGC runs: 50340975086 (join worst p99 123.275 ms; mean p99 19.030 ms; max 431.544 ms; dropped 0), 50341000183 (210.985; 30.201; 440.361; dropped 0), 50342585207 (216.600; 31.512; 659.990; dropped 0). Run 50340951682 failed at the owner-mods download step (not counted).
- G1 baseline (5 identical runs, see the noise section): join worst p99 median ≈185 ms (range 52–251).
- Result: ParallelGC median ≈211 ms, range 123–217; overlaps G1. No reliable gain. ParallelGC is NOT adopted. Default stays G1.
- Runs on separate runners of the same type, not one host.
- Next experiment (the only one left on this path with a real chance): a Rust kernel on a join hot path with Java-oracle parity; the GC arms are closed.

## Why owner-mods fails at "download the owner mods" (2026-12-18)
- Root cause: the private mods repo `iZentric/horasio-mods` (default `mods_repo`) no longer resolves: `gh release view mods -R iZentric/horasio-mods` and `-R Game-Nation/horasio-mods` both return "Could not resolve to a Repository". Failing run: 50346928554 (step fails in about 1 s).
- The retry commit `aa13dbbd` was NOT the cause (reproduced without it); it is reverted by `0f44e577`.
- The earlier successful owner-mods runs used that repo before it disappeared; nothing in this branch deletes it.
- Needed from owner: restore `iZentric/horasio-mods` with release `mods` (the 20 original jars, names and sha256 as in docs/MODS-MANIFEST.md), or give the new repo name in `mods_repo`. Until then owner-mods cannot run; no server A/B is possible.
- Jar files are never committed (rule unchanged).

## Mods repo: blocked on repo creation (2026-12-18)
- The 20 original jars are present locally (`/home/user/private-mods`), `sha256sum -c SHA256SUMS.txt` = all OK (0 mismatches).
- `gh repo create Game-Nation/horasio-mods --private` returns "Resource not accessible by integration": the Actions/agent token cannot create repositories.
- Publishing the jars as a release of the public repo `Game-Nation/horasio` is NOT allowed (owner jars must stay private).
- Needed from owner (one step): create the private repo `Game-Nation/horasio-mods` (empty). Then the agent uploads release `mods` with the 20 jars + SHA256SUMS.txt and `owner-mods` runs again with the default `mods_repo`.

## Mods repo location (2026-12-18, owner says it is in the iZentric account)
- `gh api repos/iZentric/horasio-mods` → 404 for the agent token; `gh repo list iZentric` shows no mods repo (public repos only: horizon, horizon-server, ForgeRust, horasio-related study forks; no private repo visible).
- Creating `iZentric/horasio-mods --private` → "iZentric does not have the correct permissions to execute CreateRepository".
- `horizon` is a public repo (study project, not the mods): must NOT receive owner jars.
- Needed from owner: either the exact name of the existing private mods repo under iZentric, and grant the agent token access to it, or create `iZentric/horasio-mods` (private, empty) and grant access. Then release `mods` with the 20 jars + SHA256SUMS.txt.

## iZentric/horasio-mods (2026-12-18)
- The repo exists now: `iZentric/horasio-mods`, private=false (PUBLIC), archived=false.
- The agent token cannot read its release `mods` ("Resource not accessible by integration").
- Owner jars must not live in a public repo. Needed: make it private; grant the agent token access (or confirm it is the mods repo to use). Then the agent uploads release `mods` (20 jars + SHA256SUMS.txt) and runs owner-mods.
- If the owner already put jars in this public repo, they must be removed (owner decision).

## Mods download works through GH_AGENT_TOKEN in Actions (2026-12-18)
- Run 50351453509 (owner-mods, 20 bots, 300 s, minus-conn, view-distance 6, current branch): download step success (GH_AGENT_TOKEN reads iZentric/horasio-mods); boot success; dropped_during_hold 0; join-window worst p99 167.965 ms; mean window p99 25.807 ms; max 927.218 ms; LIGHTPROBE shutdown calls=57129534 total_ms=5102 ns_per_call=89.
- The sandbox `gh` login (token GH_TOKEN, user iZentric) has no access to iZentric/horasio-mods (404); the Actions secret does. So server runs go through Actions only.
- Earlier "mods repo gone" diagnosis (runs 50346928554, 50345053201) is withdrawn: those were run-level failures of the download step; the same step passes now.
- Numbers are a single run; noise across identical runs was ~5x (see the noise section), so no gain is claimed.

## LOAD-11 — 2 CPU / 4 GB pinned bot ladder (2026-12-18, turn 11)

Pin model: java alone in cgroup `horasio-target` (cpu.max 200000/100000, memory.max 4G); bots outside (remote players). Heap 3 GB, G1, minus-conn, view-distance 6, hold 300 s.

| bots | run | joined | dropped | TPS samples | steady p99 median (excl join window) | CPU % of one core | RSS KiB |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 20 | [50380107820](https://github.com/Game-Nation/horasio/actions/runs/50380107820) | 20 | 0 | 20.000 | ~7.1 ms | 23 | 2906680 |
| 28 | [50380112348](https://github.com/Game-Nation/horasio/actions/runs/50380112348) | 28 | 0 | 20.000 | ~8.3 ms | 25 | 2923916 |
| 36 | [50380117149](https://github.com/Game-Nation/horasio/actions/runs/50380117149) | 36 | 0 | 20.000 | ~10.3 ms | 30 | 2948024 |
| 48 | [50380121331](https://github.com/Game-Nation/horasio/actions/runs/50380121331) | 48 | 0 | 20.000 | ~15.5 ms (worst steady window 17.8) | 51 | 3027452 |

All steady tick p99 windows < 50 ms at every rung including 48 held players. Join-window p99 still spikes (119–528 ms). GC max pause 92.9 / 121.5 / 93.6 / 159.3 ms; 0 full GCs. Commits: `d9f1cf1` pin, `093d9fd` server-only cgroup, `0ba0334` bash -e hold fix.

---

## CHUNK-12 — oxihybrid flag A/B at 48 bots (2026-12-18, turn 12)

The `oxihybrid` input (commit `d1f746c`) builds `oxihybrid-core`, places the jar
in `mods/`, and boots with it; `oxihybrid=false` is the same stack without the
jar. The first two A-arm attempts joined **0 of 48** because a mixin poisoned
`NettyCompressionEncoder` (`MixinTransformerError` in the probe line):

- `50382837636` (5-mixin config): 0/48. `fe0dbc1` removed `PacketDeflateMixin`
  — its own register has said "NOT IN THE CONFIG" since 2026-12-15 and the
  owner pack `545da0c` re-added it against that register.
- `50409369368` (`PacketDeflateMixin` out, `NetworkCompressMixin` alone on the
  class): still 0/48, same error — the header's "alone, therefore fine"
  argument was falsified; `32d0516` removed it too.

Valid A/B after the fix — 48 bots, minus-conn, view-distance 6, hold 300 s,
heap 3 GB, G1, pin=true, all six runs 48/48 joined, dropped 0:

| arm | run | steady p99 median (excl join) | CPU % one core | notes |
| --- | --- | --- | --- | --- |
| A (mod) | [50412379662](https://github.com/Game-Nation/horasio/actions/runs/50412379662) | 51.2 ms | 98 | A3 outlier: stalls 3 lines max 6759 ms — queued as ATTRIB |
| A (mod) | [50413972855](https://github.com/Game-Nation/horasio/actions/runs/50413972855) | 12.1 ms | 41 | |
| A (mod) | [50413992466](https://github.com/Game-Nation/horasio/actions/runs/50413992466) | 11.3 ms | 41 | |
| B (no mod) | [50412390284](https://github.com/Game-Nation/horasio/actions/runs/50412390284) | 13.3 ms | 33 | |
| B (no mod) | [50413982615](https://github.com/Game-Nation/horasio/actions/runs/50413982615) | 16.0 ms | 58 | |
| B (no mod) | [50414002574](https://github.com/Game-Nation/horasio/actions/runs/50414002574) | 13.6 ms | 46 | |

Arm medians: A 12.1 ms / 41% CPU, B 13.6 ms / 46% CPU; turn-11 baseline
(`50380121331`, no mod) was ~15.5 ms / 51%. **Verdict: parity within the
measured run-to-run noise — no gain claimed, no regression.** The A3 outlier
(one run at 51 ms / 98% CPU with a 6.8 s stall on identical config) is not
explained; do not quote the mod's median until ATTRIB runs.

Kernels active under the flag: `afk_idle` JNI (one call per tick, confirmed in
the hook line), `long_map` reachable via `NativeLongMap` callers;
`packet_zlib` stays out — its register requires a whole-frame hook plus a
round-trip test, and on this JDK the probe reports "packet input NOT readable"
so the kernel would decline anyway. `NetworkCompressMixin` returns only after
MethodProbe prints `func_179299_a(I)V` bytecode containing `new Deflater`.

Infra kept: GitHub stores at most 50 annotations per check run (run
`50382837636` emitted 57; the six dropped were exactly the boot-line
diagnostics) — gc pauses now join into one annotation, the boot-line grep
matches Mixin's actual wording (`NoClassDefFound`, `Redirector`,
`Critical injection`) and takes the last six lines, light probe keeps one line.


---

## COMPRESS-13 — NetworkCompressMixin returns on bytecode evidence (2026-12-18, turn 13)

The register asked one question of the real jar: does `func_179299_a(I)V`
contain `new Deflater`? The workflow now javap's the exact jar `RUNJAR`
launches and answers it as an annotation. Run
[50417438319](https://github.com/Game-Nation/horasio/actions/runs/50417438319):

- `new Deflater sites=1 in: public net.minecraft.network.NettyCompressionEncoder(int)`
- `func_179299_a: aload_0; iload_1; putfield field_179301_c; return` — a
  threshold setter that never reallocates the compressor.
- The constructor body shows `new #27 // class java/util/zip/Deflater` followed
  by `Deflater."<init>":()V` — **vanilla constructs it with no arguments**, so
  the previous `oxi$levelOne(int, boolean)` redirect could not have matched this
  jar in any method. That is the full cause of run `50409369368` (0/48 joined,
  `MixinTransformerError`): `defaultRequire: 1`, zero targets.

The injection moved to `<init>(I)V` `RETURN` and calls
`CompressLevelHook.onEncoderBuilt`, which does `setLevel(1)` on the object
vanilla already built (`field_179300_b`, verified `private final`) — no
constructor-argument descriptor to guess. Commits `540e809` (java) and
`cc1e4e7` (ci: ctor body in the bytecode annotation + shutdown-counter grep).

Proof, both arms 48/48 joined, dropped 0:

| arm | run | steady p99 median | p50 median | CPU % | register conditions |
| --- | --- | --- | --- | --- | --- |
| A (4 mixins, level 1) | [50419470652](https://github.com/Game-Nation/horasio/actions/runs/50419470652) | 14.064 ms | 9.135 ms | 53 | class readable (`handler$zcn000$oxi$levelOneTail` in probe list); shutdown `packet compression level: 48 Deflater(s) at level 1, 0 left at the requested level` |
| B (no mod) | [50419479860](https://github.com/Game-Nation/horasio/actions/runs/50419479860) | 13.102 ms | 8.081 ms | 46 | — |

48 Deflaters at level 1 = one per joined connection, zero passthrough: the
round-trip half of the register is met, so the mixin stays in the config.
Level-1 cost sits inside the turn-12 noise band (11.3–16.0 ms across six
arms); no gain claimed and no regression. `PacketDeflateMixin` stays out on
its own whole-frame register. Queued: ATTRIB (the A3 outlier) and LEVEL1
(isolate level-1's own cost with 3 runs per arm).

## ATTRIB-14 — who burns the core, and can LEVEL1 be seen at all? (2026-12-19, turn 14)

**What shipped** (`c3ff7ae` + `7e665ef`): `tools/ci/thread_cpu.py` — two 90 s
`utime+stime` deltas over `/proc/<pid>/task` during the hold, one annotation
per window: `sum` as percent of one core (cross-checks `CPU_PCT_ONE_CORE`)
plus the top 12 threads. Local gate: sampled a busy-loop process ->
`300t = 100.0% of one core` in 3 s. Plus `STEAL_PCT` (host /proc/stat steal
over the hold window) riding the `cpu and rss` annotation; validated on run
`50423652906` -> `STEAL_PCT=0`.

**The batch (7 runs, 48 bots / 300 s / G1 3g / pin / minus-conn; A = 4-mixin
oxihybrid, B = no mod):**

| run | arm | CPU% | probe ns/call | p99 steady med ms | GC pauses/max ms | thread-sum w1/w2 % | joined |
|---|---|---|---|---|---|---|---|
| 50422026604 | A1 | 38 | 69 | 13.83 | 37 / 104.3 | 35.8 / 35.5 | 48/48 |
| 50422043249 | A2 | 65 | 121 | 17.66 | 42 / 122.8 | 56.4 / 52.1 | 48/48 |
| 50422060246 | A3 | 35 | 87 | 11.69 | 41 / 125.2 | 26.9 / 38.1 | 48/48 |
| 50423652906 | A4 | 39 | 105 | 12.49 | 42 / 161.6 | 31.7 / 39.7 | 48/48 |
| 50422034910 | B1 | 67 | 126 | 20.93 | 41 / 97.4 | 57.9 / 59.5 | 48/48 |
| 50422051556 | B2 | 66 | 117 | 21.03 | 48 / 156.2 | 53.9 / 61.8 | 48/48 |
| 50422068639 | B3 | 45 | 117 | 11.01 | 41 / 181.0 | 35.6 / 39.8 | 48/48 |

Steady = windows 2..visible p99 median (window 1 carries the join). All 7:
drop 0/48; every A run `packet compression level: 48 Deflater(s) at level
1, 0 left at the requested level`.

**ATTRIB findings:**
1. **No burner thread anywhere.** Even the hottest run (B1, 67%) is a
   spread: Server thread 26-29%, 4x Netty Epoll 7-11% each, C2 15-18% in
   the second window, GC threads <0.2% each, VoiceChat ~0.2%. Sums
   cross-check CPU_PCT (35.8 vs 38, 57.9 vs 67, ...).
2. **A3's 98% did not recur in 7 tries.** Its signature (probe, GC, join,
   ticks inflated together) plus the no-burner pattern in every run
   bounds it as a runner/host event, not an in-JVM thread run amok.
   STEAL_PCT=0 on the validation run says it is not scheduling denial
   either — remaining axis is co-tenant cache/frequency, for which
   LIGHTPROBE ns/call is the practical per-run speed covariate.
3. **Runner condition confounds A/B at n=3.** probe 69..126 ns/call and
   CPU 35..67% move across BOTH arms and track p99 (11..21 ms). Arm
   medians A 13.16 (n=4) vs B 20.93 (n=3) are NOT a mod verdict — A
   drew the cooler runner (CPU med 38.5 vs 66). Probe-normalized p99:
   A 0.119..0.200 vs B 0.094..0.180 — overlapping, no signal.
4. **LEVEL1 (the 4-mixin arm's second job):** 13.16 ms median vs
   turn-12's 3-mixin 12.13 — bands overlap (turn-12 B was 13.64);
   neutral: no gain, no regression beyond noise. NetworkCompress stays
   registered on its parity proof (counter 48 in 4 runs).

**Method for the next batches:** dispatch A/B interleaved, then compare
only condition-matched pairs (LIGHTPROBE ns/call within ~10%) or report
probe-normalized p99; keep the thread windows — two annotations, and they
are what would name the next A3. Queued next: LOAD repeat-48 median with
that pairing rule; then HYBRID same-pin vs alternative hybrid, COMPAT
keepAliveError, STUDY permissive Rust idea, INFRA `contents: write`.

## LOAD-15 — repeat-48 medians + condition-matched pairs, and the WILD front (2026-12-19, turn 15)

**Batch (3 interleaved A/B pairs, 48 bots / 300 s / G1 3g / pin / minus-conn;
A = 4-mixin oxihybrid, B = no mod; all 48/48, counter 48 on every A,
STEAL_PCT=0 on all six):**

| pair | run A | A p99 med | A CPU/probe | run B | B p99 med | B CPU/probe |
|---|---|---|---|---|---|---|
| 1 | 50426133238 | 11.753 | 38 / 91 | 50426143134 | 10.063 | 39 / 73 |
| 2 | 50426152745 | 20.444 | 68 / 91 | 50426163756 | 13.080 | 41 / 106 |
| 3 | 50426175417 | 12.799 | 44 / 94 | 50426186797 | 13.430 | 43 / 127 |

Steady = windows 2..visible p99 median; GC max 95–173 ms, 0 full GCs.

**LOAD repeat-48 (the queue item), pooled over every 48-bot run kept so far:**
- Best build (A, 4-mixin): n=9 → median **12.80 ms** (range 11.69–20.44),
  CPU median 41%.
- No mod (B): n=10 → median **13.36 ms** (range 10.06–21.03), CPU median 45.5%.
- Bands overlap completely → parity; no gain claimed, no regression.

**Condition-matched pairs (LIGHTPROBE within ~10%, unique runs, pooled):**
A 69v B 73 → +3.77 ms; A 105 v B 106 → −0.59; A 121 v B 117 → −3.37.
Median delta −0.59 ms ≈ zero: with the host held roughly constant the mod
effect disappears into ±4 ms of residual noise. The pairing rule works as a
discipline (it forced the CPU-matched pair 3, Δ −0.63) but n=3 matched
pairs still cannot resolve a sub-4 ms effect.

**ATTRIB follow-through:** A2t15 burned 68% CPU at probe 91 (breaking the
turn-14 probe↔CPU correlation) and the thread windows named the anatomy:
Server 22.6→26.8%, C2 4.7→14.6% (second window), 4× Netty ~8–9%, GC <0.2%
— no burner; C2/JIT is the largest non-Server consumer during hold.

**WILD (turn 15 = 5th-turn WILD):** `experiments/mc-proxy` — zero-dependency
transparent TCP front (BRIEF's own first WILD example), rung 1 = prototype +
oracle. Gate green: run [50426723742](https://github.com/Game-Nation/horasio/actions/runs/50426723742),
test rc=0 / build rc=0, 2/2 e2e (byte-for-byte echo, counters agree with
client AND backend, backend-down → client EOF). SYNTHETIC loopback: 64 KiB
roundtrip 629 µs = 4.8 ns/byte. NOT on any live path; no perf claim.

**Standing task done:** all 22 projects from dayssincelastrustmcserver.com
recorded in `docs/study/RUST-MC-LEDGER.md` (names/links/dates only; study
files exist for BeichenMC, Horizon, Infrarust, Steel MC, PicoLimbo, FerrumC).

**QUEUE next:** HYBRID same-pin vs alternative hybrid (pair.yml lane) —
COMPAT keepAliveError — STUDY permissive Rust idea, now with the 22-project
ledger (Pumpkin/Hyperion tick-loop reading first) — WILD rung 2: load-gate
mc-proxy overhead under 48-bot traffic before any path decision — INFRA
`contents: write` log tails.

## NET-16 — mc-proxy rung 2: the front under real 48-bot traffic (2026-12-19, turn 16)

**Harness** (5487ede, 37a95c5, e7aa16a, 2c07d97, 4113731): `proxy` input in
owner-mods — mc-proxy built in-job (zero deps), started
`127.0.0.1:25566 -> 127.0.0.1:25565`; bots take 25566 while java, RCON,
ping and tickprobe stay on 25565 (the server itself is measured directly);
the front joins `horasio-target` when pin=true, so it shares the 2-CPU
budget; `PROXY_CPU_PCT` over the hold window rides bench.env. Two harness
findings on the way: (a) `::notice` lines emitted from the hold block never
reached GitHub — six runs produced PROXY_CPU from the same block while the
plain echo two lines later did — so the log emit moved to the GC-summary
step, which annotates reliably; (b) three separate proxy lines then pushed
runs into the 50-annotation ceiling (V7 stored 48 and lost its hold-step
join/bots lines), so the proxy now pays for one merged line.

**Batch: 7 via-proxy + 5 direct runs, 48 bots / 300 s / G1 / 3g / pin /
minus-conn / oxihybrid=true, STEAL_PCT=0 everywhere:**

| pair | direct run | D p99 | D probe/CPU | via run | V p99 | V probe/CPU/proxy |
|---|---|---|---|---|---|---|
| 1 | 50428360443 | 14.119 | 92/49 | 50428369526 | 15.038 | 119/43/9 |
| 2 | 50428378329 | 11.624 | 94/39 | 50428387941 | 15.256 | 91/41/10 |
| 3 | 50428397842 | 11.844 | 108/41 | 50428407563 | 11.067 | 98/36/7 |
| 4 | 50429855966 | 11.654 | 91/40 | 50429867061 | 38.522 | 177/80/27 |
| 5 | 50429878598 | 9.831 | 67/33 | 50429889646 | 32.275 | 138/64/19 |
| — | — | — | — | 50431422103 | 19.118 | 78/51/17 |
| — | — | — | — | 50432891434 | 18.003 | 70/44/14 |

**Rung-2 answers:**
1. **The front holds: 7/7 via runs 48/48 joined, drop 0, compression
   counter 48** — real Forge handshake and play traffic through the Rust
   pump; last stats line `conns=96 active=48` (48 live at kill; the 96
   accepts = two connections per bot, login then play).
2. **Cost: PROXY_CPU median 14% of one core** (7/9/10/14/17/19/27 — the
   hot runs pay more), sitting next to java's 33–80% inside the pin.
3. **Tick p99 — matched pairs only** (probe within 10%: 94v91, 108v98):
   +3.63 / −0.78 ms → **median +1.43 ms, not resolved from zero (n=2)**.
   Arm medians D n=5 = 11.654 vs V n=7 = 18.003 are confounded: batch 2's
   via runs drew the hot host window (probe 138/177) while their direct
   partners ran cool (67/91).
4. Known counter flaw for rung 3: `up`/`down` add only at pump EOF, so
   `up=1392 down=169344` covers the 48 short-lived first connections, not
   the 48 active ones — count per chunk next.

**Gate verdict:** functional PASS; overhead ≈ +1.4 ms p99 (unresolved)
and ~14% of a core. Pure forwarding does not pay for itself — rung 3 must
give the front something to OFFLOAD (status pings, connection limiting,
keepAlive termination) before any path decision. Still not on a live path.

**Also this turn:** pair.yml was DISABLED — the old comment misdiagnosed
the API 422 ("does not have workflow_dispatch") as a GitHub-side mismatch;
`PUT .../workflows/445232098/enable` fixed it and pair run 5 (catserver
stock vs rust, 100 bots) dispatched as 50428908382, queued for a runner —
harvest next turn. mc-proxy's own gate re-ran green on the flush fix
(50429857027).

**QUEUE next:** harvest pair 50428908382 (HYBRID) — COMPAT keepAliveError —
STUDY permissive Rust (22-project ledger, Pumpkin/Hyperion first) — WILD
rung 3 (offload design + per-chunk counters) — INFRA `contents: write`.

## HYBRID-17 — pair run 5: mixin fix, handshake wall, and the logs that prove it (2026-12-19, turn 17)

**Sandbox incident (recovered first):** between turns the workspace `.git`
was re-cloned to the branch base (545da0c) while the working tree kept the
session's files — `git fetch` + `reset --hard
origin/arena/3d03ff18-horasio` restored full history from the remote tip
(9bebf9f); the tree was a strict subset of the remote, zero content lost.

**pair.yml unblocked twice:**
1. Run 50428908382 sat `queued` with 0 jobs for 2 h while later runs
   completed → superseded by re-dispatch 50435888378.
2. 50435888378 `mod` job failed exit 1: `build_mod.sh` refuses to pack the
   mixins when `MIXIN_SERVER_JAR` is unset, and pair.yml never set it →
   fixed with the exact owner-mods recipe (fetch_mixin_jar + export) in
   `c6db3d1`; **mod green after the fix** (50436146826).
3. Cells of 50436146826 both failed — the failure-commit pattern delivered
   the logs into the repo (`bench/lineup/2026-12-19/failures/*/reason.txt`,
   commits f46d34f / e139989):
   - **stock**: server boots fine (84 s, idle 2.1% CPU / 1450 MB,
     tps 20.000, tick p50 0.065 ms) but **0/100 bots joined** — every bot:
     `DecoderException: CLoginStartPacket ... found 30 bytes extra`.
     The FML2 marker path is already in loadbot.py, the strict-server
     pre-flight passes, and the Dec-10 pair runs failed the same way →
     third failure of this cell across history.
   - **rust**: **never reached Done** — boot.log ends in a 32 KB/s
     download crawl; no handshake data at all.

**Verdict on the pair lane:** the handshake sits on the 3-strikes line —
a 4th dispatch without a bot-protocol fix would repeat it. The
login/keepalive family moves to COMPAT (already queued); pair waits for
that fix. The idle numbers it did measure (2.1% CPU, 1450 MB at 0 players)
stay as context, not results.

**NET carry-over shipped:** per-chunk byte counters (`f43b638`) — EOF-only
counting hid the 48 active connections (`up=1392` while `active=48`); e2e
now polls for live bytes before the client closes; gate green
[50436023546](https://github.com/Game-Nation/horasio/actions/runs/50436023546)
(2/2 tests, SYNTHETIC loopback 78.7 ns/byte).

**COMPAT started:** repro run 50438202021 — `mods_mode=owner` (20 jars),
5 bots, 60 s, unpinned (the historical keepAliveError configuration) on
today's instrumented harness (thread windows, steal, GC) — next turn
reads which threads and ticks coincide with the drops.

**QUEUE next:** COMPAT keepAliveError (repro 50438202021 in flight) — pair
4th attempt only after a loadbot protocol fix — STUDY permissive Rust —
WILD rung 3 offload design — INFRA `contents: write`.

## COMPAT-18 — keepAliveError split complete: connectivity kills idle players at 30 s (2026-12-19, turn 18)

**Answer (2 runs, .live/bots-tail.txt is the source of truth):** the server stops sending keep_alive the moment the hold starts; every bot dies on nmp's 30 s client timeout with `ka_age_ms` 30000-30002 while BOTH ends are healthy — bot loop_lag max 34-37 ms (idle and walk), server GC max 77.5 ms / no full GC / probe 84 ns. Walk traffic does not help (repro 50442335830: silence 898→60,917 ms monotonic, same deaths) → the sender is broken, not starved. Bisect standing: connectivity-2.4 required (minus-conn 0/5, cgm-C1 5/5 ×2, cgm-C2 0/5).

**This is a real-player bug:** any idle player on the owner's release server gets kicked at 30 s.

**Next COMPAT item (queue):**
1. Decide the fix lane: (a) owner/upstream report to connectivity (per-packet encoder mixins break the KA send path; ARR — no code copy), (b) CatServer/Forge keepalive config if one exists (study), (c) nmp `keepAliveTimeout` raise as a client stopgap (documented as hiding the bug, not fixing it).
2. Metric-validation run: minus-conn control with `keepalive_silence_max_ms` should oscillate ~15 s instead of climbing — proves the metric on the known-good config (one owner-mods dispatch, default mods_mode).
3. Thread-window correlation is closed: not needed for this split (both ends measured healthy directly). If a future stall-type drop appears, shorten thread_cpu windows to ≤30 s so files complete inside a 60 s hold.

**Infra closed this turn:** `contents: write` granted + `.live/bots-tail.txt` publish step (mod-jar pattern) — the hold step's ::notice channel is dead (3 repros = exactly 41 stored annotations, stable missing set); logs now flow to the repo on every run. `motion` input added (idle|walk).

**Runs:** https://github.com/Game-Nation/horasio/actions/runs/50441348808 (idle, deaths) · https://github.com/Game-Nation/horasio/actions/runs/50442335830 (walk, discriminator) · earlier repros 50438202021 / 50439610985 / 50440277876 (5/5 ×3)

## COMPAT-19 — fix lanes closed, the last unknown is the packet name (2026-12-19, turn 19)

**Done:** metric validated on minus-conn (silence oscillates 0.9→14.9 s, KA cadence ≈14.7 s, 5/5 held, deaths []); config lane closed (no keep-alive key in connectivity-common.toml — disconnectTimeout=60 is its own kick); upgrade lane closed (2.4-1.16.5 = last 1.16.5 build, CF 3510357); mixin inventory + full packetsSummary census published to `.live/conn-study.txt`; 5 more owner repros all 5/5 at ka_age 30000-30003 ms.

**Next (queue head):** name the server-side `I`/`bZ` count=20 candidates — `connectivity packetsPlayer OxiBot005 5 0` and/or `connectivity printpacket I` (lands in latest.log → publish it) — then: count=20 are play keep_alives → ENCODER/handler drops them → own-KA-pinger cannot help → production fix = drop connectivity (bench already on minus-conn, measured healthy) or a from-scratch tiny KA+login-limits mod; count absent → SENDER never fires → our own KA pinger (reimplemented from Purpur's public alt-keepalive description, 1/s, no code copied) inside oxihybrid-core is viable and becomes the A/B.

**Infra closed:** publish = save → reset --hard → restore only ours (the soft-reset reverted two other workflows' tails once; restored); rcon_cmd.py + page sweep in CI; `contents: write` was granted turn 18.

**Runs:** 50443705503 (minus-conn validation) · 50447112813 (latest owner repro + 12-page sweep) · 50444049001/50445278822/50445942461/50446457805 (owner repros + probes)

### Goal Cup (owner, 2026-12-20)
Owner participă la **Goal Cup — Edition 01 / Global · Online**, start
**2027-01-23 00:00 UTC**, format „One prompt. One agent. One week" (168/168
locuri). Proiectul nostru trebuie **terminat și funcțional până la
2027-01-16** (termenul blocat), ca să intre în cupă cu cel mai bun build.
Toate modificările se împing pe GitHub cu mesaj de commit + scoreboard pe
issue #52, ca ceilalți agenți care iau același proiect să vadă fiecare
schimbare — ghidul complet: `docs/AGENT-GUIDE.md`.

### item5 bisect single-plugin + inlocuitor (dupa item4)
4. (RASPUNS 2026-12-20) orice plugin prabuseste oxihybrid-perf la 100: 6pluginuri=7/100, {Vault,ProtocolLib}=7/100, {EXx4}=0/100, 0=100/100 (50627737319); profilul perf nevinovat. ramas: NUMESTE vinovatul single (ProtocolLib intai - calea de pachete pe rust) + gaseste inlocuitorul/dezactivarea -> 14 pluginuri FUNCTIONALE pe hold ~100. tinta masurabila: hold oxihybrid-perf cu toate cele7 fetchabile care trece ~100 (azi: 7/100). Ateptat: `gh workflow run hold.yml -f jars=oxihybrid-perf -f plugins_omit="<toate mai putin unul>"` cate unul.

### item6 cursa Timed-out (dupa item5)
5. (2026-12-20) prabusirea cu pluginuri = RACE: tin 2/9 cu pluginuri vs 4/9... 4/4 fara; heap3G n-a ajutat (50634040040=0/100); GC 7.5s apare si cand tine (50635513934=100/100) => cauza reala e kick-ul `Timed out`/`Flying is not enabled` (sync bot/server). ramas: (a) esantionare steal-time (/proc/stat st) in RAPORT - daca VM-ul e vecin zgomotos, pluginurile ne aduc la granita; (b) la urmatoarea prabusire citim cadrul Server thread din notice (infra gata: d2f9301+dd3fd4d); (c) HOLD_DIAG_CLIENT=protocol = discriminare bot-side vs server-side; (d) 3 replici pentru rata exacta. tinta: rata de prabusire cu 7 pluginuri < 10%.

### item7 bot-side dupa discriminare (dupa item6)
6. (2026-12-20) protocol+6pluginuri = 100/100 (50641437063) vs mineflayer+6 = 2/9 => serverul tine, clientul de bench cade. ramas: (a) motion=idle pe mineflayer+6 (hold.yml input motion, default walk) - daca tine, bot-side = pathfinding; (b) BOT_CONNECT_SPACING_MS wiring (join-urile simultane); (c) CPU/RSS al proceselor de boti in HOLD_STATUS (sunt masurati?); (d) cu bench-ul stabil: curba de capacitate oxihybrid+toate cele14 pluginuri (7 fetchabile pe runner + cele7 locale doar pe owner pack) si claim-ul de capacitate pentru GOAL. tinta: mineflayer 100/100 cu 6 pluginuri de 3/3 incercari.

### item7f dump triggered + ramp (dupa item7)
7. (2026-12-20) walk cade cu ORICE: native ON 3/11, native OFF 0/100 (50649777537, exonerat rust), allow-flight nu ajuta (14/100), 0 pluginuri push-run 69/100. idle = 2/2. bot health: gap 25-36s = serverul tace, botii sanatosi (lag<200ms), Server thread parcat, fara lockuri, steal 0. suspect ramas: furtuna de join la rung3 (70 join-uri) blocheaza trimisul keepalive. ramas: (a) dump TRIGGERED - watcher pe HOLD_STATUS keepalive_gap_max_ms>20000 care porneste jcmd in momentul exact; (b) BOT_CONNECT_SPACING_MS wiring = ramp mai lenta; (c) daca spacing repara walk => capacitatea reala se masoara cu walk lent; tinta: walk 3/3 held cu spacing.

### item7h declararea configului + chunk IO async (dupa item7f/g)
8. (2026-12-20) cauza radacina NUMITA de dump-ul triggered: bulk chunk IO pe firul principal la rung3 (cadrul: PalettedContainer<-ChunkSerializer<-ChunkManager). walk: 3/11 fara fix, 2/3 spacing500, 1/1 spacing500+heap3G (GC 3.2s = record). ramas: (a) spacing500+heap3G x2 replici -> declar configul de walk functional; (b) curba de capacitate owner: oxihybrid + 14 pluginuri + configul declarat; (c) fixul real de performanta: chunk IO async harvesuit din Paper (RegionFileIO) - tinta pentru Nivelul urmator, termen 2027-01-16.

### item7i separarea nativ ON/OFF la configul stabil (dupa item7h)
9. (2026-12-20) spacing+3G: nativ ON 1/2 (50660002994 cazut, GC 3.6s, semnatura collision/MovePlayer), nativ OFF 1/1 (50661238660 held). doua semnaturi: chunk IO bulk + VoxelShape/AABB pe handleMovePlayer. ramas: (a) inca 2 mostre nativ ON spacing+3G -> daca cade constant, tinta de fixat = calea de collision/mixins din Entity; (b) cu configul declarat: curba de capacitate 30-60-100-150; (c) owner 14 pluginuri pe configul declarat.

### item7k capacitatea oficiala + research Arclight (dupa item7i/j)
10. (2026-12-20) nativ ON 1/4 vs OFF 1/2 la spacing+3G => rust nevinovat, Arclight mixin chains = tinta; spawn-limits n-a ajutat (0/100); 60 playeri au trecut in TOATE rularile walk. ramas: (a) curba 30,60,100,150 pe configul declarat (spacing+3G+allow-flight) -> plafonul exact; (b) owner 14 pluginuri la 60 (targetul "2x" daca baza e 30); (c) regula 3-esecuri: cauta ce au facut altii cu Arclight 1.16.5 la entity-tracker/spawn/move pe firul principal (async? config? alte hibrize Mohist/Magma pe acelasi set).

### item7l MCMT entity-only - INCHIS: DROP cu dovada (2026-12-21)
11. (2026-12-21) CAUZA RADACINA a 3 esecuri mcmt = `bench/lineup/modpack/mods/` lipsea in checkout (fetch_server_mods dezactivat) -> cp arm-B murea exit 1; fix: mkdir (0460c4d) + trap EXIT cu tail-uri (2c9d9e2) + retry warmup. Dupa fix, **mcmt-entity-debug x2 (50775658855, 50778738990) = INVALID identic**: `BROKE at 7 -- held 0 of 7`, CPU 0.1-0.2, GC ~2s, config aplicat (paraMax=2, disableEntity=false), zero FATAL => **serverul se blocheaza la 7 boti = DROP MCMT** (ciclu complet: harness x3 + real x2). Infra castigata: recover `raw-receipt` + `receipt_grep=tail` (citeste receipt-uri prin blocajul CDN + cap 10 annotations). Nu se re-incerca MCMT (regula 3-esecuri + 2 reale).
### item7m swap hibrid: Mohist 1.16.5 (dupa item7l)
12. (2026-12-21) Research: **Mohist 1.16.5 = ACTIV** (mohistmc.com/downloads, GPL-3.0, build-uri 1.16.5-1237+, optimizari Paper revendicate dar FARA benchmark independent; Java 8/11 de verificat la boot) vs Magma 1.16.5 = EOL + AGPL (read-only) => **Mohist = candidatul de swap**. Task: (a) lineup Mohist 1.16.5 in hold.yml/lineup pe modurile owner + 14 pluginuri, aceeasi rampa 30,60,100,150, config declarat (spacing500+3G+allow-flight); (b) A/B acelasi set pe Arclight baseline (60 constant / 100 cade = referinta); (c) daca Mohist >= Arclight la boot+compat+60 playeri => candidat pentru best build; daca nu, ramane Arclight si cautam parghiile de pe main-thread (cele 4 semnaturi). Owner permite schimbul de hibrizi.

## QUEUE (refresh dupa loop 108, 2026-12-27)

1. ~~STREAM + LEAK deep-dive (109)~~ GATA (rs-61): framing fix + mallopt/trim; storm p50 64ms trade-off notat: BufferedConn (drain fara taiere frame-uri),
   smaps breakdown (anon vs arena), malloc_trim periodic (arena glibc nu se intoarce la OS),
   stats server la 5 s. Critic: STREAM 0 chunks noi (rs-58), LEAK +0.126 MB/ciclu.
2. worldgen wiring (kernel compilat in chunk gen, dupa variatia de la 104).
3. redstone minimal in Rust (paritate cu hibrider pentru pluginurile de protectie).
4. pagina GitHub frumoasa (imagini + badge-uri + grafice) — cerinta owner.
5. catch-up ops: refresh binare la release `oximc-bins-20261227` (--clobber).

## 2026-12-28 14:50Z — unirea liniilor (tag `fin-uniune-1`), facuta de agentul-2

- **Ce am gasit la celalalt agent (si acum e corectat):** `backup/loop151-20261228` = 25 nuclee / 22 `.so`, dar **zero RustThrottle, zero ServerSideOnly, zero surface-gate**. Adica release-ul `versiunea-finala-1.0` contine jarul care la 30 de jucatori e cu 18,5 % mai lent (masurarea noastra, CI +0,05..+1,14) si care nu declara Forge-ului ca e server-side.
- **Ce face unirea:** baza = linia lui (pune `gc_free`, `heightmap_codec`, `light_full`, `limbo`, `redstone`), peste care vin `gc_arena` + `item_stack` (ale mele), `RustThrottle` pe toate cele 3 cai de intrare, `ServerSideOnly` in constructor, `tools/ci/surface-gate.py` + `verify_client_compat.py` ca garda, si `docs/{HIBRID-RUST,PERFORMANTA-24H,RACHETA}.md`.
- **27 de nuclee declarate, ~24 `.so`.** Build + release: workflow-ul `final.yml` pe tagul `fin-uniune-1` (gazduit, cu cauzele pe #68).
- **NEXT (neredactat):** apasa `light_full` si `gc_free` pe caile reale de chemare (call-site), apoi AI/hoppers; apoi A/B `mspt` pe 60/100/150 de boti cu noul jar ca cifra „3x” sa aiba numar.
