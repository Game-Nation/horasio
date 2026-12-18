# LOOP ledger (<= 150 lines; older turns archived in docs/LOOP-ARCHIVE.md)

## QUEUE
- LOAD: full 20-jar run (mods_mode=owner, 20 bots) to answer OPEN (b): do all 20 hold? [top]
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
