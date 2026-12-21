# Forge-in-Rust — every project, tested, and what we take

Survey date: 2026-12-19 (turn 23), ordered by the owner in chat. Cross-reference:
`docs/study/RUST-MC-LEDGER.md` (the 22 pure-Rust server projects from
dayssincelastrustmcserver.com — this file does NOT repeat those; it covers the
**mod/Forge angle** the owner asked for plus his exact links).

## How each project was "tested" (honest method)

The sandbox has `python3` only — **no cargo, no rustc, no JDK** — so no local
build of any Rust/Java project is possible here. Every verdict below states what
was actually checked:

- **EXISTS** — GitHub API metadata (size, license, stars, last push, default branch);
- **DOCS** — README + ARCHITECTURE/spec read in full where the project matters;
- **CI** — upstream Actions status fetched via API on 2026-12-19;
- **INSTALL?** — compatibility of the artifact with OUR stack (MC 1.16.5, Forge,
  owner's unchanged client mods, 14 Bukkit plugins, offline-mode server).

Any project that fails INSTALL for us is **skipped per the owner's absolute
rule** (blocker → move on) and only its ideas are harvested.

---

## A. Forge INSIDE Rust (hybrid Java + Rust) — the owner's "forgerust" target

### A1. ForgeRust — `AbdelrahmanKaoud007/ForgeRust` (+ fork `iZentric/ForgeRust`)
- **What:** performance mod for **Minecraft 1.21.1 + NeoForge 21.1.x**.
  Architecture (from README, the only source published):
  1. **Java adapter** — mixins + lifecycle hooks, `RegisterNatives` JNI,
     "auto-stand-down", **pure-Java fail-closed fallback** if the native lib fails;
  2. **Rust native runtime** `forgerust_native.dll` (AVX2 / FMA / SSE4.2);
  3. **Off-heap compression stores in Rust** — static-atlas sprites (LZ77),
     client language maps (LZ77), **cold (non-ticking) chunk sections
     (hybrid Word-RLE + LZ77) with transparent inflate on read**;
  4. **Fast chunk loading** — parallel DEFLATE of region `.mca` files + **CoW
     `long[]` sharing** between integrated server and client (copy-on-write detach
     on block edit);
  5. **AdaptiveMemorySupervisor** — lifecycle-triggered pruning (mixin ASM/ScanData,
     ingredient/model caches, dead world graphs) + OS working-set trim.
- **License:** All Rights Reserved — the repo is an issue tracker/releases page,
  **source is not published**; binaries on CurseForge/Modrinth.
- **TEST verdict:** EXISTS + DOCS read. **INSTALL = IMPOSSIBLE for us**
  (NeoForge 1.21.1 ≠ Forge 1.16.5; closed source → cannot build). **Skipped for
  installation per the absolute rule; patterns harvested instead.**
- **WHAT WE TAKE:**
  1. **Cold-chunk Word-RLE+LZ77 off-heap compactor** → candidate for our
     `native/kernels` (server-side cold chunk sections in CatServer/Forge world
     storage) behind the usual parity gate;
  2. **Parallel region (.mca) inflate off the Server thread** → direct fit for our
     profiled hot spots (tick p95 = 3.018 ms under load; region IO is a classic
     stall source) — measure first, one change per A/B;
  3. **Fail-closed Java fallback** → same shape as our "measured Rust only +
     parity gates" rule — confirms the approach;
  4. **Lifecycle memory supervisor** → Java-side idea: purge caches on world
     switch/idle (we already own JVM flags; this is a mod-level lever, owner
     allows removing/adding performance mods freely).

### A2. RUSTFORGE-X — `JLSkyzer/RustForgeX`
- **What:** "Runtime adaptatif Java/Rust pour Minecraft Forge" — target
  **1.20.1 + Forge 47.x (Java 17)**, client + dedicated server, arbitrary Forge
  mod count. Observes a running modpack, analyzes what it actually does, and
  **offloads to native code only when the transformation's correctness is
  proven; when proof is missing it stays in Java.** `/rfx why` explains every
  decision. Explicitly NOT a rewrite, NOT an arbitrary bytecode translator
  (declared subset only, CDC PARTIE 10.2), NOT a numeric-gain promise.
- **Maturity:** M0–M3 closed (with reservations), M4 (safe execution) in
  progress; no published releases; builds from source (`./gradlew build` +
  Cargo workspace: `crates/` with rfx-ffi, rfx-core, rfx-profiler, rfx-cache,
  rfx-analyzer, rfx-bytecode, rfx-decision, rfx-taskgraph, rfx-scheduler,
  rfx-memory, rfx-model, rfx-exec, rfx-validate, **rfx-kernels (handwritten
  kernels, ADR-081)**, rfx-bench). Java stays authoritative; JNI +
  DirectByteBuffer FFI (ADR-004).
- **License:** Apache-2.0 (NOTICE credited). **Full docs:** ARCHITECTURE,
  CONFIGURATION, COMPATIBILITY, BENCHMARKS, SECURITY, ADRs, `docs/AGENT.md`
  (agent handoff map), `tasks/todo.md`.
- **TEST verdict:** EXISTS + DOCS read in depth + **CI green** (last 3 runs
  `CI: success`, 2026-12-11). Local build impossible (no toolchain here).
- **WHAT WE TAKE:**
  1. **Proof-gated offload policy** — the formal statement of our own
     "measured Rust only" rule; cite it in `docs/BRIEF.md`/NEXT when arguing
     scope;
  2. **Handwritten-kernels crate (ADR-081)** — independent confirmation of our
     `native/kernels` strategy;
  3. **Instrumentation-at-class-load** (ITransformer probes) → our thread-CPU
     sampler + hold.js tap already do the equivalent; their sampling/heat
     aggregation (rfx-profiler) is a reference for bench analysis;
  4. **`docs/AGENT.md` + todo.md pattern** → matches our AGENT-MEMORY practice;
     adopt their "state for an agent resuming the project" header format if ours
     grows stale;
  5. **DirectByteBuffer zero-copy FFI** → when our JNI kernels start moving
     buffers (chunk data), copy nothing.

### A3. NOT ours, name-collision false positives (never re-study)
- **`0xtlt/forge`** (613★, Apache-2.0) — a **Rust compiler backend / shared
  build cache** ("Zero LLVM"). Nothing to do with Minecraft. Linked by the
  owner's search; recorded so it is never fetched again.
- **`rocketinsidecorp/forge-rust`** (MIT) — a **Rails-like Rust web framework**
  (`forge new`, hexagonal rings, PostgreSQL). Nothing to do with Minecraft.

---

## B. Rust rewrites that ship a MOD system (with the fine print checked)

### B1. Sunrise — `sunrise-org/sunrise` (+ forks)
- **What:** MC rewritten in Rust, checked against vanilla with **281+
  differential harnesses**; content mods (`.smod`, no code) and **native Rust
  mods** the launcher compiles into the game; modpack import (`.mrpack`,
  CurseForge zips, Prism) carries **data and assets only**.
- **FINE PRINT (README line 92):** "**Java mods (Fabric, NeoForge, Forge) don't
  run: Sunrise has no Java.**" → Sunrise is NOT a Forge-compatibility answer;
  it is a replacement runtime with its own mod system.
- **TEST:** EXISTS + DOCS + **CI green** (`dyna-checks: success`, 2026-12-19).
  INSTALL for us = NO (not a Forge server, wrong MC version).
- **TAKE:** differential-harness methodology (the gold standard for our parity
  gates), native-mod manifest design, data-only modpack import.
- **Forks:**
  - `Oriacgz/Minecraft-rust-For-Tlauncher-and-Original-Game` — Sunrise fork for
    TLauncher/offline players; license NOASSERTION (upstream also NOASSERTION →
    **do not copy code without license check**).
  - `tr4m0ryp/Minecraft-rust` — **Horizon** fork (MIT) with the auth layer
    removed: "every launch plays offline", `online-mode=false` servers work,
    `REQUIRE_OWNER` flag in `launcher/src/account.rs`. **TAKE for the owner's
    non-premium directive** — offline launcher pattern, if we ever ship one.

### B2. Horizon — `horizon-rust/horizon` (+ forks)
- **What:** MC 26.3 from scratch in Rust (client + `horizon-server` + launcher),
  15.3k★, mods = content + native Rust mods; worlds 1.8→26.2 upgraded in place;
  studied earlier (`docs/study/AGENTS-horizon.md`).
- **Forks:** `omarPVP123131/mineforge-rust-edition` (LGPL-3.0, launcher+client+
  dedicated server, releases v26.3.0); `iZentric/horizon`, `iZentric/horizon-server`
  (the other agent's copies); `tr4m0ryp` (above).
- **TEST:** EXISTS + earlier study + CI badge upstream green historically.
  INSTALL for us = NO (26.3, not a Forge server).
- **TAKE:** native mod system, world-upgrade pipeline, server packaging.

### B3. DarkClient — `TheDarkSword/DarkClient`
- **What:** injection client in Rust: dynamic-library injection into a running
  MC JVM via **JNI**, game classes generated as Rust types (no mapping files),
  **loader-agnostic class-loader discovery (Fabric Knot / Forge
  TransformingClassLoader)** — runs on vanilla, Fabric, Forge/NeoForge.
- **Limits:** unobfuscated 26.x only; obfuscated ≤1.21.11 refused → **cannot
  target our 1.16.5**.
- **License:** GPL-3.0. **TEST:** EXISTS + DOCS read. INSTALL = NO for us.
- **TAKE:** JNI injection + class-loader discovery pattern (only if we ever need
  in-JVM instrumentation of CatServer beyond mixins).

### B4. stevenarella — `iceiix/stevenarella` ⭐ the one that speaks OUR wire
- **What:** multi-protocol MC client in Rust (Apache-2.0); **Forge servers
  supported on 1.7.10–1.12.2 (FML) and 1.13.2–1.16.5 (FML2)** — i.e. the only
  open-source Rust project that implements **our exact 1.16.5 FML2 handshake**.
- **TEST:** EXISTS + capability verified from README/metadata.
- **TAKE (concrete, cheap):** independent reference implementation to
  **cross-check turn-22's loadbot FML format work** (vanilla login plugin
  response = messageId + option(restBuffer) + fml_loginwrapper) — next
  experiment: diff its FML2 codec bytes against `tools/ci/loadbot.py` traces.
  If they agree, the format pin is triple-sourced (protocol.json + nmp-forge +
  stevenarella).

#### B4 verdict after the byte-diff (turn 27) — TRIPLE-SOURCED, one pinned deviation
Read `iceiix/stevenarella` `protocol/src/protocol/forge.rs` (fml2 module +
write_fml2_handshake_plugin_message) against loadbot and the mpf3 authority
(fml2.json + forgeHandshake3.js). **AGREE on all of it:** loginwrapper frame
= `string(channel) + buffer[varint]`; discriminator varint set
1/2/3/4/99; ModList = mods[] + channels[{name,marker}] + registries[{name}];
Acknowledgement = void; login_plugin_response = messageId + 0x01 + raw rest
(serverbound 0x02 on 754); reply re-wraps on `fml:handshake`.
**Divergences found and handled:** (1) ModListReply registries — loadbot sends
count 0 while mpf3 echoes {name,marker:'1.0'} and stevenarella echoes
{name}-only (the two references disagree with each other); empty is decodable
under BOTH shapes and green on CatServer since turn-22 → kept, now pinned.
(2) stevenarella's Registry::write omits marker in the reply, i.e. it would
break fml2.json's own reply codec — note for anyone copying it. (3) request
arriving ON fml:handshake directly: mpf3 ignores, stevenarella panics,
loadbot answers bare disc+payload (CatServer-accepted) → pinned as our own.
**Deliverable:** `bench/verify_fml_bytes.py` (10/10) pins both the pure
builders (extracted as `build_login_plugin_response` /
`build_loginwrapper_response` / `build_direct_handshake_response` in
loadbot.py) and the real `_handle_fml_loginwrapper` path against golden
bytes from an independent naive encoder, wired into `scripts/verify-all.sh`.
Full fake-Forge proof still green: `bench/verify_fml_handshake.py` 19/19
(60 bots), `bench/verify_loadbot_packets.py` ok.

### B5. RustCraft — `RustCraftMC/RustCraft-Public`
- 1.8.9 **client** with Vulkan/D3D12 renderers. Nothing server/Forge-side.
  TEST: EXISTS + DOCS. TAKE: nothing.

---

## C. Pure-Rust servers & tooling (performance references — see ledger for the 22)

These are the "Paper/Fabric-class performance" reference implementations the
owner wants us to learn from. Forks live on `iZentric` (the other agent's
account): *"ai fork de la toate proiectele... ia de acolo tot"*.

| Upstream | Fork (iZentric) | Why it matters to us | Test verdict 2026-12-19 |
|---|---|---|---|
| Pumpkin-MC/Pumpkin (GPL-3.0, 13.3k★) | `iZentric/Pumpkin` | fastest-moving Rust server | **CI: `Cargo Build, Test, and Linting: FAILURE` right now** (GameTest green) — do not copy broken states |
| Steel-Foundation/SteelMC (AGPL-3.0) | `iZentric/SteelMC` | "strong foundation and performance", active daily | EXISTS; AGPL → ideas only, no code copy |
| ferrumc-rs/ferrumc (MIT, 2.5k★) | `iZentric/ferrumc` | location/chunk storage study file already in ledger | EXISTS |
| thetxt/oxide | `iZentric/oxide` (+`Oxide-ceva`) | pure-Rust reimplementation, 713 commits | EXISTS (hosted on git.thetxt.io) |
| valence-rs/valence | `iZentric/valence` | Rust framework for MC servers | EXISTS |
| andrewgazelka/hyperion | `iZentric/hyperion` | massive-events game engine | EXISTS |
| MCHPR/MCHPRS | `iZentric/MCHPRS` | redstone-heavy server | EXISTS |
| temper-mc / `iZentric/temper` | fork | "stupidly fast" server | EXISTS |
| tinuxongit/calcite, beichenmc, soulshale, PointOfPressure/gritmc, Rinny-Inc/Coral, Quozul/PicoLimbo, Spinel-MC/Spinel, Vulae/pkmc, Kek5chen/kittymc, feather-rs/feather, macmv/bamboo, Cactus-minecraft-server/CactusMC | all forked on iZentric | ledger rows 1–22 | per ledger |
| `iZentric/Infrarust` | fork | **Rust reverse proxy** → direct input for our **WILD rung-3 offload** (queue item ④) | EXISTS |
| `iZentric/fast-anything` | fork | "Fix the 5% that's slow" profiler → matches our hotspot workflow | EXISTS (used by CI identity already) |
| `iZentric/IevoUCraft` | fork | **C** (not Rust) server for machines — different lane, note only | EXISTS |
| `iZentric/ForgeRust` | fork of A1 | other agent already tracking ForgeRust too | size 5 KB (mirror of the empty upstream) |

---

## D. Integration decisions (owner directive 2026-12-19)

1. **"Install the forgerust mod" → NOT INSTALLABLE.** ForgeRust targets
   NeoForge 1.21.1, is closed-source, and our product is MC 1.16.5 Forge with
   the owner's unchanged mods. Per the absolute rule: skipped instantly;
   **patterns from A1 are queued as kernel/measurement candidates instead** —
   "vezi ce a facut omul ala și hai să facem și noi" = we replicate the *ideas*
   in `native/kernels` + CI, the way we already do.
2. **RustForgeX is the study model** for how to bolt Rust onto a live Forge
   server without breaking it (proof-gated offload, fail-closed, `/rfx why`).
   Our `native/` workspace already follows the same shape; next concrete step is
   the stevenarella FML2 cross-check (B4) + ForgeRust region-inflate candidate.
3. **Multi-agent coordination:** other agent = **iZentric** (author of PR #66,
   base branch `arena/2d96bd1f-horasio`). Coordination channel = GitHub on
   `Game-Nation/horasio`: scoreboard issue **#52** (comment every turn), PRs,
   and this study file. gh authenticates as **MikeyRo96** (owner account);
   the owner-named agent token is not present in this sandbox's environment —
   existing gh auth covers access. Everything we do is pushed as commits so the
   other agent sees it on fetch.
4. **Owner rules recorded this turn (docs/NEXT.md):** non-premium/offline
   server → no premium-login work ever; NOT vanilla → target = Paper/Fabric
   -class performance with the owner's mods + 14 plugins; hybrids are
   switchable — a hybrid that holds us back with poor performance gets replaced,
   and we may run multiple hybrids in parallel to go faster.

## E. Queue additions (do in order, skip anything that blocks)

1. **stevenarella FML2 byte-diff vs loadbot** (B4) — validates turn-22 format
   with a third independent source; cheap, python-only.
2. **ForgeRust region-inflate / cold-chunk compactor candidate** (A1) — profile
   first (one change per A/B), then a `native/kernels` spike behind parity gates.
3. **RustForgeX policy citation + AGENTS header format** (A2) — docs-only.
4. **Infrarust read for rung-3 offload menu** (C) — feeds queue item ④
   (offload must actually offload; forwarding alone does not pay).
5. **Pumpkin CI is red upstream** — re-check before any adoption (C).
