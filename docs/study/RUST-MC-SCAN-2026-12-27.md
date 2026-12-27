# Rust Minecraft repo scan (2026-12-27)

Source: GitHub search API, five queries (minecraft Rust, minecraft server Rust, minecraft forge rust, forgerust minecraft, minecraft protocol Rust). Read-only; top 30 per query, deduplicated. Snapshot of stars and licence at scan time. Workflow `rust-mc-scan.yml` produces the same table once it is on `main` (workflow_dispatch needs the default branch).

## Server-side candidates (the ones that matter for performance)

| repo | stars | licence | pushed | note |
|---|---|---|---|---|
| sunrise-org/sunrise | 182 | NOASSERTION | 2026-12-23 | biggest hit; check licence before any copy |
| MorrowMC/Morrow | 1 | Apache-2.0 | 2026-09-01 | server; copy allowed with NOTICE |
| Lucasldab/ichr | 1 | Apache-2.0 | 2026-12-05 | unknown scope, check |
| ccxx48/Lumen | 1 | none | 2026-12-27 | no licence: idea only |
| i098/ferrocraft | 1 | MIT | 2026-12-27 | check scope |
| Tom039224/Rust-Computers | 1 | MIT | 2026-04-22 | computers mod, not server |
| nakoulaf4/nephritis | 7 | GPL-3.0 | 2026-12-25 | study only, no copy |
| BANSAFAn/mewolab-server-api | 0 | none | 2026-12-24 | no licence: idea only |

## Mostly launchers (not server performance)

Most other hits (about 40) are Minecraft launchers, not servers: NOT used for tick performance.

## Known in docs/study already

Valence, Hyperion, Pumpkin, Infrarust, SteelMC, Horizon, Oxide, RustForgeX, Soulshale, ForgeRust (see INDEX.md).

## Next

Open the Apache/MIT server candidates (MorrowMC/Morrow, i098/ferrocraft, Lucasldab/ichr) and record licence, scope, and a one-line idea each. No code copied in this step; no performance gain claimed.
