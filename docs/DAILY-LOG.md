# Daily log

## Track B integration

- Added pinned Feather preparation and an experimental strict Forge login-plugin
  transcript replay overlay. The replay is not the Forge handshake in full,
  does not execute mods, and has not been tested.
- Existing load tests were cancelled when the owner requested no more tests.
  Previously completed 100-connection synthetic protocol-only diagnostic:
  https://github.com/iZentric/horasio/actions/runs/49524628577 — 100 connected
  at the end of 240s, p95 tick-method 60.190 ms. Simplified motion, not real
  Forge clients, no 24h proof; CPU affinity was not actually isolated.

## Documentation inventory and oracle infrastructure

- Build-only Feather integration compiled: https://github.com/iZentric/horasio/actions/runs/49527595084.
  This is not a server start, Forge join or performance result.
- Inventoried 1,217 Markdown blobs across the 21 GitHub catalog projects.
  Byte-level scan is not a full semantic review; Oxide recursive list remains open.
- Added partial port ledger and a proposed real PacketBuffer Java oracle / Rust
  probe, issue https://github.com/iZentric/horasio/issues/11. Not run yet under
  the owner's no-tests-until-the-end instruction.

## Port inventory and build-only gate

- Planned Forge, world, bridge and protocol slices in issues #12–#20 and
  catalogued all 29 CUANTIC pack entries in issues #21–#49. These are work
  items, not claims that any mod runs on the Rust server.
- Build-only compilation https://github.com/iZentric/horasio/actions/runs/49535881431
  failed; diagnostic details unavailable from the logs CDN. The initial command
  required a lockfile that was not tracked. After removing `--locked`,
  https://github.com/iZentric/horasio/actions/runs/49536131804 passed; no tests,
  server or client were run and that compilation did not resolve dependencies
  from a tracked lockfile.
- Added a VarInt writer oracle/probe and overflow-safe Rust packet staging;
  both remain untested. Mapped Java method name and reader parity are open.
- Both Rust probes and Java oracle source files compiled in build-only run
  https://github.com/iZentric/horasio/actions/runs/49536524875; no tests,
  Java-vs-Rust comparisons, server startup or client join occurred.
- Defined a fail-closed parity-gate workflow and affected-harness selector.
  Testing is disabled pending owner approval; hosted runtime provisioning,
  required branch protection and automatic regression issues remain absent.

## Forge negotiation implementation

- Implemented an opt-in Forge 1.16.5 FML2 mod-list request/reply stage on
  Feather, with configurable advertisement, bounded parsing and explicit
  required-entry policy. It always disconnects before gameplay: registry sync,
  mod execution, and plugins are still missing. Real-client compatibility and
  all tests remain unverified.
- Build-only run https://github.com/iZentric/horasio/actions/runs/49538234587
  succeeded for revision `07623c5c`: compilation only, no server, client,
  world, parity comparison or tests. Added an unrun local tool to derive probe
  configuration from an existing private transcript without overwriting files.

## Tracker optimization investigation and accidental test run

- An isolated profile workflow was mistakenly dispatched despite the standing
  no-tests-until-the-end instruction. Its preflight tests completed and its
  temporary-server step had started when cancellation was requested. Run
  https://github.com/iZentric/horasio/actions/runs/49557046419 was cancelled;
  no new performance conclusion is claimed. No live VPS/world was touched.
- The earlier short, synthetic Lithium ABBA (49447737880) did show lower
  instrumented tick-method p95 for the whole candidate (38.480 to 29.515 ms),
  not proof for any one optimization or the full modpack. Prepared an unrun,
  disposable tracker-only variant; it deliberately cannot validate candidate
  arms until runtime mixin application can be proved. No production change.

## Owner-authorized isolated testing

- Owner authorized isolated tests and comparisons. Local tracker-profile unit
  test passed; hosted debug [49558272109](https://github.com/iZentric/horasio/actions/runs/49558272109)
  passed preflight and completed one 30-bot candidate arm: p95 42.659 ms and
  p99 58.128 ms in the instrumented tick method; CPU 1.9 cores, RSS 2663 MB
  as whole-run medians. One candidate arm alone is not an A/B performance win.
  The artifact CDN was unreachable here; annotations remain accessible. No
  live VPS/world, complete owner pack, real Forge client or 24h test.
- In parallel, fixed `make_probe_config.py` resolving a final symlink before
  exclusive creation. Three synthetic extractor tests passed locally, including
  private mode, no overwrite, dangling symlink, repository/parent-symlink
  rejection and fixed-wire malformed input. Synthetic parser tests are not a
  real Forge client or wire-parity result.
- Focused Rust Forge probe tests passed in hosted run
  https://github.com/iZentric/horasio/actions/runs/49561992224 at `1fa49487`:
  4 passed, 0 failed (11 unrelated tests filtered out). Fixed synthetic wire
  fixtures cover advertisement, reply policy, malformed lengths/VarInts and
  duplicate channels. This did not start a server or use a real Forge client,
  capture, registry sync, mods, plugins, or establish real wire parity.
- Tracker-only ABBA https://github.com/iZentric/horasio/actions/runs/49560202813
  completed four synthetic 30-bot, 300s holds on a cloned fixture. All sampled
  population/action gates passed and transformed-class markers were present in
  B only. p95 means A=15.158 ms, B=15.876 ms (+4.74%); no demonstrated gain.
  CPU medians A 0.4/0.4, B 0.5/0.4 cores; RSS A 2693/2673, B 2662/2657 MB,
  whole-run including startup. Not whole-tick MSPT, real Forge client, complete
  modpack or 24h. Compact receipt and recovery workflow 49566455125 document
  all arms. Do not deploy this candidate to a live world.

## Private hybrid candidate diagnostic

- Added a private hash-checked assembler and five synthetic tests. Audit: 15
  exact server mods, 14 plugin JARs, seven client-only exclusions and eight
  missing/mismatched server mod files. No pack or runtime committed. Engine
  reports Forge 36.2.39; client targets 36.2.42. See
  `docs/PRIVATE-HYBRID-CANDIDATE.md` for commands and limitations.
- With a copied matching runtime and full Java 11, an incomplete scratch
  candidate reached `Done (33.288s)` in a network namespace, but LuckPerms
  initialization/enabling failed (dependencies unavailable offline), missing
  mod classes warned, and dedicated-server distribution errors were logged.
  Fourteen enable attempts are not proof 14 plugins worked. No client join,
  parity, resource comparison or live VPS. Shutdown came from a 150s timeout.
- **EULA incident:** the engine itself changed generated `eula=false` to true
  during the direct diagnostic launch without explicit user acceptance. The
  stopped candidate was reset to false. The generated launcher now gates Java
  on explicit operator-set `eula=true`. Never bypass this gate; user must make
  their own EULA decision. The incomplete diagnostic launcher is blocked.

## Rust VarInt reader, isolated differential check

- Implemented an experimental Rust 1.16.5 VarInt reader with explicit
  consumed-byte reporting on success, truncated input, and oversized values.
  It is not wired into JNI, a hybrid server, or the Track B protocol path.
- Inspected `PacketBuffer.func_150787_b(int)` and `func_150792_a()` through the
  local bytecode query. Local CatServer SRG runtime Java vs Rust: 269 writes and
  10,523 reads matched exactly on the generated sample, including read error
  category and consumed count. The runtime's independent vanilla provenance is
  unverified. Hashes, seed and reproduction are in `docs/VARINT-PARITY.md`.
- In an offline copied standalone net-stage crate, `cargo check --examples`
  passed and `cargo test --all-targets` passed 22 unit + 4 allocation tests;
  one existing unused-Result warning in `tests/no_alloc.rs`. The Python
  differential runner's mock fail-closed test passed. No real client or
  performance benchmark, and no full server parity is claimed.
- Attempted the required `tools/pr_ready --final` once; it stopped immediately
  because local Cargo lacks `cargo fmt`, so workspace-wide fmt, clippy, tests
  and the full gate were not completed. The full workspace dependency registry
  is not provisioned in this isolated sandbox. The CI gate remains fail-closed;
  it now includes the read oracle and requires its mapped method variable.
- Hosted push-triggered kernel tests for `47a4fdaa` succeeded:
  https://github.com/iZentric/horasio/actions/runs/49606129153. Cargo clippy
  was advisory; this is not the strict `pr_ready` gate or Java/Rust oracle.
  Kernel-bench https://github.com/iZentric/horasio/actions/runs/49606129301
  also completed; no Java-vs-Rust process comparison or speedup is claimed.

## Private LuckPerms cache discovery

- Found an existing private LuckPerms dependency cache beside a byte-identical
  copy of the inventoried LuckPerms plugin. The private assembler can optionally
  copy regular cache JARs only, record their SHA-256, and reject unsafe inputs;
  it never copies that plugin's config, database, translations or other data.
  Matching the plugin does not authenticate the dependencies. No source server
  or world was modified and no bundled game/dependency jars were committed.
- Seven synthetic assembler tests passed. A new incomplete isolated candidate
  was assembled with 24 cached dependency JARs, eight unresolved mod inputs,
  `eula=false`, and startup blocked. It was NOT booted; LuckPerms functionality,
  dependency provenance/licensing, original-client join and performance are
  unverified. No EULA acceptance or server/network exposure was performed.
- The best prior Lithium multi-rule ABBA remains an experimental ~23.3% lower
  instrumented tick-method p95, not production performance. CPU sample
  medians A=0.9/1.0 cores, B=0.8/0.8; RSS A=2655/2665 MB, B=2664/2661 MB,
  includes startup. Two runs per arm, 30 synthetic bots, partial pack, no 24h.

## Private exact-mod acquisition tool

- Added a private downloader for the eight missing or mismatched manifest
  entries. It validates the HTTPS CDN, rejects cross-host redirects, enforces the
  exact size and SHA-1, checks JAR structure and publishes via a no-overwrite
  link only after verification. No input JARs or client files are committed.
  This is not an independent authenticity or licensing audit.
- Seven offline synthetic downloader tests and seven assembler tests passed.
  Added an explicitly dispatched hosted `owner-input-audit` mode that checks
  availability/hash in temporary storage only: no server start, no EULA
  acceptance and no artifact upload. Result must be recorded separately after
  execution; neither local access to the CDN nor a real client join is assumed.
- Hosted verify-only audit https://github.com/iZentric/horasio/actions/runs/49616164970
  at `15554b3c` passed: all eight exact missing/mismatched filenames matched
  manifest size and SHA-1 and had JAR/ZIP structure. Seven synthetic tests also
  passed in that job. Downloads used temporary storage, no JAR artifact was
  uploaded, no server ran and no EULA was accepted. This does not establish
  independently verified provenance, licenses, client join, or performance;
  the local private candidate still lacks those eight files in this sandbox.

### RustNet scratch and refusal investigation

Claimed #18. Fresh-thread output scratch capacity for 256-byte frames fell from
66,048 to 1,536 bytes (64,512 bytes less per thread for the same maximum frame);
this is not measured RSS or a tick-speed claim. A tighter failed sizing experiment
exposed corrupt next-stream output after a native refusal; recreated compressor
on refusal and added a regression that failed with baseline and passed candidate.
Local JNI/JDK tests and 472 actual CatServer SRG encoder comparisons passed; local
Rust standalone tests 18+7+4 passed using simplified offline dependency manifests,
not the normal workspace build. See `experiments/rustnet/README.md` for hashes,
limits and reproduction. No Forge client, complete modpack, production deployment
or 24-hour comparison. Upstream MIT notice was missing; original revision of the
copied Horizon code is not recorded and remains a provenance gap.

Standard hosted workspace `cargo test --all-targets --release` passed for
`c3243551`: https://github.com/iZentric/horasio/actions/runs/49621216259 .
Clippy was advisory, not a strict gate; this run did not include the local Java
oracle, Forge gameplay or a server performance comparison.

### Autonomous handoff and parity-gate coverage

- Added `docs/CURRENT-STATUS.md` as a short restart map and updated `AGENTS.md`
  for bounded autonomous work, evidence, claims and preservation of dirty files.
  This does not remove EULA, licensing, live-world or deployment protections.
- The affected-harness gate and `tools/pr_ready` now include the RustNet JNI
  and real-SRG compression oracle. Packet zlib changes select both the words
  and RustNet groups, unknown code selects all, and rename detection is off so
  the old path is not lost. Missing prerequisites and oracle failures fail.
- Four new mocked selection/fail-closed tests, one existing VarInt harness test
  and two workflow safety tests passed. A RustNet-only gate execution ran the
  real local Java/JNI oracle (472 cases and refusal regression passed) with a
  **synthetic changed-path response** and a Cargo shim for the previously
  documented offline standalone dependency build. It is not a real Git diff,
  standard workspace build, complete parity gate, Forge join or performance run.
  The hosted gate remains blocked until a mapped runtime is provisioned and
  runner opt-in set; it is not configured as a required check.
- Created and pinned the public continuity issue
  https://github.com/iZentric/horasio/issues/51; it links to the versioned
  handoff and states the incomplete status rather than claiming a release.

### Daily release automation and infrastructure permissions

The owner requests daily GitHub Releases and durable memory and grants autonomous
VPS use. Added a fail-closed daily status-release workflow, fixed-format immutable
commit notes and remote source-archive guard. Existing tracked plugin JARs are
excluded from newly generated source archives using `export-ignore`; they remain
in Git history and the current tree. Filename scanning is not a license or
secret-content audit. Tests mock release/network interactions; real GitHub
archive and first release require separate verification. Daily schedule is not
active from this non-default branch. GitHub runner and variables APIs returned
HTTP 403; no VPS access or isolation established and no live resources touched.
- First real GitHub-generated archive inspection correctly stopped on a false
  positive: the project-owned synthetic Java test fixture uses a `world/`
  package directory. Restricted the exception to the exact fixture file and
  its parent directories; arbitrary world data there remains blocked. The
  fetched archive then passed the filename/type check (3,478 entries, no JARs).
  This does not establish copyright or secret safety.
- Published first notes-only prerelease
  https://github.com/iZentric/horasio/releases/tag/daily-2026-12-04 . GitHub tag
  points to `77c712a0d236ece35b8a82ef319fc6c2621895b5`, zero attached assets;
  the remote source archive passed the filename/type guard. GitHub's API
  reported `published_at=2026-12-15T19:28:34Z`, inconsistent with the session's
  reporting day 2026-12-04; the release notes flag this discrepancy. The SHA,
  not the day label, is the reliable snapshot identity. Corrected the release
  `target_commitish` metadata to match the existing tag; did not move the tag.
  A workflow API lookup returned 404 because the new workflow has not been
  registered on the default branch; the daily schedule is NOT active.

### Forge S2C mod-list Java oracle and Rust correction

Claimed #12. A Java reflection oracle invokes actual local Forge 36.2.39 SRG
`FMLHandshakeMessages$S2CModList.encode` on synthetic inputs; the Rust probe
uses the same standalone encoder file included by the experimental Feather
overlay. Local result: 375 matches, comprising 362 exact message-body byte
comparisons and 13 same-category rejections; seed 1165, corpus SHA-256
`5fd8cad3255e2ea944150c71dca9767b1b5cf59ea0f19f343c4919a28aa1ad0c`.
This exposed unqualified ResourceLocation normalization and Forge's 256-byte
mod/marker limit. The candidate encoder corrects both, intentionally rejects
canonical channel aliases, and retains stricter resource limits. Three standalone
Rust tests, three existing extractor tests, four gate-selection tests and one
harness fail-closed test passed. The Forge runtime was 36.2.39, not target
36.2.42; wrapper, client reply, registry sync, real Forge join, mod/plugin
execution and performance remain unverified. Details, bytecode commands and
runtime hash: `experiments/track-b/README.md`. Hosted integration test still to
be run after pushing; no game server, EULA or live infrastructure touched.

Hosted integration follow-up: [49631377762](https://github.com/iZentric/horasio/actions/runs/49631377762)
at `7f021541` applied the overlay to pinned Feather and passed all four focused
synthetic Forge probe tests. This is not the local Java oracle and no server or
client ran. The local blocking watch timed out near completion; the GitHub API
subsequently reported workflow and focused step successful.

### Forge login-wrapper Java/Rust comparison

Claimed #12. The experimental Feather encoder now shares its wrapper with a
standalone Rust probe. The actual local Forge 36.2.39
`FMLLoginWrapper.wrapPacket` was invoked reflectively without booting a server;
266 synthetic payloads produced exactly matching bytes, with seed 116512 and
input SHA-256 `de3f706fb4a5ec11b8730dab1c1010e8bdf57e62e56b8eece4e1760590f7db16`.
Offsets and lengths up to 262,144 bytes and VarInt boundaries were covered.
Java input reader index advanced; Rust borrows its slice, so ownership/index
semantics are not equal. Rust's wrapper enforces a 1 MiB bound and the sample
used one channel. Discriminator, actual target Forge 36.2.42, complete login,
registry sync, gameplay and speed are unverified. See `experiments/track-b/README.md`.
The Forge parity gate ran locally with the changed-path response mocked while
using real Java/Rust execution; the full normal gate did not run. Gate command
logging now redacts the private runtime classpath. Hosted overlay result must be
recorded separately after the code is pushed.

Hosted integration at commit `23fa58d6`: [workflow 49635561353](https://github.com/iZentric/horasio/actions/runs/49635561353) succeeded. The focused step requires four `forge_probe::tests` and four nested `forge_wire::tests` after applying the overlay to pinned Feather. The log download endpoint returned EOF locally, so this receipt uses the successful step and its fail-closed commands rather than an independently downloaded log. No Java runtime oracle or server startup ran in that hosted job.

### Forge client mod-list reply

Investigated #12 with actual local Forge 36.2.39 `C2SModListReply.decode`.
354 synthetic bodies matched Rust decoded values and remaining bytes; seed
116513, input SHA-256
`050e105adad6bbbc91ba0433d0b25421a2e62df513388435c317107eae019ce3`.
Fixed a concrete false rejection: channel IDs now normalize to Java-style
`minecraft:` names before applying the experimental required-channel policy.
Invalid names and canonical collisions now fail closed, with intentional
stricter malformed UTF-8 and duplicate behavior than Java. Body-only sample;
actual target 36.2.42, outer reply, discriminator, full Forge policy, registry
sync, real client and gameplay remain unverified. No server started; no private
binaries or modpack data published. See `experiments/track-b/README.md`.

Hosted integration [49637670900](https://github.com/iZentric/horasio/actions/runs/49637670900) succeeded at `1b3b655c`: the fail-closed focused step requires four probe and five wire tests after pinned Feather overlay application. It did not run the Java oracle or start a server. The local focused gate executed all three real Java/Rust Forge oracles but used mocked changed-path selection; the full gate remains unrun.

### Requested project and workflow inventory

Created `PROJECT-REQUEST-COVERAGE.md` and its machine-readable ledger for 77
names from the supplied timeline/wiki, including four non-GitHub links and
three GitHub API 404s; eight named overlaps include Bamboo's unverified
GitLab/GitHub relationship. The cited wiki revision is CC BY-SA 3.0; names and
links used for identification, no table prose copied. User-provided future
dates conflict with the session date; do not infer chronology.

Hash-verified root-tree inventory: 1,447 Markdown files and 133 GitHub workflow
files across 69 accessible pinned GitHub repositories (21 timeline and 48
additional). Oxide's Forgejo tree and the four other non-GitHub sites were not
enumerated; submodules, separate wikis, all source files, runtime Actions
history and reusable-action semantics remain uncovered. Workflow event/ref
counts are only regex hints. Neither every document nor every workflow has been
semantically reviewed. Reviewed selected README/metadata for Bullet (including
its legacy 1.16.5 branch and workflow), Starfield, PyMine and Lantern; see
`PROJECT-REVIEW.md`. No upstream workflow or code executed/copied. Added
independently written catalog tooling and offline integrity tests; connected
those tests to branch parity workflow, which is not enabled on default branch.
Next: verify external-host identities, inspect remaining documents and workflows
semantically by priority, and advance private hybrid/client testing separately.

### Private candidate metadata checks

In response to the owner's request to build the actual mod/plugin server, added
`tools/server/audit_candidate_metadata.py`: read-only inspection of bounded
Forge/Bukkit descriptors and declared mandatory dependency closure, duplicate
IDs, and candidate manifest flags. It does not load classes or start a game.
Python 3.11/PyYAML requirements and limitations are in
`docs/PRIVATE-HYBRID-CANDIDATE.md`. The local incomplete candidate has 14 parsed
mod and 14 plugin descriptors with zero unresolved declared mandatory edges
among present JARs; the audit correctly exits 1 because eight inputs remain
missing/mismatched and the candidate reports Forge 36.2.39, not target 36.2.42.
The audit trusts candidate manifest fields and does not resolve version ranges,
aliases, nested JARs, runtime availability, classloading or actual gameplay.
No EULA accepted, game launched, client joined, live world touched, or private
report/JAR published. Synthetic tests cover malformed archives, duplicate IDs,
client-only/optional edges, YAML unsafe tags, wrong versions and incomplete
inputs. A synthetic-only hosted mode is defined; check its actual run separately.

Hosted synthetic test mode [49644157411](https://github.com/iZentric/horasio/actions/runs/49644157411) succeeded at `4231a819`, running metadata, assembler and downloader fixture suites with PyYAML 6.0.2; the profile job was skipped. The actual private diagnostic audit ran locally only. No game or private candidate ran in hosted CI.

### Experimental Forge EventBus server-side naming workaround

Examined the existing isolated CatServer 36.2.39 diagnostic log and the local
EventBus 4.0.0 bytecode without modifying a mod or booting a game. Three Forge
invalid-dedicated-server warnings arose when wrapper naming called
`Class.getSimpleName()` on nested handlers whose outer renderer classes were
client-only. The earlier incomplete server did reach `Done`; this evidence does
not prove boot failure. Added a **disabled, experimental** early Java agent
under `experiments/eventbus-agent/`, conditioned on an explicit exact target
class SHA-256 and exactly two callsites. It changes generated wrapper name
fragments, not modpack content; it may change names and is not production-ready.

Against separately supplied actual EventBus 4.0.0 with a synthetic listener and
blocked outer class, baseline naming/wrapper/registration failed, while the
experiment passed naming, wrapper invocation, registration, posting and
unregistration. Wrong hash did not transform; a synthetic ordinary name matched.
This is not a test of the actual mod, RuntimeDistCleaner, game server, client,
Forge 36.2.42 or plugin/mod compatibility. JDK internal ASM and early
instrumentation are risky; a first prototype put agent classes on the bootstrap
path, causing a JVM abort, then helper and transformer JARs were separated for
the successful local tests. See `experiments/eventbus-agent/README.md` for
hashes, reproduction and limitations. No private binaries/logs were published,
no EULA accepted and no world touched. Hosted synthetic test must be recorded
separately; no full game test was run.

Hosted synthetic-stub agent test succeeded [49646610615](https://github.com/iZentric/horasio/actions/runs/49646610615) at `6dce12ac`; the profile job was skipped. The real local EventBus oracle was not run there, and neither a game nor the private candidate was used.

### Track B Anvil compressed-record bounds and contributor rules

Verified pinned Feather LICENSE.md blob/SHA against our retained Apache license
and added an experimental overlay guard rejecting compressed chunk records that
extend beyond the location's allocated sectors. Two synthetic Rust tests
passed locally in unoptimized and optimized builds (11 fixed examples and all
255 representable positive sector-count boundaries); overlay applied once to a
clean pinned Feather source archive and refused the second attempt. This is not
a file parser security proof, actual world, Java oracle, client join, or M1.
Header, offsets, decompression, save and mod/plugin execution remain unverified.
Added root/area rules and project skills, including no upstream interactions and
no unverified 1.16.5 packet data. Hosted integrated debug/release test outcome
must be recorded separately.

### Requested project ledger coverage and license spot checks

Added a generated row for each of 77 pinned project identifiers to
`docs/PROJECTS.md`, with explicit unknowns rather than invented licenses,
AI policies or imports. Inspected 16 requested pinned root license files and
recorded their Git blob/SHA-256, inferred family and pinned commit dates in
`PROJECT-LICENSE-SPOTCHECK.json` (heuristic classification; file/submodule/
dependency review remains necessary). In particular the pinned Calcite root is
AGPL, Horizon LGPL, Coral/Cactus custom or unclassified, and Temper's correct
repo is `temper-mc/temper` with a GPL-family root license. No new code was
copied from those. These are pinned API timestamps and the environment's clock
previously conflicted with the session date. The ledger check rejects drift
between its rendered table and pinned inventory; it does not automatically
fetch new revisions of either upstream list. Local ledger tests 3 and catalog
tests 5 passed. Hosted results are recorded separately when available.

Hosted standalone Rust 1.70 synthetic Anvil-sector guard tests passed both debug
and optimized in [49648634140](https://github.com/iZentric/horasio/actions/runs/49648634140)
at `6e1fea8b` (no server). The full Feather-integrated debug/release run
[49647591244](https://github.com/iZentric/horasio/actions/runs/49647591244)
was still in progress when recorded; inspect its final state before relying on
it. Hosted ledger and pinned catalog tests passed in
[49648065942](https://github.com/iZentric/horasio/actions/runs/49648065942)
at `991976b9` with the profile job skipped. Initial manual dispatch of the new
standalone ledger workflow returned HTTP 404 because the workflow is not on the
default branch; the existing dispatchable workflow ran the same checks. These
runs do not verify all upstream license content or the live source lists.

Update: Feather-integrated [49647591244](https://github.com/iZentric/horasio/actions/runs/49647591244) succeeded at `2c7bd63f`: overlay applied and two synthetic sector arithmetic tests ran inside `feather-base` in debug and release; focused Forge probe/wire tests also passed. No Anvil file, Java oracle, server, client or actual world was tested. A rerun of updated ledger tests passed in [49648880628](https://github.com/iZentric/horasio/actions/runs/49648880628) at `cbfb8cb8`.

### Owner reset — isolated hybrid only

Owner paused Rust, Track B and inventories and requested the full original
Forge 1.16.5 client pack + 14 plugins on an isolated VPS, with stock/tuned
measurements. The EULA must be accepted by the owner, never by the agent. No
server was started, no live world touched and no real client joined.

GitHub reports repository visibility public. Removed from this branch's index,
while leaving local files in place: 14 plugin JARs, all 89 tracked `.live`
files, 415 lineup `.log` files, 546 `*-load.txt` files and 9
`server-join-lines.txt` files. `.gitignore` prevents re-addition; historical
commits, older archives and default branch were not rewritten. The default
branch currently still has 74 tracked `.live` files and 4 lineup `.log` files.
These local files were not uploaded as artifacts: public repository artifact
access and unreviewed log content do not meet the requested private handling.
Safe private retention still needs an access-controlled runner/storage.
The full public-tree path guard still flags three pre-existing test stubs; a
clean staged-path scan is not a secret or license audit.

GitHub reports 403 for runner list with `X-Accepted-GitHub-Permissions:
administration=read`; Actions variables list separately reports
`actions_variables=read`. The connected GitHub installation needs those
repository permissions; user account admin is not the same as app permission.
GitHub compare and local merge-base both show no common ancestor between current
`main` and the fixed session branch. A normal PR cannot merge unrelated
histories; no forced merge, force-push, branch switch or history rewrite was
attempted. Main remains unchanged and schedules from this branch are not yet
activated. The existing default-branch inventory workflow ID `453261840` and
15 Rust-specific workflow IDs `446071344`, `446566668`, `448031634`,
`453189299`, `447512534`, `449571980`, `443732516`, `453682330`, `446086050`,
`447730820`, `447490400`, `447747198`, `442297180`, `444015767`, `445232098`
were disabled via GitHub (repository-level workflow state); this does not prove
other workflows are stopped or change their files. Resume only when authorized.

Existing hosted [49616164970](https://github.com/iZentric/horasio/actions/runs/49616164970)
verified downloads but retained no binaries; there is no private persistent
cache. Local hybrid engine reports Forge 36.2.39, not 36.2.42; no compatible
36.2.42 hybrid has been verified. Candidate Lithium's historical partial-pack
run [49447737880](https://github.com/iZentric/horasio/actions/runs/49447737880)
showed ~23.3% lower instrumented method p95, not a full-pack whole-tick result.
A static unmeasured stock/tuned table has been added at `site/hibrid.html`;
no valid stock or tuned data has been obtained. Local tests: hybrid hygiene 3,
workflow safety 2, private assembler 7 and private downloader 7. Tests are
synthetic and do not validate a server or client.

Cleanup and the pending status table were committed at `405eda02`. Hosted
[hygiene run 49651524443](https://github.com/iZentric/horasio/actions/runs/49651524443)
passed its three synthetic Git/ignore/table checks; the profile job was
skipped and no server ran. A `gh pr create` attempt was rejected: GitHub said
the branch has no history in common with `main`; nothing was merged. Vercel
production deployment of `405eda02` reached READY and the public
[status page](https://oxihybrid-status.vercel.app/hibrid.html) was fetched and
showed only unmeasured entries. Its deployment proves publication of the
placeholder, not the requested server or comparison. Vercel's file-tree API
returned 404, but the public page itself was successfully retrieved.

### Hybrid guard and bounded parallel study

Owner requested optional parallel study of Feather, FerrumC and Pumpkin, at
most ~20% and never blocking the isolated hybrid; other project research stays
paused. Three hosted matrix jobs were dispatched at `c44c9e63`:
[Feather](https://github.com/iZentric/horasio/actions/runs/49652740308/job/152929698082),
[FerrumC](https://github.com/iZentric/horasio/actions/runs/49652740308/job/152929698567),
[Pumpkin](https://github.com/iZentric/horasio/actions/runs/49652740308/job/152929699048).
Each uses a pinned SHA, disposable hosted runner and bounded release build,
selected tests and benchmark attempt (Feather has no benchmark target found).
They do not intentionally launch a server or accept EULA; idle RSS is therefore
not measured. Pumpkin's build script may download 26.4 server datapack into
scratch; no binaries or data are uploaded. Inspect actual final statuses rather
than assuming these attempts passed. `docs/study/` records partial source
inspection, scope and licensing. A feature-gated MIT-attributed FerrumC
location-table function is tested only against an independent synthetic oracle,
not integrated into the hybrid and not a real Anvil/Java parity test. No new
Feather or Pumpkin component has been extracted in this work.

For the active hybrid, an isolated local search found none of the eight exact
missing inputs by hash, including inside the local modpack archive. Runner API
still returned 403 (`administration=read` required). The private assembler now
prevents newly generated launchers from starting when the engine reports the
wrong or unknown Forge version, returns nonzero on a mismatch, and verifies the
assembled engine SHA-256 before executing Java. Synthetic tests exercise wrong
36.2.39, unknown and changed engine cases, without starting a game. Manifest
version is self-reported, the hash protects only the engine, and old launchers
are not changed: this does not establish runtime authenticity, client join,
EULA acceptance or isolation. Local 9 assembler and 8 metadata tests passed.
No cache, target engine or full-pack comparison has been obtained.

Follow-up receipts: hosted hygiene + assembler/downloader synthetic tests passed
[49654140571](https://github.com/iZentric/horasio/actions/runs/49654140571)
(profile skipped). The isolated component tests passed
[49653979336](https://github.com/iZentric/horasio/actions/runs/49653979336)
in debug, optimized and feature-disabled modes. The Feather upstream matrix job
completed successfully; FerrumC failed in its build/test step, with the exact
failed command and cause not retrievable locally while the workflow still ran.
Pumpkin was still running at this snapshot. These are study receipts, not hybrid
runtime outcomes. Check the linked jobs for eventual status and summaries.

### Private recovery and final study snapshot

User asked to finish the original hybrid work. The connected Dropbox was
inspected for the eight exact mod names (none found) and a root recovery folder
was created without shared-folder ID or links. The 1,073 previously removed
paths all still matched their `405eda02^` Git blob hashes. Three ZIPs containing
14 plugin JARs, 89 `.live` files and 970 logs were checked member-by-member,
uploaded privately to owner Dropbox, and their returned Dropbox content hashes
matched local calculations. See `docs/PRIVATE-RECOVERY.md`. This is not a
workflow artifact and does not clean main, history, releases, or past exposures.

Correction: the earlier archive check used a 2,284-byte generated `.mrpack`,
not the owner's actual 90,746,165-byte pack. The latter was found locally,
verified against the connected Drive SHA-1 and inspected; none of the eight
exact missing mod names is embedded in it. The larger Drive RAR exceeds the
connector's 100 MiB limit and has not been inspected. Filename search on Drive
also found none separately. No claim is made about unsearched storage. Arclight
final 1.16.5 release metadata says Forge 36.2.39, not requested 36.2.42.

[Study 49652740308](https://github.com/iZentric/horasio/actions/runs/49652740308)
is now complete: Feather succeeded, FerrumC and Pumpkin failed in their
build/test steps. Authenticated raw log fetch redirects to a network-blocked
host, and public pages show exit 1 but not individual command results. Their
causes and timings remain unknown, no benchmark or idle RSS is claimed. No
EULA accepted, game started, owner client tested, isolated VPS proven, or
full-pack stock/tuned metrics obtained.

### Owner EULA confirmation and prerequisites

After the assistant directly asked whether the owner accepted the Minecraft
EULA for the isolated test, the owner replied `accept orice` (accept anything).
That is an explicit acceptance in the context of the question; it is not proof
that the owner read any particular terms, nor permission to touch the live
world. No local EULA file was changed and no game was started on this basis.
Dedicated-user/cgroup isolation, eight exact private inputs and the target
hybrid remain prerequisites. The earlier EULA incident and old snapshots retain
their historical meaning.

The connected Drive recovery-source archive was checked by member name and
contained no member with the eight target names. A GitHub code search located
a same-name mapperbase JAR in a third-party repository, but its content API
returned an LFS pointer rather than a JAR; the incomplete candidate was deleted.
A search by name is not proof of licensing, origin, or full storage coverage.
The generated comparison page now acknowledges the owner's confirmation while
keeping all performance cells unmeasured. This work is not a game test.

The owner confirmation status page was deployed from `e637a8a0` to Vercel
(`dpl_EsVyRXs7utssiBYvbQoenVR2wSTJ`, READY/PROMOTED), and the actual
[public page](https://oxihybrid-status.vercel.app/hibrid.html) was fetched:
acceptance acknowledged, all metrics unmeasured. Hosted synthetic hygiene and
private assembler/downloader tests passed [49744453453](https://github.com/iZentric/horasio/actions/runs/49744453453);
the server profile was skipped. Runner enumeration still returned 403. No
server start, full-pack run or client join is implied.

### Owner-requested partial isolated startup

Owner requested starting instead of repeated status messages. After explicit
EULA acceptance, assembled a fresh **incomplete** scratch candidate with the
present verified mod/plugin JARs and locally cached LuckPerms dependencies.
A dedicated unprivileged sandbox user, chroot without host home or old worlds,
network/PID/mount namespaces and cgroup caps (2 GiB RAM, no swap, 1.5 CPUs,
192 tasks) were checked before launching. The network namespace had only
loopback and no default route; the host did not listen on port 25565. Java had
no capabilities. The EULA file was set only in the new scratch. This is the
Arena sandbox, not verification of the owner's VPS. Generated launcher refusal
remained in place; a separate, labeled partial diagnostic was run with an
automatic 600-second limit.

Startup reached `Done (38.783s)`, with 14 plugin enable attempts. Errors and
warnings remain: missing ModernLife config, offline update checks and
client-only class-loading errors; enable attempts do not prove plugin
functionality. A loopback status request returned Minecraft protocol 754 and
zero online players; not a real login/Forge handshake or full-pack test. The
current start lacks eight required mods and reports Forge 36.2.39. No A/B
performance claim. Raw console snapshot retained privately in Dropbox with
verified content hash; only a snapshot, not the complete future log or a
public workflow artifact. See `docs/PRIVATE-HYBRID-CANDIDATE.md`.

### 2026-12-04 — final reference review and release-tree guard

- Reviewed the last five BeichenMC reference files (README, AGENTS,
  ARCHITECTURE, SECURITY, THIRD_PARTY_NOTICES). Added only scoped notes on
  exact-file provenance and bounded trust-boundary testing. BeichenMC's
  Java 26.4 runtime extraction, architecture, policies and license summaries
  are not Horasio requirements or blanket reuse permission.
- Added an exact-path allowlist for the three existing project-owned synthetic
  Java fixtures in `tools/check_public_tree.py`, without allowing new files,
  siblings, or binary suffixes. The daily release workflow now tests that guard
  and scans all tracked paths before publication; archive inspection remains a
  separate gate. These filename checks are not a license, privacy, or secret
  audit.
- Local verification: daily-release tests 3/3, public-tree tests 4/4 and GC-flag
  tests 3/3 passed; `python3 tools/check_public_tree.py --all` and
  `git diff --check` passed. The broader `verify_mixin_sources.py` check reported
  1 failure (its soak-workflow push-trigger assertion) and 1 blocked compile
  check (`javac` unavailable); the soak workflow was not changed. This is a
  release-safety improvement, not a server, client, or performance result.
- Post-push GitHub check: default branch is `main`; `gh workflow list` omits
  `Daily progress release`, and `gh run list --workflow daily-release.yml`
  returned 404. The scheduled workflow is not registered on the default branch.
  Its prior integration attempt is blocked by unrelated branch histories; no
  release was published and no history was rewritten. This branch alone cannot
  guarantee daily automation.

### One-agent hybrid milestone — clean build and Rust mod smoke

The owner delegated the architecture choice and requested steady progress toward
a functioning server by next week. I chose the existing 1.16.5 JVM hybrid as
the compatibility host for the unchanged Forge client and Java/Bukkit APIs;
Rust remains for bounded server-side kernels/bridges that can be tested. This is
not a promise to rewrite the Forge/Bukkit runtime in Rust or a production
stability guarantee.

- Claimed issue #8 for the clean-checkout packaging/build prerequisite; unclaimed
  issue #50 after recording the JFR profile and switching the priority to the
  full hybrid. The issue #8 local-script task itself is not being called done.
- `build.yml` first passed at `e7c20478` except strict Clippy, which rejected
  `rustnet_deflate` for missing `# Safety` documentation. Added the JNI buffer
  contract in `native/kernels/packet_zlib/src/jni.rs`, commit `dcd31856`, then
  reran [49762179374](https://github.com/iZentric/horasio/actions/runs/49762179374):
  workflow success, including all Rust tests, strict Clippy, release library and
  symbol checks, Java/JUnit, and the Arclight job. The baseline server was empty
  of owner mods/plugins and used Arclight Forge 36.2.39. RSS annotations were
  from that empty baseline; not a full-pack resource comparison.
- Push-triggered [mod-jar run 49762177252](https://github.com/iZentric/horasio/actions/runs/49762177252)
  succeeded: build, load into Arclight, and the EssentialsX-to-Rust harness jobs
  all passed. In the checked-in load script, success requires an `OxiHybrid
  backend` marker, server `Done`, at least one synthetic bot joining, and the
  `full` bot joining and staying connected. Only the produced OxiHybrid jar is
  placed in the clean Arclight 1.16.5 server. I attempted both `gh run download`
  for its load/AFK/build log artifacts and `gh run view --log`; each failed with
  EOF from the signed Actions-results blob host, which is outside this sandbox's
  network allowlist. Therefore the exact marker/backend choice and bot/sweep
  counts remain unread. The script accepts native or Java fallback, and its
  collision-hook sweep count is informational rather than a job gate: this run
  does not establish native selection or mixin behavior. The separate AFK
  harness compiles against EssentialsX 2.20.1 and requires the synthetic
  bridge/JNI/Rust decision chain to pass; it is not the owner's EssentialsX
  2.19.7 plugin running in Bukkit. These are not an unchanged Forge 36.2.42
  client or owner-pack test.
- This sandbox has no local Java or Cargo toolchain; hosted CI provided these
  checks. No VPS/live world was touched. No full pack, all 14 working plugins,
  original-client gameplay, 24-hour stability or performance gain is claimed.
  The private candidate remains 14 matched server mods/14 plugins with eight
  missing or hash-mismatched mod inputs and a 36.2.39 engine versus client
  target 36.2.42. The prior hosted verify-only audit discarded its downloads.
- Next: find a private, safe path to a complete candidate and compatible
  hybrid runtime; boot it in a bounded isolated environment; test the unchanged
  client and real plugin/mod behavior before any optimization or A/B.

### Clean-checkout build entrypoint — Rust + OxiHybrid mod artifact

Continued the bounded issue #8 packaging task after the prior CI smoke. The old
root `scripts/build.sh` only printed stale Tenet/Farmer's Delight clone commands;
this changes it into the build command for the current repository artifact:

- On Linux, it checks for Rust 1.88+, matching JDK 11+, Python, and archive
  tools; it does not install toolchains. It obtains only the compile-time Mixin
  annotation jar, runs Rust workspace tests, strict Clippy and release build,
  checks the Java/Rust ABI source contract, invokes `tools/ci/build_mod.sh` for
  the Java 8 mod, its compression proof and jar reachability/purity checks, and
  prints the resulting ignored local jar path and SHA-256.
- `.github/workflows/mod-jar.yml` now runs this command on a clean runner, uses
  the pinned local Rust toolchain action, and watches the script and its build
  inputs. It still runs the separate Arclight-load and EssentialsX bridge jobs.
- Local checks: `bash -n scripts/build.sh`; ABI and refmap checks; workflow
  verifier (345 checks); public-tree scan; public-tree tests 4/4; `git diff
  --check`. The actual local build is **blocked** because Cargo is absent.
- Hosted [mod-jar run 49764960967](https://github.com/iZentric/horasio/actions/runs/49764960967)
  passed the entrypoint, uploaded the artifact, and passed both Arclight-load
  and AFK-bridge jobs. This proves the component build path and the configured
  synthetic smoke only. Exact backend choice and bot/sweep counts are not in
  the run summary; the checked-in script accepts Java fallback, and the hook
  sweep is informational. No native-selection or mixin-effect claim follows.
- This script does not download Mojang files, apply patches to a hybrid server,
  assemble the owner's private pack, accept EULA, or start a game. It builds the
  mod artifact only. `native/Cargo.lock` is absent, dependency hashes and ZIP
  timestamps are not normalized, so it is not yet a byte-for-byte reproducible
  build. The issue body’s full server-source/patch path remains unimplemented;
  issue #8 is open and was unclaimed after recording this bounded result at
  [comment 7766019445](https://github.com/iZentric/horasio/issues/8#issuecomment-7766019445).
- No private pack, VPS, live world or player data was touched. Eight mod inputs
  and the Forge 36.2.39/36.2.42 mismatch remain the critical blockers for the
  full-pack/client target.

### MET-01 — one-second process sampler and synthetic smoke

- Claimed MET-01 in [STATUS #51 comment 7766576165](https://github.com/iZentric/horasio/issues/51#issuecomment-7766576165),
  after checking open issues and searching for a duplicate `process metrics`
  issue. The task is only the clean synthetic Arclight/OxiHybrid smoke.
- Commit `e87a0f5b` added one-second `/proc` + optional `jstat` + unified-GC-log
  sampling and artifact upload. Hosted [run 49768432484](https://github.com/iZentric/horasio/actions/runs/49768432484)
  passed sampler tests/build/AFK bridge but its Arclight load step failed with
  exit 2. The artifact upload step succeeded; direct run-log and artifact
  download returned EOF from the signed results host, so the failure cause and
  artifact contents could not be inspected.
- Commit `38ef7eef` made unavailable network-namespace counters explicitly blank
  rather than fatal, added a regression test for missing `/proc/<pid>/net/dev`,
  and added staged failure logs and a summary annotation. Local validation:
  process-metrics tests 10/10, resource-stats test 1/1, workflow verifier 346
  checks, extracted workflow `bash -n`, public-tree scan and `git diff --check`.
- Follow-up hosted [run 49770084121](https://github.com/iZentric/horasio/actions/runs/49770084121)
  passed build, sampler, AFK bridge and the synthetic load gate. It uploaded
  `mod-load-resources-49770084121` (30,899 bytes); its check-run annotation
  reports 154 one-second samples over 154 seconds (idle/smoke/shutdown:
  26/127/1), `jstat` heap data in 153 samples, and GC-log parsing in 154.
  Final-sample values: CPU 0.67 cores / 16.75% of host, RSS 1,710,804,992 B,
  JVM heap 705,301,504 B, 55 threads, 162 cumulative GC pauses / 2,132.85 ms,
  and network-namespace totals 229,925,086 RX / 8,870,083 TX bytes. The CPU and
  memory values are points, not run averages or peaks; network is namespace-wide,
  not process-local. The raw CSV was not downloaded/re-analyzed in this sandbox.
- MET-01 is done for this synthetic smoke only. Neither this nor the earlier
  failure establishes full-pack compatibility, an unchanged real Forge-client
  join, owner plugin behavior, tick p50/p95, a comparable A/B gain, doubled
  capacity or 24-hour stability. The earlier failure cause remains unknown;
  the successful rerun is not attributed to a proven causal fix. No private pack,
  live world or VPS was touched.

### RUST-01 — trace the selected profile candidate

- Searched issue history/duplicates and open PRs; claimed the existing synthetic
  profile issue #50 in [comment 7766823802](https://github.com/iZentric/horasio/issues/50#issuecomment-7766823802).
- Verified [profile run 49757096630](https://github.com/iZentric/horasio/actions/runs/49757096630),
  commit `e7c204788d4260b916dc4217b18ebccf42673528`. The hosted check annotation
  reports a valid CPU-sampled JFR, 30/30 synthetic clients, 1,077 Server-thread
  samples, with `AbstractBlock$AbstractBlockState.func_204520` at 3.90% self
  samples. These are not tick-time or MSPT shares; the raw artifact is
  inaccessible from this sandbox.
- Traced the versioned MCPConfig `1.16.5-20210115.111550` mapping entry:
  `AbstractBlock$AbstractBlockState.func_204520_s` has descriptor `()Lcux;`,
  and `cux` maps to `net/minecraft/fluid/FluidState`. This is a no-argument
  Java-owned state accessor, not a numeric kernel. Recreating modded fluid-state
  lookup in Rust would mirror Java object/registry behavior and require a JNI
  boundary; the top profile sample does not justify it. Rejected this candidate
  without changing code.
- The same profile puts `VoxelShapeSpliterator.func_234878` at 3.16%. Its
  `tryAdvance(Consumer)Z` path iterates Java voxel shapes. Existing
  `spatial_hash` computes pairs of AABBs and does not replace shape traversal,
  union or selection-context behavior; the mixin only observes sampled sweeps.
  No Rust port or optimization follows from that mismatch. The raw stack needed
  to trace the other `ServerChunkProvider` entries is not available here.
- No source, Rust code, microbenchmark or A/B changed. RUST-01 remains queued
  for another profile candidate with accessible caller/stack evidence and a
  narrow, parity-testable kernel. Unclaimed issue #50 after recording the result
  in [comment 7766903997](https://github.com/iZentric/horasio/issues/50#issuecomment-7766903997).

### Status dashboard — product best-history wiring

- Added `best_history: []` to the status snapshot and connected the dashboard to
  a product-only SVG history chart and evidence table. Rows require a kept
  product scope, one benchmark ID, a valid UTC date, commit/run URL and all five
  metrics; exploratory and synthetic scopes are excluded. The current empty
  state explicitly says that no qualifying owner-pack product result exists.
- Updated the site schema guidance and added unit/static wiring coverage. The
  site verifier now resolves root-relative static assets under `site/`, and the
  existing hybrid comparison page now has the required site navigation.
- Local checks: heartbeat tests and JavaScript syntax checks passed; site
  verifier 140/140, GC parser self-test 6/6, tick-analysis unittest 1/1,
  public-tree scan and `git diff --check` passed. No benchmark was run in that
  dashboard change; the product best remains NOT ESTABLISHED and the G1 matrix
  was pending at that point.

### PERF-01 — exploratory G1 matrix and collector follow-up

- The plain-G1 versus Aikar-G1 matrix
  [49780563481](https://github.com/iZentric/horasio/actions/runs/49780563481)
  completed successfully at `72781d073f901519e635d23064e1af33d4707cb6`.
  Both the 2G and 3G jobs completed all four same-runner ABBA arms. Recovery
  summaries from [49783744662](https://github.com/iZentric/horasio/actions/runs/49783744662)
  and [49783744797](https://github.com/iZentric/horasio/actions/runs/49783744797)
  reported all four arms in each stratum. All arms confirmed 30 synthetic bots
  for roughly 118–119 seconds; each job used Temurin JDK 11.0.33.1. The 2G and
  3G jobs captured distinct fixtures (`ee71aa7c…` and `2dd4fb94…` respectively).
- Means below are across the two repeats per arm; max GC pause is the worst
  complete-run GC-log pause across those two repeats. At 2G, plain G1 → Aikar:
  CPU 13.5% → 13.5% host, RSS 2,101.5 → 2,550 MB, tick-method p50/p95
  7.356/17.782 → 7.234/17.564 ms, and max STW GC pause 199.729 → 69.719 ms.
  At 3G, CPU 14.5% → 13.5%, RSS 2,695 → 3,624 MB, tick-method p50/p95
  9.029/20.165 → 8.590/19.064 ms, and max pause 184.347 → 129.230 ms.
  Aikar lowered tick-method p95 and GC pause metrics but used substantially
  more RSS (21.3% more at 2G; 34.5% at 3G). These two repeats on a short
  synthetic public subset do not justify promoting Aikar or a product gain.
- To follow the no-clear-winner rule, the next configuration test compared
  Aikar G1 with Shenandoah at 2G in
  [run 49784182625](https://github.com/iZentric/horasio/actions/runs/49784182625),
  commit `a0695e2fa5ffe035a8c33db9f2619380eea255cd`. All four ABBA arms were
  valid. Complete GC-log metrics were recovered by
  [49787630415](https://github.com/iZentric/horasio/actions/runs/49787630415).
  Aikar → Shenandoah means: tick-method p50/p95 6.311/15.001 → 7.404/18.322
  ms, CPU 12.0% → 13.5% host, RSS 2,561 → 2,553.5 MB, mean whole-run GC time
  1,261.324 → 219.758 ms, and worst STW pause 118.849 → 48.905 ms. Shenandoah
  reduced GC pauses but worsened tick p95 by 22.1% and CPU by 1.5 percentage
  points; it is not retained. Neither test is a full-pack or product benchmark.
- The generic artifact recovery now parses `gc.log` when a JSON GC summary is
  absent, so maximum pauses are not lost to the aggregate receipt fallback.
  Commit `493e0f36` added this narrowly scoped path and a regression test;
  `test_recover_bench_summary.py` passed 2/2 and `gc_parse.py --self-test`
  passed 6/6. Full numbers and interpretation are kept in `docs/BEST.md`;
  product metrics remain NOT MEASURED and product `best_history` remains empty.

## PERF-01 — valid one-flag `ParallelRefProcEnabled` ABBA

- Hosted [run 49806090258](https://github.com/iZentric/horasio/actions/runs/49806090258)
  at commit `9cfc4ccc54b94623be9d630ea467e6b8d0d48c1e` completed both heap
  strata. A = plain G1/JDK 11 default `ParallelRefProcEnabled=true` with
  `{default}` origin; B = same plain G1 plus only
  `-XX:-ParallelRefProcEnabled`, effective `false` with `{command line}` origin.
  Recovery [49809624091](https://github.com/iZentric/horasio/actions/runs/49809624091)
  and [49809633484](https://github.com/iZentric/horasio/actions/runs/49809633484)
  confirmed the per-arm evidence.
- All eight arms passed the live-flag, loopback-only listener, clean tick-agent
  match/close with zero drops, 4/4 `HELD all` shards, ≥90-second sampled-full-
  population, CPU/RSS and parseable GC gates. The observed sampled intervals
  were 118.65–119.15 s with 30 synthetic bots. Each heap job restored the same
  captured fixture across A/B/A/B; fixture hashes differ between independent
  2G (`9fbbc6ab…`) and 3G (`726ebd27…`) jobs, so compare only within a heap.
- Mean A→B results at 2G: CPU 17.5→18.0% host, RSS 2,048→2,045 MB,
  tick-method p50/p95 10.093/23.971→10.404/25.835 ms, mean pause count/GC
  total 52 / 1,871.668→51 / 1,840.357, and worst full-run STW pause
  233.952→173.856 ms. At 3G: CPU 18.0→18.0%, RSS 2,516→2,640 MB,
  p50/p95 11.489/25.086→11.506/25.790 ms, mean pause count/GC total
  43.5 / 1,648.262→44.5 / 1,699.404, and worst pause 153.401→161.434 ms.
- Mixed result; no setting is promoted. This completes the requested
  one-flag synthetic comparison, not the full-pack PERF-01 objective. Owner
  mod inputs and verified Forge 36.2.42 runtime remain blocked; no real-client,
  24-hour, capacity or product-best conclusion follows. Detailed table and
  caveats are in `docs/BEST.md` and `docs/NEXT.md`.

## PERF-01 — `G1HeapRegionSize` ABBA and fresh profile

- Workflow work: `600462f1` added `G1HeapRegionSize` to JVM receipts;
  `1cc9fbf3` made the B-arm attribution regex whitespace-tolerant;
  `880b97a5` added and successfully exercised the single-heap selector. An
  intermediate job-level `matrix.heap` condition in `2e87e0d2` was rejected by
  GitHub's workflow parser with HTTP 422; matrix filtering was moved into the
  matrix expression. Focused workflow-safety tests passed 4/4, recovery tests
  6/6, workflow YAML parsed, extracted experiment shell and `mf_hold.sh` passed
  `bash -n`, `git diff --check` passed, and local JDK 11 flag output matched the
  validator.
- Valid 2G ABBA: [49824337114](https://github.com/iZentric/horasio/actions/runs/49824337114)
  at `880b97a50f5d4ebf5c2007dc871e112c51739726`, all four arms passed;
  recovery [49828433872](https://github.com/iZentric/horasio/actions/runs/49828433872).
  Fixture manifest SHA-256 was
  `b5b60a7756b4f2506c38cad2f695ed266132aeb5cc8f05e4f5f5cdc8ebb2e300`.
- Valid 3G ABBA matrix job: [49820640933](https://github.com/iZentric/horasio/actions/runs/49820640933)
  at `1cc9fbf386189f43a5a316029738ef8023cd77ab`, all four arms passed;
  recovery [49823964335](https://github.com/iZentric/horasio/actions/runs/49823964335).
  The overall workflow failed because its sibling 2G job was invalid. The 3G
  fixture manifest SHA-256 was
  `c88141666186d0300a86ec1d5226e1f88208de0b856973237ab59ea91c7d7308`.
- 2G A→B means across two repeats: CPU 17.5→18.5% host, RSS 2,095.5→2,035 MB,
  tick-method p50/p95 10.312/25.016→10.608/25.184 ms, mean pause count / total
  GC 46.5 / 1,764.664→51.5 / 2,014.097, worst full-run STW 189.638→185.740 ms.
  3G A→B: CPU 11.5→12.0%, RSS 2,703→2,669.5 MB, p50/p95
  7.304/13.214→7.451/13.272 ms, pauses / total 46.5 / 1,463.347→44.5 /
  1,327.838, worst pause 116.341→203.985 ms. Both fixtures differ, so compare
  only within heap. Results are mixed; do not promote 8 MiB or change defaults.
- The later 3G-only retry [49828632159](https://github.com/iZentric/horasio/actions/runs/49828632159)
  failed validity because B arm 2 held 3/4 shards; recovery
  [49832873142](https://github.com/iZentric/horasio/actions/runs/49832873142)
  confirms the invalid arm. Do not interpret that retry.
- Following the mixed flag result, fresh profile
  [49833300708](https://github.com/iZentric/horasio/actions/runs/49833300708)
  passed JFR checks with 30/30 synthetic bots, 1,296 Server-thread samples and
  a 1,481,238-byte recording. Top shares: `AbstractBlockState.func_204520`
  3.32%, `VoxelShapeSpliterator.func_234878` 3.16%, `HashMap.remove` 2.85%,
  `Long2ObjectOpenHashMap.find` 2.55%, `HashMap.getNode` 2.47%. CPU sample
  shares are not MSPT. Java-owned object/shape/collection calls offer no
  justified bounded Rust kernel; no code or A/B was made.
- Full pack is not hash-clean (`fetched=0 already=6 failed=0 bad_hash=1`); these
  are not product metrics, real-client proof, 24-hour evidence or capacity
  claims. No live server/world was touched. Product best and site history stay
  NOT MEASURED / empty. Exact blockers and next queue item are in `docs/NEXT.md`.

## PERF-01 — Lithium partial-evidence reconciliation

- Reviewed successful synthetic compatibility/actions run
  [49835252873](https://github.com/iZentric/horasio/actions/runs/49835252873).
  Its original check annotations expose only `run-1-A` and `run-2-B`: A had
  30 bots, 5,985 ticks, tick-method p50/p95/p99 7.330/12.720/17.066 ms,
  CPU 11% host, RSS 2,553 MB and 102 / 1,515.429 ms whole-run GC pauses;
  B had 30 bots, 5,984 ticks, p50/p95/p99 5.235/10.001/13.001 ms, CPU 10%,
  RSS 2,560 MB and 86 / 1,375.384 ms pauses. These are two arm-labelled
  fragments, not the complete ABBA result or whole-tick MSPT.
- The later recovery [49841948338](https://github.com/iZentric/horasio/actions/runs/49841948338)
  completed and its annotations say `valid arms: A=2 B=2`, but the visible
  `run 2 arm B` lines repeat values from the original `run-1-A` annotation
  (p50 7.330 ms; GC 102 / 1,515.429 ms) and do not expose a complete,
  consistently associated four-arm table. Downloads of the original and
  recovered artifacts, and local `gh run view --log`, each returned EOF.
- Decision: keep this experiment quarantined and out of measured PERF-01
  comparisons. Do not compute an ABBA mean or infer a Lithium effect from the
  two visible original arms or the recovery's validity count. The experiment
  used an unofficial Lithium Forge pre-release and has explicit instability /
  world-damage warnings; it is synthetic and proves neither full-pack safety,
  whole-tick MSPT, capacity, original Forge-client compatibility nor 24-hour
  stability. Details are cross-linked in `docs/BEST.md`, `docs/NEXT.md` and
  `docs/AGENT-MEMORY.md`.

## PERF-01 — complete Lithium ABBA receipt recovered; bundle not promoted

- To resolve the missing arm association, commit `7869c046` added
  `tools/ci/summarize_lithium_receipt.py`: one check annotation per arm, strict
  ABBA order, valid gate, CPU/RSS, tick sample, whole-run GC, action-probe and B
  candidate/config markers. The four focused summarizer tests passed; workflow
  safety passed 5/5 and recovery tests 6/6; YAML/shell syntax and the
  public-tree check passed.
- Hosted recovery [49845494304](https://github.com/iZentric/horasio/actions/runs/49845494304)
  completed successfully against original run
  [49835252873](https://github.com/iZentric/horasio/actions/runs/49835252873).
  It reported the expected 1-A / 2-B / 3-B / 4-A sequence, all four `VALID`,
  and `valid arms: A=2 B=2`. Both B arms showed the same candidate SHA prefix
  `dac7f49678d3`, Lithium loaded, and the entity-filtering mixin disabled. The
  raw recovered artifact still returned EOF; values below are from these hosted
  check annotations, not a local artifact inspection.
- Four-arm values (A1, B1, B2, A2): tick-method p50/p95/p99 respectively
  7.330/12.720/17.066, 5.235/10.001/13.001, 4.908/9.085/12.071,
  7.517/12.736/16.973 ms; CPU 11/10/9/10% host; RSS 2,553/2,560/2,564/2,575
  MB; whole-run GC pauses/time/max STW 102/1,515.429/72.607,
  86/1,375.384/91.175, 85/1,342.448/76.919, 101/1,508.442/71.593.
- Means A (arms 1,4)→B (arms 2,3): p50/p95/p99 7.424/12.728/17.020→
  5.072/9.543/12.536 ms; CPU 10.5→9.5% host; RSS 2,564→2,562 MB; mean GC
  101.5 pauses / 1,511.936→85.5 / 1,358.916 ms; worst full-run STW
  72.607→91.175 ms. This is a mixed synthetic result: tick-method percentiles
  and mean GC totals fell, but worst STW increased 25.6%. The B treatment is a
  combined unofficial Lithium pre-release plus mixin disable, not Lithium-only
  attribution. Do not promote it or treat these diagnostics as whole-tick
  MSPT, full-pack, capacity, unchanged Forge-client or 24-hour proof.
