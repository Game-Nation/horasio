# LOOP ledger (<= 150 lines; older turns archived in docs/LOOP-ARCHIVE.md)

## QUEUE
- HYBRID (top): mod-group bisect on the connectivity-free base: minus-conn-emote, minus-conn-road, minus-conn-supp at 48 bots, one run each (dispatched in parallel)
- HYBRID: which mod group costs ~27 ms steady p99 (only after the drop cause is known; minus-cgm is a dead end)
- STUDY: first port from valence/ferrumc (MIT), NOTICE entry, bench number
- STUDY (top): pick one idea from valence or ferrumc (MIT) for chunk/packet send; reimplement in native/ with NOTICE; A/B alternating on the 44-bot setup
- LOAD: replicate 44 bots x2 and 46 x2 (bar confirmation), dispatch in parallel
- MEM: ZGC pause replicate only if ZGC stays an arm
- MEM: re-run ZGC at 48 bots once so the fixed parser reports ZGC pauses (only if ZGC is still an arm we keep)
- LOAD (top): replicate 44 bots x2 more (confirm the bar), and 46 x2; dispatch in parallel
- STUDY: port one permissive Rust idea (Hyperion/Valence, Apache/MIT) with NOTICE entry; measure on a bench, not on the server yet
- LOAD (top): find the player count where steady p99 < 50 ms holds (ladder 20, 28, 36, 48 with ramp input), one dispatch each
- TICK (next lane after LOAD): the join-path tick cost at 48 bots; profile with alloc_profile=true at 48 bots
- HYBRID: second hybrid base on the same runner, same load
- TICK (parked): stream hotspot is inside Forge event post; needs an own listener, not a rewrite
-  replace one stream in the join path with an explicit loop (find via tools/ci/bench/oxiprobe or alloc JFR), A/B alternating in one job (3 runs per arm) [top]
- LOAD: 19-gameplay-jar hold test with 20 bots as the strict bar (owner set after connectivity removal)
- INFRA: make mod-jar rustc error readable (tee to summary, commit tail)
- HYBRID: second hybrid base on the same runner, same load

## DEAD ENDS
- Rust light kernel as the main gain (~1.2% wall time, run 50135212492)
- G1 vs ZGC vs ParallelGC; view-distance 4 vs 6 (noise, runs 50140914174..50342585207)

## OWNER
- 2026-12-18: GH_AGENT_TOKEN in Actions is the only token in use; the chat token is gone. Only gameplay mods are strict; connectivity-2.4 is removed now (default mods_mode=minus-conn stays). Other non-gameplay jars may be removed when they hurt. Do not try the 20-jar set again.

## STARTING FACTS
- See docs/BRIEF.md "STARTING FACTS". OPEN (c) resolved: the owner-mods download step passes with GH_AGENT_TOKEN (run 50351453509).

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
8 | DONE | MEM | no gain shown. 48 bots, minus-conn, 300 s, all success, 0 dropped, all 48 joined.
  ZGC (steady p99 mean / worst / max ms): 50368629480 71.578/546.932/1136.635; 50368646961 51.212/350.267/1166.041; 50368663149 50.941/388.367/1600.471. Medians 51.2 / 388.4 / 1166.0.
  G1 (same): 50368681985 53.512/403.000/1251.551; 50368698934 53.164/409.895/2316.973; 50368718378 36.952/280.879/1816.004. Medians 53.2 / 403.0 / 1816.0.
  G1 earlier 50365056563 77.472/625.840/1472.745 (not in the same block, kept as data). 4-run G1 median 53.4; 5-run ZGC median 51.2: ranges overlap, no difference.
  GC: G1 pauses 37 per run, max 77-78 ms, share 0.22-0.27%, alloc 59-68 MB/s, 0 full GC. ZGC pauses reported 0 (parser bug: ZGC pause lines carry GC(n) prefix); fixed in the next commit, so ZGC pause numbers are NOT measured. ZGC alloc 74-80 MB/s (cycle lines parsed OK).
  Decision: default stays G1. Steady p99 at 48 is ~51-53 ms median, above the 50 ms target.
9 | START | LOAD | find bot count where steady p99 median < 50 ms: bots 32, 40, 44, two runs each, minus-conn, 300 s, dispatched in parallel
9 | DONE | LOAD | bot sweep, minus-conn, 300 s, view-distance 6, G1, all success, 0 dropped, all joined. Steady p99 mean (run 1 / run 2, ms): 32 bots 50370503606 29.153, 50370520733 38.625; 40 bots 50370537676 24.113, 50370555588 57.022; 44 bots 50370572693 40.735, 50370589568 26.791. Medians: 32 33.9, 40 40.6, 44 33.8; 48 bots (turns 6-8) 51-53. Worst p99 windows 44: 301.0 and 167.6; max 795 and 968 ms. Caveat: alloc_mb_s null in these six runs because turn 8's gc_summary change skipped G1 lines; fixed in the next commit (checked on a synthetic G1 sample: pauses 2, alloc 48.35 MB/s). Pause counts and join numbers are unaffected. Decision: 44 bots is the working bar candidate (two runs both below 50 ms mean); 48 is above. Needs replicate before it is called a bar.
10 | START | STUDY | search GitHub for Minecraft+Rust projects (incl. ForgeRust, Forge/NeoForge/Fabric); record licence and the one idea to port next into docs/study/MC-RUST-SEARCH.md
10 | DONE | STUDY | research only, measured nothing. Search gave 8 Minecraft-Rust repos; 6 are no-licence (not copyable), 2 unrelated. Permissive Rust MC projects already in docs/study (horizon-server, feather, ferrumc, valence, hyperion, pkmc, picolimbo, spinel, bamboo, mchprs, gritmc, beichenmc). Written to docs/study/MC-RUST-SEARCH.md. Next: first port of an idea from a permissive project, with a bench number.
11 | START | HYBRID | control: what the owner mod set costs. mods_mode=none (vanilla Forge, no mods) at 48 bots, minus-conn 48 bots baseline already 3 G1 runs (51-53 ms median); 2 runs of none dispatched in parallel
11 | DONE | HYBRID | control found the mod set's cost. 48 bots, view-distance 6, 300 s, G1, vanilla Forge (mods_mode=none): 50516000497 and 50516011631, both success, 48/48 joined, 0 dropped. Steady p99 mean 25.314 and 24.375 ms (median 24.8); worst window 109.1 and 125.6 ms; max 1954 and 1412 ms. GC 68-70 pauses, max 75-95 ms, 0 full GC, GC share 0.384-0.385%, alloc 180-198 MB/s, heap 3 GB. Mod set (minus-conn, same settings, turns 6-8): median steady p99 51-53 ms. So the 19 mods roughly double steady p99 at 48 bots (about +27 ms). Caveat: control has no mods, so alloc and GC are not comparable to the mod arm. Kept: nothing (measurement). Next: find which mod group costs the 27 ms (minus-cgm, minus-emote, minus-road, minus-supp, one run each at 48 bots).
11 | DONE-2 | HYBRID | mod-group bisect at 48 bots (G1, view 6, 300 s): minus-cgm 50516961296 failure (no Done in 300 s; mixin error: vehicle classes missing; known dead end, do not retry). minus-emote 50516970465, minus-road 50516979995, minus-supp 50516989009: all success, but joined 48 and still_connected 0, dropped_during_hold 48 (every bot lost during the hold). Their windows (p99 mean 47.5 / 28.1 / 33.7 ms) are therefore NOT valid load numbers. Cause not visible: the summary step does not print HOLD_JSON errors. Action: add errors and error_counts to the summary step (INFRA), then re-run one arm (minus-emote) to read the cause.
12 | START | INFRA | print HOLD_JSON errors and error_counts in the step summary and notice; re-run minus-emote 48 bots (the arm that dropped 48/48 in run 50516970465) to read the cause
12 | DONE | INFRA | cause found for the 48/48 drops. minus-emote 50517971770 (success, 48 joined, 0 still connected, 48 dropped, errors keepAliveError x48). The three minus-emote/road/supp arms were not connectivity-free: they keep connectivity-2.4, the mod that breaks keepalive (turn 1, runs 50026429723 etc). So their windows are invalid. Also a mixin warning: AbstractServerEmotePlay class missing. Fix: new modes minus-conn-emote, minus-conn-road, minus-conn-supp (connectivity removed plus one group). Kept: error printing in the summary (commit before this one).
