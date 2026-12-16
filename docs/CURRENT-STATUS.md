# Project handoff — read first

## Active scope — see `docs/NEXT.md`

`docs/NEXT.md` is the authoritative owner-directed queue. The fixed goal is an
isolated Minecraft 1.16.5 hybrid for the unchanged Forge client/mod jars and the
owner's mods + 14 Bukkit plugins, with honest CPU/RAM/tick/GC/player measurements.
Rust ports of profiled hot spots and the pinned 22-project audit may progress
without waiting for heavy bot/soak runs; the project audit must not block the
server path. The owner states they accepted the Minecraft EULA and authorizes
`eula=true` only for isolated test/bench servers. Never touch live data; verify
the actual scratch user, filesystem, network and cgroup limits before a launch.

The current full-pack candidate is **blocked** by eight missing/hash-mismatched
mod inputs and the absence of a verified Forge 36.2.42 hybrid runtime. The
prior bounded Arena-sandbox diagnostic is incomplete and is not a VPS,
full-pack, real-client or performance result. No valid full-pack stock/tuned
table exists. Read the queue and **OWNER NEEDS** in `docs/NEXT.md` before
choosing work.

Repository visibility is **public**. On this branch, 14 tracked plugin JARs,
89 `.live` files and 970 raw lineup logs/text outputs were removed from the Git
index but left on the local filesystem. Ignore rules protect future adds, not
Git history, old source archives, other branches or artifact downloads. As of
this check the default branch still contains 74 tracked `.live` files and four
lineup `.log` files; this cleanup is not yet on default. Old logs and binaries
have not been uploaded as Actions artifacts: on a public repository their
privacy and licensing cannot be assumed. Preserve them privately until an
access-controlled destination and content review are established.

The GitHub integration receives `403 Resource not accessible by integration`
for runner enumeration: the response says `administration=read` is required;
repository Actions variables similarly require `actions_variables=read`.
Account UI admin status does not give the installation those permissions.
GitHub's `main` and this fixed session branch currently have no common ancestor
(`git merge-base` and GitHub compare); no PR merge has been performed and no
history was rewritten. Resolving that needs repository-side reconciliation;
never force-push or merge unrelated histories implicitly. Review schedules
before activation. Explicitly paused inventory and 15 Rust-specific workflow
IDs are recorded in `docs/DAILY-LOG.md`.

The networked hosted verify-only [49616164970](https://github.com/iZentric/horasio/actions/runs/49616164970)
previously verified eight downloads against the manifest but discarded them;
there is **no verified private persistent cache**. Public-repository Actions
artifacts/cache are not a safe substitute for a private mod cache. The local
hybrid engine reports Forge **36.2.39**, not the requested 36.2.42; no suitable
36.2.42 hybrid runtime has been verified. The original 23.3% Lithium result was
an instrumented tick-method result on a partial pack, not a full-pack server
comparison; do not assume it is a proven gain for this goal.

[The live status page](https://oxihybrid-status.vercel.app/hibrid.html) contains
a deliberately unmeasured stock/tuned table. Production deployment from
`e637a8a0` was observed READY and the page fetched successfully; it records the
owner's explicit EULA confirmation without claiming a test. Do not replace
placeholders until same-load, isolated runs report CPU, RAM, tick p50/p95, GC
and run URLs and the original Forge client is tested; this is not a completed
comparison. Hygiene CI [49651524443](https://github.com/iZentric/horasio/actions/runs/49651524443)
passed without starting a server. An attempted pull request was rejected by GitHub
because the branch and `main` have no history in common.

This is a compact navigation and decision record, **not** a claim of a finished
server. The per-turn scoreboard is [STATUS #52](https://github.com/iZentric/horasio/issues/52);
[STATUS #51](https://github.com/iZentric/horasio/issues/51) remains the detailed
handoff. Update both when the state changes; preserve historical details and
run links in `docs/DAILY-LOG.md`, and keep best measurements in `docs/BEST.md`.
Check Git status, open issues and claims because this file is a snapshot, not a
live dashboard.

## Goal and scope

The authoritative goal, A–E scope and active queue are in `docs/NEXT.md`.
The unchanged Forge 1.16.5 client and original client mod JARs, owner's mods
and 14 Bukkit plugins remain acceptance criteria. Favor measured throughput and
low resource use; progress Rust ports of profile-backed hot spots without
waiting for heavy load tests. The full objective is **not achieved**.

## Current evidence

- **Track A, hybrid:** an incomplete private CatServer 36.2.39 diagnostic
  reached startup, but eight exact mod inputs were missing locally, LuckPerms
  failed, mod errors occurred and no client joined. A hosted verify-only audit
  found the eight inputs matched the manifest without retaining them:
  [49616164970](https://github.com/iZentric/horasio/actions/runs/49616164970).
  The complete candidate still needs private assembly and real Forge gameplay.
- **Track B, Rust Feather:** experimental Forge probe only, intentionally
  disconnects; registry synchronization, actual mod execution and Bukkit
  plugin hosting are absent. See `docs/TRACK-B-GAPS.md`.
- **RustNet:** a measured scratch-buffer reduction and refusal-corruption fix
  exist but are not deployed. Local 472-case SRG oracle sample passed; hosted
  standard kernel tests passed [49621216259](https://github.com/iZentric/horasio/actions/runs/49621216259).
  No demonstrated tick improvement for RustNet; bandwidth, full pack, real
  client and 24-hour operation unverified. `experiments/rustnet/README.md`.
- **Lithium experiment:** a partial-pack synthetic multi-rule test showed lower
  instrumented tick-method p95; tracker-only later did not. Neither is proof of
  a safe production win. See `experiments/gameplay-action-results.md`.

- **Clean-checkout hybrid baseline, commit `dcd31856`**: hosted `build.yml`
  [49762179374](https://github.com/iZentric/horasio/actions/runs/49762179374)
  passed after documenting the RustNet JNI safety contract that strict Clippy
  required. Rust tests, strict Clippy, release library/symbol checks and Java
  tests passed; the Arclight smoke reached its configured readiness checks.
  The server was Arclight 1.16.5 / Forge 36.2.39 with empty `mods/` and
  `plugins/`; this is only a baseline, not the owner's target pack or Forge
  36.2.42 client.
- **OxiHybrid smoke, same commit**: `mod-jar` push run
  [49762177252](https://github.com/iZentric/horasio/actions/runs/49762177252)
  passed its build and Arclight-load jobs. The checked-in load script gates on
  an `OxiHybrid backend` log marker, server `Done`, at least one synthetic bot
  joining, and the `full` bot joining and staying connected; it places only the
  OxiHybrid jar in a clean Arclight 1.16.5 server. The artifact and job-log
  downloads failed with EOF at the sandbox's non-allowlisted Actions-results
  hosts, so the exact marker/backend choice and bot/sweep counts could not be
  independently read. The gate accepts the Java fallback as well as native, and
  hook-sweep count is informational, not a success condition: do not claim
  native selection or a mixin effect. The separate AFK harness is not the
  plugin running in Bukkit and uses EssentialsX 2.20.1, not the owner's 2.19.7.
  None of these checks load the complete owner mod/plugin set, use a real Forge
  client, establish stability over 24 hours, or measure a production gain.
- **Clean-checkout build entrypoint, commit `febd0fce`**: `scripts/build.sh`
  orchestrates Rust workspace tests, strict Clippy, release libraries, the
  OxiHybrid Java mod build, packet-compression proof and jar inspection. The
  `mod-jar` workflow uses it on a clean Linux runner; [run 49764960967](https://github.com/iZentric/horasio/actions/runs/49764960967)
  passed the build, Arclight-load and AFK-bridge jobs. The load job is still a
  clean OxiHybrid-only synthetic smoke; it does not test the owner pack or a real
  client, and the exact backend marker/counts are not available from the run
  summary. This command is not the full Mojang/Forge server patch pipeline and
  is not byte-for-byte reproducible: `native/Cargo.lock` is absent and archive
  timestamps/dependency hashes are not pinned. Local execution is blocked by
  missing Cargo; CI executed it.
- **MET-01 synthetic process metrics**: hosted [run 49770084121](https://github.com/iZentric/horasio/actions/runs/49770084121)
  passed and uploaded `mod-load-resources-49770084121` (30,899 bytes). Its
  check-run summary reports 154 one-second samples across idle/smoke/shutdown
  (26/127/1), `jstat` heap samples 153/154, final CPU 0.67 cores / 16.75% host,
  RSS 1,710,804,992 bytes, heap 705,301,504 bytes, 55 threads, GC pauses
  162 / 2,132.85 ms, and namespace RX/TX totals 229,925,086 / 8,870,083 bytes.
  CPU and memory values are last-sample points, not averages/peaks; network is
  namespace-wide, not process-local. The raw artifact was not locally downloaded
  because the signed Actions-results host is outside the sandbox allowlist; the
  summary annotation is available. This is synthetic OxiHybrid-only evidence,
  not an owner-pack, real-client, 24-hour or performance result. The earlier
  run [49768432484](https://github.com/iZentric/horasio/actions/runs/49768432484)
  failed and its cause remains unknown. See `docs/NEXT.md` for the detailed
  evidence and limitations.
- **PERF-01 single-flag G1 comparison**: hosted ABBA [run 49806090258](https://github.com/iZentric/horasio/actions/runs/49806090258)
  at `9cfc4ccc54b94623be9d630ea467e6b8d0d48c1e` passed both 2G and 3G jobs.
  Recovery [49809624091](https://github.com/iZentric/horasio/actions/runs/49809624091)
  and [49809633484](https://github.com/iZentric/horasio/actions/runs/49809633484)
  confirmed all eight arms: live A default `ParallelRefProcEnabled=true`, B
  only explicit `false`, loopback-only listener, clean agent/no drops, four
  held-all shards, 118.65–119.15s sampled population, CPU/RSS and parseable GC.
  Results are mixed; no setting is promoted. This is synthetic public-subset
  evidence, not a product baseline, real-client proof or 24-hour/capacity result.
  Per-heap results and limits are in `docs/BEST.md` and `docs/NEXT.md`.
- **PERF-01 G1HeapRegionSize ABBA**: the 2G four-arm job passed in
  [49824337114](https://github.com/iZentric/horasio/actions/runs/49824337114),
  recovered by [49828433872](https://github.com/iZentric/horasio/actions/runs/49828433872).
  The 3G matrix job passed in [49820640933](https://github.com/iZentric/horasio/actions/runs/49820640933),
  with recovered summary [49823964335](https://github.com/iZentric/horasio/actions/runs/49823964335);
  the workflow as a whole failed because its 2G sibling was invalid. B set only
  the region size from ergonomic 1 MiB to explicit 8 MiB. Effects were mixed
  and no setting is promoted; a later 3G-only run [49828632159](https://github.com/iZentric/horasio/actions/runs/49828632159)
  failed because B arm 2 held 3/4 shards and is not a comparison. Full table,
  fixtures and scope limits are in `docs/BEST.md` and `docs/NEXT.md`.
- **Fresh profile after configuration tests**: [49833300708](https://github.com/iZentric/horasio/actions/runs/49833300708)
  passed JFR checks (30/30 synthetic bots, 1,296 Server-thread samples).
  Caller paths were recovered from its original JFR artifact in
  [49847444920](https://github.com/iZentric/horasio/actions/runs/49847444920):
  the top five remain Java FluidState/block access, VoxelShape stream iteration,
  EntityTracker collection removal, TicketManager FastUtil lookup and JDK map
  lookup. No bounded parity-testable Rust kernel was identified.
- **RUST-01 separate 100-bot profile traces**: `load-diagnostic`
  [49849171455](https://github.com/iZentric/horasio/actions/runs/49849171455)
  with caller recovery [49850671639](https://github.com/iZentric/horasio/actions/runs/49850671639),
  and `load-staggered` [49850883188](https://github.com/iZentric/horasio/actions/runs/49850883188)
  with recovery [49852663353](https://github.com/iZentric/horasio/actions/runs/49852663353).
  Both recorded 100 joins, but all four 25-player shard holds broke and only
  one bot remained connected at the end. Caller samples repeat Java HashMap /
  EntityTracker set updates; the run summaries are not stable-load/capacity or
  Rust-port evidence. Existing `long_map` A/B is slower than FastUtil
  (0.58–0.72×). No server change or gain; details are in `docs/NEXT.md`.
- **Lithium exploratory compatibility/actions ABBA**
  [49835252873](https://github.com/iZentric/horasio/actions/runs/49835252873):
  structured receipt recovery [49845494304](https://github.com/iZentric/horasio/actions/runs/49845494304)
  associates all four valid arms (A=2, B=2). Two-repeat A→B means: tick-method
  p50/p95 7.424/12.728→5.072/9.543 ms, CPU 10.5→9.5% host, RSS 2,564→2,562 MB,
  mean whole-run GC 101.5 / 1,511.936→85.5 / 1,358.916 pauses/ms; worst STW
  rose 72.607→91.175 ms. This is a combined unofficial Lithium + mixin-disable
  synthetic treatment, not an isolated Lithium effect or product result; it is
  not promoted. Raw artifact downloads still return EOF. Full details/limits:
  `docs/BEST.md` and `docs/AGENT-MEMORY.md`.
- **Architecture decision under the current owner rules**: changing the hybrid
  base or architecture, including a Rust server with a Forge/Bukkit compatibility
  layer, is authorized; the unchanged Forge client, original client JARs, owner
  mods and 14 plugins remain fixed acceptance criteria. No replacement runtime
  is currently proven functional. Deadline: 2027-01-16; a major rewrite that is
  not functional by 2027-01-06 must stop in favor of the best working build.
  Weekly checkpoints: 2026-12-23, 2026-12-30, 2027-01-06 and 2027-01-13.

## Immediate queue

`docs/NEXT.md` is authoritative and contains statuses, concrete next steps and
OWNER NEEDS. `HYB-01` is blocked by exact private inputs and a verified Forge
36.2.42 runtime. `MET-01` is complete only for the synthetic
Arclight/OxiHybrid smoke (run 49770084121); it is not a benchmark baseline.
`PERF-01` remains IN PROGRESS. The single-flag `ParallelRefProcEnabled`
comparison and the `G1HeapRegionSize` 1 MiB→8 MiB comparison have valid same-heap
A/B evidence; both are mixed, and no setting is promoted. Region-size evidence:
2G [49824337114](https://github.com/iZentric/horasio/actions/runs/49824337114)
with recovery [49828433872](https://github.com/iZentric/horasio/actions/runs/49828433872),
and the successful 3G matrix job within [49820640933](https://github.com/iZentric/horasio/actions/runs/49820640933)
with recovery [49823964335](https://github.com/iZentric/horasio/actions/runs/49823964335).
The overall 498206 run failed only because its sibling 2G job was invalid; a
later 3G-only retry [49828632159](https://github.com/iZentric/horasio/actions/runs/49828632159)
failed the 4/4-shard hold gate and is excluded. Fresh profile
[49833300708](https://github.com/iZentric/horasio/actions/runs/49833300708)
passed 30/30-bot JFR coverage but again shows Java object/shape/map methods, not
a measured Rust-ready kernel. Full-pack PERF-01 remains blocked by HYB-01.
The product-score table remains NOT ESTABLISHED; the status dashboard still
has an empty product-only best-history chart/table and `best_history` snapshot,
and these site changes have not been deployed. Full metrics and scope limits
are in `docs/BEST.md`, `docs/NEXT.md`, and `docs/AGENT-MEMORY.md`.
`RUST-01` is IN PROGRESS: caller stacks recovered for the 30-bot profile
[49847444920](https://github.com/iZentric/horasio/actions/runs/49847444920) and
100-bot profiles [49850671639](https://github.com/iZentric/horasio/actions/runs/49850671639)
and [49852663353](https://github.com/iZentric/horasio/actions/runs/49852663353)
show Java-owned object/state/collection paths; both 100-bot runs failed all
shard hold gates. The existing Rust long-map benchmark is 0.58–0.72× FastUtil;
no bounded faster Rust candidate, port or gain is identified. The 22-project
audit is non-blocking. This is a snapshot, not a replacement queue.

## Working rules and recovery

`AGENTS.md` is the concise operating contract. The owner requests daily GitHub
Release snapshots; activation and safeguards are in `docs/DAILY-RELEASES.md`.
Search issues/PRs and claim a bounded task before work; unclaim when stopping.
Record source and license,
commands, hashes, meaningful failures, tests and next steps in the repo; publish
only safe code and summaries. Do not commit game jars, packs, worlds, secrets,
private data or decompiled sources. The owner states that the EULA was accepted
and authorizes `eula=true` only for isolated test/bench servers; keep the launch
guard and never touch live data. Offline mode permits impersonation; do not
expose it without identity protection and explicit deployment approval.

`tools/port_ledger.py` locates recorded slices; `tools/rea_vanilla.py` inspects a
separately supplied mapped local JAR. `tools/pr_ready --final` is fail-closed
and needs toolchain and a local mapped runtime. The hosted parity gate has no
runtime provisioned and is not a required branch-protection check. See
`docs/PORT-WORK.md` for actual gate scope and reproduction.

### Latest Forge wrapper evidence

At `23fa58d6`, 266 synthetic `fml:handshake` wrapper frames matched the
separately supplied Forge 36.2.39 Java implementation byte for byte; Java
consumes the source buffer while Rust borrows input. Hosted overlay workflow
[49635561353](https://github.com/iZentric/horasio/actions/runs/49635561353)
succeeded in its focused synthetic tests. See `experiments/track-b/README.md`
for exact scope, input hash and log-download limitation. Forge 36.2.42,
discriminator, full handshake, real client and gameplay remain unverified.

### Forge reply decoder

Fixed experimental channel-policy matching for canonical Java resource
locations. 354 synthetic client mod-list bodies matched the local Forge 36.2.39
Java decoder in parsed values and remaining bytes; strict malformed-input and
size handling intentionally differs. Details and corpus hash:
`experiments/track-b/README.md`. This is not a full handshake or real-client
compatibility result.
Hosted pinned-Feather integration passed [49637670900](https://github.com/iZentric/horasio/actions/runs/49637670900) at `1b3b655c`: four focused probe tests and five wire tests required by its workflow. This was not a real-client/server or hosted Java-oracle test.

### Project research requested by owner

The requested-name coverage ledger is `docs/PROJECT-REQUEST-COVERAGE.md`.
Mechanical inventories and selected reviews do not constitute a full semantic
review of every project or its GitHub Actions; unresolved hosts, unavailable
repositories and other gaps are explicit in `docs/PROJECT-REVIEW.md`. No claim
is made that every listed project contributed code. This research does not
replace the first priority above: an isolated, complete hybrid candidate and an
unchanged real client test.

### Hybrid candidate: metadata-only dependency check

The incomplete scratch candidate's 14 present mod and 14 plugin descriptors
were statically parsed. No mandatory declared edge was missing among those
present, but **eight inputs remain missing/mismatched**, and the engine reports
Forge 36.2.39 rather than target 36.2.42. The new audit exits nonzero for this
candidate; it cannot prove runtime behavior, version compatibility or a client
join. See `docs/PRIVATE-HYBRID-CANDIDATE.md`. No game was started or EULA
accepted for this check.
Synthetic-only hosted fixture tests passed [49644157411](https://github.com/iZentric/horasio/actions/runs/49644157411) at `4231a819`; the hosted run did not receive the actual candidate or start a server.

### Experimental EventBus workaround

A disabled early Java agent experimentally addresses a wrapper-naming path seen
in the earlier incomplete 36.2.39 diagnostic. Local actual EventBus 4.0.0 plus
synthetic blocked-outer listeners passed naming, wrapper, registration, post
and unregister tests; baseline failed for that synthetic case. It is **not**
deployed or tested with the actual mod, full game, target 36.2.42, or client.
Instrumentation can abort a JVM and generated names can differ. See
`experiments/eventbus-agent/README.md` before any future isolated evaluation.
Hosted synthetic-stub agent test succeeded [49646610615](https://github.com/iZentric/horasio/actions/runs/49646610615); the local actual EventBus comparison was not run in that hosted job.

### Track B Anvil boundary work

An experimental Feather overlay checks compressed chunk length against assigned
sectors, tested with synthetic Rust boundaries locally in debug and optimized
modes. Not M1: real Anvil chunks, full parser safety, plain client join, Forge
client and plugin/mod compatibility remain unverified. See Track B README.

### Project copy map

The requested 77-identifier pinned source inventory is rendered in
`docs/PROJECTS.md`; a separate CI checks table coverage. Sixteen priority root
license files were spot checked and hashed, not approved for whole-project or
file-level reuse. Most semantic review and requested integrations remain undone;
this is not M1 and not an implementation of all requested projects.
Hosted receipts: standalone synthetic Anvil guard debug/optimized [49648634140](https://github.com/iZentric/horasio/actions/runs/49648634140); ledger/catalog [49648065942](https://github.com/iZentric/horasio/actions/runs/49648065942). The Feather-integrated test [49647591244](https://github.com/iZentric/horasio/actions/runs/49647591244) was still running when recorded.
Update: Feather-integrated synthetic tests completed successfully in [49647591244](https://github.com/iZentric/horasio/actions/runs/49647591244); no real Anvil file, server, Java oracle or client was run. Updated ledger test passed [49648880628](https://github.com/iZentric/horasio/actions/runs/49648880628).

## Follow-up: synthetic guard and bounded study (not a server result)

Newly assembled private candidates fail closed on wrong/unknown reported Forge
version, and the launcher rechecks the assembled engine SHA-256 before Java.
Old generated launchers do not have these checks. The engine version is
self-reported, not a compatibility or authenticity proof. Hosted synthetic
hygiene/assembler/downloader tests passed
[49654140571](https://github.com/iZentric/horasio/actions/runs/49654140571);
no server was started or EULA accepted. Hybrid blockers above remain.

The owner's separate ~20% study exception is recorded in `docs/study/`.
At last observation [the hosted matrix](https://github.com/iZentric/horasio/actions/runs/49652740308)
had Feather succeeded, FerrumC failed for a not-yet-confirmed reason, and
Pumpkin still running. One small MIT-attributed FerrumC location-table decoder
has synthetic tests only; [49653979336](https://github.com/iZentric/horasio/actions/runs/49653979336)
passed. No complete project review, game-start idle RSS, full-pack benchmark,
real Java parity or newly integrated Feather/Pumpkin component is claimed.

## Private recovery follow-up

The 1,073 paths removed from the working branch at `405eda02` have now been
backed up in the owner's connected Dropbox, in three archives whose contents
and uploaded Dropbox content hashes were verified; see `docs/PRIVATE-RECOVERY.md`.
This is private storage, **not a workflow artifact**, and does not remove the
old public files from main or history. The owner pack's actual 90 MB `.mrpack`
was rechecked and none of the eight missing exact filenames is embedded. A
larger Drive RAR exists but exceeds the connector download limit; its contents
are unknown. Drive/Dropbox filename search found no separate files. Upstream
Arclight's final 1.16.5 release reports Forge 36.2.39. Neither conclusion is a
server compatibility test. The study matrix has finished: Feather succeeded,
FerrumC and Pumpkin failed in their build/test steps; exact causes were not
accessible because authenticated log downloads redirect to a blocked host.

## Isolated partial sandbox diagnostic

At the owner's request, a fresh, loopback-only diagnostic **did start**, reached
`Done (38.783s)`, and answered a local protocol-754 status probe. It uses Forge
36.2.39, 14 present server mods and 14 plugin enabling attempts, not the full
pack; eight mod inputs are still missing. Errors and class-loading warnings
remain. It is a temporary sandbox process with a ten-minute automatic limit,
not the VPS, a real client join or a public service. A private startup-log
snapshot was saved to Dropbox. Isolation, limits and caveats are documented in
`docs/PRIVATE-HYBRID-CANDIDATE.md`. No qualifying full-pack/product metrics have
been obtained; the product comparison table remains pending. Exploratory G1
and Shenandoah results are recorded separately in `docs/BEST.md`.
