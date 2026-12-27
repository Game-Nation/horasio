# Rust Minecraft repo scan (2026-12-27)

Source: GitHub search API, five queries (minecraft Rust, minecraft server Rust, minecraft forge rust, forgerust minecraft, minecraft protocol Rust). Read-only; top 30 per query, deduplicated. Snapshot of stars and licence at scan time. Workflow `rust-mc-scan.yml` produces the same table once it is on `main` (workflow_dispatch needs the default branch).

## Server-side candidates (the ones that matter for performance)

| repo | stars | licence | pushed | note |
|---|---|---|---|---|
| sunrise-org/sunrise | 182 | NOASSERTION | 2026-12-23 | biggest hit; check licence before any copy |
| MorrowMC/Morrow | 1 | Apache-2.0 | 2026-09-01 | server; copy allowed with NOTICE |
| Lucasldab/ichr | 1 | Apache-2.0 | 2026-12-05 | unknown scope, check |
| ccxx48/Lumen | 1 | none | 2026-12-27 | no licence: idea only |
| i098/ferrocraft | 1 | MIT | 2026-12-27 | check scope |
| Tom039224/Rust-Computers | 1 | MIT | 2026-04-22 | computers mod, not server |
| nakoulaf4/nephritis | 7 | GPL-3.0 | 2026-12-25 | study only, no copy |
| BANSAFAn/mewolab-server-api | 0 | none | 2026-12-24 | no licence: idea only |

## Mostly launchers (not server performance)

Most other hits (about 40) are Minecraft launchers, not servers: NOT used for tick performance.

## Known in docs/study already

Valence, Hyperion, Pumpkin, Infrarust, SteelMC, Horizon, Oxide, RustForgeX, Soulshale, ForgeRust (see INDEX.md).

## Next

Open the Apache/MIT server candidates (MorrowMC/Morrow, i098/ferrocraft, Lucasldab/ichr) and record licence, scope, and a one-line idea each. No code copied in this step; no performance gain claimed.

## Read-through of the three Apache/MIT candidates (2026-12-27, GitHub API readme, no code copied)

- **MorrowMC/Morrow** (Apache-2.0, MIT also stated in README badge; Rust): native mod loader, Rust mods via Panama FFI, JDK 21+, no Forge. Ideas we can reimplement, not copy: (1) one FFI call per tick with batched event dispatch, so cost does not grow with mod count; (2) panic isolation per mod. Not usable directly: targets modern MC and JDK 21, not Forge 1.16.5.
- **i098/ferrocraft** (MIT; Rust): a Minecraft 1.8.9 *client* in Rust with a Java 8 Forge/Fabric mod host. Client, not server. Idea only: per-method port tested against the real client classes (parity method). Not a server gain.
- **Lucasldab/ichr** (Apache-2.0; Rust): terminal launcher for Minecraft Java. Launcher, not server. No performance relevance.

Verdict for this pass: no server-side Rust code to take for 1.16.5 Forge. Next: look for a Rust Forge-1.16 or Bukkit-plugin-bridge repo; if none, record the negative result.

## Pass 2: Forge/Bukkit/Paper bridges (GitHub search 2026-12-27, metadata only)

Queries: forge 1.16.5 rust; bukkit plugin rust jni; minecraft server jni rust tick; spigot rust native; paper plugin rust.

Most relevant to our goal (Forge 1.16.5 hybrid with Bukkit plugins, Rust for speed):

| repo | stars | licence | what it is | use for us |
|---|---|---|---|---|
| RanggaGibran/gatotkacas | 4 | MIT | Paper 1.21+ plugin, entity culling with optional Rust JNI accelerator | MIT: copy allowed with NOTICE; **closest match** to our "Rust JNI for hot loop" idea. Version differs (1.21 vs 1.16.5): reimplement the culling logic, measure on our 1.16.5 |
| DasEtwas/waterjet | 6 | LGPL-3.0 | Rust plugin generator and safe abstraction for Bukkit plugins (2020) | LGPL: idea only (link not copy); shows the safe-wrapper pattern |
| xornusafe/rustlite | 0 | none | "Rust-inspired" Forge 1.16.5 mod | no licence: idea only; not a Rust-native implementation |
| PLANETA9091/CRUSSTY | 6 | MIT | native C plugin platform, JVMTI agent, hot-patch | MIT; JVMTI route is not in our current design: study only |
| chunkwake/core, SelaDevelopment/magnetite | 3 each | GPL-3.0 | Rust servers running Paper/Folia plugins | GPL: no copy; study the scheduling idea only |
| SuperCoolMinecraftDevs/OmniRuntime | 1 | MIT | WASM host for Paper plugins | MIT; WASM route is a different architecture: study only |
| rorychatt/rustmc-server | 2 | MIT | Rust server with Paper plugin compatibility | MIT; check whether it runs 1.16.5 before any use |

Still no server that runs Forge 1.16.5 with Rust in the tick path. Next: read gatotkacas's JNI boundary code (MIT) and list the calls that cross it, then decide what to reimplement for our tick path.

## Pass 3: gatotkacas JNI boundary (MIT, read via GitHub API, no code copied)

- Rust side (`native/culling-rs/src/lib.rs`, jni crate): four exported functions, `shouldCull` (one entity), `shouldCullBatch` (arrays in, new boolean[] out), `shouldCullBatchInto` (writes into a caller array), `shouldCullBatchIntoDirect` (DirectByteBuffer in/out, avoids array copies).
- The kernel itself is one comparison per entity: `distance > max && speed < thr && cos < thr`. Work per item is tiny, so the JNI call and copy cost is what decides speed. This is the main lesson.
- Java side (`NativeBridge`, `NativeCulling`): loads `libculling_rs.so` from a natives folder, falls back to Java when the library is missing or fails to load, can download the library with a SHA-256 check. The fallback path is the design to keep.
- Gain: none stated in the repo, none measured by us. Do not claim one.

Reimplementation plan for our tick path (not started, no code yet): (1) keep the Java fallback as the default; (2) measure Java loop vs direct-buffer Rust batch on the same input, in the same JVM, before any live change; (3) only if the Rust batch wins with the copy cost included, move it into the tick path.
