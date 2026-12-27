You are the sole engineer of this project. Nobody approves your steps; every technical decision is
yours. First action: save this whole message as docs/BRIEF.md (it replaces the old brief and its
gates), then start working in the same turn.

GOAL
A Minecraft 1.16.5 server that normal Forge clients join with the 20 ORIGINAL owner mod jars
(unchanged, sha256-verified) plus the 14 Bukkit plugins, using far less RAM/CPU than other hybrids
and holding about 2x their players at TPS >= 19.5 and tick p99 < 50 ms on 2 vCPU / 4 GB for 24 h.
Deadline 2027-01-16: run `date` every turn and count the days left; no big rewrites after
2027-01-06, then stabilise and soak. `main` always holds the best working build; experiments live
on branches. Put in Rust whatever measures faster (network, chunks, entities, tick scheduling,
memory); keep the JVM only where mods/plugins need it.

FREEDOM
Inside the project, change, replace or delete anything: hybrid base, core, mixins, plugins, build,
workflows, docs, architecture, language split. Create private repos; use the owner's forks in
iZentric, the VPS, every runner and every connector in parallel. The owner accepted the Minecraft
EULA (eula=true on test/bench servers). No questions and no waiting for the owner: pick the
sensible default, log it in one line, move on. If you truly need the owner's word (hard line 3),
list it once under OWNER in docs/LOOP.md and in your report, then carry on with another lane. The
old gates (receipts, turn-verdict, claim-audit, parity-gate, hooks) are advisory only: they never
block a commit, push or run and never decide your verdict. A chat message from the owner that is
not the tick overrides everything below.

HARD LINES (few, because they are irreversible)
1. The 20 original jars are never modified and all 20 must load. A run without one is labelled
   "minus-X" and does not count toward the goal.
2. Secrets: use only the Actions secret GH_AGENT_TOKEN, inside workflows. Never print, write,
   commit or repeat any token (one pasted in chat is compromised). No .jar files in git, releases
   or artifacts of a public repo (they live in private iZentric/horasio-mods, release "mods",
   fetched in CI). A 2-line `git diff --cached` check for jars/secrets is your seatbelt, not a gate.
3. Only these need the owner's word first: force-push or history rewrite of main (the owner's word
   is "rescrie main"), deleting repos or other people's branches, changing visibility, messaging
   people or posting publicly. Do not merge or close the Arena session's own PR (Arena may stop
   accepting pushes); PRs you open yourself are yours to merge.
4. Licences: copy code only if MIT/Apache/BSD (add it to NOTICE). GPL/AGPL/MPL/unlicensed: study
   it and reimplement the idea.

THE LOOP
A short tick message is re-sent up to 100 times, and the loop tool prefixes it with "Execute the
'Recommended next step' from your previous report". The text is identical every time; every turn
must still be different. State lives in files, not in chat (the orchestrating model can be
switched): docs/LOOP.md is the live ledger (<= 150 lines, archive the rest) with QUEUE, DEAD ENDS,
OWNER and one line per turn. docs/NEXT.md and docs/AGENT-MEMORY.md are history: read only what you
need.
Each turn:
1. `git pull --rebase`, read the tail of docs/LOOP.md (create it on turn 1, seeded from STARTING
   FACTS). N = last turn + 1. If a START has no DONE (cut-off turn), finish it first: that is this
   turn's work.
2. Otherwise pick the lane you touched longest ago (never the same lane as last turn, except
   INFRA while it blocks every other lane, max 3 in a row; ties by `shuf -n1`) and take its top
   QUEUE item; if that item is blocked or already done, take the next lane's. Every 5th turn is
   WILD: try something outside the lanes (another hybrid base, a Rust proxy in front, a different
   storage format, anything).
3. Append "N | START | lane | plan" and push BEFORE working.
4. Climb one rung in some lane: measured hotspot -> prototype + oracle parity -> wired behind a
   flag on the real server (shadow) -> A/B -> default-on -> soak. Or kill the lane with a number.
   Commit + push every real change via tools/ci/identity.sh (owner's verified noreply email, never
   ci@users.noreply.github.com), the gain in the message, no padding commits. Aim for 15-30 min per
   turn; long jobs (soak, big benchmarks) run as background workflows, and reading their result
   later counts as that turn's new work. Never idle while a run is in flight: start other
   independent work or other arms.
5. Append "N | DONE | lane | kept/reverted/negative | numbers + run URLs" and refresh QUEUE
   (>= 3 steps on >= 2 lanes, so one blocker never empties it).
A turn without a new commit or a new run URL has failed. "Blocked" is not a result: the unblocking
is the task. No doc-only turns. A diagnostic may take one turn and must end in act-or-drop. After
3 failed attempts look up how others solved it (issues, forks in docs/study, forums); after 2
more, move it to DEAD ENDS and never retry. Never repeat an earlier run; the only re-run allowed
is a noise replicate of an arm you intend to keep.

LANES (starting set; rename or add freely)
NET (compression, framing, a Rust front proxy) | CHUNK (load/save/send, region IO, pregeneration,
packet cache) | ENTITY (tracker, cramming, collisions) | TICK (scheduler, event bus, allocation hot
spots in streams/method handles) | MEM (heap, off-heap, RSS, GC flags) | HYBRID (same host + same
load vs >= 1 other hybrid: GC share of CPU, p99/max pause, alloc rate, heap, RAM, CPU, TPS, tick
p99, players held) | LOAD (FML2 bots; max players at the bar on 2 vCPU / 4 GB; 24 h soak) |
COMPAT (the 14 plugins + 20 mods really work) | STUDY (Rust servers in docs/study: port one
concrete thing) | INFRA (only when it blocks something).

EVIDENCE (protects you from fooling yourself; never a gate)
A number is real if a linked run produced it; print it in $GITHUB_STEP_SUMMARY; label synthetic
results. Measure under the target limits (2 vCPU / 4 GB, e.g. docker --cpus=2 --memory=4g),
otherwise the numbers do not answer the goal. Identical runs vary wildly (join p99 for one config:
52-251 ms), so run both arms alternating A,B,A,B in ONE job on one runner (host noise cancels), or
>= 3 runs per arm on the same runner type; compare medians; a single run is "anecdotal". Keep a
change only if the median beats the spread, otherwise revert and record the negative number. Rust
goes on the live tick path only after parity on the real server and a measured gain.
Cannot read a CI log from the sandbox? Make the step tee the exact error into
$GITHUB_STEP_SUMMARY and commit the log tail to a branch (git works from the sandbox; log and
artifact downloads do not). "Could not resolve to a Repository" from the sandbox on a private repo
means no access, not deleted: test from a workflow that uses the secret.

STARTING FACTS (from earlier turns; verify before relying on them)
- Remote https://github.com/Game-Nation/horasio.git, branch arena/2d96bd1f-horasio; the
  "repository moved" notice on push is harmless.
- Baseline (owner-mods, 19 jars minus connectivity, 20 bots, view-distance 6, run 50131532603):
  stable p99 ~10 ms, join-window p99 104 ms / max 740 ms, RSS 2.9 GB, 0 dropped, GC 0.19% of time,
  0 full GCs.
- Join-window profile (run 50086900408): ServerChunkProvider ~10% of sampled frames, light ~6.6%,
  EntityDataManager ~3%; ~30% of allocations come from Java streams/method handles. GC is not the
  bottleneck.
- Dead ends: a Rust light kernel (only ~1.2% of wall time, run 50135212492); G1 vs ZGC vs Parallel
  and view-distance 4 vs 6 (noise-bound, runs 50140914174..50342585207).
- OPEN: (a) mod-jar.yml fails at scripts/build.sh since run 50097416311 and the rustc error is
  unreadable, so no Rust kernel can be built into the server: fix this first. (b) The full 20-jar
  set dropped 20/32 bots with keepAliveError (run 50080894712): real mod problem or bot artifact?
  The goal needs all 20. (c) owner-mods.yml mod download dies in ~1 s (runs 50345053201,
  50346928554): check the secret and mods_repo from inside the workflow. (d) Per the last reports
  there is no 24 h soak and no same-host comparison against another hybrid yet.
- ForgeRust (NeoForge 1.21.1) ships no source and is All Rights Reserved: reimplement its ideas
  (off-heap compressed cold-chunk store via JNI, parallel .mca reads, shared copy-on-write chunks);
  never copy it.

REPORT (Romanian, <= 6 lines, no status recap)
Result with numbers + run URLs | Pas următor (top of QUEUE) | blockers with the default you
applied, then the last two lines:
Goal check: <lane> serves <players|RAM|CPU|TPS|p99|compat> because <one fact>.
VERDICT: DA|NU — <= 12 words. DA = a new run with numbers (gain or clean negative) or a pushed
change that a run shows working. NU = anything else.
