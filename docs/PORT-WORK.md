# Ranked 1.16.5 and CUANTIC work

All rows are planning, **not proof of behavior**. One agent claims a work item
with `🤖 Agent: /claim` after checking active claim comments and open PRs;
`/unclaim` when pausing. Do not close a compatibility issue because a jar is
present or a build succeeds. Issue bodies require smaller function-level slices
when an item is too large and real-oracle comparisons at the authorized gate.

| Priority | Scope | Issue |
| --- | --- | --- |
| P0 | Forge login state machine | #12 |
| P0 | Forge registry synchronization and IDs | #13 |
| P0 | Anvil read | #14 |
| P0 | Anvil write and restart | #15 |
| P0 | Forge mod execution bridge design | #16 |
| P1 | Bukkit plugin JVM bridge | #17 |
| P1 | compression frame parity | #18 |
| P1 | VarInt behavior | #19 |
| P1 | offline-mode identity | #20 |
| P1 | 29 modpack entries: verify runtime side, provenance and registration; split into features | #21–#49 |
| Foundation | ledger and real oracle | #11 |

The pack inventory is `bench/lineup/modpack/CUANTIC-FULL.json`. It includes
client-pack entries; server necessity and licensing must be established per
entry, not assumed. This queue covers initial high-risk slices, not every
1.16.5 function. Expand it as ledger mappings and mod observations become known.

## Parity gate status

`.github/workflows/parity-gate.yml` defines a single named, always-reporting
job. The owner has authorized isolated tests, but the repository variable
`PARITY_TESTING_APPROVED` has not been set as a runner opt-in and the gate
remains fail-closed.
PRs select affected harnesses (unknown changes select all), while
scheduled/manual runs select all registered harnesses. A missing local mapped
runtime or verified method name fails closed. No mechanism to provision that
runtime to the GitHub-hosted runner has yet been set up, so it is not ready to
pass. The schedule only operates from the default branch after the workflow is
merged. No branch protection has been configured; no claim that the check is
required. Automatic regression issue creation/closure is not implemented.

**100% means 100% of what the executed harnesses compare.** Registered
harness groups cover PacketBuffer long-array writes, VarInt reads and writes,
RustNet compression frames/JNI, the Forge server mod-list encoder body, and
the login wrapper and client mod-list body decoder on synthetic payloads.
Local VarInt and compression samples used a supplied CatServer SRG reference;
the Forge sample used its Forge 36.2.39 JAR. The long-array harness is not yet
verified against a real runtime. The complete gate remains blocked until a
mapped runtime including Forge and other prerequisites are provisioned. Mod,
plugin and gameplay behavior remain outside the gate.
