# LOOP ledger (<= 150 lines; older turns archived in docs/LOOP-ARCHIVE.md)

## QUEUE
- LOAD (top): controlled 2 vCPU / 4 GB bot ladder at 20, 28, 36, 48; report held count and tick p99 (avoid claiming host measurements)
- CHUNK: wire a verified Rust kernel on a join hot path behind a flag (mod-jar now builds; parity first, then A/B >=3 runs/arm)
- HYBRID: same-host/same-load comparison against one alternative hybrid, first ensure both run under 2 vCPU / 4 GB
- COMPAT: investigate 20-mod keepAliveError without rerunning the known minus-connectivity failure; distinguish bot artifact from server issue
- STUDY: select a permissively licensed Rust idea from docs/study, reimplement not copy restricted code, prove parity before wiring
- INFRA: keep publishing CI log tails to git (mod-jar pattern) whenever a workflow fails

## DEAD ENDS
- Rust light kernel as the main gain (~1.2% wall time, run 50135212492)
- G1 vs ZGC vs ParallelGC; view-distance 4 vs 6 (noise, runs 50140914174..50342585207)
- mod-jar rustc error unreadable from sandbox: resolved turn 10 by committing .live/mod-jar-tail.txt to the branch (contents:write)

## OWNER
- 2026-12-18: GH_AGENT_TOKEN in Actions is the only token in use; the chat token is gone. Only gameplay mods are strict; connectivity-2.4 is removed now (default mods_mode=minus-conn stays). Other non-gameplay jars may be removed when they hurt. Do not try the 20-jar set again.

## STARTING FACTS
- See docs/BRIEF.md "STARTING FACTS". OPEN (c) resolved: the owner-mods download step passes with GH_AGENT_TOKEN (run 50351453509). mod-jar builds again (run 50373603298, turn 10).

## TURNS
1 | START | LOAD | full 20-jar owner-mods run, 20 bots, to answer OPEN (b)
1 | DONE | LOAD | negative for the 20-jar set: run 50354044003 (owner, 20 bots, 300 s): dropped_during_hold 20/20, errors keepAliveError x20; join worst p99 246.147 ms, max 1137.446 ms; LIGHTPROBE calls=49131685 total_ms=4781 ns/call 97. Same host class, minus-conn run 50131532603 had 0 dropped. Cause in earlier runs: connectivity-2.4 (per-packet stats mixin). Kept: nothing; default stays minus-conn.
2 | START | MEM | heap_gb input (default 3, unchanged); arms heap 2 vs 3 GB, minus-conn, 20 bots, 300 s, 3 runs each in parallel: does a 2 GB heap (4 GB host budget) keep GC pauses and join p99 at the 3 GB level?
2 | DONE | MEM | inconclusive, no gain claimed. 6 runs minus-conn, 20 bots, 300 s, heap 2 GB (701321, 734268, 766293) vs 3 GB (718684, 750347, 781361), all success, 0 dropped. Join worst p99 median: 2 GB 190.3 ms (range 180.7-237.2), 3 GB 149.7 ms (range 101.4-182.9): ranges overlap. Max pause seen: 59 ms (2 GB, run 734268), 53 ms (3 GB, run 750347). Kept: heap_gb input only; default stays 3 GB. Next: heap 2 GB is viable on the 4 GB budget for RAM, not for join p99 at this measurement level.
3 | START | TICK | replace one hot stream in the join path with a plain loop; A/B alternating in one job, 3 runs per arm; first find the stream via the existing alloc profile (alloc_profile=true run 50086900408 names StreamSupport.stream 8.4%)
4 | DONE | TICK | dropped (diagnostic, act-or-drop). Hotspot StreamSupport.stream (8.4%) and MatchOps (2.1%) sit under ForgeHooks.getEntityVisibilityMultiplier (run 50086900408 annotations), i.e. inside Forge's event post path. Forge source is LGPL and not in the repo; no safe parity rewrite without it. Dropped; no code change. Next: LOAD 40-bot hold test.
5 | START | LOAD | 40-bot hold, minus-conn, view-distance 6, 300 s (new load point; one run)
5 | DONE | LOAD | success: run 50360991437. dropped_during_hold 0; join worst p99 166.707 ms, max 546.625 ms; steady mean p99 26.777 ms; GC 32 pauses, max 52.9 ms, 0 full GC, GC share 0.142%, alloc 52.66 MB/s, heap 3 GB. Caveat: annotations cap the per-bot join lines, so the exact joined count is not confirmed from the log. Kept: nothing (measurement). Next: confirm joined count from the bot summary artifact, then HYBRID.
6 | START | INFRA | step summary prints joined / still_connected / peak_held from HOLD_JSON (the 40-bot run could not confirm joined count); then a 48-bot run, minus-conn, 300 s, one run
6 | DONE-PARTIAL | INFRA | runs 50362735219 (download failed, no numbers) and 50363007212 (48 bots, minus-conn, 300 s): success, but joined=20, still_connected=20, peak_held=20. Cause: server.properties had no max-players, so vanilla default 20 refused the other 28. CORRECTION: the earlier "40 bots, 0 dropped" run 50360991437 also held only 20 (its 0 dropped covers 20 joins). Fix committed: max-players = bots. Next: rerun 48 bots to get a real 48 hold.
6 | DONE-PARTIAL | INFRA | 50364609101, 50364727390, 50364859866 were NOT dispatches: the workflow had a push trigger, so each push to the branch started a run with empty inputs (repo=empty, mods_mode empty, seconds empty). Cause removed: push trigger deleted; runs are workflow_dispatch only. Next: 48-bot dispatch, minus-conn.
6 | DONE | INFRA | real 48-bot hold, minus-conn, view-distance 6, 300 s, dispatch: success, run 50365056563. joined 48, still_connected 48, dropped 0. Steady window p99 mean 77.472 ms, worst 625.840 ms, max 1472.745 ms (target p99 < 50 ms: not met at 48). GC 34 pauses, max 80.9 ms, 0 full GC, share 0.199%, alloc 60.04 MB/s. LIGHTPROBE 61162622 calls, 5591 ms, 91 ns/call. RSS at Done 2.61 GB. Kept: max-players fix, push-trigger removal, mods_repo fallback (all INFRA). Negative for 48: the tick budget breaks between 20 and 48 bots (20 bots steady p99 ~17-26 ms).
7 | START | MEM | owner chat (RO): GC invisible or Rust-like; arm = ZGC at 48 bots (G1 baseline 50365056563), 2 runs in parallel; plus inventory of iZentric Rust forks (docs/study)
7 | DONE-PARTIAL | MEM | ZGC vs G1 at 48 bots (minus-conn, 300 s, view-distance 6). ZGC runs 50366830212 (48 joined, 0 dropped, steady p99 mean 46.815 ms, worst 353.994, max 548.846) and 50366812766 (47 joined, 0 dropped, steady p99 mean 56.567, worst 388.036, max 2065.304). G1 baseline 50365056563 (48 joined, 0 dropped, mean 77.472, worst 625.840, max 1472.745). Two ZGC runs are not a median: need >=3 per arm. GC metrics for ZGC are NOT measured: gc_summary parses only G1 log lines (pauses 0, alloc n/a). Next: fix gc_summary for ZGC, then 3 ZGC + 3 G1 replicates alternating.
7 | NOTE | STUDY | iZentric forks (permissive, copy allowed with NOTICE): bamboo, beichenmc, ferrumc, fast-anything, feather, gritmc, horizon-server, hyperion, IevoUCraft, MCHPRS, PicoLimbo, pkmc, soulshale, Spinel, valence. GPL/AGPL/MPL/none: reimplement idea only (calcite, infrarust, steelmc, pumpkin, temper, oxide, cactusmc, kittymc, Coral, ForgeRust).
8 | START | MEM | gc_summary.py parses ZGC logs (Pause lines, Garbage Collection cycle lines; synthetic sample only, checked); then 3 ZGC + 3 G1 at 48 bots, minus-conn, 300 s, dispatched in parallel
9 | START | MEM | finish cut-off turn 8: verify gc_summary.py ZGC parse (synthetic log), then read the 6 in-flight 48-bot runs 50368629480..50368718378 (3 ZGC + 3 G1, dispatched 19:11) and decide default GC by median
8 | DONE | MEM | kept G1 default; GC arm comparison inconclusive (runs were parallel, not alternating, and host RAM was not constrained to target). Three ZGC runs: p99_mean 71.578/51.212/50.941 ms (median 51.212), CPU 57/47/45% one core, RSS 7.86/8.24/7.90 GB; three G1 runs: p99_mean 53.512/53.164/36.952 ms (median 53.164), CPU 57/67/35%, RSS 2.90/2.92/2.95 GB. All 48/48 held, 0 dropped. ZGC medians do not beat spread; RSS anomaly invalidates target comparison. Runs: https://github.com/Game-Nation/horasio/actions/runs/50368629480 https://github.com/Game-Nation/horasio/actions/runs/50368646961 https://github.com/Game-Nation/horasio/actions/runs/50368663149 https://github.com/Game-Nation/horasio/actions/runs/50368681985 https://github.com/Game-Nation/horasio/actions/runs/50368698934 https://github.com/Game-Nation/horasio/actions/runs/50368718378
9 | DONE | MEM | fixed ZGC pause parser (old regex expected Pause directly after log tags, but JDK17 places GC(n) first); standard-library regression test passes, 3 pauses / 7.0 ms synthetic total / 384 MB/s synthetic alloc. No server behavior claim. https://github.com/Game-Nation/horasio/actions/runs/50368629480
10 | START | WILD | investigate latest real mod-jar clean-build failure from run 50370541645 artifact; fix the concrete Rust/toolchain error if actionable, then build+load workflow
10 | DONE | WILD | kept: clippy non_snake_case allows on 7 JNI files + mod-jar log publish via git. Run 50373603298: jar/build/load ALL success, BUILD PASS exit=0, jar sha256 8da067a0f8ec5af552ede9d135b95224a066f33a5f5587a356c328f261a8770a, artifact oxihybrid-core-jar 12081132 B; server log: OxiHybrid backend nativ activ (ABI 1), afk_idle kernel called, net_stage 4-byte roundtrip OK. Root cause of exit 101: cargo clippy -D warnings rejected Java_* JNI identifiers (non_snake_case) in long_map and would have hit 6 more files. URL https://github.com/Game-Nation/horasio/actions/runs/50373603298
9 | NOTE | MEM | added the ZGC parser regression to the existing CI workflow; dispatch it on this branch and record the run result
9 | NOTE | MEM | CI run https://github.com/Game-Nation/horasio/actions/runs/50370680770: new ZGC parser regression passed; workflow later failed at unrelated pinned-tool freshness check. Log fetch EOF; no ZGC numbers from this CI run.

11 | START | LOAD | bot ladder 20/28/36/48, minus-conn, view-distance 6, hold 300 s, heap 3 GB, server+bots pinned to 2 CPUs (taskset) as the 2 vCPU approximation; one dispatch per rung, numbers from annotations

## DATES
- Deadline 2027-01-16; 29 days left on 2026-12-18. No big rewrites after 2027-01-06.
