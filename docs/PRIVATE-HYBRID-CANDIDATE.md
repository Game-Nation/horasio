# Private 1.16.5 hybrid candidate (not a release)

`tools/server/assemble_private.py` audits the local owner-provided pack against
`bench/lineup/modpack/CUANTIC-FULL.json` and `bench/lineup/plugins.json`. It
copies only hash-matched JARs into a **new** private scratch directory; it
never downloads or publishes JARs, copies an existing world, or edits the
source pack. Seven client-side graphics/visibility files are excluded from the
server candidate; this classification is a hypothesis, not a client test.
Matching a hash is an inventory check, not a license, integrity, or functional
compatibility audit. Do not commit the candidate, runtime, or pack.

## Status of the observed local run

- The audit found 15 exact server mods, 14 exact plugin JARs, seven client-only
  exclusions, and eight missing or mismatched server mods. The normal assembler
  refuses incomplete candidates; `--allow-incomplete-diagnostic` produces an
  explicitly blocked diagnostic directory and exits nonzero.
- A direct diagnostic bootstrap was run in a Linux user/network namespace,
  with loopback only, 1 GiB maximum Java heap and two active processors, using
  a matching local runtime and a temporary world. It reached `Done (33.288s)`;
  Forge reported 36.2.39, not the client's target 36.2.42. Fourteen plugins
  logged an enabling attempt; **LuckPerms failed** during initialization and
  enabling because runtime dependencies could not be downloaded in the
  network namespace. A later local inventory found a matching private plugin
  and 24 cached dependency JARs; the assembler can now copy those JARs only,
  without plugin config or database, into a fresh diagnostic candidate. This
  has **not** been booted and does not establish that LuckPerms works. Cache
  hashes are recorded, but authenticity, licenses and compatibility have not
  been independently established. Missing mod classes produced warnings and Forge logged
  dedicated-server distribution errors involving `ShrekEntity`. The final
  server did not establish that any plugin or mod is fully functional. There
  was no real Forge-client join or performance comparison. The process stopped
  at the 150-second timeout; it was not a 24-hour test.
- **EULA incident:** the tested hybrid engine rewrote the initially generated
  `eula=false` file to `eula=true` during startup, without an explicit operator
  acceptance. This was unintended and the diagnostic file was reset to false
  after the server stopped. The generated launcher now refuses to invoke Java
  unless the operator has first read the Minecraft EULA and explicitly changed
  the file to `eula=true`. Do not bypass this check, even for diagnostics;
  third-party engines may change that file themselves. EULA acceptance must
  not be inferred from a generic server request. After the earlier incident,
  the owner was directly asked to confirm acceptance for an isolated test and
  replied `accept orice` (accept anything). This is the owner's explicit
  acceptance in that context, not evidence they read any particular wording.
  It does not waive the missing-input, target-engine, dedicated-user, resource
  limit, or isolation requirements. No EULA file has been changed on the basis
  of the new confirmation and no new game has been started.
- The first Java 11 used for testing was a minimized runtime without `jdk.zipfs`
  and failed before discovery. A full Java 11.0.10 runtime allowed the above
  diagnostic. It was old and obtained from an npm archive for this isolated
  experiment, not a recommended production Java distribution. Use a trusted,
  current full Java runtime compatible with the selected engine; evaluate its
  security and licensing independently. Java 17 was rejected by this engine.

The missing exact files were `player-animation-lib-forge-0.4.0+1.16.5.jar`,
`emotecraft-for-MC1.16.5-2.2.7-b.build.47-forge.jar`,
`roadstuff-1.16.5-4.3.0.jar`, and `selene-1.16.5-1.9.0.jar`. Same-name files
with nonmatching expected SHA-1 were `mapperbase-1.16.5-2.4.0.0.jar`,
`supplementaries-1.16.5-0.18.4b.jar`, `ferritecore-2.1.1-forge.jar`, and
`voicechat-forge-1.16.5-2.3.23.jar`. Do not replace these silently with other
builds; obtain the exact files legitimately and verify licensing. Client input,
registry, custom packet and plugin compatibility still need real testing.

## Acquiring missing inputs privately

`tools/server/fetch_private_mods.py` downloads the eight exact missing/mismatched
entries from the HTTPS Modrinth CDN URLs in the existing manifest. It enforces
manifest size, SHA-1 and JAR structure, refuses redirects to other hosts and
never overwrites an existing file. SHA-1 matching identifies the intended pack
bytes, not independent authenticity, licensing or compatibility. Review
upstream licensing before use; never commit or publish the fetched files.
This machine's sandbox cannot access the CDN directly; the script is intended
for a machine with permitted access. A `--verify-only` mode retains no JARs.
Hosted audit [49616164970](https://github.com/iZentric/horasio/actions/runs/49616164970)
verified all eight files' manifest size, SHA-1 and JAR structure in temporary
storage; no JARs were retained or uploaded. This is not independent provenance,
a licensing audit, a local assembled pack or proof they work together.

```sh
mkdir -p -m 700 build/private-mod-inputs
python3 tools/server/fetch_private_mods.py --output build/private-mod-inputs
```

Pass the new directory as an additional `--mod-source` to the auditor or
assembler. Existing same-name mismatches are never silently substituted. The
output must already exist outside the repository or under ignored `build/`;
choose a new scratch directory, never a live server directory. A failed file
is not published and pre-existing files are never replaced. Select individual
files with repeated `--file` arguments when retrying a partial acquisition.

## Local use

Use Linux with `unshare`, `ip`, and permission for user/network namespaces.
Create a private, empty parent **outside any live server or world** and keep
all inputs separate from output. Supply only legally acquired JARs and an
isolated engine runtime. To audit:

```sh
python3 tools/server/assemble_private.py audit \
  --mod-source /private/client-mods --mod-source /private/server-mods \
  --plugin-source /private/plugins
```

Once all required entries match, assemble (the final output must not exist):

```sh
python3 tools/server/assemble_private.py assemble \
  --mod-source /private/client-mods --mod-source /private/server-mods \
  --plugin-source /private/plugins --engine /private/engine/server.jar \
  --runtime-dir /private/engine --output /private/scratch/candidate
```

The optional runtime directory must contain the identical engine filename and
SHA-256 plus `libraries/` and `foxlaunch-data/`; its contents are copied, not
validated against upstream dependencies. Avoid runtime directories containing
private information, symlinks, or live server data. If omitted, the caller
must provision required libraries separately; downloads cannot succeed in the
network-isolated launcher. The script only verifies the engine matches the
runtime's copy, **not** that either is authentic or safe.

Optionally, `--luckperms-plugins-dir /private/plugins-with-cached-libs` stages
only regular JARs under `LuckPerms/libs`, after checking that the plugin JAR in
that directory is byte-identical to the verified inventory entry. The tool
rejects symlinks, unexpected files and invalid archives, limits cache size, and
records each copied JAR's SHA-256 in `candidate.json`. It does **not** copy
LuckPerms configuration, database, translations, players or other data. Cache
contents still need independent provenance, licensing and functional checks;
matching the plugin JAR does not authenticate its cached dependencies. Never
modify the source server or read its world as part of assembly.

`candidate.json` records inventory and makes no compatibility claim. New
launchers refuse incomplete inputs and engines whose manifest does not report
Forge 36.2.42; the CLI returns nonzero on a mismatch. After the owner accepts
the EULA, the launcher verifies the engine JAR against the SHA-256 recorded at
assembly before invoking Java. The version is a self-reported manifest field,
not authentication or proof of Forge/Bukkit compatibility; only the engine JAR
is rehashed at launch, and a modified launcher or races can defeat these guards.
Previously assembled candidates do not acquire them; recreate those before any
future test. No check accepts the EULA on behalf of the owner.

The launcher requires explicit EULA acceptance, then starts in an isolated network
namespace. There is intentionally no public reachability. Offline mode is
configured for diagnostics; it permits identity impersonation and is unsafe
without additional controls. Missing namespace support should fail closed; do
not expose this diagnostic to the Internet or deploy it on a VPS/live world.
Before release, separately validate all mods, plugin dependencies, identities,
versions, licenses, real client gameplay, isolated stability, and resource
usage; obtain authorization before any live networking or deployment.

## Tests

`python3 -m unittest discover -s tests -p 'test_assemble_private_server.py' -v`
uses synthetic JARs and mocks. It checks input auditing, no overwrite, runtime
matching, unsafe path rejection and EULA/startup guards; it does not establish a
Minecraft server boot or EULA acceptance.

## Offline Forge/Bukkit metadata audit

`tools/server/audit_candidate_metadata.py` reads only the generated private
candidate's `candidate.json`, `mods/*.jar` Forge `META-INF/mods.toml`, and
`plugins/*.jar` Bukkit `plugin.yml`. It does not run class files, start a
server, accept the EULA, read a world or send data to the network. The tool
requires Python 3.11 and PyYAML (`tools/server/requirements-audit.txt`). For
example, after installing that requirement into a suitable private environment:

```sh
python3 tools/server/audit_candidate_metadata.py /private/scratch/candidate
# Only when needed: includes private names and dependency IDs; do not publish:
python3 tools/server/audit_candidate_metadata.py /private/scratch/candidate --details
```

The audit detects unreadable/duplicate/oversized descriptors, duplicate mod or
plugin names, and declared mandatory server-side Forge or hard Bukkit plugin
dependencies absent from the parsed top-level JAR names. It excludes explicitly
client-only and optional Forge dependencies. It treats Minecraft and Forge as
provided platform names. It checks the candidate manifest's **declared** input
completeness, copied-runtime flag and reported Forge version against target
36.2.42. It does not independently authenticate that manifest or rehash its
contents. It does not resolve version ranges, runtime-injected or nested JARs,
plugin `provides` aliases, soft dependencies, classloading, licensing, plugin
function, gameplay, or client compatibility. An absent declaration can be a
false alarm when loaders provide it dynamically; a zero count is **not** proof
of a working set. Exit 0 means only these bounded checks found no issue; exit 1
means an observed incomplete/mismatched candidate or unresolved declaration;
exit 2 means the scan could not be completed safely. The audit is intentionally
separate from the launcher and does not override its EULA or isolation guards.

On the existing **incomplete private diagnostic**, the tool parsed 14 present
mod and 14 plugin descriptors, found no duplicates or unresolved declared
mandatory dependencies among *those present*, and exited 1 because the
candidate declares incomplete inputs and its engine reports 36.2.39. Eight
server inputs remain missing or hash-mismatched. The result is not a full-pack
check and does not explain or resolve the previous classloading errors. No
private names, binaries or detailed metadata reports were published. Synthetic
fixtures cover the audit's limits; no server was started for this check.

The synthetic-only GitHub workflow [49644157411](https://github.com/iZentric/horasio/actions/runs/49644157411) succeeded at `4231a819`: it installs PyYAML 6.0.2 and runs the metadata, assembler and downloader fixture tests. The profile job was skipped. The run did not receive the private candidate, execute the local descriptor audit, start a server, download the modpack or connect a client.

## Owner-requested isolated partial startup

Following the owner's explicit EULA confirmation and later request to start,
a **separate partial diagnostic**, not a full candidate, was run on the Arena
sandbox (not the owner's VPS). It used a newly assembled scratch directory:
14 SHA-1-matched server mods, 14 SHA-1-matched plugin JARs, 24 pre-existing
LuckPerms dependency-cache JARs, and the local CatServer engine reporting Forge
36.2.39. Eight required mods were still missing. The normal generated launcher
retains its refusal to launch such a candidate; a separate explicitly labeled,
10-minute-limited diagnostic runner was used. This is not permission to bypass
those guards for production, nor a full-pack success.

Before launch, a fresh dedicated unprivileged sandbox account, a private
chroot containing no host home or previous scratch world, an isolated network
namespace with only loopback and no default route, a new PID/mount namespace,
and a new cgroup were established. Cgroup limits were 2 GiB RAM, no swap,
1.5 CPU and 192 tasks; the Java process ran as the dedicated UID with no
capabilities. The bootstrap/mount helper ran as root within the sandbox; this
is not a verification of the owner's VPS. The owner-authorized EULA acceptance
was written only into this fresh private diagnostic. No host port 25565 was
opened. The scratch world was generated there; the live world was not used.

The log showed `Done (38.783s)`. All 14 plugins logged an enabling attempt,
but that does not establish correct functionality; there were error/warning
lines, including missing `config/modernlife-common.toml`, failed update checks
in the offline namespace, and client-only class-loading warnings. A local
loopback Minecraft **status** protocol probe received protocol 754 and zero
online players; this was not a login or Forge handshake. The temporary process
is configured to stop automatically after ten minutes; its status is a snapshot,
not a persistent service, public endpoint, 24-hour test or performance result.
No actual client joined. The automatic limit and namespace are intentional.

A point-in-time raw startup console snapshot is stored in owner Dropbox at
`/horasio-private-recovery-405eda02/isolated-startup-snapshot.log`, not in
public Actions artifacts. Its returned Dropbox content hash matched the local
snapshot (`67d1ac99f6bcdf769286046869645e24401cd991ff1a28f026a99fa32a4e98a4`);
it does not include later output. The scratch directory and process are
sandbox-ephemeral, not durable VPS infrastructure. Do not publish raw logs.
After the process exits, a future agent should verify the dedicated cgroup is
empty before removing it and the dedicated test account, without deleting user
data or affecting other processes.
