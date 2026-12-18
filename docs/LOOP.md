# LOOP ledger (<= 150 lines; older turns archived in docs/LOOP-ARCHIVE.md)

## QUEUE
- LOAD: find the keepAlive cause inside the 20-jar set: bisect by removing connectivity-2.4 only (already known) vs a 20-jar set with connectivity patched out of the per-packet path (own mixin, our jar only) [top]
- INFRA: make mod-jar.yml error readable (tee exact rustc error to $GITHUB_STEP_SUMMARY, commit tail to a branch) = OPEN (a)
- HYBRID: pick one other hybrid base on the same runner type; same load; GC share, p99, RSS
- MEM: measure RSS and alloc rate per arm at --memory=4g (docker) with the 19-jar set
- TICK: allocation hot spots in streams/method handles (~30% of allocations): replace one with a plain loop, A/B alternating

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
