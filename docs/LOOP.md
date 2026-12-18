# LOOP ledger (<= 150 lines; older turns archived in docs/LOOP-ARCHIVE.md)

## QUEUE
- TICK: replace one stream in the join path with an explicit loop (find via tools/ci/bench/oxiprobe or alloc JFR), A/B alternating in one job (3 runs per arm) [top]
- LOAD: connectivity isolation (own mixin in our jar only) and 20-jar hold test
- INFRA: make mod-jar rustc error readable (tee to summary, commit tail)
- HYBRID: second hybrid base on the same runner, same load

## DEAD ENDS
- Rust light kernel as the main gain (~1.2% wall time, run 50135212492)
- G1 vs ZGC vs ParallelGC; view-distance 4 vs 6 (noise, runs 50140914174..50342585207)

## OWNER
- (none yet)

## STARTING FACTS
- See docs/BRIEF.md "STARTING FACTS". OPEN (c) resolved: the owner-mods download step passes with GH_AGENT_TOKEN (run 50351453509).

## TURNS
1 | START | LOAD | full 20-jar owner-mods run, 20 bots, to answer OPEN (b)
1 | DONE | LOAD | negative for the 20-jar set: run 50354044003 (owner, 20 bots, 300 s): dropped_during_hold 20/20, errors keepAliveError x20; join worst p99 246.147 ms, max 1137.446 ms; LIGHTPROBE calls=49131685 total_ms=4781 ns/call 97. Same host class, minus-conn run 50131532603 had 0 dropped. Cause in earlier runs: connectivity-2.4 (per-packet stats mixin). Kept: nothing; default stays minus-conn.
2 | START | MEM | heap_gb input (default 3, unchanged); arms heap 2 vs 3 GB, minus-conn, 20 bots, 300 s, 3 runs each in parallel: does a 2 GB heap (4 GB host budget) keep GC pauses and join p99 at the 3 GB level?
2 | DONE | MEM | inconclusive, no gain claimed. 6 runs minus-conn, 20 bots, 300 s, heap 2 GB (701321, 734268, 766293) vs 3 GB (718684, 750347, 781361), all success, 0 dropped. Join worst p99 median: 2 GB 190.3 ms (range 180.7-237.2), 3 GB 149.7 ms (range 101.4-182.9): ranges overlap. Max pause seen: 59 ms (2 GB, run 734268), 53 ms (3 GB, run 750347). Kept: heap_gb input only; default stays 3 GB. Next: heap 2 GB is viable on the 4 GB budget for RAM, not for join p99 at this measurement level.
