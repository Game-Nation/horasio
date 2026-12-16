# Project handoff — read first

## Owner reset: active scope

The owner reset the next seven days to **one goal**: an isolated 1.16.5 hybrid
running the unchanged client modpack and 14 plugins, with a comparable stock vs
one-change-at-a-time tuned table. Rust/Track B and project inventories remain
paused as main work; the owner permits a parallel study budget of at most ~20%
for Feather, FerrumC, Pumpkin and optionally MCHPRS, never blocking the hybrid.
Earlier sections below are historical evidence, not the active queue.
The owner explicitly accepted the Minecraft EULA for the isolated test in
conversation, answering the direct confirmation request. This does not prove
they reviewed any particular text, does not authorize a live world, and does
not establish the other test prerequisites. A dedicated VPS user, runner,
cgroup limits and isolation must be verified before a VPS server launch. A
separate short-lived sandbox diagnostic has now started, as described below;
it is not a VPS or the full-pack result. No valid full-pack stock/tuned table
exists.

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
server. The pinned GitHub entry point is [STATUS #51](https://github.com/iZentric/horasio/issues/51).
Update both when the state changes; preserve historical details and run links in
`docs/DAILY-LOG.md`. Check current Git status, open issues and claims, because
this file is a snapshot, not a live dashboard.

## Goal and scope

A Minecraft 1.16.5 server supporting the owner's mods and Bukkit plugins, with
original Forge 36.2.42 clients and client-side modpack unchanged. Favor measured
throughput and low resource use. Server-side components can be replaced,
including with Rust, subject to licenses. Work autonomously; use two tracks and
choose by evidence, not a Rust rewrite promise. Never assert a result that has
not been measured. Current objective is **not achieved**.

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
- **Architecture decision for the owner's one-week request**: retain the JVM
  Forge/Arclight host needed for original Java Forge mods and Bukkit plugins;
  use Rust only for bounded server-side components when their behavior and
  value are verified. A from-scratch Rust server/runtime rewrite would not
  execute these Java mod/plugin APIs and would put the unchanged client target
  at risk. The deadline is a best-effort target, not a stability guarantee.

## Immediate queue

1. Build a complete, private, isolated hybrid candidate from legally obtained
   inputs. Prove mod and plugin operation and an unchanged real Forge client;
   the current evidence is insufficient. See `docs/PRIVATE-HYBRID-CANDIDATE.md`
   and issues #8, #12–#17. The sandbox cannot access the Modrinth CDN directly.
2. Measure isolated, comparable A/B loads with identical inputs; evaluate CPU,
   memory, tick latency and bandwidth, then decide what to enable. A 24-hour
   claim requires a real 24-hour run. The owner authorizes autonomous VPS use;
   runner availability and isolation remain unverified. Protect live workloads
   and apply `docs/VPS-PLAN.md` before using self-hosted infrastructure.
3. Continue Track B's bounded protocol and registry work without claiming a
   replay or synthetic probe implements Forge. Keep the ledger and Java/Rust
   oracle beside every port; protect private data and provenance.

## Working rules and recovery

`AGENTS.md` is the concise operating contract. The owner requests daily GitHub
Release snapshots; activation and safeguards are in `docs/DAILY-RELEASES.md`.
Search issues/PRs and claim a bounded task before work; unclaim when stopping.
Record source and license,
commands, hashes, meaningful failures, tests and next steps in the repo; publish
only safe code and summaries. Do not commit game jars, packs, worlds, secrets,
private data or decompiled sources. Tests and short isolated comparisons are
authorized. Explicit EULA acceptance still belongs to the operator; do not
bypass the launch guard. Offline mode permits impersonation; do not expose it
without identity protection and explicit deployment approval.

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
`docs/PRIVATE-HYBRID-CANDIDATE.md`. No valid performance metrics have been
obtained; the comparison table remains pending.
