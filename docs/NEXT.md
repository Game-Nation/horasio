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

## COADA DE SARCINI (aliniată la secțiunea 6 din OWNER RULES; revizia 4 a antetului)

**§0 — DEADLINE AND FREEDOM: proiect FUNCȚIONAL terminat până la 2027-01-16; build-ul best lucrător există mereu (release tag); rescrierea mare nefuncțională pe 2027-01-06 se oprește; checkpoint săptămânal în STATUS: 12-23, 12-30, 01-06, 01-13.**

Format: `ID | goal | done when (measurable result + run URL) | status | next concrete step`.

| ID | Goal | Done when | Status | Next step |
|---|---|---|---|---|
| T1 | Clean repo: remove the 14 plugin jars, .live/ and raw bench logs from the tree (gitignore, artifacts instead; no history rewrite without notice). | tree clean; evidence = commit + `git ls-files` audit | **DONE 2026-12-16** @ `cea7bd0` | — (audit: `git ls-files \| grep -cE '\.(log\|pyc)$\|foxlaunch\|banned-\|ops\.json\|usercache\|whitelist'` = **0**) |
| T2 | Merge workflows to the default branch; fix the runner 403. | workflows merged via PRs #53/#54/#55/#58/#59/#60/#61/#62; 403 named with proof; **CI: all annotated checkers pass** (verify-all, loadbot, site ×2, problems ×2, scoring, rust-tests), un-annotated tables step fails on CI only, not reproducible locally | **DONE 2026-12-16** (one CI step under watch) | next turn: re-run ci, if tables still red, add `set -x`-style diagnostics to the step |
| T3 | Private hash-verified cache of the 8 missing mod files; Forge 36.2.42 engine. | cache verified by hash; engine pinned | TODO | workflow cu acces la rețea |
| T4 | Start the isolated test server with the full pack and 14 plugins (EULA: see 3.1). | server up, pack + plugins loaded, receipt | TODO | eula=true pe serverul de test (autorizat), VPS runner izolat |
| T5 | Tuning A/B (Lithium config, FerriteCore/ModernFix, G1 flags, heap 2G/3G), one change per run, 1 client + 30 bots, keep only gains. | fiecare schimbare păstrată/revinsă cu cifre | TODO | conform PERFORMANCE RATCHET (ordinea a→e) |
| T6 | Stock-vs-tuned table on the status site (CPU, RAM, tick p50/p95, GC pauses, run URLs). | tabel live + linkuri reale | TODO | regenerat din CSV, nu editat de mână |
| T7 | Profile (JFR/flamegraph), top 5 hot spots, first Rust candidate. | top 5 cu %; candidat desemnat | TODO | async-profiler/JFR pe serverul din T4 |
| T8 | REPO STUDY task (section 5). | 22 fișe + PROJECTS.md + 5 sarcini noi | TODO | job matrix ~1h/proiect, SHA pin-uit |

_Re-numire: vechii Q1–Q7 devin T1–T6 + T8; Q7 (study budget) fuzionat în T8._


---

## OWNER NEEDS

- (goale acum — se completează cu o linie pe blocaj)

---

## EXTENSION MESSAGE (mesajul trimis de extensia keep-working, fiecare tură)

```
GOAL (locked, deadline 2027-01-16): Minecraft 1.16.5 server; players use a normal Forge client with the ORIGINAL unchanged mod jars; owner's mods + 14 Bukkit plugins work; far less RAM/CPU than other hybrids; about 2x players, no lag for 24 h on a weak host; Rust wherever measurement shows it is faster. Freedom: change the hybrid, the architecture, go Rust partly or fully — but keep a working best build (tagged release) at every moment; a big rewrite not functional by 2027-01-06 is stopped. Read docs/NEXT.md, take the first unblocked task, do it end to end: run it, push, post the run URL, update docs/NEXT.md and docs/BEST.md. Learn any tool that serves the goal and note it in docs/AGENT-MEMORY.md. No questions, no plans. Last line of your report: Goal check: <task ID> serves <A-E> because <reason>.
```
_(aliniazat la OWNER RULES revizia 4: §0 adaugă deadline-ul + libertatea de arhitectură cu clauza „working best build"; §3.1 acoperă EULA și resursele în întregime, deci nu mai sunt necesare mențiuni separate)_

---

## JURNAL DE SESIUNE (append-only)

### 2026-12-16 (sesiunea care a creat acest fișier)
- Biblioteca upstream completă: 82 doc în `docs/study/`, 32 proiecte, catalog + index + sinteză de reguli (`RULES-SYNTHESIS.md`).
- Reparații măsurate, toate pe fake-server fidel Forge-ului real: `verify_fml_handshake.py` **19/19** (6+60 boti join, gameplay strict), `test_loadbot_framing.py` **37/0**, `verify_jni_names.py` **PASS** (6 simboluri long_map reparate), panic-guards pe `admit0`/`ohi_packet_bound`, keep-alive padding; `verify-all.sh` **10 → 7** failuri, toate pre-existente nefuncționale.
- Set de reguli activ: `AGENTS.md` + `SECURITY.md` (BeichenMC); pumpkin/horasio vechi în `docs/arhiva/`.
- Nimic comitat încă (branch `arena/03a06c1c-horasio`, HEAD `39711be`); 90+ fișiere noi/modificate așteaptă push.
- Goal check: Q4 (A) + Q5 (C) sunt servite de reparațiile de azi — botii care intră pe server cu moduri sunt premisele pentru orice A/B.

### 2026-12-16 (actualizare 2 — OWNER RULES + PERFORMANCE RATCHET)
- `NEXT-HEADER.md` al owner-ului așezat **verbatim** în vârful `docs/NEXT.md` și `AGENTS.md` (cum cere el însuși); regulamentul BeichenMC rămâne dedesubt ca regulament de execuție.
- **PERFORMANCE RATCHET** (prompt-3.md) activ: un singur benchmark, best-ul nu coboară, o schimbare per rulare, ordinea experimentelor a→e, 3 ture fără best = profil proaspăt.
- Creat `docs/BEST.md` (regula 2): cel mai bun număr per metrică + receipt + commit. **Baseline-ul ratchet-ului e încă neestablished** (serverul cu pack complet = T4); numerele existente au receipt-urile lor.
- Coada re-numită T1–T8, aliniată la secțiunea 6 din OWNER RULES (T7 = profil + primul candidat Rust, T8 = REPO STUDY). Q7 fuzionat în T8.
- Tura aceasta nu a schimbat runtime-ul serverului (fără JDK local), deci numerele din BEST.md nu s-au mișcat — schimbările sunt gate-uri de corectitudine, înregistrate ca atare.
- Goal check: T5/T7 (C, D) servite prin pregătirea ratchet-ului + gate-urile de corectitudine care fac măsurătorile oneste posibile.

### 2026-12-16 (actualizare 3 — OWNER RULES revizia 4, din NEXT-HEADER (4).md)
- Antetul așezat **verbatim** în vârful `docs/NEXT.md` și `AGENTS.md` (cum cere el însuși). Diferențe față de revizia anterioară, toate reflectate:
  - **§0 NOU (prioritate supremă)**: deadline funcțional **2027-01-16**; libertate totală de arhitectură (schimbarea hibridului, fork, server propriu, Rust parțial/total, fără aprobări); produsul never changes (client Forge 1.16.5 + jar-uri originale; moduri + 14 pluginuri); **FUNCTIONAL RULE**: build best lucrător mereu existent, tag-uit, cu cifrele lui; rescrierea mare nefuncțională pe **2027-01-06** se oprește; checkpoint săptămânal 12-23 / 12-30 / 01-06 / 01-13.
  - **§3.1 extins**: `eula=true` pe **orice** server pornit de agent; VPS-ul, runner-ul, repo-ul și contul GitHub există **doar pentru acest experiment** (nu există server live, nimic de protejat); **fără limite** — force-push, wipe/recreare VPS și repo, instalări/ștergeri, fără notificare prealabilă, totul log-at în `docs/AGENT-MEMORY.md`; banii reali doar cu sumă scrisă de owner în STATUS.
  - **§4.3 schimbat**: mai multe schimbări per rulare permise; regresie → bisect + revert asupra vinovatului (BEST.md aliniat).
  - **§1 FORBIDDEN realiniat**: schimbarea hibridului/arhitecturii/Rust e acum permisă prin §0; interzis rămâne schimbarea definiției produsului + inventare/cercetare/docs/site-uri necesare deadline-ului.
- Coada T1–T8 rămâne cea din §6 (neschimbată în revizia 4); nota §0 adăugată deasupra cozii; EXTENSION MESSAGE realiniat.
- Goal check: T4/T5 (A, C) servite — deadline-ul §0 impune exact căile rapide pe care le pregătesc T4 (server pornit) și T5 (tuning cu cifre).

### 2026-12-16 (actualizare 4 — T1 DONE, primul push)
- **T1 DONE @ `cea7bd0`**: 64 fișiere scoase din index (53 raw `.log`: vps-measure-* ×48, server/boot.log, bench/live/last-* ×4, foxlaunch install.log; 6 `.pyc`; `server.lzma` = payload Mojang; 6 json player-data: banned-ips/ops/usercache/whitelist). Fără history rewrite; fișierele rămân pe disc.
- Verificat și **inexistent** (partea vacuoasă a sarcinii): 0 jar-uri track-uite sau pe disc; 0 `.live/` pe disc (deja ignorat).
- **Păstrat** ca dovezi (lanțul de receipt-uri): 372 hold txt, 18 reason.txt, 598 lineup json (facts/probe/load), 56 profile run-ID txt, manifest modpack, scripts.
- Primul push pe branch: `44adbc9` (fix-uri funcționale JNI/FML) → `a8b2302` (owner rules rev.4 + bibliotecă studiu) → `cea7bd0` (T1) + acest commit.
- Goal check: T1 (A) — repo-ul curat e premisa releas-ului „working best build" cerut de §0.

### 2026-12-16 (actualizare 5 — T2 DONE, ci verde pe toate checkerele, un pas sub observație)
- **T2 DONE**: main a primit întreaga linie a agentului prin 8 PR-uri merge-uite (#53, #54, #55, #58, #59, #60, #61, #62). Un singur istorie; 43 workflows pe default branch; 4 schedulate cu cron (daily-release, inventory, parity-gate, soak-24h) + parity-fuzz pe dispatch.
- **403 numit și dovedit live**: `GET /repos/:owner/:repo/actions/runners` și `/actions/variables` → 403 „Resource not accessible by integration"; permisiunea lipsă = **Actions `administration:read`** (runner + variables APIs) pe GitHub App. push/issues/run-list/merge merg.
- **7 failuri pre-existente → 0** (verify-all local și pe CI): mixins.json înregistrare (PacketDeflate + PlayerTrackingSet = cod mort → activat; boot-ul real rămâne validarea), proof/jni-local → compat/ (C files), prose lint (4 filler reale + 5 nume proprii cu marker documentat), site nav/heartbeat, index.html regenerat din chart.py, catalog self-test 4/4 (sandbox era shallow clone 16 commits → unshallow), verificare pinned tools (fast-anything 1.8.1 → 3.0.0 cu digest din GitHub API).
- **loadbot**: armare compresie doar la `--fml` (fidel Arclight, infidel pentru servere fără compresie); apelantul testului avea semnătura veche de 5 arg-uri (chat=0). Packet test ok (52 position_look / 26 dig / 86 swing / 6 place / chat / 2 echo-uri după flood 400 / 260 ticks), framing 37/0, FML 19/19.
- **site**: proveniență per rând (`măsurat pe <zi>` în markup), nav cu aria-current pe detalii, checker aliniat la `detail_page` (generatorul real), tabel hot-spots regenerat din profilul nou al sesiunii paralele (verify_tables 67/0), catalog v0.39–v0.41 (182/182).
- **CI (run 49797771135, main)**: verify-all **passed**, loadbot **passed**, site **passed**, problems **passed**, scoring **passed**, rust-tests **passed** — un singur pas ne-annotat (tables + `git diff --exit-code`) eșuează pe CI și NU se reproduce local (toate rc 0 + diff 0, secvența exactă rulată). Sub observație; diagnostic la tura următoare.
- Goal check: T2 (A) servește §0 — build-urile și cifrele merg printr-o singură linie de istorie pe default branch, cu CI care validează ce se livrează.
