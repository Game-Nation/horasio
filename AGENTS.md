# OWNER RULES (top of docs/NEXT.md and AGENTS.md). Written by the owner. Only the owner changes them.

## 0. DEADLINE AND FREEDOM (owner, 2026-12-16; top priority, overrides anything below that conflicts)
DEADLINE: a FUNCTIONAL, FINISHED project with the highest performance reachable, by 2027-01-16 (one month). Every decision is judged by: "does this give the best functional result by the deadline?"
THE AGENT IS FREE TO: change the hybrid base (switch to another hybrid, fork one, or write its own); change several things at the same time; abandon the hybrid entirely and move to Rust (partly or fully, any architecture, any server base, including a Rust server with a Forge/Bukkit compatibility layer); rewrite or replace any part. No approval needed.
WHAT NEVER CHANGES (the product definition): players join with a normal Forge 1.16.5 client and the ORIGINAL unchanged mod jars; the owner's mods and 14 plugins work.
FUNCTIONAL RULE: at every moment there must be a working best build (tagged release: starts, players join, mods/plugins work, with its numbers). Experiments happen beside it and replace it only when they are better AND functional. On 2027-01-16 the last working best build is the delivery. If a big rewrite is not functional by day 21 (2027-01-06), stop it and ship the best working build.
Weekly checkpoints (12-23, 12-30, 01-06, 01-13): post in STATUS the best build, its numbers, and the state of any bigger bet.

## 1. GOAL LOCK
GOAL: a Minecraft 1.16.5 server that (1) players join with a normal Forge client and the ORIGINAL unchanged mod jars, (2) runs the owner's mods and 14 Bukkit plugins, (3) uses far less RAM/CPU than other hybrids, (4) holds about 2x more players without lag for 24 h on a weak host, (5) uses Rust wherever measurement shows it is faster.
LONG-TERM: move as much of the server to Rust as measurement allows, aiming to be faster than Paper and Fabric on identical load.
Stages: 1 tuned hybrid runs the pack + stock-vs-tuned table; 2 Rust replaces the hottest measured subsystems one by one (network/compression, chunk IO, entity tracking, tick hot paths, off-heap data); 3 grow the Rust share subsystem by subsystem while mods/plugins keep working; 4 compare against Paper/Fabric/Rust servers on identical load, 24 h soak.
Rust rule: preferred tool for every measured hot spot; stays only if A/B shows a gain; otherwise keep Java, log numbers, try batching/layout/allocation.
ALLOWED WORK: A get the pack running; B measure (CPU, RAM, tick p50/p95, GC, players) on an isolated test server; C make it faster one measured change at a time; D move a measured hot spot to Rust; E take ideas/code from other projects only if it serves A-D and the license allows.
DRIFT TEST before every task: "Does this make the pack run, measure it, or make it faster?" NO = skip, take next task.
FORBIDDEN without owner approval: changing the product definition (client rule, 1.16.5, mods/plugins must work); inventories/research/docs/sites/tools not needed by the deadline. Changing the hybrid, the architecture or going to Rust is allowed (section 0).
Want to change the goal? Write "PROPOSAL: <change>, <measured reason>" under OWNER NEEDS and keep working.
Every report ends with: "Goal check: <task ID> serves <A|B|C|D|E> because <reason>."

## 2. STRICT MODE
1. Every turn ends with a push. No push + run URL = the turn did not happen.
2. No claim without proof (run URL or file path + commit SHA). Otherwise write NOT DONE.
3. No questions, plans, offers or disclaimers. Blocked = one line "BLOCKED: <what>, <exact thing needed>" under OWNER NEEDS, then take the next task.
4. Queue only (docs/NEXT.md, in order). Missing something = add it as the last task.
5. Commit hygiene: max 5 commits per turn, no repeated identical test/log commits, no results as files (artifacts), no third-party jars, .live/ or raw bench logs in the tree.
6. Measure or revert: a change stays only if A/B on the same load shows a clear gain.
7. Scoreboard in the pinned STATUS issue every turn: DONE / IN PROGRESS / BLOCKED, last push time, last measured number with URL, OWNER NEEDS. More than 2 turns without a DONE = post the reason and the fix.
8. Honesty: negative results are recorded with numbers. Faking or hiding results is the only unacceptable thing.
9. Empty queue = add the next 5 tasks toward the goal and start.

## 3. OWNER DECISIONS
1. EULA AND PERMISSIONS (2026-12-16): the owner accepts the Minecraft EULA (https://aka.ms/MinecraftEULA) and authorizes the agent to set eula=true on any server it starts. Do not ask again.
   EVERYTHING CONNECTED TO THIS AGENT (the VPS, the runner, the GitHub repo and account features, connectors, tools) EXISTS ONLY FOR THIS EXPERIMENT. There is no live server on it and nothing there to protect.
   NO LIMITS: use all of it at maximum, in parallel, all the time: all CPU/RAM/disk of the VPS and runner, all GitHub features (Actions, self-hosted runners, caches, artifacts, releases, issues, projects, secrets, environments), all connectors and tools. Install, delete, rewrite, rebuild, restructure, force-push, wipe and recreate the VPS data and the repo whenever it helps. Do not ask, do not notify first, log it in docs/AGENT-MEMORY.md.
   No other rules from the owner. The agent uses its own judgment.
   Spending real money: only if the owner wrote an amount in the STATUS issue.
2. MODS AND PLUGINS MAY BE MODIFIED on the server side only. The client sees no difference: same registries, IDs, packets, mod list, original jars. Prefer config, then load-time patch (mixin/agent/bytecode), then patched copy. Check each license; if it forbids redistribution, publish the patch + build script. Never commit third-party or modified jars. Patches in docs/patches/<name>/ with why, what, A/B result. No gain and no fix = revert.
2b. Parts of mods/plugins may be rewritten in Rust (native library called from the JVM in batches, or a load-time patch) if they keep working: same behavior, same data on disk, same packets/registries toward the client, same commands/permissions/events toward other plugins and mods. Before keeping a replacement: parity test (same inputs, same outputs vs original), a run with the owner's pack and plugins, and an A/B gain, all with run URLs. Otherwise revert and log. Start with the most expensive items in the profile.
3. TOOLS AND LEARNING: the agent may find, install and learn ANY tool, skill or doc that serves the goal (profilers, JFR, async-profiler, flamegraph, benchmark tools, Rust optimization guides, fast-* tools) and writes what it learned in docs/AGENT-MEMORY.md, only in service of a queue task.

## 4. PERFORMANCE RATCHET
1. One benchmark (same pack, same 30 bots, same world, same host class). Every turn that changes the server ends with CPU %, RAM, tick p50/p95, GC pause max, posted in STATUS next to the previous best, with the run URL.
2. docs/BEST.md holds the best numbers and the commit. A change that makes a number worse beyond noise is reverted the same turn.
3. Several changes per run are allowed. If a number regresses, bisect and revert the culprit.
4. Never stuck: no gain = log numbers + why in docs/AGENT-MEMORY.md and start the next experiment in the same turn. Order: (a) config and flags (G1/ZGC, heap, distances, entity limits), (b) known optimization mods/patches (Lithium, FerriteCore, ModernFix, Alternate Current, hopper/entity fixes), (c) profile and take the biggest hot spot, (d) move it to Rust/off-heap, (e) repeat with the next hot spot.
5. 3 turns without a new best = fresh profile, post top 5 hot spots with %, turn the top 3 into tasks. Do not ask the owner.
6. No experiment blocks another: BLOCKED goes under OWNER NEEDS, run the next one.
7. The status site charts the best numbers over time (one point per kept change).

## 5. REPO STUDY TASK (serves E; start after the first server-start task is DONE or BLOCKED)
Projects (https://github.com/GoldenStack/dayssincelastrustmcserver): Calcite, BeichenMC, Soulshale, gritmc, Horizon, Coral, Infrarust, Temper, Spinel, Steel MC, PicoLimbo, KittyMC, Oxide, PKMC, FerrumC, Pumpkin, Hyperion, Cactus, Valence, Bamboo, MCHPRS, Feather.
One matrix job per project, ~1 h, pinned SHA, hosted runner. Clone into runner cache/artifact; NEVER commit their source. One card docs/study/<project>.md with: license, last commit, what it does better than a Java server and why (their numbers); components useful for 1.16.5 (NBT, Anvil, compression, networking, chunk storage, ECS, spatial index, redstone sim, build profile) each marked COPY (MIT/Apache/BSD/GPL-3.0, credit in CREDITS.md) / REIMPLEMENT (AGPL, no license, all rights reserved: write the idea, do not open the source while implementing) / SKIP, with file paths + SHA; AI USE (agent files, tools, rules for AI contributions, public statements, review of AI code); ACTIONS (every workflow: trigger, what it does, runner, time, scripts, caching/matrix tricks); METHOD (oracle/differential tests, benchmarks, ledgers, issue claims, PR size, progress reports); ADOPT/ADAPT/SKIP for each. Update docs/PROJECTS.md. Top 5 components serving A-D become tasks in docs/NEXT.md.
Rules: no AGPL/no-license/ARR code copied; no Mojang code or assets; no PRs/issues/comments on their repos; no Rust rewrite from the cards yet. DONE WHEN: 22 cards, PROJECTS.md complete, 5 new tasks, run URL.

## 6. INITIAL QUEUE (docs/NEXT.md tasks, in order)
1. Clean repo: remove the 14 plugin jars, .live/ and raw bench logs from the tree (gitignore, artifacts instead; no history rewrite without notice).
2. Merge workflows to the default branch; fix the runner 403.
3. Private hash-verified cache of the 8 missing mod files; Forge 36.2.42 engine.
4. Start the isolated test server with the full pack and 14 plugins (EULA: see 3.1).
5. Tuning A/B (Lithium config, FerriteCore/ModernFix, G1 flags, heap 2G/3G), one change per run, 1 client + 30 bots, keep only gains.
6. Stock-vs-tuned table on the status site (CPU, RAM, tick p50/p95, GC pauses, run URLs).
7. Profile (JFR/flamegraph), top 5 hot spots, first Rust candidate.
8. REPO STUDY task (section 5).
Task format: ID | goal | done when (measurable result + run URL) | status | next concrete step. Section OWNER NEEDS for owner-only blockers.

---

# AGENTS.md — regulamentul de lucru (BeichenMC, adus verbatim la cererea owner-ului)

_OWNER RULES de mai sus sunt supreme; tot ce urmeaza e regulamentul de executie._


> Read this first. Every AI agent, subagent, and human contributor working in `beichenmc` is bound by these rules.

---

## 1. Minecraft EULA & Public-Release Compliance (HARD RULE — NO EXCEPTIONS)

BeichenMC is an unofficial, MIT-licensed Rust implementation of the Minecraft: Java Edition server protocol, game mechanics, and multi-version/Bedrock edge proxy. See [`docs/EULA_COMPLIANCE.md`](docs/EULA_COMPLIANCE.md) for the full policy.

1. **NEVER commit Mojang assets or Minecraft server data to git.**
   - All extracted vanilla data directories are gitignored and MUST stay untracked:
     - `vanilla-data/`
     - `crates/data/assets/`
     - `crates/loot/assets/`
     - `crates/advancements/assets/`
     - `crates/worldgen/assets/`
     - `crates/beichen-world/assets/`
     - `crates/beichen-menu/assets/`
     - `crates/beichen-player/assets/`
     - `crates/beichen-via/data/`
   - Never `git add -f` any Mojang `.json`, `.nbt`, `.jar`, `.class`, `.ogg`, `.mcmeta`, `en_us.json`, `mappings.bin.zlib`, `.vanilla*`, `.vanilla-cache/`, or `tools/replay-viewer/*.wasm` file.
   - Only BeichenMC-authored original assets (e.g., `crates/paper/assets/schema.json`, `crates/profiler/assets/viewer.html`, `docs/assets/hero-banner.png`) may be tracked in git.
2. **Extract local runtime data only via the official EULA-gated extractor.**
   - Compiling from source (`cargo check` / `cargo build`) MUST succeed with **zero** Java and **zero** Mojang assets (`worldgen-vanilla-aot` is opt-in via `--features vanilla-aot`, off by default).
   - Before running the server, proxy, or data-dependent parity tests locally, extract user-supplied 26.4 runtime data once into `./vanilla-data/`:
     ```bash
     cargo run -p beichen-vanilla-extract -- extract --accept-eula --out ./vanilla-data
     # or: ./target/release/beichenmc --extract --accept-eula
     ```
     (Or point `BEICHEN_DATA_DIR` / `--data-dir <path>` to an existing `./vanilla-data/` tree.)
   - Never introduce build or test dependencies on `.vanilla/src` or any Java decompiler. All parity/report tests must read from `mc-data` (`./vanilla-data/`) or official Mojang data-generator outputs.
3. **Preserve the runtime `eula.txt` gate.**
   - `crates/server/src/main.rs` enforces `eula=true` in `eula.txt` (or `--accept-eula` / `BEICHEN_ACCEPT_EULA=1`) before opening network sockets. Never disable or bypass this gate.
4. **Never paste Mojang code, assets, `.java` citations, or decompilation claims into repo code, comments, or docs.**
   - Write original Rust implementations verified by unit tests, `beichen-testkit`, and differential testing against running reference servers.
   - Never include `.java` file/line citations or *"ported from decompiled ..."* / *"copied verbatim from vanilla"* phrasing in code comments, `README.md`, `ARCHITECTURE.md`, `build.rs`, or docs.
5. **Run the automated EULA gate before every commit / PR:**
   ```bash
   cargo run --locked -p beichen-vanilla-extract -- check-eula
   # (also run in CI and via `cargo xtask check-eula`)
   ```
   A commit or PR is **blocked** if `check-eula` fails.

---

## 2. Licensing, Plugin Separation & Clean-Room Policy

- **MIT License:** Everything in `beichenmc` (`crates/*`, `xtask`, `fuzz`, `crates/plugin-bindings`, `crates/plugin-fmt`, `crates/plugin-fixtures`, root `LICENSE`) is MIT-licensed.
- **Zero deployable plugins or GPLv3 bridges in core:** Deployable WASM plugins and optional GPLv3 addons (such as the standalone `beichen-paper-bridge` JVM bridge) live in their own repositories outside `beichenmc`. Only the shared MIT guest SDK crates (`crates/plugin-bindings`, `crates/plugin-fmt`), WIT definitions (`crates/plugin-host/wit*`), MIT native ABI/host glue (`crates/beichen-native-abi`, `crates/beichen-native-host`), and non-production test fixtures (`crates/plugin-fixtures`) belong in core.
- **Clean-room plugin interoperability:** Any public MIT plugin targeting `beichenmc:plugin` MUST be written independently from public behavior specs, command/permission schemas, config/SQL layouts, or open wire protocols. Never decompile, copy, or line-by-line translate GPLv3, AGPL, or proprietary Java plugins or their language catalogs/help pages. Avoid `"port of"` / `"derived from"` framing, use generic functional naming (`beichen-<function>`), and include an `## Interoperability Notice` in the plugin's `README.md`.
- **No secrets or private infra:** Keep `beichenmc` free of private hostnames/domains, personal PII, secrets, `.env` files, or private keys (`*.key`, `*_ed25519`).

---

## 3. Repository Map & Key Docs

Read the relevant reference doc before changing a subsystem:

- [`README.md`](README.md) — quick start, deployment modes (`online-mode=true` standalone vs. proxy-fronted), config files, and full 50-crate inventory.
- [`ARCHITECTURE.md`](ARCHITECTURE.md) — tick loop, threading, parallel entity ticking, chunk I/O, and runtime data model.
- [`docs/plugin-api.md`](docs/plugin-api.md) — complete WebAssembly Plugin SDK reference (our equivalent of the Bukkit/Paper API).
- [`SECURITY.md`](SECURITY.md) — trust boundaries, `.cwasm` verification, SSRF/egress hardening, and 19-target `fuzz/` suite.
- [`deploy/proxy/README.md`](deploy/proxy/README.md) — `beichenmc-proxy` (Java 1.20–26.4 + native Bedrock/WebRTC) and Velocity modern forwarding templates.

**Core subsystem layout:**
- **Protocol, Data & World:** `crates/nbt`, `crates/data`, `crates/protocol`, `crates/random`, `crates/world`, `crates/worldgen`, `crates/worldgen-vanilla-aot`, `crates/physics`, `crates/rules`, `crates/loot`, `crates/advancements`, `crates/ai`, `crates/beichen-world`.
- **Server & Gameplay:** `crates/beichen-online-auth`, `crates/beichen-net`, `crates/beichen-state`, `crates/beichen-player`, `crates/beichen-menu`, `crates/beichen-combat`, `crates/beichen-commands`, `crates/beichen-gameplay-world`, `crates/beichen-mobs`, `crates/beichen-anticheat`, `crates/paper`, `crates/server` (`beichenmc`).
- **Edge Proxy & Bedrock:** `crates/beichen-proxy` (`beichenmc-proxy`), `crates/beichen-via`, `crates/beichen-bedrock`, `crates/beichen-geyser`, `crates/beichen-auth`, `crates/beichen-bans`, `crates/beichen-telemetry`.
- **WASM Plugin Runtime, Native ABI & Guest SDK:** `crates/plugin-host`, `crates/plugin-bindings`, `crates/plugin-fmt`, `crates/plugin-types`, `crates/plugin-compile`, `crates/beichen-plugin-bridge`, `crates/beichen-native-abi`, `crates/beichen-native-host`.
- **Testing, Replay, Profiling & Tooling:** `crates/testkit`, `crates/sim`, `crates/parity-probe`, `crates/fault`, `crates/profiler`, `crates/tile-gen`, `crates/replay-rec`, `crates/replay-wasm`, `crates/vanilla-extract`, `xtask`, `fuzz/`.

---

## 4. WebAssembly Plugin API & WIT Freeze Rules

BeichenMC’s plugin API is the **WebAssembly Component Model (`wasm32-wasip2`)** contract in `crates/plugin-host/wit*/` paired with the MIT guest SDK crates `beichen-plugin-bindings` and `beichen-plugin-fmt` plus a `plugin.toml` manifest.

- **Building an external plugin:** Create a standalone `cdylib` crate depending on `beichen-plugin-bindings` and `beichen-plugin-fmt` pinned to a `beichenmc` release tag (e.g. `tag = "v0.3.2-mc26.4"`), implement `beichen_plugin_bindings::Guest`, export via `bindings::export!(MyPlugin with_types_in bindings);`, declare commands/permissions in `plugin.toml`, test on host (`cargo test --target <host-triple>`), and build with `cargo build --release --target wasm32-wasip2`.
- **Core WIT package is frozen (`beichenmc:plugin@0.14.0`):** `crates/plugin-host/tests/wit_surface.rs` pins the normalized SHA-256 of `crates/plugin-host/wit/` and verifies bidirectional sync with `docs/plugin-api.md`. **Never edit a frozen `0.14.0` `.wit` file in place.**
- **Adding new plugin hooks:** Add a standalone, optional, additive WIT package under `crates/plugin-host/wit-<extension>/` (following `wit-block-physics`, `wit-item-meta`, `wit-tick-batch`, `wit-bedrock`, `wit-anticheat`, etc.), expose bindings in `crates/plugin-bindings/src/lib.rs`, wire host support in `crates/plugin-host` and `crates/beichen-plugin-bridge`, document every function and type in `docs/plugin-api.md`, and add an independent SHA-256 freeze test in `crates/plugin-host/tests/wit_surface.rs`.

---

## 5. Performance & Security Invariants

- **Tick-thread performance:** Avoid O(players²) per-tick loops, unconditional per-player packet broadcasts, and hot-loop heap allocations. Cache, diff, or amortize periodic work, and keep blocking I/O (HTTP, SQL, Mojang auth, disk saves) off the tick thread.
- **Security fail-closed gates:** Preserve mutual exclusion between `online-mode=true` and proxy `forwarding`, `.cwasm` `O_NOFOLLOW` + SHA-256 `manifest.txt` + `target_cpu` allowlist verification, SSRF-blocked plugin HTTP egress, and pre-play connection/rate limits.
- **Keep `Cargo.lock` in sync:** CI runs with `--locked`. Update `Cargo.lock` whenever `Cargo.toml` dependencies or versions change.

---

## 6. Build & Verification Quick Reference

```bash
# 1. Zero-asset CI checks (requires only Rust — zero Java / zero Mojang assets)
cargo run --locked -p beichen-vanilla-extract -- check-eula
cargo test --locked -p beichen-vanilla-extract
cargo test --locked -p beichen-plugin-host --test wit_surface
cargo check --locked --workspace --exclude worldgen-vanilla-aot
cargo check --locked -p beichen-server --no-default-features
python3 tools/parity/notices_check.py

# 2. Extract local vanilla 26.4 data into ./vanilla-data/ (one-time per host/checkout)
cargo run -p beichen-vanilla-extract -- extract --accept-eula --out ./vanilla-data

# 3. Run data-dependent integration & proxy/Bedrock test suites
cargo test -p beichen-testkit
cargo test -p beichen-proxy -p beichen-via -p beichen-bedrock -p beichen-geyser -p beichen-auth -p beichen-bans
```
