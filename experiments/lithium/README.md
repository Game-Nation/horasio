# Tracker-only experiment — not production ready

A previous short ABBA comparison with the unofficial Lithium Forge 0.6.6
pre-release showed mean instrumented tick-method p95 of 38.480 ms baseline
versus 29.515 ms with many Lithium changes enabled. See
[`../gameplay-action-results.md`](../gameplay-action-results.md) and
[run 49447737880](https://github.com/iZentric/horasio/actions/runs/49447737880)
for limits: 30 synthetic bots, two five-minute samples per arm, partial pack,
server-side block updates in each shard, not real Forge clients or whole-tick
MSPT. This is a candidate-level observation, not proof any particular rule is
responsible. Default Lithium previously crashed on the Arclight fixture.

The earlier JFR [49319603693](https://github.com/iZentric/horasio/actions/runs/49319603693)
recorded 2.23% of sampled server-thread self samples at an EntityTracker method.
That observation motivates examining `alloc.entity_tracker`; it does **not**
measure the cost of its collection or establish an expected speedup.

`tracker-only.properties` disables all other known 0.6.6 rule groups and other
allocation rules. Options were checked against the versioned configuration
names and hierarchy at
[upstream tag](https://github.com/AeiouEnigma/lithium-forge/tree/mc1.16.5-0.6.6-forge).
It is configuration, not a copy of the upstream implementation. Lithium Forge
is LGPL-3.0-only; this repository does not distribute its jar as part of this
experiment, and license/combined-work obligations need review before shipping.

The manually dispatched `lithium-tracker-actions-debug` and
`lithium-tracker-actions-ab` modes apply this file only to candidate arms on a
restored disposable fixture with the pinned candidate jar. A filtered Mixin
export is inspected locally after each arm: the marker checks that a tracker
constructor calls a same-class reinit handler which allocates an open hash set
and stores a Set field. Baseline must show absence and candidate presence.
Exported game class files are never published or committed. This static marker
shows a transformed call path, not that it executed or preserved gameplay.
Missing files, unexpected marker, incomplete population, or action failure
invalidate an arm. Semantic parity and iteration-order differences remain open.
Never use this config or the upstream pre-release on a live world; it is not a
Rust port or proof of compatibility, production safety, or 24-hour operation.

## Isolated preliminary result

[Debug run 49558272109](https://github.com/iZentric/horasio/actions/runs/49558272109)
completed its preflight and one candidate arm. The sampled interval reported
30 synthetic bots, tick-method p95 42.659 ms and p99 58.128 ms, CPU 1.9 cores
and RSS 2663 MB (whole-run process medians). Candidate and population gates
passed in that workflow; it is one arm, **not a comparison**, and does not
prove a performance gain. Artifacts exist but the sandbox could not access the
artifact CDN; annotations are the accessible receipt.

## Tracker-only ABBA result — no demonstrated win

[Run 49560202813](https://github.com/iZentric/horasio/actions/runs/49560202813)
used the same stopped fixture, 30 synthetic moving bots and four five-minute
holds. The B arms added the tracker-only Lithium profile; A arms did not. Both
A markers were absent, both B markers matched, all four population and action
gates passed. The marker shows a transformed constructor call path, not
handler execution or semantic parity. Server air updates at a target can be
caused by another bot. Status checks are snapshots. See the compact
[receipt](../../bench/profile/lithium-tracker-actions-ab-49560202813-summary.txt)
and [recovery run](https://github.com/iZentric/horasio/actions/runs/49566455125).

| Arm | tick p50 ms | p95 ms | p99 ms | CPU cores | RSS MB |
|---|---:|---:|---:|---:|---:|
| A1 | 7.031 | 16.622 | 24.320 | 0.4 | 2693 |
| B2 | 7.436 | 15.524 | 22.171 | 0.5 | 2662 |
| B3 | 7.188 | 16.228 | 24.216 | 0.4 | 2657 |
| A4 | 7.022 | 13.693 | 19.762 | 0.4 | 2673 |

Mean tick-method p95 was 15.158 ms for A and 15.876 ms for B: **B was 4.74%
higher**, not an improvement in this short experiment. Two samples per arm
are too few to infer a general regression or gain. CPU/RSS are whole-run process
medians including startup; GC totals in the receipt also include startup. This
is not whole-tick MSPT, the complete pack, real Forge-client validation, or 24h.
The candidate remains experimental and disabled on live worlds.
