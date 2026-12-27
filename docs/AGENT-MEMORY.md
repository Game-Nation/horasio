# Agent memory — current state

## Latest owner update: supplied cross-project references

The owner superseded the previous 20% study cap and project allowlist by asking
that the supplied cross-project documents be used as reference guidance. The set
includes Pumpkin, Hyperion, Bamboo, Oxide, pkmc, KittyMC, Spinel, Infrarust,
CactusMC, MCHPRS, SteelMC, Feather, PicoLimbo, Horizon, Soulshale, BeichenMC,
Coral, Calcite and gritmc. Transferable practices and project-specific limits are
recorded in `docs/ATTACHED-REFERENCE-GUIDANCE.md`. The files are not one coherent
Horasio specification and do not imply cloning or copying those projects. No
replacement Horasio product target was specified in the attachments. The final
BeichenMC batch (README, AGENTS, ARCHITECTURE, SECURITY, THIRD_PARTY_NOTICES) has
now been reviewed in full. Transfer only exact-file provenance practices and
relevant bounded parser/security testing; its Java 26.4 data extraction, EULA
workflow, Rust/plugin architecture, dependency claims, and security policy remain
BeichenMC-specific. See `docs/ATTACHED-REFERENCE-GUIDANCE.md`. The owner currently
requests no follow-up questions: verify repo/source/tests, avoid guesses, and
record an exact blocker if a subtask cannot safely proceed.

- Track A: JVM hybrid with opt-in Rust experiments; no production gameplay win
  proven. CPU affinity in older 4-shard/2-bot-core runs was not enforced.
- Track B: pinned Apache-2.0 Feather checkout plus an experimental strict
  Forge login-plugin transcript replay overlay, `experiments/track-b/`. The
  overlay is untested and cannot run Forge mods or Bukkit plugins. See gaps.
- Owner authorized tests and comparisons on temporary isolated environments.
  Heavy 100-bot/24h tests remain weekly/on-demand; never touch live VPS/world.
  Build-only dispatches do not start a server or a client; label accordingly.
- Real client pack is not published. Never run on the shared VPS without its
  explicit isolation/permission plan. No live world access.
- Full Forge join, mod/plugin functionality, 24h stability and real resource
  comparison have not been proven.
- Owner decision: target an offline-mode (non-premium) server; premium/Mojang
  account authentication is not required. This does not provide identity
  verification; assess impersonation protection separately before deployment.
- Markdown inventory: `docs/PROJECT-MARKDOWN.json` records 1,217 files across
  21 GitHub projects with blob verification; Oxide recursive scan is still
  incomplete. This is a mechanical scan, not a full semantic or license audit.
- Port ledger and the PacketBuffer runtime oracle/probe are work in progress,
  not yet compared to a mapped Java runtime. Issue #11 tracks them.
- Track B Feather + experimental login overlay compiled in build-only Actions
  https://github.com/iZentric/horasio/actions/runs/49527595084. No server,
  Forge client, mod/plugin integration, or performance test was run there.
- Project and Markdown research: `docs/PROJECT-REVIEW.md` is the scope-qualified
  project summary and `docs/PROJECT-MARKDOWN-TOPICS.json` is a mechanically
  classified per-file index. Topic matching is not semantic reading. Oxide's
  full tree remains unverified because it is hosted outside GitHub.
- Work queue: issues #12–#20 are ranked initial subsystem slices; #21–#49
  inventory the 29 CUANTIC entries, not completed ports. Subdivide behavioral
  features into smaller issues before implementing them. #11 and #19 track
  the ongoing oracle work. Check active claims and duplicate PRs.
- Build-only `kernel-compile` run 49535881431 failed; log CDN was inaccessible.
  The checkout lacks `native/Cargo.lock`, while that job requested `--locked`.
  After removing that flag the build-only run 49536131804 succeeded. This
  supports that diagnosis but does not recover the original error message.
  Dependencies are not locked on that path. Neither run executed tests.
- Latest compile-only run of both Rust probes and Java oracle sources passed:
  https://github.com/iZentric/horasio/actions/runs/49536524875. It did not run
  either oracle, Rust tests, a server, or client. The workspace has no tracked
  Rust lockfile, so the build does not prove locked dependency reproducibility.
- The parity gate remains fail-closed: its repository approval variable is not
  set and its mapped runtime is not provisioned. The owner now permits isolated
  testing; this does not make the gate ready or configured as required. Automatic
  regression issue lifecycle is also missing; see `docs/PORT-WORK.md`.
- Issue #12: `experiments/track-b/overlay/forge_probe.rs` adds an opt-in FML2
  mod-list negotiation stage to pinned Feather using private local config. It
  parses bounded replies but deliberately stops before LoginSuccess; registry
  sync, dynamic mod channels, Java Forge mod execution and plugins are absent.
  No real client, parity harness, or tests have run. Compilation receipt and
  exact revision must be checked before claiming build success.
- Build-only Forge probe revision `07623c5c` succeeded:
  https://github.com/iZentric/horasio/actions/runs/49538234587. No server,
  client, parity comparison, or test ran. `tools/track-b/make_probe_config.py`
  derives an advertisement from a private existing replay transcript; it has
  not been run and does not capture traffic or establish compatibility.
- Accidental workflow https://github.com/iZentric/horasio/actions/runs/49557046419
  violated the standing test deferral: its preliminary tests completed and an
  isolated server step started before cancellation. Do not repeat without
  explicit permission, which the owner subsequently granted for isolated tests.
  Tracker-only debug 49558272109 ran one candidate arm; no A/B conclusion.
  Historical Lithium candidate ABBA 49447737880 did show a narrower synthetic
  tick-method p95 improvement; do not attribute it to the tracker rule.
- Track B extractor now preserves the final path component for exclusive,
  no-follow creation; three local synthetic tests passed. This does not prove
  interoperability with a real Forge client or actual capture.
- Focused Track B synthetic Forge probe tests passed 4/4 in hosted run
  https://github.com/iZentric/horasio/actions/runs/49561992224 (`1fa49487`).
  No server or client ran there; synthetic examples are not real wire parity.
- Tracker-only Lithium ABBA 49560202813 (recovery 49566455125): two 300s
  synthetic samples each side, marker and population/action gates passed;
  mean tick-method p95 A=15.158, B=15.876 ms (+4.74% B). No demonstrated
  gain; no real Forge client, full modpack, parity or 24h. Receipt in
  `bench/profile/lithium-tracker-actions-ab-49560202813-summary.txt`.

## Private hybrid scratch candidate

See `docs/PRIVATE-HYBRID-CANDIDATE.md`. An incomplete isolated CatServer
candidate reached `Done` with Forge 36.2.39 but LuckPerms failed, mod-side
errors occurred, eight exact mod inputs remain absent/mismatched, and no real
client joined. It is not a usable release or proof of performance. The engine
rewrote `eula=false` to true without explicit acceptance in a direct diagnostic
run; it was reset after shutdown. Generated launchers now require the user to
set `eula=true` themselves before Java is invoked. Do not bypass that gate.

## VarInt parity slice

See `docs/VARINT-PARITY.md`. `codec::decode_varint` is an experimental,
unintegrated Rust reader; its result/error and consumed count matched a local
CatServer SRG PacketBuffer on 10,523 generated inputs. The existing writer
matched 269 inputs. Runtime provenance beyond local hashes is not established;
no JNI, real client or performance claim. Standalone offline net-stage tests
passed 26/26. The single `tools/pr_ready --final` attempt stopped at missing
`cargo fmt`; workspace-wide final checks and full gate did not run.
- Hosted kernel tests for `47a4fdaa` succeeded:
  https://github.com/iZentric/horasio/actions/runs/49606129153 (clippy advisory,
  no oracle). This does not replace the incomplete strict `pr_ready` gate.

## Owner scope: server-side mod/plugin changes

- Prioritize a functioning server, throughput and low overall resource use;
  strengthen stability incrementally. A 24-hour claim requires an actual
  measured continuous run; shared/self-hosted infrastructure still requires
  separate authorization and isolation.
- The owner permits modifying or replacing server-side parts of mods and
  plugins, including with Rust, if useful. Original Forge 1.16.5 client mods
  must remain unchanged and be able to connect; preserve their expected
  registries, IDs and custom packets. Compatibility must be verified with a
  real client; permission to modify server behavior is not proof it works.
- Permission from the owner does not waive third-party licenses or allow copying
  restricted code. Continue license/provenance review and clean-room rules,
  preserve private packs and original client files, and test in scratch only.

## Private LuckPerms cache

The private assembler accepts an explicit directory containing a byte-matching
inventoried LuckPerms JAR plus `LuckPerms/libs/`, copying only regular JARs and
recording hashes, never config or database. Seven synthetic tests pass. A new
scratch diagnostic copied 24 cached JARs, retains eight unresolved mod inputs,
`eula=false` and a blocked launcher. No server boot or dependency provenance,
license, compatibility or performance verification has occurred. Do not
publish the cache or treat the matching plugin as authentication of dependencies.

## Exact mod acquisition

`tools/server/fetch_private_mods.py` privately fetches the eight unresolved
manifest inputs with strict size/SHA-1/JAR checks and no overwrite. Seven
synthetic tests pass. Hosted `owner-input-audit` verifies downloads temporarily
without retaining or uploading JARs; record its result before claiming remote
availability. Hashes do not establish license, independent provenance, runtime
compatibility or a Forge client join. Never commit or publish the pack.
- Hosted audit https://github.com/iZentric/horasio/actions/runs/49616164970
  verified size, SHA-1 and JAR structure for all eight inputs and retained no
  JAR artifacts. Sandbox still lacks CDN access, so its local candidate remains
  incomplete; users can run the private fetcher where access is allowed.

### RustNet refusal and scratch follow-up

See `experiments/rustnet/README.md` and #18. Baseline JNI compressor can output a
corrupt next stream following incomplete deflate; candidate reconstructs the
compressor on refusal and has a baseline-red/candidate-green regression. Reduced
output scratch overhead by 64,512 bytes per thread at equal maximum frame. This is
experimental, not deployed or a CPU/24h gain; standalone offline manifests differ
from normal workspace. Need isolated full-modpack/real Forge, bandwidth and CPU
comparison before any deployment. Horizon MIT notice added; exact copied upstream
revision remains unknown.

The standard hosted kernel test workflow passed for `c3243551`:
https://github.com/iZentric/horasio/actions/runs/49621216259 . Clippy was
advisory; the run did not execute the local Java oracle or server gameplay.

### Autonomous handoff and gate scope

Start from `docs/CURRENT-STATUS.md`; the owner wants autonomous work and durable
GitHub records, not repeated requests for routine approval. Preserve explicit
EULA, license, private data and live-infrastructure protections. RustNet is now
included in the affected-harness gate and final script; tests validate selection,
missing input and failure propagation. A local RustNet-only gate execution passed
using a synthetic changed-path response and standalone-build Cargo shim; it was
not the full normal gate. Hosted gate still lacks a supplied mapped runtime and
runner opt-in. See `docs/DAILY-LOG.md` for exact results.

### Owner request: daily release trail and VPS use

The owner requests a daily GitHub Release status and durable repo memory rather
than dependence on chat, and authorizes autonomous VPS/GitHub use. See
`docs/DAILY-RELEASES.md` for activation, tests and privacy limitations, and
`docs/VPS-PLAN.md` for isolation. Runner/variables APIs returned HTTP 403, so
runner availability and separation from live workloads are not established.
A scheduled workflow is not active from a non-default branch. Do not claim
that the daily automation is running until verified on the default
branch. Never publish private inputs, fabricate activity, or bypass EULA.

First notes-only progress prerelease:
https://github.com/iZentric/horasio/releases/tag/daily-2026-12-04, tag SHA
`77c712a0d236ece35b8a82ef319fc6c2621895b5`, zero attached assets. GitHub API
publication timestamp disagrees with session date; see release notes and daily
log. Daily workflow is not registered/default-branch scheduled yet. Runner and
variable APIs returned HTTP 403; no VPS isolation verified. See
`docs/DAILY-RELEASES.md` for safety and activation limits.

### Forge mod-list outbound oracle

See `experiments/track-b/README.md` and issue #12. Local Forge 36.2.39 SRG
`S2CModList.encode` vs the Track B shared Rust encoder: 362 exact message-body
outputs and 13 matching rejection categories on synthetic data. Fixed default
resource namespaces and 256 UTF-8-byte mod/marker limits. The standalone encoder
is integrated into the experimental overlay; wrapper, decoder, actual 36.2.42
client, registry sync, mod/plugin execution and performance remain unverified.
Hosted integration tests must be recorded separately. Do not present this as a
Forge-compatible server.

Hosted Feather overlay integration / four synthetic probe tests passed:
https://github.com/iZentric/horasio/actions/runs/49631377762 (`7f021541`).
No Java oracle, server or client ran in that job. The local watch timed out
before workflow completion; the GitHub API confirmed success afterwards.

### Forge login-wrapper oracle

The experimental Feather wrapper was checked against local Forge 36.2.39
`FMLLoginWrapper.wrapPacket`: 266 byte-identical synthetic frames, different
Java/Rust input ownership semantics. It remains bounded and experimental; the
discriminator, target 36.2.42, complete login, real client, registries, mod and
plugin operation and performance are not proven. Java and Rust test data/hashes
and bytecode command are in `experiments/track-b/README.md`. The focused local
gate used mocked changed-path selection and actual Java/Rust subprocesses, not
full CI. Gate logs no longer print the private runtime classpath.
Hosted integration workflow [49635561353](https://github.com/iZentric/horasio/actions/runs/49635561353) at `23fa58d6` succeeded; its focused step checks four probe and four wire tests. Log download returned EOF; step status and workflow commands are the receipt. Java oracle and server startup were not part of the hosted job.

### Forge reply decoder

The experimental client mod-list reply decoder canonicalizes channel and
registry resource locations, and required-channel policy keys, fixing a valid
`foo` vs `minecraft:foo` false rejection. Against actual local Forge 36.2.39,
354 synthetic decoded bodies matched (seed and corpus hash in the Track B
README); strict bounds, invalid UTF-8 and canonical duplicate rejection differ
intentionally from Java. Target Forge 36.2.42, discriminator, outer wrapper,
actual policy, complete login/registry sync and real modpack remain unverified.
Hosted Feather overlay [49637670900](https://github.com/iZentric/horasio/actions/runs/49637670900) succeeded at `1b3b655c`, requiring four probe and five wire tests. It did not run Java oracle or a server. Local focused gate executed all three Forge Java/Rust comparisons with mocked changed-path selection, not the full normal gate.

### Owner-requested project audit remains incomplete

`docs/PROJECT-REQUEST-COVERAGE.md` enumerates 77 distinct requested names;
`docs/PROJECT-REQUEST-INVENTORY.json` tracks each project's revision and gaps.
Markdown/workflow root-tree inventories total 1,447 and 133 files across 69
accessible GitHub trees; content was mechanically hashed, **not** read and
understood in full. Oxide, four other non-GitHub entries, three 404 entries,
submodules, separate wikis, non-Markdown docs, source files, workflow execution
and most semantic review remain outstanding. Bamboo's GitLab/GitHub link and
Feather provenance are unresolved. New catalog tests run locally; parity gate
workflow is branch-only and not proof of a hosted run. See
`docs/PROJECT-REVIEW.md` for Bullet/Starfield/PyMine/Lantern findings and
licenses. Keep the user's request open; do not claim integration from every
project or copy code without rights. The private hybrid and unchanged-client
objective remains unachieved.

### Private candidate static metadata audit

The owner clarified the target is to build our own mod/plugin-capable server,
not merely catalog external projects. Work on issue #8 added a non-executing
Forge/Bukkit metadata dependency audit: `tools/server/audit_candidate_metadata.py`.
The existing incomplete scratch candidate parsed 14 mod + 14 plugin descriptors;
zero absent declared mandatory edges among those present is NOT a full-pack or
runtime result. Eight inputs remain missing/mismatched, candidate says Forge
36.2.39 rather than target 36.2.42, and the tool exits 1. It trusts the private
candidate manifest and does not resolve versions, dynamic JARs or aliases.
No game/client ran; EULA remains unaccepted. Requirements and reproduction are
in `docs/PRIVATE-HYBRID-CANDIDATE.md`. Continue by privately provisioning the
correct complete runtime/mods and testing the real unchanged client under an
appropriately isolated setup, without publishing private binaries.
Synthetic hosted tests for this work passed [49644157411](https://github.com/iZentric/horasio/actions/runs/49644157411) at `4231a819`; profile skipped, private candidate and Java game not run on hosted CI.

### EventBus experimental naming agent

Old incomplete CatServer 36.2.39 diagnostic showed three invalid-dist renderer
outer class warnings in EventBus wrapper naming, despite reaching `Done`.
`experiments/eventbus-agent/` contains a newly written, **disabled by default**,
not deployed early Java agent targeting the actual EventBus 4.0.0 naming
method. Local supplied EventBus + synthetic blocked outer reproduced baseline
failure and passed with the agent, including wrapper invoke and register/post/
unregister; wrong target hash refused. Ordinary synthetic name matched. This
is not actual mod, RuntimeDistCleaner, Forge 36.2.42, gameplay, client or full
server evidence. Internal JDK ASM/instrumentation can abort startup: an initial
prototype did abort due to split classloaders, then current two-JAR design passed
synthetic tests. Read the experiment README before considering any future use;
never enable it on a live world or imply it solves full compatibility.
Hosted synthetic-stub smoke test passed [49646610615](https://github.com/iZentric/horasio/actions/runs/49646610615) at `6dce12ac`; actual EventBus comparison remains local-only, no server or client in hosted job.

### Track B Anvil boundary experiment

The Feather overlay now rejects an Anvil chunk compressed record exceeding its
allocated sector count before reading. Standalone synthetic Rust arithmetic
passed debug/optimized locally; pinned source overlay applied and second apply
refused. Not tested on real chunks or a Java oracle; other header, offsets,
decompression and write issues remain. `experiments/track-b/README.md` details
scope. Rules/skills now document no upstream interactions and require profile-
scoped tests; do not mistake this guard for M1 or complete world safety.

### Requested project ledger

`docs/PROJECTS.md` now includes a generated table for the 77 pinned catalog
identifiers. `tools/research/render_project_ledger.py --check` validates the
render, and `.github/workflows/project-ledger.yml` tests it independently of
mapped Java runtime opt-in. Pinned source lists are snapshots, not an automatic
live crawl. Root license file spot checks for 16 priorities are in
`docs/PROJECT-LICENSE-SPOTCHECK.json` (hashes + heuristic family, not legal or
per-file clearance); unreviewed fields explicitly remain unknown. No new code
was copied from these projects except existing Feather fetch/overlay use. Do
not claim the entire user integration request, M1, or full review complete.
Hosted standalone synthetic guard debug/optimized pass: [49648634140](https://github.com/iZentric/horasio/actions/runs/49648634140); Feather-integrated test [49647591244](https://github.com/iZentric/horasio/actions/runs/49647591244) was still running when recorded. Ledger/catalog hosted pass: [49648065942](https://github.com/iZentric/horasio/actions/runs/49648065942); standalone ledger workflow is not on default and manual dispatch returned 404, so existing dispatchable workflow was used.
Update: Feather-integrated [49647591244](https://github.com/iZentric/horasio/actions/runs/49647591244) succeeded for the two synthetic arithmetic tests in debug/release plus focused Forge probe/wire tests; not an Anvil file/server/client test. Updated ledger test [49648880628](https://github.com/iZentric/horasio/actions/runs/49648880628) succeeded.

### RESET — active hybrid scope

Owner paused Rust, Track B and project inventories. Work only on isolated
1.16.5 full-pack hybrid + 14 plugins and a same-load stock/tuned table. Never
accept EULA on owner's behalf; verify runner/user/cgroups and keep live world
untouched. See top of `docs/CURRENT-STATUS.md` and latest `docs/DAILY-LOG.md`.
GitHub repo public; requested cleanup was committed on this branch at
`405eda02`, not historical or default-branch removal. Old files remain locally but have not been stored
as private workflow artifacts. `main` and session branch have no common ancestor,
so normal PR merge is blocked without repository-side reconciliation; never
force histories. Runner enumeration 403 requires `administration=read` on the
GitHub integration; Actions variables require `actions_variables=read`.
Networked hosted audit verified eight inputs without retention; no private
cache. Existing candidate is Forge 36.2.39 not target 36.2.42. Lithium ~23%
was partial-pack instrumented-method p95 only. No measured full-pack table or
real-client join exists. `site/hibrid.html` uses honest pending placeholders.
Hygiene CI [49651524443](https://github.com/iZentric/horasio/actions/runs/49651524443)
passed (no server); PR creation was explicitly rejected for no common history.
The [unmeasured status table](https://oxihybrid-status.vercel.app/hibrid.html)
was deployed from `405eda02` and fetched successfully, but no stock/tuned data
exists. Local ignored files must not be assumed to be durable or stored as
workflow artifacts.

### Bounded study exception / hybrid launch guard

Owner now allows ~20% parallel study of Feather, FerrumC, Pumpkin and MCHPRS if
time; other projects remain paused and research must not block hybrid work.
Three pinned hosted jobs run independently in
[49652740308](https://github.com/iZentric/horasio/actions/runs/49652740308);
inspect final job status, no assumed pass or idle RSS. `docs/study/` is partial,
not complete semantic review. MIT-attributed FerrumC location-table excerpt is
feature gated with synthetic independent-reference tests; no real region/Java
parity and no server integration. No new Feather/Pumpkin extracted component.
Hybrid assembler now emits a start guard for mismatched/unknown Forge and
rechecks engine SHA-256; only newly assembled launchers get it. Its manifest
is not an authenticity proof, and it does not enforce VPS isolation or accept
EULA. Exact eight inputs still unavailable locally; search included local pack
archive and runner enumeration remains 403.

At the follow-up snapshot, hosted hybrid synthetic safety tests passed
[49654140571](https://github.com/iZentric/horasio/actions/runs/49654140571)
and FerrumC component synthetic tests passed
[49653979336](https://github.com/iZentric/horasio/actions/runs/49653979336).
Study matrix: Feather completed success; FerrumC build/test step failed (cause
unknown until logs/summary accessible); Pumpkin remained in progress. Recheck
[49652740308](https://github.com/iZentric/horasio/actions/runs/49652740308)
before reporting an outcome. No idle RSS or whole-server result was measured.

### Private recovery follow-up

`docs/PRIVATE-RECOVERY.md` records verified Dropbox recovery copies of all
1,073 branch-removed files. No sharing link or explicit file members detected;
it is not an Actions artifact, public history is not cleaned and archive
privacy is point-in-time. Earlier pack check used the wrong small `.mrpack`;
the actual `google_drive/CUANTIC-Client-1.7.7.mrpack` matches connected Drive
and contains none of the eight exact missing names. The Drive `.rar` is over
connector's download limit and uninspected. Arclight final 1.16.5 release
metadata reports Forge 36.2.39. Study matrix now finished with Feather success,
FerrumC/Pumpkin failures; raw logs inaccessible due network restrictions so
causes unknown. No server progress or EULA acceptance is implied.

### Owner EULA confirmation

In response to a direct question whether they accept the Minecraft EULA for the
isolated test, the owner replied `accept orice` (accept anything). Treat that as
explicit acceptance for that isolated test, not as permission to touch live
data, proof they read any particular text, or permission to bypass isolation.
No EULA file changed or new server launched in response. Once a new candidate
and verified isolation exist, the authorized operator can apply that acceptance
to its private EULA file; retain the existing launcher guard. Eight exact mods,
verified isolated VPS and target hybrid are still absent.

The EULA-confirmation page from `e637a8a0` was deployed and independently
fetched, with all metrics still unmeasured. Hosted synthetic hygiene tests
passed [49744453453](https://github.com/iZentric/horasio/actions/runs/49744453453),
profile skipped; runner enumeration remains 403. No server was started.

### Short-lived owner-requested diagnostic

A fresh partial CatServer diagnostic was started on the Arena sandbox, not
the VPS: new dedicated UID/chroot, loopback-only net namespace, 2 GiB RAM,
1.5 CPU, 192 task cgroup limits and 600-second automatic timeout. It reached
`Done (38.783s)` and a loopback status protocol probe returned 754, zero online.
14 plugin enable attempts are not proof of function; errors/warnings remain.
Eight server mods were missing and Forge reported 36.2.39. No real client or
full-pack A/B. The private raw startup snapshot was uploaded to owner Dropbox;
see `docs/PRIVATE-HYBRID-CANDIDATE.md`. This process and `/tmp` are ephemeral.
After it stops, verify the cgroup is empty before deleting that cgroup and its
one-off test account; do not kill unrelated processes or delete user data.

## Final BeichenMC references and daily-release guard

The five final BeichenMC uploads (README, AGENTS, ARCHITECTURE, SECURITY and
THIRD_PARTY_NOTICES) are fully reviewed. Scoped transferable notes are in
`docs/ATTACHED-REFERENCE-GUIDANCE.md`; no BeichenMC EULA extractor, Rust/WASM
architecture, license summary, or security policy is adopted for Horasio.

`tools/check_public_tree.py --all` now allows only the three exact project-owned
synthetic Java test fixtures whose package path resembles `net.minecraft`; it
still rejects siblings and binary/private suffixes. `.github/workflows/daily-release.yml`
runs this tracked-path guard and its tests before source-archive inspection.
Local tests: daily-release 3/3, public-tree 4/4 and GC-flag 3/3; tracked-tree
scan passed. A broader `verify_mixin_sources.py` run reported one soak-workflow
push-trigger assertion failure and one compile check blocked by missing `javac`;
no soak workflow change was made. This is only a path/type safeguard. A post-push GitHub check confirmed `main`
is the default branch, `gh workflow list` omits `Daily progress release`, and
`gh run list --workflow daily-release.yml` returns 404. No scheduled automation
is registered on default. The session branch has no common history with `main`,
so repository-side reconciliation is required; do not force-merge or rewrite
history. No new release was published.

## Current owner task: functioning hybrid, with Rust where it fits

The owner delegated architecture choice and asked for active progress toward a
working server by next week. Decision: keep a JVM Forge/Arclight host for the
unchanged Forge client, Java mods and Bukkit plugins; use Rust for bounded
server-side kernels/bridges only when behavior is testable. Do not promise a
full Rust rewrite or production stability by a fixed date. The agent cannot
continue work asynchronously after a turn ends.

- Commit `dcd31856` adds the missing `# Safety` contract for the RustNet JNI
  alias. Hosted `build.yml` [49762179374](https://github.com/iZentric/horasio/actions/runs/49762179374)
  succeeded: tests, strict Clippy, release build/symbol checks, Java/JUnit,
  and the clean Arclight boot/RSS check. That boot has empty mods/plugins and
  runs Forge 36.2.39, not target 36.2.42; its memory readings are not a full-pack
  A/B.
- `mod-jar` [49762177252](https://github.com/iZentric/horasio/actions/runs/49762177252)
  succeeded on the same commit. Its script gates on the backend marker, server
  readiness and a synthetic `full` bot joining/staying. The source gate accepts
  native or Java-fallback backend; the hook-sweep count is informational, not a
  pass condition. Artifact and job-log downloads returned EOF from the signed
  Actions-results host, so exact backend choice and bot/sweep counts are
  unavailable. No native-selection or mixin-effect claim is supported. Its
  separate AFK bridge job exercises a synthetic bridge/JNI/Rust decision chain
  against EssentialsX 2.20.1; it does not prove the owner's 2.19.7 plugin works
  in the actual server.
- Commit `febd0fce` adds a clean-checkout `scripts/build.sh` for Rust tests,
  strict Clippy, release libraries, and the Java mod jar/proof; `mod-jar` run
  [49764960967](https://github.com/iZentric/horasio/actions/runs/49764960967)
  passed that entrypoint plus the synthetic Arclight-load and AFK-bridge jobs.
  It builds only the mod artifact, not a Mojang/Forge server source pipeline or
  owner pack. `native/Cargo.lock` and hash/timestamp normalization are absent,
  so do not call it byte-for-byte reproducible. The sandbox has no Cargo, so the
  local build could not run; issue #8 remains open and is unclaimed.
- No VPS/live world was touched. Local private candidate metadata records 14
  present server-mod inputs and 14 plugin JARs, with eight mod inputs
  missing/mismatched; this is not a license or runtime verification. The engine
  reports Forge 36.2.39 versus client target 36.2.42; the hosted verify-only
  audit discarded downloads. Full pack, unchanged Forge client join, actual
  functionality for all plugins, 24-hour
  stability and any production performance win remain unproven.
- Next: securely assemble a complete private candidate and resolve the engine
  version; run it only in a bounded isolated scratch; verify real client
  gameplay and plugin behavior before optimization or A/B. Public Actions must
  not retain or upload private JARs/logs.

## PERF-01 exploratory results — no product setting selected

The unblocked plain-G1 versus Aikar-G1 `g1-matrix` completed in
[49780563481](https://github.com/iZentric/horasio/actions/runs/49780563481)
at commit `72781d073f901519e635d23064e1af33d4707cb6`. Both 2G and 3G jobs
completed four same-runner ABBA arms with 30 synthetic bots confirmed for
roughly 118–119 seconds per arm. Per-heap recovery runs
[49783744662](https://github.com/iZentric/horasio/actions/runs/49783744662)
and [49783744797](https://github.com/iZentric/horasio/actions/runs/49783744797)
reported all arms. Compare only within a heap: 2G plain→Aikar averaged
13.5→13.5% host CPU, 2,101.5→2,550 MB RSS, tick-method p50/p95
7.356/17.782→7.234/17.564 ms, and worst observed whole-run STW pause
199.729→69.719 ms. At 3G those values were 14.5→13.5%, 2,695→3,624 MB,
9.029/20.165→8.590/19.064 ms, and 184.347→129.230 ms. The lower p95/GC
numbers are offset by materially higher RSS; only two short repeats on a public
subset are insufficient to select a product setting. Each heap job captured a
different fixture. `docs/BEST.md` has the full table, units and limitations.

The same-turn follow-up compared Aikar G1 with Shenandoah at 2G in
[49784182625](https://github.com/iZentric/horasio/actions/runs/49784182625),
commit `a0695e2fa5ffe035a8c33db9f2619380eea255cd`. Recovery run
[49787630415](https://github.com/iZentric/horasio/actions/runs/49787630415)
reported all four valid ABBA arms and parsed each `gc.log`. Mean tick-method
p50/p95 was 6.311/15.001 ms for Aikar and 7.404/18.322 ms for Shenandoah;
CPU was 12.0% vs 13.5% host, RSS 2,561 vs 2,553.5 MB, mean whole-run GC time
1,261.324 vs 219.758 ms, and worst observed STW pause 118.849 vs 48.905 ms.
Shenandoah cut GC pauses but raised p95 22.1% and CPU 1.5 percentage points;
not retained. Neither run is a full owner-pack/Forge-36.2.42 benchmark or a
product-best result. HYB-01 blockers remain; `docs/BEST.md`'s product table and
site `best_history` stay empty.

Commit `493e0f36` made `recover_bench_summary.py` fall back to parsing each
arm's `gc.log` when `gc-summary.json` is absent, instead of losing max-pause
evidence in the aggregate receipt. Local recovery regression tests passed 2/2;
GC parser self-test passed 6/6. This is a bounded evidence-recovery change, not
a runtime or performance change.

### One-flag G1 follow-up — `ParallelRefProcEnabled` (no setting promoted)

Hosted [run 49806090258](https://github.com/iZentric/horasio/actions/runs/49806090258)
at commit `9cfc4ccc54b94623be9d630ea467e6b8d0d48c1e` completed the two matched
four-arm ABBA strata. The only intended effective-flag difference was A:
plain G1/JDK 11 default `ParallelRefProcEnabled=true` (`{default}`), versus B:
the same plain G1 plus only `-XX:-ParallelRefProcEnabled` (`false`,
`{command line}`). Per-heap recovery summaries
[49809624091](https://github.com/iZentric/horasio/actions/runs/49809624091) and
[49809633484](https://github.com/iZentric/horasio/actions/runs/49809633484)
confirm every arm's `jcmd VM.flags -all` line and matrix gate checks.

All eight arms verified the loopback-only listener, tick-agent match and clean
close with zero drops, 4/4 `HELD all` shard verdicts, CPU/RSS, parseable
whole-run GC summaries, and `SAMPLED FULL POPULATION` for 118.65–119.15 s.
Every arm confirmed 30 synthetic bots. 2G fixture SHA-256 was
`9fbbc6ab7dec5ff0d8e13af79e52329ab8407853fb4677214f37f41fd4204378`; 3G was
`726ebd279ad5898b8bdded5c1ed4379812bc30b9a2aa39d6da7d1cf7d97f1737`. Each
heap job restored its own captured fixture for all four arms; the two heap
fixtures are different and their absolute values are not cross-comparable.

Means below average the two A or two B repeats. `max STW` is the largest
full-run pause across the two logs; GC time is the arithmetic mean of the
per-run pause totals.

| Heap | A default true → B explicit false | CPU (% host) | RSS (MB) | Tick-method p50/p95 (ms) | Mean pause count / GC total (ms) | Worst full-run STW (ms) |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 2G | A → B | 17.5 → 18.0 | 2,048 → 2,045 | 10.093/23.971 → 10.404/25.835 | 52 → 51 / 1,871.668 → 1,840.357 | 233.952 → 173.856 |
| 3G | A → B | 18.0 → 18.0 | 2,516 → 2,640 | 11.489/25.086 → 11.506/25.790 | 43.5 → 44.5 / 1,648.262 → 1,699.404 | 153.401 → 161.434 |

Disabling the flag worsened 2G tick p95 by 7.8% while lowering its worst
observed pause; at 3G tick p95 worsened 2.8%, RSS rose 4.9%, and the worst
pause was slightly higher. This is mixed evidence with only two repeats and a
short synthetic public mod/plugin subset. Do not promote the setting, and do
not infer full-pack, real-client, capacity, 24-hour, or product-best results.
The requested single-flag comparison criteria are met; broader PERF-01 remains
in progress pending the product-input/runtime blockers in HYB-01.

## PERF-01 — G1HeapRegionSize ABBA and fresh profile (no setting promoted)

The one-flag comparison was A = plain G1/JDK 11 with ergonomic 1 MiB
`G1HeapRegionSize`; B = same plain G1 with only `-XX:G1HeapRegionSize=8M`.
The workflow now captures this flag from the JVM receipt and uses a
whitespace-tolerant effective-origin regex. Local JDK output confirmed
`8388608 {product} {command line}`. GitHub rejects `matrix.heap` references in a
job-level `if`; to rerun one failing heap independently, filter the job matrix
with `fromJSON(inputs.g1_heap ...)` instead. Commit `2e87e0d2` used the invalid
job-level condition and GitHub returned HTTP 422 before dispatch; `880b97a5`
fixed it. The 2G selection passed at the workflow level. A prior 3G matrix job
also passed in run 49820640933; a later 3G-only selection on the fixed matrix
expression launched but failed a shard gate described below.

Valid measurements:
- 2G four-arm matrix [49824337114](https://github.com/iZentric/horasio/actions/runs/49824337114)
  at `880b97a50f5d4ebf5c2007dc871e112c51739726` passed; recovery
  [49828433872](https://github.com/iZentric/horasio/actions/runs/49828433872)
  has all four arms. Fixture manifest SHA-256:
  `b5b60a7756b4f2506c38cad2f695ed266132aeb5cc8f05e4f5f5cdc8ebb2e300`.
- The separate 3G matrix job in [49820640933](https://github.com/iZentric/horasio/actions/runs/49820640933)
  at `1cc9fbf386189f43a5a316029738ef8023cd77ab` passed; overall run failed
  because its sibling 2G job did not. Recovery
  [49823964335](https://github.com/iZentric/horasio/actions/runs/49823964335)
  confirms all four 3G arms. Fixture manifest SHA-256:
  `c88141666186d0300a86ec1d5226e1f88208de0b856973237ab59ea91c7d7308`.
- Means across two repeats per arm (compare only within each heap):

| Heap | CPU (% host) | RSS (MB) | Tick p50/p95 (ms) | Mean pauses / whole-run GC total (ms) | Worst full-run STW (ms) |
| --- | ---: | ---: | ---: | ---: | ---: |
| 2G A→B | 17.5→18.5 | 2,095.5→2,035 | 10.312/25.016→10.608/25.184 | 46.5 / 1,764.664→51.5 / 2,014.097 | 189.638→185.740 |
| 3G A→B | 11.5→12.0 | 2,703→2,669.5 | 7.304/13.214→7.451/13.272 | 46.5 / 1,463.347→44.5 / 1,327.838 | 116.341→203.985 |

The effects are mixed: 2G has higher candidate tick p50/p95, CPU and GC total;
3G has slightly higher p50/p95 and CPU and a much larger worst pause despite
lower RSS and mean GC total. Two repeats are insufficient to separate small
p95 differences from run noise. Do not promote 8 MiB or change runtime defaults.
The repeated receipts report `fetched=0 already=6 failed=0 bad_hash=1`; this is
the available public subset, not the owner pack. The later isolated 3G retry
[49828632159](https://github.com/iZentric/horasio/actions/runs/49828632159)
failed validity because B arm 2 held 3/4 shards; its recovery is
[49832873142](https://github.com/iZentric/horasio/actions/runs/49832873142). Do
not use that retry's performance values.

Following the mixed setting result, fresh profile
[49833300708](https://github.com/iZentric/horasio/actions/runs/49833300708)
passed JFR checks with 30/30 synthetic bots, a 1,481,238-byte recording and
1,296 Server-thread samples. Top Server-thread self-sample shares:
`AbstractBlockState.func_204520` 3.32%, `VoxelShapeSpliterator.func_234878`
3.16%, `HashMap.remove` 2.85%, `Long2ObjectOpenHashMap.find` 2.55%, and
`HashMap.getNode` 2.47%. These are CPU sample shares, not tick/MSPT. The
leading methods repeat the prior trace: Java-owned state/shape/collection
operations, not a bounded batchable Rust kernel. No code or A/B follows from
this profile. Profile summary is available in the check annotation; the raw
artifact was not locally reanalyzed.

Local workflow checks passed: YAML parsing; extracted experiment shell and
`tools/ci/mf_hold.sh` `bash -n`; workflow-safety 4/4; recovery tests 6/6;
`git diff --check`; and local JDK 11 flag-origin match. No live server, world,
private pack or runtime default was changed. Product best remains NOT MEASURED;
HYB-01 remains blocked.

## PERF-01 — Lithium ABBA receipt reconstructed; bundle not promoted

Original synthetic run
[49835252873](https://github.com/iZentric/horasio/actions/runs/49835252873)
was `lithium-compat-actions-ab`, A/B/B/A on one hosted runner, one restored
2G fixture, 30 synthetic bots and five-minute holds. B added unofficial
Lithium Forge 0.6.6 pre-release and disabled
`mixin.collections.entity_filtering`; this is one combined candidate treatment,
not attribution to Lithium alone. The workflow warns of instability and
world-damage risk.

The first recovery [49841948338](https://github.com/iZentric/horasio/actions/runs/49841948338)
only surfaced confusing fragments. Commit `7869c046` adds
`tools/ci/summarize_lithium_receipt.py`, which validates arm order, per-arm
metrics/gates, B candidate markers and action summaries, then emits one concise
annotation per arm. Tests in `tests/test_summarize_lithium_receipt.py` cover
association, missing arms, failed gates and wrong order. Hosted recovery
[49845494304](https://github.com/iZentric/horasio/actions/runs/49845494304)
passed and exposed all four correctly labelled summaries: A=2/2 and B=2/2
valid; both B arms loaded the candidate, disabled entity filtering and shared
candidate SHA prefix `dac7f49678d3`. This is recovery of the original run, not a
new measurement. Artifact downloads still return EOF; data below is from its
hosted check annotations, not a local raw artifact analysis.

| Arm | Ticks / full-population interval (s) | Tick-method p50/p95/p99 (ms) | CPU (% host) | RSS (MB) | Whole-run GC pauses / total / max STW (ms) | Action probe confirmed/attempts; failed; no_target |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-A | 5,985 / 299.25 | 7.330/12.720/17.066 | 11 | 2,553 | 102 / 1,515.429 / 72.607 | 45/52; 5; 2 |
| 2-B | 5,984 / 299.22 | 5.235/10.001/13.001 | 10 | 2,560 | 86 / 1,375.384 / 91.175 | 51/53; 2; 2 |
| 3-B | 5,966 / 298.30 | 4.908/9.085/12.071 | 9 | 2,564 | 85 / 1,342.448 / 76.919 | 51/53; 2; 2 |
| 4-A | 5,967 / 298.35 | 7.517/12.736/16.973 | 10 | 2,575 | 101 / 1,508.442 / 71.593 | 51/52; 1; 3 |

Two-repeat means A (runs 1,4) → B (runs 2,3): tick-method p50/p95/p99
7.424/12.728/17.020 → 5.072/9.543/12.536 ms; CPU 10.5→9.5% host; RSS
2,564→2,562 MB; mean whole-run GC 101.5 / 1,511.936→85.5 / 1,358.916
pauses/ms; worst observed full-run STW 72.607→91.175 ms. B's tick-method
percentiles and mean GC totals were lower, but the worst full-run pause rose
25.6%. CPU/RSS are median steady resource samples; GC includes startup/join;
tick durations are not whole-tick MSPT. Action probes are targeted natural-
block digs, not full gameplay proof. The result belongs in the exploratory
handoff but is not a product best or a promotion recommendation: the pre-release
risk, bundled mixin change, two repeats, public subset and lack of original
Forge-client/full-pack/24-hour validation remain decisive.

## RUST-01 — 100-bot caller traces; no Rust-safe kernel

The profile workflow was hardened at `d5c53c99` before launching two existing
100-bot diagnostic modes: `load-diagnostic` [49849171455](https://github.com/iZentric/horasio/actions/runs/49849171455)
and `load-staggered` [49850883188](https://github.com/iZentric/horasio/actions/runs/49850883188).
It now checks hosted-runner identity, non-root user, owned/writable scratch
paths, CPU/memory/cgroup limits and a free TCP/25565 before launch, and binds
and inspects the server as loopback-only. Workflow-safety tests passed 7/7 and
ranker tests 2/2; YAML parsing, extracted shell `bash -n`, Python compile and
`git diff --check` passed. The two server/profile steps completed these gates.

The workflows reported 100/100 joined and a `SAMPLED FULL POPULATION` interval,
but all four 25-player shards in both runs ended `BROKE at 25`; only 0 or 1 of
25 remained held per shard, and only one bot remained connected at the end.
This distinction matters: a JFR population marker and valid sample summary do
not override the load-hold gate. Treat both recordings as join/disconnect/move
churn diagnostics, not a steady 100-player profile or capacity result.

- `load-diagnostic` (1.5s connect spacing): median CPU 0.1 cores (~2% of a
  4-core host), RSS 2,707 MB, tick-method p95 75.012 ms, GC 125 / 4,164.827 ms.
  JFR Server-thread top: HashMap.putVal 9.20%, HashMap.remove 5.60%,
  EntityTracker.func_219400_b 2.98%, HashMap.getNode 2.80%,
  NetworkManager.func_150732_b 2.58%. Caller receipt recovery
  [49850671639](https://github.com/iZentric/horasio/actions/runs/49850671639)
  traces put/remove through `HashSet.add/remove` and EntityTracker.
- `load-staggered` (6s spacing): median CPU 0.1 cores (~3%), RSS 2,684 MB,
  tick-method p95 65.697 ms, GC 118 / 2,782.333 ms. JFR Server-thread top:
  HashMap.putVal 10.60% (217/2,048), EntityTracker.func_219400_b 6.15%,
  VoxelShapeSpliterator 2.83%, ChunkManager.func_219183_a 2.49%, and
  Long2ObjectLinkedOpenHashMap.get 2.34%. Caller recovery
  [49852663353](https://github.com/iZentric/horasio/actions/runs/49852663353)
  shows 184/217 putVal samples through `HashSet.add` → EntityTracker update →
  ChunkManager player update; 109/126 EntityTracker self samples are on
  player-movement update paths. The same Java-object-set/map path appears in
  both profiles, but the broken shard gates invalidate any steady-load claim.

No Rust batch kernel is visible: HashSet elements are Java `ServerPlayerEntity`
objects and the candidate path mutates Minecraft's entity-tracking state per
movement update. Do not translate individual set/map operations across JNI.
The nearby long-map sample is also not a Rust invitation: `bench/long_map/VERDICT.md`
records the native map at 0.58–0.72× FastUtil despite 10/10 parity, so do not
wire it into the tick path. A previous tracker-only ABBA
[49560202813](https://github.com/iZentric/horasio/actions/runs/49560202813)
showed mean tick-method p95 A=15.158 ms, B=15.876 ms; no gain was demonstrated.
These 100-bot profiles are not an A/B and did not change code or product best.

## RUST-01 — keep_alive gaps, server thread dumps and ProtocolLib (learned)

- A client-side `keepAliveError` means the bot saw no keep_alive for 30 s. The
  bot's own event-loop lag (`monitorEventLoopDelay`) and largest keep_alive gap
  are now printed in `HOLD_STATUS`; a short `CLIENT HEALTH` annotation reports
  them per run. Lag of 200–330 ms with 25–37 s keep_alive gaps means the server
  went silent, not that the bot process was starved.
- Annotations are the only log channel that works. Three hosted-runner lessons:
  an annotation printed after the long load loop disappeared in the first attempt
  (moved it earlier); `gh api` annotation lists need `--paginate` (default 30).
- `jcmd <pid> Thread.print` at 40 s and 90 s during a hold (`HOLD_DIAG_STALL=1`)
  separated two states: TIMED_WAITING in `driveUntil` (idle) at 6 s spacing, and
  RUNNABLE packet-path work at 1.5 s spacing.
- ProtocolLib 4.8.0 on Arclight sits on the packet-send path
  (`EventLoopProxy.execute`). The repo's own note in `.github/workflows/live.yml`
  says ProtocolLib does not support hybrids and flags it as a suspect; that is a
  repo note, not verified upstream. Removing it from the
  bench copy only (`load-noprotocol`, `HOLD_OMIT_PLUGINS`) raised held
  population from 0–1 to 14–15 of 25 per shard at the same spacing. This is one
  labelled A/B, not product evidence; the owner's manifest still lists it.
- The 14 plugin.yml files (`bench/lineup/srv-live/plugins`) have no `depend` or
  `softdepend` on ProtocolLib.
- Next limit with ProtocolLib absent: `ChunkManager$EntityTracker.func_219400_b`
  under `CPlayerPacket` movement — Java tracker work; no bounded Rust kernel.
- Searched others: ProtocolLib reviews and docs recommend PacketEvents as the
  async alternative; Arclight #596 and Paper #6769 show the same
  `EventLoopProxy.execute` stack under load. Config-only `injection method:
  NETWORK_MANAGER_OBJECT` did not remove the path (run 49867375343, no gain).
- Per packet from the server thread: `EventLoopProxy.execute` →
  `SingleThreadEventExecutor.execute` → `EpollEventLoop.wakeup` → eventfd write.
  This is the mechanism to remove, not the hold count.
- PacketEvents 2.15.1 digest (GitHub API `digest` field) is `7574f06c…dd53`; the sandbox cannot
  reach `release-assets.githubusercontent.com`, so verify downloads on the runner.
- Plugin evidence: the workflow now annotates `Enabling`, `Could not load`, `Caused by` and
  pluginuri/OMITTED lines. The EssentialsX `ClassNotFoundException` is the first root-cause
  line visible from the API; the rest are downstream "Could not load" messages.

## RUST-01 — EssentialsX test-only jar; load arms still lack verdicts (learned)

- The manifest pin for EssentialsX 2.19.7 (sha1 `e82a3ce5…`, 2,967,617 bytes) is rejected by `fetch_plugins.py`; the current upstream asset is 2,967,611 bytes, sha1 `1142297f…`, plugin.yml name Essentials, version 2.19.7. Added `HOLD_UPSTREAM_JAR` in `tools/ci/mf_hold.sh` so load bench copies (not profile) use the upstream bytes, labelled in the log. The manifest was NOT repinned; that is an owner decision.
- Evidence step bug: the GitHub default shell is `pipefail`, so an empty `grep` in the plugin-load block aborted the step. Fixed with `|| true`. Lesson: every grep in annotation steps needs `|| true` under pipefail.
- Runs with the fixed jar: [49880714621] (load-noprotocol), [49880736727] (load-diagnostic) show the JFR summary `population-coverage record is missing`; no verdict annotation. [49882418653] (load-noprotocol) reached clean shutdown with JFR coverage 1/100 (INCOMPLETE). The `server tail` annotations show only save lines, so the hold verdict remains unknown from this channel.
- Next step for the handoff is a hosted recovery run to read the hold receipt, not a repeat of the same arm.


## RUST-01 — root cause found in the load harness: fresh-world chunk generation and ProtocolLib (learned)

- The `load-*` arms (100 bots) used a FRESH world; the gc-ab arms used a verified pre-generated fixture. The fresh-world arms collapsed (0–15 connected). The first stall dump (stall-40) was TIMED_WAITING in `ThreadTaskExecutor` park, which is chunk wait.
- ProtocolLib on this Arclight 1.16.5 hybrid causes `DecoderException: Packet 0/0 (CConfirmTeleportPacket) was larger than I expected, found N bytes extra` (matches dmulloy2/ProtocolLib#1832, reported on Mohist). With ProtocolLib present, the load-fixture arm joined 100 and kept 0 bots. Without it, 100 joined.
- New arms (all synthetic, 100 mineflayer bots, 4 shards, `HOLD_BENCH_FIXTURE` verified):
  - `load-fixture` (with ProtocolLib): 49884366933 → 0 held, and `DecoderException` above; readout 49887160137.
  - `load-fixture-noprotocol`: 49889933146 → 95 still connected at the end; shard holds 24/24/24/23; kicks: `Flying is not enabled on this server` plus `Timed out`.
  - `load-fixture-noprotocol` + `allow-flight=true` (bench only): 49892136136 → 77 still connected; `Flying` kick gone; shard holds 19/21/23/14; `Timed out` kicks remain; keep_alive gap ~21–25 s.
  - `load-fixture-noprotocol` + allow-flight, rerun with stall dumps: 49894483366 → 0 connected (variance is large; same config gave 77 and 95).
- Stall stacks from 49894483366: stall-40 Server thread RUNNABLE in `VoxelShapeSpliterator` inside a `findAny` stream (collision search). stall-90 TIMED_WAITING in `ThreadTaskExecutor` (task wait). Both are CPU shares in one stack dump, not tick time.
- Variance: same config 0–100 connected. Any single run is not a capacity result; need N≥3 per arm before any A/B claim.
- Tooling lesson: the GitHub API exposes check-run annotations (about 10 per step visible). Artifacts and raw logs cannot be downloaded from the sandbox (blob host blocked; EOF). `tools/ci/readout_annotations.py` packs the decisive lines into ≤9 notices.
- Next arm: `load-fixture-nomobs` (no mob/animal spawn, bench only), run in parallel twice to see variance.

## RUST-01 — first valid 30-bot profile; caller paths; 100-bot holds still break (learned)

- Hold log annotations (new "Hold log tail" step, `783710ae`) made the 100-bot results readable without artifact download. Run [49903689062]: 100 joined, 100 connected at spawn, 1 still connected at end; all four shards BROKE at 25 (`keepAliveError`, `kicked: Timed out`); keep_alive gap up to ~48.8 s; loop lag max 114 ms. Not capacity evidence.
- The 30-bot `profile` mode is the valid one: [49905136420] reports `VALID JFR CPU sample shares; bots=30/30 confirmed`, 776 server-thread samples. Shares are CPU samples, not tick time.
- Caller recovery [49906075212] (`recover`, `jfr-profile`): the top leaf `AbstractBlockState.func_204519_t` (5.15%) has 40/40 callers in `ServerWorld.func_217441_a` under `ServerChunkProvider.func_241099_a_`, which is the chunk loop over the Arclight redirect. `VoxelShapeSpliterator.func_234878_a_` (2.84%) is driven by Java `Stream` pipelines over shapes. `World.func_217353_a` (2.45%) comes from `ActivationRange` and `VoxelShape` lookups. `EntityTracker.func_219400_b` (2.19%) comes from `CPlayerPacket` handling.
- The top five leaves together are about 15% of server-thread samples. Even a perfect kernel could not exceed that ceiling, and a per-sample share is not a tick-time gain. No port.
- Conclusion: the random-tick chunk path (`ServerWorld.func_217441_a`) is the one remaining bounded candidate. Its inner step is a block-state lookup on Java objects, so it needs a primitive table and an independent oracle before any Rust A/B.
- Lesson: the `readout` step caps annotations at about 6 notices. Use a dedicated tail step for any content that must be seen.

## RUST-01 — first tick-time numbers (30 bots), caller shares, no kernel yet (learned)

- The tick-agent percentiles (`tools/ci/tick_agent/analyze.py`) were computed but never visible. Publishing them as annotations (`42dcef41`, `5ebf9bf3`) made them readable. First values: 30 bots, full population for 148 s, p50 8.6–9.2 ms, p95 27.6–30.7 ms, p99 59–66 ms, max ~670–700 ms, 19.7 ticks/s. Those are synthetic numbers, see `docs/BEST.md`.
- The 30-bot hold now holds (run 49908207330), so shard holds are valid at 30 bots. The 100-bot holds still break.
- New caller shares on the 1179-sample profile [49907086009] / recovery [49908015718]: `AbstractBlockState.func_204520_s` 4.41% (45/52 in the random-tick path); `HashMap.putVal` 3.73% (EntityTracker); `Arrays.binarySearch0` 3.14% (37/37 from `SortedArraySet` in `TicketManager`); `HashMap.getNode` 3.14% (EntityDataManager and chunk entity multimap); `VoxelShapeSpliterator` 2.80%.
- Kernel check: none of these has a primitive, bounded input with an independent oracle. `binarySearch0` sorts Comparable tickets, not primitive keys, so a Rust port would need a key-extraction change to the owner's behavior. The random-tick path reads Java block-state objects. No port.
- Next upgrade (config step 1 in the owner order, not Rust): an A/B that changes only one server setting on the same 30-bot workload. Candidates from the queue: view or simulation distance, or entity activation range. Compare p50/p95/p99 and CPU to the 2-run baseline above.

## RUST-01 — view-distance A/B at 30 bots: no measurable gain; baseline was already the fast tier (learned)

- The `-perf` rows apply `tools/ci/perf_profile.py --tier fast` (view 6, sim 6, activation, item merge, autosave spreading, max-tick-time off). My earlier belief that the baseline was view-distance 8 was wrong. `prepare_dir` writes 8, then the perf tier overwrites it to 6. A pre-start notice (`7f425e9d`) and a post-run config notice (`9750f055`) confirmed this.
- Override path: `HOLD_VIEW_DISTANCE` from the workflow input `view_distance` (`11b064a3`); applied with sed after the perf tier. Verified: override 4 shows `view-distance=4` in the post-run notice.
- Runs (tick-method p50/p95/p99 ms): baseline 12 runs, p95 17.7–42.7 (median ~33.8); view 4, 8 runs, p95 20.5–43.5 (median ~26.0). Pairwise AUC for p95 ~0.49. Identical configs vary by 2x at p95, so this harness cannot resolve a 25% change with 8–12 runs. Recorded in `docs/BEST.md`.
- Lesson: run-to-run variance is larger than the single-setting effects I can test here. Future A/B needs either a much larger N, or a deterministic workload (fixed bot seeds, fixed positions) to reduce variance first.
- Next upgrade (not yet done): stock vs fast tier as one A/B, which needs the hard-coded `arclight-mods-plugins-perf` path parameterized in the workflow.

## RUST-01 — tracker_delta kernel: parity OK, microbench 4.5x (same function), NOT on the server (learned)

- Target: `ChunkManager$EntityTracker` per-tick visibility loop, the largest profiled Java path that is pure arithmetic plus set membership. Kernel `native/kernels/tracker_delta`: per-entity bitset of tracked players, returns only add/remove deltas. Pure Rust, zero dependencies, JNI surface in `jni.rs` on the repo's `jni_common.rs`.
- Rust tests (kernel-compile run [49915985874]): 5 unit tests plus parity against an independent naive reference over 300 ticks, 131 players, 57 entities; the boundary tie goes to tracked; multi-word (>64 players) covered.
- Java-vs-Rust bench (`tools/parity/tracker_delta_bench.sh`, run [49916298592]): PARITY 600 ticks, 40,000 pairs, 44,921 deltas, 0 mismatches against the Java HashSet baseline. TIMING java 312,679 ns/tick vs rust 69,441 ns/tick, ratio 4.5x.
- Limits, stated plainly: (1) the Java baseline allocates a list per tick, so part of the 4.5x is allocation, not set cost; a non-allocating Java control is still required before any claim. (2) The Rust timing includes JNI pinning per call. (3) This is one function on synthetic positions. It is not the server, not a tick, not MSPT. (4) Not wired: the server still runs the Java tracker. Wiring needs a mixin on the real tracker and an A/B on the 30-bot profile; `PlayerTrackingSetMixin` exists in the repo and is NOT configured.
- Control and order effects (learned): run [49916605026] (no warm-up) gave non-allocating Java 307,283 ns/tick and list Java 204,923 ns/tick; the variant run last looked faster, which is JIT order, not cost. Adding an untimed warm-up of every variant before timing (run [49916721562], commit 3c4082e0) gave non-allocating Java 297,565 ns/tick, list Java 352,939 ns/tick, Rust 69,053 ns/tick. Ratios 4.31x (non-allocating) and 5.11x (list). Allocation is about 19% of the Java cost; the set path is the rest. Parity 0 mismatches in every run.

## RUST-01 — the vanilla tracking rule is chunk-based; the Euclidean kernel is NOT parity-equivalent (learned)

- Bytecode from the profile's server jar (`forge-1.16.5-36.2.39-server.jar`, not the 36.2.42 the owner pack requires; recorded in HYB-01). Runs: [49919560818] (method list), [49921518845] and [49923429318] (invoke targets of func_219400_b), [49926105360] (ops and fields of the range helpers). Bytecode is not committed; only counts and call targets are.
- `ChunkManager$EntityTracker.func_219400_b(ServerPlayerEntity)` is the per-player update. Its body, per player: allocates `ChunkPos` (`<init>`, `func_201841_a`), `Vector3d` subtraction, `Math.min`, `ChunkManager.func_219219_b(long)` (a `Long2ObjectLinkedOpenHashMap.get` on a chunk-holder map), `ChunkHolder.func_219298_c`, `ChunkManager.access$500(ChunkPos, player, bool)` which calls `func_219215_b`, and `Entity.func_174827_a(player)` (virtual; its base body has no ops or fields). Set work is only `Set.add` and `Set.remove` (on `TrackedEntity` calls `func_219455_b` / `func_219454_a`).
- `ChunkManager.access$400` reads the field `field_219247_A` (int). So the rule uses chunk coordinates and a view-distance int, not a Euclidean radius on positions.
- Consequence: `native/kernels/tracker_delta` tests a Euclidean `dx*dx + dz*dz <= r2` rule. Wiring it would change which players track which entities, which is a behaviour change, not an optimisation. It is NOT wired, and must not be until its rule matches `func_219215_b` exactly.
- The profile's bytecode tools (`tools/ci/javap_tracker_summary.py`, `tools/ci/javap_method_ops.py`) print counts; GitHub caps notices per step at 10, so each step prints few lines. Lesson: a `grep -c` returning 1 under `-e` does not abort, but `grep -q` on a `$`-containing name does not match; use `grep -F`.
- Next step (not done): extract `func_219215_b` and the subclass overrides of `func_174827_a` with the same tool, write the chunk-rule kernel, and test parity against a Java re-implementation of that exact rule before any wiring.


### RUST-01 — range clamp and view-distance accessor (run 49932305105, commit 2198752a)
- `ChunkManager.access$400(ChunkManager)` returns field `viewDistance` (`field_219247_A`), a plain getter.
- `EntityTracker.func_241091_a_(int)` (private) loads `ChunkManager.access$300(...)` → `ServerWorld.func_73046_m()` → `MinecraftServer.func_230512_b_(int)` and returns its int. The argument is the caller's value. What `func_230512_b_` computes is not established by this dump; do not name it or claim a clamp until its body is read.
- Consequence for the kernel: `range = min(passengerRange, (viewDistance − 1) * 16)` in the `func_219400_b` rule is still the working hypothesis. Parity must not be claimed until `func_241091_a_`'s effect on that value is confirmed.

### RUST-01 — MinecraftServer.func_230512_b_ read (run 49933784040, commit 5e6c0da4)
- `MinecraftServer.func_230512_b_(int)` body is `iload_1; ireturn`: an identity. So `EntityTracker.func_241091_a_(int)` returns its argument unchanged. The only clamp in the tracking range is `(viewDistance − 1) * 16` plus the passenger range. This corrects the earlier open question.
- Kernel primitives added (`b741cc98`, `chunk_rule` module in `native/kernels/tracker_delta`): `effective_range`, `inside`, `block_to_chunk`, `chunk_distance`, with unit tests. Not wired; parity against Java not yet run.
- kernel-compile run 49934603261 (commit b741cc98): success, which includes `cargo test -p oxihybrid-tracker-delta` (the chunk_rule unit tests run with the existing tests). These are unit tests of the rule primitives, not parity with the Java tracker.

### RUST-01 — chunk-rule parity (run 49935509949, commit ac63e4b2)
- `tools/parity/ChunkRuleOracle.java` (Java transcription of the bytecode rule) generates 200,000 seeded synthetic cases (boundary values included) and writes expected decisions. `native/kernels/tracker_delta/examples/chunk_rule_check.rs` computes the Rust decisions. The kernel-compile step `cmp`s them: identical, step success.
- Scope: parity of the rule formula only (range clamp, square inside, Chebyshev chunk distance, floor-div block→chunk). The spectator term is an input boolean, not evaluated. The `PlayerEntity.func_174827_a` body is still unconfirmed. This is not a server result and not a speed result.
- Fix made before the run: `block_to_chunk` uses `floor(b/16)` to match vanilla rather than floor-then-div_euclid.

### RUST-01 — chunk-rule microbenchmark (runs 49936438135 numbers; 49936253825 same code, numbers not readable)
- Same 200k cases, pre-parsed in memory, min of 30 reps, synthetic. Checksums identical (1919426073290940175).
- Java `ChunkRuleBench`: 10.64 ns/case. Rust `chunk_rule_check --bench`: 13.40 ns/case. Rust is about 0.79× Java on this rule, so no speed gain for the per-entity arithmetic. Not wired. Labeled synthetic microbenchmark.
- For contrast, the existing Euclidean batched kernel (same run, `tracker_delta_bench.sh`): Java no-alloc control 149,677 ns/tick vs Rust 37,280 ns/tick (4.0×), parity 0 mismatches over 40,000 pairs × 600 ticks. That kernel does not implement the server rule and is not wired.
- Lesson: per-entity arithmetic is not where the time is. The profiled cost is the HashSet membership churn in EntityTracker (`HashMap.putVal` via `HashSet.add`, 10.6% of caller samples). Next level: a batched per-tick kernel that returns enter/leave deltas for the chunk rule in one JNI call, measured in the same pattern as the tracker_delta bench. Do not wire the single-decision form.

### RUST-01 — batched chunk-rule step (run 49937443519, commit 18029109)
- `chunk_step` in `native/kernels/tracker_delta` (Rust) + JNI `chunkStep` + `ChunkDeltaBench.java` (Java no-alloc reference, same state layout). Per tick: all 400 entities × 100 players, 600 ticks, same process, seeded synthetic data.
- PARITY: 0 mismatches over 40,000 pairs and 26,949 deltas. Rust unit test `chunk_step_matches_naive_chunk_rule` also passes (kernel tests in same run).
- TIMING (min over 600 ticks, synthetic): Java no-alloc bitset 103,429 ns/tick; Rust via JNI 70,539 ns/tick; ratio 1.47×. The Rust timing includes the JNI call and array pinning.
- Caveat: the Java arm is a bitset control, the strongest Java baseline. The server's real path is a HashSet per entity (`HashMap.putVal` via `HashSet.add`), which is slower. That gap is NOT measured yet. Next level: add a HashSet arm to ChunkDeltaBench (same data, same ticks) to measure what the server pays.
- Not wired. The viewer-spectator term is not in the kernel; Java must fall back when any viewer is a spectator.

### RUST-01 — HashSet arm (server-like cost model), run 49938346281, commit 77f858ed
- Same data and ticks: Java HashSet per entity 131,969 ns/tick; Rust batched via JNI 43,896 ns/tick; ratio 3.01×. HashSet arm parity: 0 mismatches.
- Bitset control this run: 68,593 ns/tick (1.56×). The previous run gave 103,429 ns/tick for the same control (1.47×), so run-to-run noise on the control is large. Use the HashSet ratio as the server-like number, with that noise in mind.
- Synthetic, 400 entities × 100 players, 600 ticks. Not a server result. Next: decide on a flagged wiring behind a switch, with the viewer-spectator fallback, and run the 30-bot A/B.

### RUST-01 — per-tick hook point for the tracker kernel (run 49940850339, commit e919cdff)
- `EntityTracker.func_219397_a(List<ServerPlayerEntity>)` (updatePlayers, per tracker per tick) loops players and calls `func_219400_b(player)` for each. This is the batch point: one kernel call covers all entities × players per tracker.
- The earlier 3 callers (`func_219180_a`, `func_219210_a`, `func_219183_a` in `ChunkManager`) are single-pair entry points for chunk watch, entity add and player move. They must keep calling the Java path or update the kernel state.
- Wiring spec (not implemented):
  1. Kernel owns the tracked bitset per tracker. It must be kept in sync with the Java HashSet on every other mutation: entity add (`func_219210_a`), untrack, tracker removal, and any `clear`. Rebuilding the bitset from the Java set each tick would cost what the kernel saves.
  2. Viewer-spectator term: if any player in the list is a spectator, use the vanilla loop for that tick.
  3. Entity-side spectator and passenger terms are fed in as `entity_ok` and `passenger_ranges`. The passenger range needs `func_229843_b_` per entity; currently this is read-only evidence.
  4. For each delta, apply the same Java side effects as the vanilla pair path: add plus `TrackedEntity.func_219455_b` under its chunk/field condition, or remove plus `func_219454_a`. Order must match the kernel output order.
  5. Gate: feature flag off by default; parity test on the live tracker in the hold harness before any A/B.
- The `func_219397_a` hook is the single batch site; state sync is the real risk. This is the next implementation step.

### RUST-01 — tracked-set mutation sites (run 49943136900, commit ec063d3d)
- `Set.add`: 1 site, inside `EntityTracker.func_219400_b(ServerPlayerEntity)` (the per-pair path).
- `Set.remove`: 2 sites, both inside `EntityTracker.func_219399_a(ServerPlayerEntity)` (untrack).
- `Set.clear`: 0 sites. `Set.iterator`: 1 read-only site in `func_219391_a(IPacket)` (broadcast to trackers).
- Consequence for the state-sync design: all membership changes go through `func_219400_b` (add) and `func_219399_a` (remove). A mixin that sets or clears the kernel bit from `set.contains(player)` at the return of those two methods keeps the bitset equal to the Java set, one O(1) update per changed pair. Tracker removal drops the whole EntityTracker, so its bitset goes with it.
- Still open before wiring: confirm the tracker is not also mutated through another path (e.g. entity removal in ChunkManager that calls these methods only), and run a server-side parity check on the live tracker.

### RUST-01 — verified field names for the tracker mixin (run 49944605904, commit 00e7cc08)
- The tracked-player set in `ChunkManager$EntityTracker` is `field_219406_f` (`Ljava/util/Set;`). Every `Set.add` / `Set.remove` reads it: `func_219400_b` (add, offset 201–206) and `func_219399_a` (remove, offsets 0–5 and 225–230).
- `field_219402_b` is the `TrackedEntity` object (its `func_219455_b` is the send-spawn call inside the remove path).
- The old `PlayerTrackingSetMixin` shadow `field_219403_c` is NOT the tracked set. Do not reuse that name. Use `field_219406_f` in any new @Shadow, and check it against this dump before wiring.

### RUST-01 — EntityTracker field map (run 49947371039, commit faf80d48), from bytecode
- `field_219401_a` = `ChunkManager` (outer). `field_219402_b` = `TrackedEntity`. `field_219403_c` = `Entity` (the tracked entity; read at offset 2 of `func_219400_b`). `field_219406_f` = `Set<ServerPlayerEntity>` (tracked players).
- The earlier note that `field_219403_c` "is not the tracked set" is correct, but it is also not a set: it is the entity. Do not write a mixin that treats it as the set.
- `func_219400_b` reads: player `func_213303_ch` (position vector), `TrackedEntity.func_219456_b` (last position), delta via `Vector3d.func_178788_d`, range via `func_229843_b_` (passenger), `ChunkManager.access$400` (viewDistance) and `Math.min`. Matches the chunk rule in the kernel.
- `func_219399_a` (remove) reads `field_219406_f` first.

### RUST-01 — draft tracker mixin compiles (run 49950903110, commit e1893d1c)
- `experiments/trackerkernel` (draft, NOT in mixins.json, NOT in the mod build): `TrackerKernelMixin` + `TrackerKernelState`. Compiled in the profile job with `javac` against `forge-1.16.5-36.2.39-server.jar` plus every jar under srv/build and the real Mixin annotations (`fetch_mixin_jar.sh`). Result: COMPILE ok.
- Lesson: `ChunkManager$EntityTracker` is package-private, so `@Mixin(ChunkManager.EntityTracker.class)` fails javac. Use `@Mixin(targets = "net.minecraft.world.server.ChunkManager$EntityTracker")`.
- Compile proves the Java types and the Mixin annotations exist. It does NOT prove the shadowed fields or injected methods resolve at runtime. That check needs a server launch with the mixin configured (not done).
- Classpath: the Forge server jar keeps libraries in nested or sibling jars under srv/build; a single-jar classpath gives `Dist` warnings and then fails.

### RUST-01 — tracker boot check attempt (run 49953418543, commit d460fc7d)
- A new `tracker-boot.yml` could not be dispatched: GitHub only dispatches workflows present on the default branch. Moved the steps into `bot-check.yml` behind a `draft_tracker` input (default false).
- Dispatch with `draft_tracker=true`: the draft compile step FAILED. The boot step was skipped. The log-read step succeeded but had no boot log to read.
- Likely cause (inferred, not confirmed from logs): `bench/lineup/srv-live/` is gitignored, so the bot-check job has no server jar to compile against. The profile job finds a Forge server jar under `srv/` from the owner's private assembly step, which bot-check does not run.
- Next: either run the private assembly step in bot-check when `draft_tracker=true`, or do the boot check inside the profile job behind a flag. Do not change the default profile fixture.
- Default bot-check (draft off) is unaffected.

### RUST-01 — shadow names resolve by reflection (run 49954238023, commit 61667a04)
- After the draft compile, a read-only Java reflection check loads `net.minecraft.world.server.ChunkManager$EntityTracker` from the forge server jar and confirms: `field_219406_f` is `java.util.Set`, `field_219403_c` is `net.minecraft.entity.Entity`, `func_219400_b(ServerPlayerEntity)` and `func_219399_a(ServerPlayerEntity)` exist as declared methods. Result: REFLECT ok.
- This is the strongest non-boot evidence that Mixin can resolve the draft's shadows. It is NOT a Mixin apply and NOT a server boot. The boot check is still open.
- Source: `experiments/trackerkernel/check/`. Read-only; runs in the profile job after the compile; does not change the benchmark path.

### RUST-01 — draft mixin APPLIES on a bare Forge 1.16.5 server (run 49963465555, commit b7d4ea2a)
- Method (different from the profile fixture): install a bare Forge 1.16.5 server from the official installer (`forge-1.16.5-36.2.39-installer.jar --installServer`), compile the draft against its libraries, put the draft jar in `mods/`, boot with `java -jar forge-1.16.5-36.2.39.jar nogui`. Result: `Done (17.3s)`, no mixin errors in the log.
- Proof of apply: `TrackerKernelDraftMod` (entry, in sibling package) prints `injected_methods=2` on the transformed `ChunkManager$EntityTracker` (the two injected handlers, found by name). The shadows (`field_219406_f`, `field_219403_c`) and both injection targets resolved, since a missed target would fail with `require = 1`.
- Traps hit, in order: (1) Forge 1.16 ignores `MixinConfigs` in the manifest for this case; use `Mixins.addConfiguration` from the entry. (2) A jar without `META-INF/mods.toml` or without a `@Mod` class is "not a valid mod file" / "constructed 0 mods". (3) A mod entry class inside the mixin's own package is rejected by Mixin. (4) Mixin renames injected handlers to `handler$...$name`; a `trackerkernel$` prefix check reads 0 falsely. (5) Forge 1.16.5 on Java 17 needs `--add-exports java.base/sun.security.util=ALL-UNNAMED` and several `--add-opens`. (6) 1.16.5 has no `unix_args.txt`; launch the root forge jar with `-jar`.
- Caveat: the injected bodies are a no-op (state sync not written). The draft is applied in this bench jar only; it is NOT in the owner's mod and NOT active in any server path.

### RUST-01 — send conditions for the tracker (run 49966297274, commit 92109b38, read only)
- `EntityTracker.func_219400_b` has 120 ops. Order (from the compact listing): skip if `player == entity` (ops 0–5); delta = `player.func_213303_ch − TrackedEntity.func_219456_b` (8–22); range = `min(func_229843_b_, access$400 − 1 × 16)` (23–42); square inside test (43–82); then `Entity.func_174827_a(player)` (85–93), the viewer-dependent visibility term; then the chunk path: `Entity.field_98038_p` check (108–112), chunk position from the entity's chunk fields, `ChunkManager.func_219219_b` / `ChunkHolder.func_219298_c` / `access$500` (133–183); then add (`Set.add`, 201–206) and `TrackedEntity.func_219455_b` (send); remove branch: `Set.remove` (230) and `TrackedEntity.func_219454_a`.
- Consequence for the kernel contract: `Entity.func_174827_a(viewer)` is evaluated PER PAIR. The base returns true, but `ServerPlayerEntity` overrides it with the viewer-spectator rule. So a per-entity `entity_ok` flag is only exact for non-player entities. For tracked `ServerPlayerEntity` targets, the batch path must fall back to Java or evaluate the term per pair.
- Chunk-loaded and chunk-distance gating sits on the send side only; the kernel's inside decision does not need it. The Java side must still replicate it when applying add deltas.
- `TrackedEntity.func_219455_b` body (send) starts with `player.field_71135_a` (the network handler) and sends a spawn packet; `func_219454_a` (remove) reads `field_219461_c` (Entity) and calls `Entity.func_184203_c`. Full bodies not yet read.

### RUST-01 — live parity of the inside predicate on a bare Forge 1.16.5 server (run 49971907344, commit b3abbfa1)
- Probe (bench only, `experiments/trackerkernel`): at HEAD of `EntityTracker.func_219400_b` it predicts the inside decision from the PRE-update state (dx/dz vs passenger range `min(func_229843_b_(), (viewDistance-1)*16)`, plus `Entity.func_174827_a(player)`); at RETURN it compares with `field_219406_f.contains(player)`. Reflection on purpose; correctness only, no speed meaning.
- Result: `pairs=78100 agree=78100 mismatch=0 self=354 probe_err=0` with 8 mineflayer bots joined to the bare server, held 40 s, MOTION idle.
- Limits, stated plainly: idle bots, short hold, one run. Mismatches would show mainly when players move across range edges, so this does NOT yet cover movement. Next: rerun with motion (MOTION=walk or the ladder with movement) and more bots before any claim beyond this run.
- Lessons: (1) Mixin rejects helper classes in the mixin's own package (IllegalClassLoadError). (2) The shutdown hook is not a reliable readout under load; write the totals to a file during the run. (3) A relative path written from inside a `cd` subshell silently lands elsewhere; use `$GITHUB_WORKSPACE`.

### RUST-01 — predicate parity with MOVING bots (runs 49973227303, 49973977052 build error, 49974712367, 49975461944, 49976958277, 49978434983)
- Setup: 16 mineflayer bots, `MOTION=walk`, 60 s, bare Forge 1.16.5 with the draft probe. Idle bots (earlier run) showed 0 mismatches; they did not cross range edges.
- Totals, predictor V1 (square test with passenger range, plus visibility): 49973227303 pairs=5,457,850 mismatch=8; 49974712367 pairs=6,722,950 mismatch=24; 49975461944 pairs=4,322,100 mismatch=5; 49976958277 pairs=4,960,100 mismatch=0; 49978434983 pairs=5,582,750 mismatch=0. Total 37 of ~27 M pairs (~1.4e-6). All 37 are of one kind: predicted inside, vanilla not in the set.
- Mismatch detail (49974712367, Sheep): predicted=true tracked=false, dx=159.5 dz=32.5, range=160, view=11, passenger=160. (49975461944, Pig): dx=18.5 dz=158.5, range=160, view=11, entity cached chunk fields far from the player (chunkDist 17 > view 11).
- Hypothesis V2 (add chunk gate: forced || chunkDist <= view) is REJECTED: mismatch_v2=3,642,442 of 5,582,750 in 49978434983. The chunk-field reading (`field_70164_aj`, `field_70176_ah` as chunk coords) or the gate's form is wrong. Do not use V2.
- Open: the rare residual mismatch is not explained. Its cause could be the lastPos used by vanilla vs the probe's read at HEAD, or an add/remove order detail. Next: log the pre-update lastPos and the post-update lastPos, and the TrackedEntity identity, for the mismatch cases only.
- Gate: a batch path must not claim exact parity at this level until the residual is explained. At ~1.4e-6 per pair it is small, but it is not zero.

### Reference list: Rust Minecraft server projects (source: https://dayssincelastrustmcserver.com/, read 2026-12-04)
The page tracks the last release of a Minecraft server written in Rust (10 days at the read; Calcite and BeichenMC released 6 Dec 2026). Each is a full server reimplementation, so none runs the owner's unchanged Forge mods or 14 Bukkit plugins. Use them as references for techniques (networking, chunk/entity tracking, world storage), not as a replacement. Listed by release date, newest first:
- Calcite, 6 Dec 2026 — https://github.com/tinuxongit/calcite
- BeichenMC, 6 Dec 2026 — https://github.com/beichenmc/beichenmc
- Soulshale, 24 Nov 2026 — https://soulshale.org/
- gritmc, 23 Oct 2026 — https://github.com/PointOfPressure/gritmc
- Horizon, 11 Oct 2026 — https://playhorizon.dev/
- Coral, 18 Jun 2026 — https://github.com/Rinny-Inc/Coral
- Infrarust, 8 Jun 2026 — https://infrarust.dev/ (proxy)
- Temper, 29 Apr 2026 — https://temper-mc.com/
- Spinel, 1 Nov 2025 — https://github.com/Spinel-MC/Spinel
- Steel MC, 15 Oct 2025 — https://steelmc.dev/
- PicoLimbo, 13 May 2025 — https://github.com/Quozul/PicoLimbo (limbo, auth/login server)
- KittyMC, 28 Mar 2025 — https://github.com/Kek5chen/kittymc
- Oxide, 26 Mar 2025 — https://git.thetxt.io/thetxt/oxide
- PKMC, 20 Jan 2025 — https://github.com/Vulae/pkmc
- FerrumC, 8 Sep 2024 — https://github.com/sweattypalms/ferrumc
- Pumpkin, 30 Jul 2024 — https://pumpkinmc.org/
- Hyperion, 14 Mar 2024 — https://github.com/andrewgazelka/hyperion (high-player-count design)
- Cactus, 5 Jan 2023 — https://github.com/Cactus-minecraft-server/CactusMC
- Valence, 3 Sep 2022 — https://github.com/valence-rs/valence (Rust server framework)
- Bamboo, 26 Jan 2022 — https://github.com/macmv/bamboo
- MCHPRS, 19 Jun 2020 — https://github.com/MCHPR/MCHPRS (redstone server)
- Feather, 31 Aug 2019 — https://github.com/feather-rs/feather
Relevance to RUST-01: Hyperion and Valence are the closest to a high-player-count, ECS-based tracking design; read their entity-tracking code before writing any batch path. Not yet read in this session.

### RUST-01 — residual check, run 49983578610 (commit 661a6a6f)
- Walking bots (16, 60 s, MOTION=walk), probe logs lastPre/lastPost and tracker identity for mismatch cases.
- Result: `pairs=6028250 agree=6028250 mismatch=0 probe_err=0`. The residual did not recur, so no mismatch detail was captured.
- Running total for predictor V1 across six walking runs: 37 mismatches in ~33 M pairs (~1.1e-6). Rate is intermittent and small; the cause is still open.
- Keep the mismatch logging in the probe; re-check with more pairs before deciding whether the predictor needs a fix or a documented tolerance. A batch path must not claim exact parity until that is settled.

### RUST-01 — residual at scale: run 49984528089 (32 walking bots, 120 s, commit dfdd014d)
- Result: `pairs=15,400,450 agree=15,398,545 mismatch=1,905` (~1.2e-4). Earlier 16-bot 60 s runs gave ~1e-6; the rate is higher with more bots and longer holds, so the earlier total understated it.
- Detail: all three logged mismatches are CowEntity. predicted=true (square test inside), tracked=false. lastPre = lastPost (the tracker's last position does not change across the update). dx=159.5 dz=142.5 vs range 160, view 11. The entity's cached chunk fields print as (-18, 3) against a player chunk far away (chunkDist 31). Note the tracker's lastPos chunk is about (3, -17), so the two printed numbers look swapped. That suggests `field_70164_aj` / `field_70176_ah` are not the chunk X/Z I assumed. This also explains why the V2 chunk-gate predictor failed.
- Working conclusion: vanilla excludes these pairs through a gate the predictor does not model; the gate likely depends on the entity's real position or chunk, which the probe does not read correctly yet. Cause is NOT confirmed.
- Implication for RUST-01: the Rust chunk-rule kernel, as written, would track entities that vanilla does not track, for specific entity types at far chunk distances. Do not wire a batch path until the gate is identified and a re-run shows 0 mismatches at this scale.
- Next: read the entity's true position (confirm SRG names for posX/posZ via bytecode, not guesses) and the chunk fields' true meaning from the bytecode of `Entity` getters; re-run at the same scale.

### REPO STUDY — 22 cards generated (2026-12-04)
- Method: tools/ci/study_cards.py, GitHub REST metadata only (license SPDX, last commit SHA/date, stars, language, workflow file names, AI-agent file names in root). No source fetched or stored. Cards mark what is NOT READ.
- Lessons: the list has 15 projects with a GitHub repo; 7 are site-only and have no verified repo here, so they are SKIP until a repo is confirmed. License classes decide COPY vs REIMPLEMENT, and unknown counts as REIMPLEMENT.
- Next: read the Valence, Hyperion, FerrumC, PKMC and PicoLimbo component files (STUDY-V1, H1, F1, P1, L1) and update their cards with paths and SHAs.

### Drive file hibiridrust.rar — blocked by size (2026-12-04)
- get_file works (name, 115,251,574 bytes, RAR). download_file: refused, 100 MiB workspace limit. download_file with return_download_url: refused (the parameter is not in the schema; the error says not to repeat it). read_file_text: refused, 25 MB extraction cap.
- Needed from owner: split upload under 100 MiB per part, or a direct link. Logged under OWNER NEEDS in docs/NEXT.md.
- Valence read (STUDY-V1): chunk-indexed entity layer; visibility is chunk-based, which matches the RUST-01 finding that block distance alone is not the vanilla rule.

### rustmods.rar — blocked by size; mod-set rule (2026-12-04)
- Drive id 1F3CrzVhO7b6mLy3fXiuGT5SQ5VWeUygw, 110,741,152 bytes, over the 100 MiB connector limit. Not downloaded.
- Owner rule: only the mods in rustmods.rar may be used (gameplay plus optimization mods chosen by the agent from that set). No other mod jars.
- Needed: split upload under 100 MiB per part, or a repo link. Logged under OWNER NEEDS.

### rustmods.rar download attempt (2026-12-04)
- download_file: refused, "Arena did not send this download. File metadata reports 110741152 bytes, more than the 100 MiB (104857600 byte) workspace file limit." Recorded under OWNER NEEDS. Not retried.
- Hyperion read (STUDY-H1): sync_entity_state.rs (change-only sync, i16 delta positions). Visibility gating not yet found.

## 2026-12-04 — Owner mod set enforced
- The owner's mod set is the 20 jars in docs/MODS-MANIFEST.md (Drive folder). Nothing else is allowed on the server.
- Found: the repo is public (`isPrivate=false`), so jars cannot go to a GitHub release or artifact. The runner has no access to the sandbox's private folder.
- Found: `fetch_server_mods.py` (CUANTIC pack + Modrinth) was called by steady-profile, hold, live and soak-smoke. It is now disabled (exit 2). The callers will fail closed until switched to the owner set.
- Added `tools/ci/owner_mod_set.py verify DIR` (exact name, size and sha256 against the manifest; fails on any extra file) and `tests/test_owner_mod_set.py` (3 tests pass).
- Correction: connectivity, emotecraft and player-animation-lib are in the owner's set, so they are kept, not excluded. Only the owner's named list is client-only.
- A/B for ferritecore, lazydfu, modernfix: NOT RUN. No server boot: sandbox has no Java.

## 2026-12-04 — CUANTIC pack removed (owner: not ours)
- Removed 10 tracked CUANTIC pack files from git and 2 local archives. Ignore rules block the pack from returning. Do not reference CUANTIC again.

## 2026-12-04 — RUST-01 send-side read (run 49995523887, read only)
- func_219455_b (send): sends the spawn via a consumer on the connection, calls Entity.func_184178_b(player), ServerPlayerEntity.func_184848_d(entity), then ForgeEventFactory.onStartEntityTracking. No distance check.
- func_219454_a (remove): Entity.func_184203_c(player), ServerPlayerEntity.func_152339_d(entity), then ForgeEventFactory.onStopEntityTracking. No distance check.
- Conclusion: the send and remove paths are side effects only. The track/untrack decision is in func_219400_b. The 1,905 CowEntity mismatches (predicted inside, tracked outside) come from that predicate, not from send or remove.
- Earlier steady-profile read failed to show these: the 50-annotation cap per job dropped the output, and the TrackedEntity class name was wrong (net.minecraft.world.TrackedEntity; the bytecode resolves it, see the workflow). Fixed in tracked-entity-read.yml.

## 2026-12-17 — RUST-01 add-gate fully read (bytecode, run 49998162798, read only)
- `ChunkManager.access$500(ChunkPos, player, boolean)` is a delegate to `func_219215_b`. The first `access$500` read (49997852988) only showed the delegate, and `func_219219_b` is a plain `Long2ObjectLinkedOpenHashMap.get`.
- `func_219215_b(ChunkPos, player, forced)`: if forced, uses `SectionPos` of the player; else uses `floor(player.x/16)`, `floor(player.z/16)`. It returns `func_219232_a(chunkPos, px, pz)`.
- `func_219232_a` = Chebyshev distance `max(|cx-px|, |cz-pz|)`.
- `func_219400_b` add decision: inside && (forced || (holder != null && holder.func_219298_c() != null && chebyshev(entityChunk, playerChunk) <= access$400(viewDistance))) → add.
- `ChunkHolder.func_219298_c()` returns the chunk only when the holder's full-chunk future (`func_219296_a`) has completed (`getNow(null)`, then `Either.left`). So a chunk that is loaded but not yet FULL is NOT a gate pass.
- Conclusion: the V1 predicate (1,905 / 913 CowEntity mismatches) does not model the holder's FULL state. The missing condition is most likely the completed-full-chunk check, not the distance. V2 (chunk distance) and V3 (membership transition) were rejected at runtime; the next probe should test the FULL-state check. Not yet run.
- Workflow notes: `access$500` and `func_219219_b` names were resolved against `forge-1.16.5-36.2.39-server.jar`. Use `cd "$RUNNER_TEMP/forge"` in every step. GitHub caps annotations per step at 10, so put each dump in its own step. Bash runs with `-e`, so end diagnostic groups with `|| true`.

## 2026-12-17 — RUST-01 probe V4 (FULL state + correct chunk axes), bench only
- Runs (bot-check, draft_tracker, 240 s, 32 walking bots): 49998827676 → pairs 9,522,150; V1 mismatch 25; V2 16,183; V3 74; **V4 0**. 50000318534 → pairs 14,567,200; V1 1,510; V2 9,793,374; V3 10,005; **V4 0**.
- V4 = vanilla add gate: inside && (forced || (holder != null && holder.func_219298_c() != null && chebyshev(entity chunk, player chunk) ≤ viewDistance)). Chunk X = field_70176_ah, chunk Z = field_70164_aj (the V1–V3 probe had the axes swapped in its chunk distance).
- Synthetic, zero mismatches in two runs with different loads. This is parity evidence only. No gain is measured and nothing is wired into the tick path.
- Next: a Java-oracle-tested batch path in Rust (inputs: positions, chunk, forced, FULL flag, view, range), then a same-load A/B.
- Run 50000318534 had the hold at 32 BROKE (20 held). Its load is not the same as 49998827676, so it is a repeat, not a steady-load run.

## 2026-12-17 — GH_AGENT_TOKEN used in Actions only
- Workflow `gh-agent-pr.yml` (run 50001881473) confirmed the secret works: login iZentric, opened PR #64 (arena/2d96bd1f-horasio → main, progress). No token value is printed or stored.
- Contribution graph: PRs count right away; commits count only when they reach the default branch with a matching author email. Merging to main was NOT done (large branch, needs owner decision).
- Tokens pasted in chat (github_pat_…, ghp_…) were NOT used and NOT stored; they should be revoked.

## 2026-12-17 — mod-jar failure is pre-existing (not the tracker_delta change)
- `mod-jar.yml` job `jar` fails at step "clean-checkout build entrypoint" (`bash scripts/build.sh`, exit 101) on runs 49989826778 (commit 984d4832), 49992776497, and 50002367318 (commit 1bb93a6e). The failure predates the Rust add_gate change.
- Logs are not readable from the sandbox; the cause inside scripts/build.sh is NOT yet isolated. Next: read scripts/build.sh and reproduce its first failing command on a runner.
- Also failing on the same commit: hold.yml (`hold (mineflayer…)`). Not investigated yet.

## 2026-12-17 — tracker_delta add_gate tests PASS on CI
- kernel-tests was DISABLED in the repo (workflow 453189299). Enabled via API, then run 50005412929 on commit with add_gate + decide_batch: success (cargo test --all-targets across the workspace, including tracker_delta; clippy advisory: warnings=0 errors=0).
- The 20k-pair grid test compares decide_batch with an independent reference (not add_gate). Parity vs the live Java probe is measured separately (V4 mismatch 0). No performance claim: no Rust-vs-Java timing on the server path yet.
- mod-jar still fails at scripts/build.sh (exit 101). build.sh runs `cargo clippy --lib -- -D warnings` and `cargo build --release`, which kernel-tests does not run with -D warnings. The cause is still open; next step: a diagnostic workflow that runs the build.sh lines one by one.

## 2026-12-17 — mod-jar build FIXED (lint gate, no behaviour change)
- Root cause: scripts/build.sh runs `cargo clippy --lib -- -D warnings`. Existing lints in spatial_hash, tracker_delta, worldgen_noise, cramming, entity_cull, packet_zlib failed it (is_multiple_of, chunks_exact over constants, missing # Safety, deprecated fetch_update, one index loop). Pre-existing since 984d4832.
- Fixes: is_multiple_of; as_chunks/as_chunks_mut; range loop where the chunk was unused; `# Safety` docs; `#[allow(deprecated)]` on get_seed (try_update is unstable on 1.88); one index loop kept with `#[allow(clippy::needless_range_loop)]` because its body can touch `scratch`.
- Evidence: build-diag run 50006573439 (every step rc=0); mod-jar run 50006575542 on e7659b3f: jar success, EssentialsX bridge success, server load success.
- Not a performance claim. Merged PR and default-branch state still pending the owner.

## 2026-12-17 — owner mod set boots (idle, synthetic, no clients)
- Run 50019378917 (owner-mods.yml on arena branch): download via GH_AGENT_TOKEN ok (20 jars); owner set verify ok (sha256 + bytes; 2 names rewritten by GitHub upload); Forge 1.16.5-36.2.42 installed; plugins: ProtocolLib, Vault fetched; boot reached "Done".
- Idle numbers (one run, no clients, isolated bench runner): RSS 1,261,600 KiB at Done; 1,248,476 KiB after 90 s; CPU ~2% of one core over 30 s. Synthetic. Not a load test, not a product best.
- Boot log still shows: mod update checks 403 (cfm, obfuscate); missing config/modernlife-common.toml; TOML "[maxThreads]" defined twice.
- Not measured: client join, load, A/B, 24 h stability.

## 2026-12-17 — owner set join test: bots REFUSED (negative, synthetic bots)
- Run 50021477843 (owner set, Forge 36.2.42, Done reached): 5 mineflayer bots, 60 s, 0 joined, 5 kicked with "This server has mods that require Forge to be installed on the client".
- Meaning: the server enforces the Forge mod list at login. Vanilla-protocol bots do not send the Forge handshake/mod list, so they are refused. This is the server working as designed for a real Forge client; it is NOT a measurement of load.
- Earlier 30-bot holds (synthetic) used a different server without this mod set; they are not comparable to this result.
- Next experiment (queue): give the bot the Forge mod list the client would send (FML2 handshake via minecraft-protocol-forge with the owner mod ids and versions from mods.toml), OR join with a real headless Forge 1.16.5 client. Label the result synthetic until a real client joins.

## 2026-12-17 — owner set: Forge bots JOIN, then drop on keepAlive (synthetic, 5 bots, 60 s)
- Run 50023903576. Join fixed by using PrismarineJS node-minecraft-protocol-forge from GitHub (master has forgeHandshake2/3 for 1.16; npm 1.0.0 only does FML|HS). Test dependency only, nothing copied into the repo. The repo has no detected license for that package (GitHub API lic null): do not vendor it.
- Join outcomes: "joined in 2.7s / 3.1s / 2.9s" (3 entries in the outcome list; per-bot join count not parsed from the truncated JSON).
- During the 60 s hold: 5 x "end: keepAliveError", dropped_during_hold=5. The server ran Done, RSS 1.56 GB at Done, 1.43 GB after 90 s, CPU ~2% idle.
- Reading: not a capacity result. A keepalive timeout while idle can mean a server main-thread stall (earlier 25-player holds broke the same way on other builds) or a bot-side keepalive issue. Not yet separated.
- Next experiment: log each bot's keepalive gap and the server's tick time (/tps or Spark-free timing from the log) during the hold; compare with the same bots on the vanilla-tuned server to split server stall from bot fault.

## 2026-12-17 — A/B control: owner mods vs no mods, same bots, same 60 s hold (synthetic, n=1 each)
- control mods_mode=none: run 50026401502 — 3 bots joined (2.7 / 3.2 / 3.3 s), dropped_during_hold=0, errors=[].
- owner mods_mode=owner: run 50026429723 — 3 bots joined (2.4 / 3.0 / 2.9 s), dropped_during_hold=5, keepAliveError x5.
- Reading: with the owner jars the bots lose keepalive within the 60 s hold; without them they do not. Same join path, same bots. This points at the owner mod set (or something it does on the main thread), not at the bot harness. n=1 per side, so it is a lead, not a proof.
- Not separated yet: whether the drop is a server stall. The stall count step was moved to its own step (dcef8b2f); its annotation did not show in these runs.
- Noise: idle CPU differs between the two runners (19% vs 1% of one core); do not rank CPU from one run.
- Open: push-triggered owner-mods runs (50025407558, 50026394802) failed; dispatched runs passed. Not investigated.

## 2026-12-17 — owner-mod join A/B, 3 runs per side (synthetic, 5 bots, 60 s hold)
- none (control): 50027361061, 50027390460, 50027419687 — dropped_during_hold 0 in all three; 0 errors.
- owner set: 50027375868, 50027404986, 50027434830 — dropped_during_hold 5 in all three (keepAliveError).
- Stall check (after the step fix): none 50029685600 — 0 "Can't keep up" lines; owner 50029699192 — 0 "Can't keep up" lines, 5 drops. So the drops happen WITHOUT a server tick over 2 s logged. Stall (>2 s) is not the cause at that granularity. Sub-2 s stalls, keepalive path, or bot-side timing are still open.
- Root cause of the failed stall step: GitHub's default run shell is bash -e -o pipefail; grep returns 1 on zero matches. Fix: || true (commit in the workflow history). Same cause as the earlier failing boot step.
- RSS at Done varies between runs (1.5 to 2.4 GB) in both arms; do not rank memory from one run.

## 2026-12-17 — keepalive drops: bisect result (synthetic, 5 bots, 60 s hold)
Full owner set (20 jars): 5/5 dropped in 3 of 3 runs. No mods: 0/5 in 3 of 3.
Bisect (dependency-closed groups; half-splits were invalid because they fail boot on missing deps):
- minus-cgm (no obfuscate/cgm/additional-guns/vehicle): does not boot (mixin error on vehicle class). Not testable this way.
- minus-emote / minus-road / minus-supp: 5/5 dropped each. Not the cause.
- only-deps (the 10 dependent jars alone): boots, 0/5 dropped.
- only-nodep (the 10 dependency-free jars alone): does not boot.
- no-small-deps (14 jars, without emote/road/supp groups): 5/5 in 2 of 2 runs.
- cgm-nodepB (cgm + lazydfu, modernfix, modernlife, pamhc2foodcore, voicechat): 0/5.
- cgm-nodepA (cgm + Modernxl, Pizzaland, cfm, connectivity, ferritecore): 5/5.
- cgm-A2 (cgm + cfm, connectivity, ferritecore): 5/5. cgm-A1 (cgm + Modernxl, Pizzaland): does not boot.
- cgm-B3 (cgm + cfm): 0/5. cgm-B4 (cgm + connectivity, ferritecore): 5/5.
- cgm-C2 (cgm + ferritecore): 0/5. cgm-C1 (cgm + connectivity): 5/5 in 2 of 2 runs.
- minus-conn (full set without connectivity-2.4-1.16.5.jar): 0/5 (1 run; repeat in progress).
Cause: connectivity-2.4-1.16.5.jar. Its mixins (NettyPacketEncoderMixin, NetworkSystemMixin) count network stats for every packet. License in mods.toml is ARR (all rights reserved), so the code is not copied. No config switch found in the jar.
No tick over 2 s was logged in any run ("Can't keep up" count 0), so the drop is not a logged server stall.

## 2026-12-17 — GC and CPU baseline, owner set vs owner set minus connectivity (synthetic harness, 32 bots requested, 240 s hold, -Xms3G -Xmx3G, JDK 17, 4-vCPU runner)
Synthetic: bots are the in-repo harness, not a real client. Server max-players is the default 20. Numbers from gc.log (unified GC) and /proc utime over the hold.
| arm | run | pauses | total pause ms | max pause ms | alloc MB/s (est.) | GC pause share % of window | CPU % one core over hold | RSS KiB | bots dropped |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| owner set | 50047647287 | 26 | 380.3 | 66.0 | 61.72 | 0.277 | 10 | 2,888,692 | 20 |
| owner set | 50047659661 | 26 | 518.2 | 70.4 | 54.11 | 0.347 | 18 | 2,818,764 | 20 |
| minus connectivity | 50049356017 | 35 | 627.0 | 85.9 | 45.23 | 0.182 | 24 | 2,927,916 | 0 |
| minus connectivity | 50049369332 | 33 | 809.4 | 55.2 | 52.24 | 0.212 | 48 | 2,822,680 | 0 |
Reading: the owner-set arm loses its players to keepalive drops inside the hold, so its CPU is not a load number and cannot be compared with the minus-connectivity arm, which holds players. GC pauses stay under 90 ms in all four runs, with no full GC. Allocation rate ~45-62 MB/s estimated from heap occupancy. Players held at the end of the hold: 0 (owner set), 0 drops with the join list truncated in the annotation (minus connectivity). Exact join count is not captured; the outcome annotation is cut at 400 characters.

## 2026-12-17 — TPS and mean tick over RCON (`forge tps`), 32 bots requested, 240 s hold, 4-vCPU runner (synthetic harness)
| arm | run | mean tick ms (samples 150-210 s) | TPS | players held at end | CPU % one core | max GC pause ms |
| --- | --- | --- | --- | --- | --- | --- |
| owner set | 50051389286 | 1.015 / 1.026 / 1.036 | 20.000 | 0 (20 dropped) | 19 | 90.9 |
| owner set | 50051405397 | 0.987 / 0.865 / 1.045 | 20.000 | 0 (20 dropped) | 16 | 75.3 |
| minus connectivity | 50051420367 | 6.791 / 6.952 / 7.251 | 20.000 | 20 held | 35 | 86.1 |
| minus connectivity | 50051437206 | 6.444 / 6.112 / 6.711 | 20.000 | 20 held | 35 | 64.7 |
Reading: the owner-set tick is low only because its 20 players are disconnected by keepalive, so it is not a load result. With 20 players held, mean tick is 6.1-7.3 ms on this runner, far under the 50 ms p99 bar. This is a MEAN, not p99: `forge tps` does not report percentiles, so tick p99 is still unmeasured.

## 2026-12-17 — tick p99 with 20 players held (bench tick probe, hold only, 32 bots requested, 240 s hold, 4-vCPU runner, synthetic harness)
Probe: Forge ServerTickEvent START→END, 600-tick windows (30 s). tickprobe.csv truncated right before the bots join, so the 8 windows cover the hold (plus the join seconds in the first window).
| arm | run | windows | p99 mean ms (per window) | p99 worst window ms | max tick ms | 20 held | CPU % one core |
| --- | --- | --- | --- | --- | --- | --- | --- |
| minus connectivity | 50057429472 | 8 | 45.672 | 277.441 | 873.029 | yes (0 dropped) | 41 |
| minus connectivity | 50057444497 | 8 | 45.628 | 304.121 | 444.077 | yes (0 dropped) | 26 |
| owner set | 50057457583 | 8 | 31.108 | 231.385 | 818.301 | no (20 dropped) | 14 |
Earlier runs 50053980639, 50053996133, 50054009839, 50055710535, 50055723281, 50055738076 included boot-time world generation (11 windows) and are NOT used as the hold result.
Reading: the mean of the per-window p99 sits below 50 ms, but the worst windows are 230-300 ms and single ticks reach 0.44-0.87 s. The 50 ms bar is NOT held in every window with 20 players on this runner. Joins in the first window may explain part of the spikes; not separated here.

## 2026-12-17 — server set without connectivity (default, owner decision), 32 bots, 420 s hold, per-window tick probe (synthetic harness, 4-vCPU runner)
Runs 50060459098 and 50060473979: 0 bots dropped in both (all 32 held the whole hold). 14 windows of 600 ticks each.
- Window 1 (contains the join): p99 206-221 ms, max tick 1.0-1.5 s. Join-time spikes, not steady state.
- Windows 2-14 (steady state): p99 8.2-17.1 ms; p50 5.6-9.5 ms.
- One single-tick spike per run in a mid window: max 584 ms (run 50060459098) and 417 ms (run 50060473979). Not separated (GC pauses in these runs were <= ~90 ms, so GC alone does not explain it).
- CPU 38 and 24 percent of one core over the hold; RSS about 2.86 GB.
Reading: with connectivity removed and 32 bots held, steady-state p99 is about 8-17 ms, well under 50 ms. The first window and the single stalls are what still break the bar.

## 2026-12-17 — std-only Rust patterns on the runner (synthetic micro-benchmarks, parity checked)
Run 50063189871. Not server numbers.
| pattern | before ms | after ms | speedup |
| --- | --- | --- | --- |
| binary_search vs contains (1000 q, 1M ids) | 92.952 | 0.105 | 886x |
| swap_remove vs remove (1000 x 10k) | 5.036 | 0.026 | 193x |
| select_nth_unstable top-3 of 10M | 240.035 | 13.183 | 18x |
| BufWriter vs unbuffered (100k lines) | 35.536 | 1.120 | 32x |
| sort_by_cached_key (100k names) | 80.123 | 15.769 | 5x |
| entry or_insert_with (100k, 90% cached) | 25.996 | 5.718 | 4.6x |
smallvec inline-4: not measured (crate not available offline).

## 2026-12-17 — allocation profile (JFR ObjectAllocationSample), owner set minus-conn, 32 bots, 300 s hold, synthetic
Run 50068959869 (sampled weight 23,100 MB). Shares of sampled bytes, top by stack frame:
- java.lang.invoke.DirectMethodHandle.allocateInstance 10.5%
- java.util.stream.StreamSupport.stream 9.2%
- SkyLightEngine.func_215480_b 4.4%
- Spliterators.spliterator 4.2%
- ReferencePipeline.filter 4.0%
- ForgeHooks.getEntityVisibility (LivingVisibilityEvent) 2.3%
Top by class: ReferencePipeline$Head 9.2%, byte[] 4.8%, MutableInt 4.6%, Spliterators$IteratorSpliterator 4.4%, ReferencePipeline$2 4.0%, double[] 3.9%.
Reading: most allocation comes from Java stream pipelines and Forge event/method-handle calls inside vanilla, Forge and mod code, not from anything Rust could take over directly. Rust can only take a site after its call path is known and its Java code is replaced by a call to Rust, which changes the mod code. Next: record the caller frame (depth 3-5) to see which mod owns the stream calls.
Earlier run 50064810194 (same mods, 420 s): GC pauses 37, max 83.8 ms, full GCs 0, gc pause share 0.146%, alloc ~53 MB/s. GC is not the main cost; single-tick stalls of 1.6 s and window p99 up to 69.6 ms are.

## 2026-12-19 — keepAliveError split: delivery path, both ends healthy (turn 18, owner 20 jars, 5 bots, 60 s)

Spec answered (per-bot keepalive gap vs drop time -> server stall / delivery path / bot event loop):
- repro 50441348808 (idle): HOLD_DEATHS = all 5 bots `keepAliveError` at hold_t 29/29/30/30/30 s with `ka_age_ms` 30000-30002 (nmp keepAliveTimeout = 30 s exact). Last keep_alive received = hold start, then TOTAL silence. Bot loop healthy (loop_lag max 34 ms, p99 21-22); server healthy (GC max 77.5 ms, full 0, probe 84 ns, CPU 42%).
- repro 50442335830 (motion=walk, traffic ON): discriminator — position/jump packets flowing, silence STILL total (`keepalive_silence_max_ms` monotonic 898 -> 60,917; arrival-gap stays 0), deaths identical (ka_age 30000-30001 at 29-30 s), loop_lag max 37 ms. Traffic does NOT restore keep_alives -> the server's KA sender is outright broken with connectivity, not starved by idle clients.
- Split: server stall RULED OUT (GC/probe/CPU), bot event loop RULED OUT (lag <40 ms under load), delivery path = culprit (connectivity required: minus-conn 0/5, cgm-C1 5/5 x2, cgm-C2 0/5). Thread windows unneeded — both ends measured healthy directly (and the 90 s sampler never completes inside a 60 s hold).
- Metric lesson: an arrival-gap keepalive metric reads 0 under TOTAL silence — that is precisely what hid this failure earlier; always sample `now - last_keep_alive_at` on a timer.
- Infra shipped: `motion` input on owner-mods; `.live/bots-tail.txt` publish (contents: write granted — closes the standing INFRA item; mod-jar identity/commit/3-attempt-push pattern). Why: the hold step's ::notice channel is dead — 3 repros stored exactly 41 annotations with a stable missing set (ping/bots rc/hold outcomes/hold health absent while boot-reach/rss/idle from the same step arrive); the log is the source of truth, 2/2 publishes landed.
- Open (next COMPAT item): the fix belongs in connectivity/CatServer (ARR: no code copy) or an owner decision; raising nmp keepAliveTimeout is a client stopgap that would hide a real-player kick bug — any idle player on the owner's release server dies at 30 s.

## 2026-12-19 — connectivity fix lanes: config and upgrade both closed; the sender question (turn 19)

- **Metric validated (minus-conn control 50443705503):** `keepalive_silence_max_ms` oscillates 0.9 → 14.9 s and resets on each keep_alive arrival (vanilla cadence ≈14.7 s), held 5/5, `HOLD_DEATHS []`. Owner-set: silence climbs forever, 5/5 dead at ka_age 30000-30003 ms (5 runs this turn). The split is now numeric: **connectivity sends the client ZERO keep_alives in 60 s where vanilla sends ~4 per bot.**
- **Config lane CLOSED:** generated `config/connectivity-common.toml` keys = disableLoginLimits, disablePacketLimits, debugPrintMessages, logintimeout=2400, disconnectTimeout=60 (its own ingame kick), packetHistoryMinutes, showFullResourceLocationException — nothing governing keep-alive sending.
- **Upgrade lane CLOSED:** connectivity-2.4-1.16.5 (2021-10-31, CF file 3510357) is the LAST 1.16.5 build (files.xmdhs.com history: 2.4>2.3>2.2>2.1>2.0>1.8>1.6>1.5); upstream's keepalive/stuck-online fixes landed in 6.1 (1.21+). Public repo someaddons/connectivity has NO license file → no copying; ideas only.
- **Mixin inventory (2.4, .live/conn-study.txt):** ServerPlayNetHandlerMixin, ServerLoginNetHandlerMixin, NetworkSystemMixin, NettyPacketEncoderMixin + networkstats/*, NettyCompressionDecoder, SimpleChannel, SCustomPayload*, MixinConfig plugin. Class strings: ReadTimeoutHandler, logintimeout/loginTimeout/playTimeout/disconnectTimeout.
- **packetsSummary sweep (rcon_cmd.py, `packetsSummary 5 <startIndex>`, 12 pages):** full server-side rate-sorted census; NO type named keep_alive appears; obfuscated candidates `I`/`bZ` count=20 (exactly 5 bots × 4) at max 40 B, `bQ` count=20 at 150 B, `d` count=5. Naming those = the sender-vs-encoder discriminator: `connectivity printpacket I` (writes to latest.log) or packetsPlayer per-bot view next run.
- **RCON tooling:** tools/ci/rcon_cmd.py — one-shot; drain = 20 s first packet + 3 s continuation window (vanilla sends no terminal empty packet; waiting for one timed out run 50445942461); rcon_tps-style first-packet-only truncated summaries at "next --->" (pagination = ClickEvent RunCommand with startIndex).
- **Publish pipeline lessons:** `git reset --soft origin/ref` keeps the PRE-FETCH index → 6f9f14a re-recorded old versions of .live/mod-jar-tail.txt and .live/bench-fetch.txt (restored from 3ff70ac in 2d3122f). Correct pattern: save generated files → fetch + reset --hard → restore only ours → add ours → commit → push (5 attempts). Parallel runs push constantly; always rebase local commits before dispatching (a dispatch silently picked a remote SHA without my sweep once — cancelled 50447062057, re-dispatched 50447112813).
t20: turn20 (COMPAT, packet naming → wire counting): PARTIAL + blind spot. WORKED: (a) mid-hold packetsPlayer via `( sleep 16; pages ) &` before hold.js → full per-bot census (OxiBot00: 20+ types, keep_alive absent from top pages; idx>=15 once read "Unknown or incomplete" — arg range?). (b) KA_RX logging in hold.js (`client.on('keep_alive')`) = client-side ground truth: ids 182624..198080, control = TWO rounds ~15 s apart (the 14.7 s cadence), owner-set = single round at login only (0 during hold, 8 runs). (c) rcon_cmd full-drain (first answer waited ≤20 s) so packetsSummary/packetsPlayer read all rows. DROPPED printpacket (3 strikes). WIRE: (1) BPF id 0x1F → 0 packets even on healthy control (real id = 0x20 per minecraft-data 3.120.0 protocol.json: clientbound keep_alive=0x20, serverbound=0x10); (2) pcap + ka_scan.py (stdlib parser, synthetic-tested) with pattern 09 20 + epoch-zeros → 0 (ids are small); (3) pattern 09 20 + 5 zero bytes → STILL 0 on both configs, BPF id=0x20 line mode → 0 packets, BUT capture sanity = 152709 records / 8.8 MB payloads / handshake+status frames present / loose 09 20 = 121 ≈ noise → the wire form is systematically different (compression-form 09+deflate if threshold<=9, or nmp-vs-wire id mismatch). NEXT = client-socket tap in hold.js (log raw first bytes of received chunks) → exact encoding → one grep. Dispatch lessons: pull-rebase-push BEFORE gh workflow run (twice dispatched a sha without the fix — cancelled + redid); inline python heredoc inside the run:| block breaks on indent (ka_scan.py as a file instead). Runs: 50448741829/50449357694 (baseline), 50449972698 (first mid census), 50450689469+50451170899 (0x1F fail), 50452038967/50452041575 (heredoc fail), 50452469389/50452471603 (epoch-pattern fail), 50453142719/50453144953 (small-id pattern fail), 50453853025/50453855353 (sanity-proven blind spot; current). Split verdict UNCHANGED: with connectivity = 0 KAs during hold (client-side), without = every ~14.7 s. Fixes/lanes unchanged: config/upgrade CLOSED; fix = own-KA-pinger vs drop-connectivity (pending tap).
t21: wire tap v1→v4 (4 owner+control pairs, all SUCCESS): v1 gated-small → ka=0 both (KA_RX 5/25); v2 ungated 09 20 = 0 + hold len9 packets start `09 00` → id byte on the wire = 0x00, NOT 0x20/0x1F (all earlier pcap/BPF probes used the wrong id from minecraft-data); v3 start-of-chunk shape = 0 → frames coalesced MID-chunk; v4 ungated 7-byte scan over every byte: CONTROL midAhold=60 (`09000000000000010b00278d` = len9+id00+long top-zeros), KA_RX=25, HELD 5/5 vs OWNER midAhold=0, KA_RX=5 (login only), BROKE 5/5; midB(0x20)/midC(0x10)=0 both. SPLIT = BYTE-LEVEL: connectivity set emits ZERO keep_alives on the wire; minus-conn ~60/60 s. Justifies owner decision 2026-12-17 (minus-conn default, workflow line48: 19 jars). Tap lessons: TCP chunk ≠ frame (coalescing), single log cap burned by samples → separate budgets, listener re-bind guard, counters must be ungated from log caps. Runs: 50455808036/50455810123 (v1), 50456562880/50456564986 (v2), 50457492461/50457494637 (v3), 50458071262/50458073414 (v4 = the proof). Fix lane CLOSED as decision: minus-conn (already default+bench-validated); mechanism study (which mixin) only if connectivity ever returns.
t21b: owner confirmation 2026-12-18 (chat): connectivity = performance mod → removal FINAL, mechanism study cancelled; ABSOLUTE RULE recorded in docs/NEXT.md "Owner decisions and operating rules": any blocker → remove instantly (optional/performance things) or switch method, never stall; only GAMEPLAY mods + the 14 Bukkit plugins are untouchable. Stale "owner decision still needed" lines in NEXT.md resolved (GC baseline now runs on minus-conn as THE owner set).
t22: pair attempt-4 GREEN (50468261423, all 4 jobs) after 5 protocol attempts. ROOT CAUSE of the whole failure ladder = our login_plugin_response BODY shape: server reads vanilla packet_login_plugin_response {messageId varint, data option(restBuffer)}; we sent channel-first (attempt-5 IOOBE index 1 length 102 = 'f' of "fml:loginwrapper" consumed as a byte[] length). Shape pinned from TWO independent sources: minecraft-data pc/1.16/protocol.json (toClient request = messageId+string+restBuffer; toServer response = messageId+option(restBuffer)) and PrismarineJS/node-minecraft-protocol-forge@3d86a35 (the client production bots run: forgeHandshake3.js writes {messageId, data: createPacketBuffer(LOGINWRAPPER, {channel, data})}). Correct response = varint(messageId) + 0x01 + string("fml:handshake") + varint(len) + [varint(discriminator)+payload]; request parse was ALSO missing the loginwrapper.data buffer varint (msg was read as hsLen); Acknowledgement payload = void (fml2/fml3 handshake switch "void"). CRITICAL LESSON: fake_fml_server+probe+Liar were self-consistent with the OLD channel-first shape — local gates CANNOT catch a shared-wrong format; always re-pin from protocol.json + a known-good client (nmp) before blaming the server. All four sides moved in one commit (6e9f862): loadbot parse+reply, fake _fml+response/ack parse, probe parse+send, Liar reply; gates 19/19+21/21+37/37. RESULT: stock cell MEASURED on real CatServer+mods (level 100, tps 20.000, tick p50 0.238 ms p95 3.018, 0 overruns, rtt p50 0.04, GC 141/1850/max 74.5 ms). rust cell 0 joins EOFError — server still in its 16-32 KB/s download crawl at bot start (boot-readiness gap, same as turn 17) = the only remaining pair blocker. Attempts: 50461747641 (preflight pid 0x04), 50464327031 (IOOBE), 50468261423 (GREEN). NEXT queue: (1) pair rust-cell boot readiness (wait for Done/download before bots); (2) STUDY permissive Rust (ledger docs/study/RUST-MC-LEDGER.md); (3) WILD rung-3 offload (must offload, forwarding doesn't pay).

t25: interleaved A/B for rung-3 compression termination = first KEEP of the offload lane. Design: D-T-D-T, matched config (48 bots walk 60s minus-conn oxihybrid pin heap3 g1), arms differ ONLY in proxy_compress (server threshold 256 vs -1 + front zlib-rs). Server-only CPU from /proc/pid/stat: D 96/93 vs T 65/50 - medians 94.5 vs 57.5, no overlap even at n=2; PROXY_CPU 26/16; RSS parity ~2.9-3.0 GB; steady tick sub-ms both arms (T p99 tighter: 1.8-5.4 vs 6.2); all four runs joined+held 48/48 dropped 0. Reading: the JVM loses ~39% of its hold-window CPU to the front's Rust compressor, net system -17%, and the37 freed points sit exactly where the 2x-players goal needs them (Server/Netty threads). Chunk-storm windows (W2) noisy at n=2 (T1 48.6 outlier) - not claimed; only CPU delta claimed. Harvest lessons: annotations are one line with semicolon windows (grep -oE per match); CPU_PCT_ONE_CORE = java pid utime+stime (server-only, NOT whole cgroup - the offload arithmetic only works because of this); dispatch after pull so the run picks the publish commit of the previous run. Runs: 50475341533, 50475939033, 50476581718, 50477086020 (all success).

## t26 (2026-12-19) - promotion shipped, GREEN pair at 100 bots, two silent-failure bugs killed
- Promotion: lineup.sh `PROXY_COMPRESS=1` (server threshold -1 + terminating mc-proxy on
  PORT+1000, bots through the front; default 0 keeps lineup.yml unchanged), pair.yml builds
  mc-proxy + runs BOTH cells with it, owner-mods `proxy_compress` default false -> true
  (direct arms pass `-f proxy_compress=false`).
- GREEN PAIR 50489938059 (attempt after fixes): rust(mod) boot 26 s tps20 p50 0.929 /
  p95 4.224 ms loadCPU 15.80% kernel apelat vs stock boot 38 s p50 1.874 / p95 5.282 ms
  loadCPU 18.70%; both 100/100 joined, 240 s held, bad_packets 0, fml_mods_known 12 vs 11,
  RSS 1627 vs 1628 MB. Mod wins everything; keep promoted config.
- Rust cell died 3x first, each cause different: (a) CatServer 36 MB mirror crawl at 16 KB/s
  (stock did 4 MB/s same day) -> seed step: Mojang manifest URL+sha1 vanilla jar, launcher
  pulls the rest with full job budget, cells PRESEED_DIR-copy it; (b) possible re-check/
  orphan race -> `-Dcatserver.skipCheckLibraries=true` over complete seed + seed
  process-tree kill (`pkill -f 'server\.jar nogui'`) + port-25565-free proof;
  (c) THE ROWS WERE FINE BUT INVISIBLE: measure step's `echo rc=$?` recorded tee's status
  (always 0) so the failure step never fired (fixed: PIPESTATUS[0] + exit), and the merge's
  blanket `cp -r artifacts/*/...` extracted stock's archive LAST, overwriting rust's FRESH
  row with the stale checkout copy - 3 runs of green rust published as "never reached Done"
  (fixed: overlay each variant's own files from its own artifact before merge_rows).
- reason.txt (now landing) showed the intermediate failure: all bots kicked with
  "Packet 2/0 (CLoginStartPacket) ... 30 bytes extra" under the seed/orphan race - gone
  after the kill fix.
- Freshness: iZentric/ForgeRust + ForgeRust forks still 2026-11-27, nothing new to take.

## t27 (2026-12-19) - COMPAT: stevenarella FML2 byte-diff = triple-sourced, golden bytes pinned
- Read iceiix/stevenarella (Apache-2.0) forge.rs fml2 module + mpf3
  (fml2.json, forgeHandshake3.js) + turn-22 traces vs loadbot. AGREE:
  loginwrapper string+buffer[varint], disc varint 1/2/3/4/99, ModList
  mods+channels[{name,marker}]+registries[{name}], Ack void, response
  messageId+0x01+rest, reply re-wraps on fml:handshake, serverbound 0x02.
- Divergences: (1) ModListReply registries: loadbot=0, mpf3 echoes
  {name,marker:'1.0'}, stevenarella echoes {name}-only - references
  disagree with EACH OTHER, empty decodes under both, CatServer-green
  since t22 -> KEEP, pinned. (2) stevenarella Registry::write omits the
  marker its own json reply codec requires (do not copy that). (3) direct
  fml:handshake login-plugin path: mpf3 ignores, stevenarella panics,
  loadbot answers bare disc+payload -> ours, pinned.
- Refactor: loadbot.py pure builders build_login_plugin_response /
  build_loginwrapper_response / build_direct_handshake_response; Client
  methods now call them (no behavior change).
- New bench/verify_fml_bytes.py: independent naive encoder + literal goldens
  vs builders AND the real _handle_fml_loginwrapper capture path - 10/10;
  wired into scripts/verify-all.sh. Local proofs: verify_fml_handshake
  19/19 (60 bots), verify_loadbot_packets ok.

## t28 (2026-12-19): prima rulare CI verde din istoria repo-ului

Run 50518134183 (ci.yml, head 499d5ab7) = **success** — proofs job, toate
etapele. Lanțul de reparații (9 runde roșii): pin fast-anything 3.1.0;
pyc urmărit + sweep-ul din pair-merge + mixinul mort +13 linii de umplutură
+ catalog v0.42; rebase peste reparațiile agentului paralel (358dfde1);
regenerări site/detalii+chart la fiecare sync; STUBS completa (Shadow,
Redirect, CallbackInfo, Final, Mutable + memberi At/Inject — numiți de
annotările run-50512691329); sursele de compilecuprind NativeLibrary/Probe/
Perf+backend+jni (8 diagnostice, run-50514920595); pasul15 prin annotate.py
(logul pe blob e inaccesibil, annotările + GITHUB_STEP_SUMMARY sunt ochii);
pair.yml regenerează PROBLEMS.csv cu randurile lui; catalogul re-pointat la
cel mai recent shipping <2 înainte de fiecare dispatch (href de 7 caractere).
Mecanici noi: cardurile cer exact 7 hex în href; id-ul de 8 = link mort;
`git checkout --theirs` în rebase = versiunea UPSTREAM nu a mea (am învățat
de două ori); două commit-uri identice = push reject → pull --rebase mereu
înainte de dispatch; dispatch-ul pe sha greșit se anulează imediat.

## t29 (2026-12-20) — raspunsul la intrebarea owner-ului + cauza reala a controlului
- OWNER Q: 'fost FerriteCore sau ModernFix?' → RASPUNS: NICIUNA nu mai blocheaza bootul. Control 50613731364 = pachet complet (19 jar, perechea prezenta) → TOATE cele 4 hibrizi au bootat. Vechiul refuz Arclight = setul vechi de 9 (CUANTIC), nu perechea.
- Tabel rampa 100 (acelasi run): oxihybrid+Rust 100/100 HELD (CPU 1.4, boot 66s, rust nativ ABI 1, kernel apelat) | forge 81/100 (boot 52s, CPU 1.8) | catserver 58/100 (boot 119s) | arclight-pack 0/100 (GC 6037ms cel mai prost).
- A/B minim: minus-pereche 50608465927 → forge 0/100 CU perechea exclusa vs 81/100 cu ea => TINEM ferritecore+modernfix (ferritecore dedup = memorie la 100 jucatori).
- CONTROLUL MORT DE 3 ORI: modelul `*"$m_*"*` in case → bash citea variabila m_ → set -u oprea shell-ul instant, trap ERR nu apuca; minus-pair supravietuia DOAR pentru ca `*" $m-"*` (primul model) se potrivea intai. FIX: ${m} in ambele. Lectie: sub set -u, $m_ = m_ + nimic; intotdeauna ${m} in pattern-uri.
- INFRA: (1) hold modpack = `gh release download mods` + owner_mod_set verify (fetch_server_mods.py refuza exit2 by design); (2) hold_notices.py = un notice per sectiune ===name=== din RAPORT (grep|head -8 publica doar randul1; artefactul 701MB = gazda blob EOF); (3) RAPORT tail in GITHUB_STEP_SUMMARY; (4) `ls|grep -q` sub pipefail =141 (teorie abandonata, cauza era m_).
- Push discipline: pull --rebase inainte de fiecare push (al doilea agent impinge des), dispatch DOAR dupa ce head-ul are patch-ul (altfel 422 sau run pe vechi).


## 2026-12-27 JNI-cull closure
- Compute kernel: Rust ~2x (no native flag), ~4x at 1M with native flag; sums equal.
- Spread 28-65 ns across runs is not Java sum loop, not JNI downcall, not padding, not alignment. Possibly runner host; unverified.
- Do not repeat the chunk/padding/allocation sweeps. Next Rust work needs a live profile hot spot first.
