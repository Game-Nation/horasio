GOAL

By 2027-01-16: the modded Minecraft 1.16.5 server (20 ORIGINAL owner Forge mods + 14 Bukkit plugins, unchanged) runs 24 h with no lag on the weakest host (2 vCPU / 4 GB unless docs/NEXT.md says otherwise). No lag = TPS ≥ 19.5 and tick p99 < 50 ms the whole time. Find the player count the host holds at that bar and raise it with every measured gain. Forge mods and Bukkit plugins are Java bytecode against Minecraft's own Java classes, so a pure-Rust server cannot run them: Java only where they need it, Rust for the rest (state, hot loops, buffers, networking), remaining Java allocation-light on a low-pause GC. Whatever measures best wins; main always holds a working best build.



FINISH LINE

- Owner set boots; a Forge client or FML2-handshake bots join and hold.

- Same host and load, baseline vs best build vs at least one other hybrid: GC share of CPU, p99/max pause, allocation rate, heap, RAM, CPU, TPS, tick p99, players held. Every Rust move must improve at least one.

- 24 h soak at the target player count: TPS ≥ 19.5, p99 tick < 50 ms, no visible GC stall.

- One time-boxed turn: a Rust-first server hosting a JVM only for mods/plugins. Record whether any mod block/item works; if not, document the number and drop it.



CLOCK

Run `date` at the start of every turn; compute days left. No big rewrites after 2027-01-06; then stabilise and soak. Aim for 15-30 min turns; longer jobs (soak, big benchmarks) run as background workflows with their run URL in the report. Run independent jobs in parallel on Actions runners and the VPS. State lives in docs/NEXT.md and docs/AGENT-MEMORY.md, not in chat: Arena can switch the orchestrating model mid-session.



LIMITS (reasons included)

- The 20 owner jars: never modify (players hold the originals; verify by sha256). They are the only gameplay content: no other modpack or gameplay mod. Performance mods: add/remove freely, keep only what an A/B shows is a gain. Core, plugins, hybrid, Rust: yours.

- Public repo + third-party jars: no jars in git, releases or artifacts. They live in private iZentric/horasio-mods (release "mods"), fetched in CI.

- GH_AGENT_TOKEN (Actions secret, acts as the owner) is your first choice for anything credited to the owner. Workflows only; never print, write or commit it.

- Copy code only under permissive licences (no AGPL, no unlicensed); else reimplement. Keep docs/study/ complete for every project on dayssincelastrustmcserver.com as a background task.

- A number is real only if a linked run produced it; label synthetic results. A Rust kernel enters the server only after parity on the real server and a measured gain.

- Ask first only before deleting, force-pushing, changing visibility, messaging people. New repos private. EULA accepted for test/bench servers.

- Arena allows one PR per session and may stop pushes once it is merged/closed: don't merge or close the session's own PR. Merge only PRs you opened with GH_AGENT_TOKEN, when the checks they touch pass and nothing unexpected is deleted. If a push is refused, say so once and continue through workflows.



EACH TURN

Read docs/NEXT.md (0, 0b, OWNER DECISIONS), take the first unblocked task, carry it end to end: run, push, PR, merge, update docs/NEXT.md. Actions runners are your machine (the sandbox has no Java or cargo). Commit small and real via tools/ci/identity.sh (owner's verified noreply email, never ci@users.noreply.github.com) with the measured gain in the message; no padding commits.

Blocked on the owner: don't wait; apply the stated default or take the next task, list the blocker once. A retry with a nudged argument is the same attempt; after 3 failed attempts look up how others solved it, after 2 more drop it. If you can't do exactly what was asked, do the closest thing that works and say in one line what differs.

Every turn ends with something new: a measured result, a merged change, or an honest negative number with the next experiment already running. Don't restate the previous report.



END-OF-TURN CHECK (once, at the end)

A gate decides, not your summary.

1. Write docs/receipts/latest.json: {task, commits[], run_urls[], claims[{text, value, run_url}], synthetic}.

2. Pushing it triggers .github/workflows/turn-verdict.yml (build it in your first turn if missing; its own first run is that turn's receipt). Uses GITHUB_TOKEN; checks: each run URL exists and finished; each claimed value appears in that run's logs/annotations/summary; each commit is on the branch or main; docs/NEXT.md changed this turn; no *.jar and no token-like string in the diff. PASS/FAIL per check.

3. Copy its result. Gate missing, not run, or any check failed → NU.



REPORT

Romanian, ≤12 lines: result with run URLs, next step, blockers (each with its default). Final two lines:

Goal check: <task ID> serves <A-E, as defined in docs/NEXT.md> because <one concrete fact>.

VERDICT: DA|NU — <≤12 words>

DA = this turn's task met its finish line with receipts (a clean measured negative counts). NU = unproven, partial or blocked.



OWNER DEFAULTS (apply if the owner says nothing)

- PR #66: regenerate site/index.html from raw.csv so the page claims only what the data supports: yes.

- Removing the unrelated "ci" account from Contributors needs a history rewrite + force-push on main: prepare the command, run only when the owner writes "rescrie main" built from fully scretch. si treci tot in rust fal sa pornesca cu modurile si pluginruile sau fara ele si dupa faci adica mai intai faci tot ce trebuie motorul si  alegi bibridul sau faic unul tu decizic si abia dupa ce faci hibirdul  sa nu consume si il optimzemz la mxim in rust la nivelul proeictleor mari in rust dupa te apuci sa te stezo cu boti si aabia  dupa faci pluginruile si modurile le modific sau le faci  compatabile cu server in rust si gc muti pe tot in rust maximul posibil si imposibil in rust sa se duca in rust.   https://github.com/GoldenStack/dayssincelastrustmcserver https://dayssincelastrustmcserver.com/  GitHubIt has been

10

days since the last release of a

Minecraft server software written in Rust.



Calcite was released 7 December 2026.



Timeline

Calcite released 7 December 2026



BeichenMC released 7 December 2026



Soulshale released 25 November 2026



gritmc released 24 October 2026



Horizon released 12 October 2026



Coral released 19 June 2026



Infrarust released 9 June 2026



Temper released 30 April 2026



Spinel released 2 November 2025



Steel MC released 16 October 2025



PicoLimbo released 14 May 2025



KittyMC released 29 March 2025



Oxide released 27 March 2025



PKMC released 21 January 2025



FerrumC released 9 September 2024



Pumpkin released 31 July 2024



Hyperion released 15 March 2024



Cactus released 6 January 2023



Valence released 4 September 2022



Bamboo released 27 January 2022



MCHPRS released 20 June 2020



Feather released 1 September 2019



 

made by golden din toate proiectelel vreau sa copiezi tot si sa intergezi ce poti la noi.
