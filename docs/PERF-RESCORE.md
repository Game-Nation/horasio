# Re-score of owner-mods runs: join window vs steady (turn 23, INFRA)

Source: per-window p99 (600 ticks = 30 s each, 10 windows per 300 s run) from check-run annotations
(tools/ci/rescore_annotations.sh). Input: docs/PERF-RESCORE-INPUT.txt. Window 1 is the join window.
Steady mean = mean of windows 2-10 (no join). All runs: minus-conn, view 6, G1, 300 s, 0 dropped.
Note: the older "p99_mean_ms" printed by the workflow includes window 1; it is NOT a steady number.

| bots | heap | run | join window p99 (ms) | steady mean p99 (ms) |
|---|---|---|---|---|
| 44 | 3 | 50370572693 | 301.0 | 11.8 |
| 44 | 3 | 50370589568 | 167.6 | 11.1 |
| 44 | 3 | 50521283586 | 280.9 | 17.7 |
| 44 | 3 | 50521293496 | 344.8 | 12.7 |
| 45 | 3 | 50525802905 | 434.0 | 11.0 |
| 45 | 3 | 50525812019 | 276.3 | 15.5 |
| 46 | 2 | 50523730362 | 365.5 | 13.3 |
| 46 | 2 | 50523739372 | 317.3 | 15.4 |
| 46 | 2 | 50524745185 | 352.1 | 12.8 |
| 46 | 2 | 50524763070 | 214.0 | 8.2 |
| 46 | 3 | 50522423254 | 387.4 | 14.7 |
| 46 | 3 | 50522432864 | 352.2 | 13.0 |
| 48 | 2 | 50525821244 | 464.1 | 11.3 |
| 48 | 2 | 50527109035 | 312.5 | 12.8 |
| 48 | 2 | 50527127772 | 229.4 | 8.6 |
| 48 | 3 | 50520203559 | 335.4 | 16.8 |
| 48 | 3 | 50525830234 | 381.9 | 14.3 |
| 48 | 3 | 50527118594 | 324.2 | 12.8 |
| 48 | 3 | 50527137217 | 293.9 | 14.1 |

Reading: steady p99 is 8-18 ms in every configuration (44-48 bots, heap 2 or 3 GB). Join window p99 is 170-465 ms in every run, so the join spike is the real open issue against a p99 < 50 ms target, not the steady load. Earlier "40-55 ms steady" numbers were the join window mixed into the mean.
Caveat: the sandbox runs 2 vCPU-class host with bots on the same runner; bots joining together may cause the spike itself. Not separated yet.
