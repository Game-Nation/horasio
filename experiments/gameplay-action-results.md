# Gameplay action experiment: evidence and correction

Lithium Forge 0.6.6 is an **unofficial Java** pre-release. The experiment is not
a Rust engine, it is not production-ready, and upstream warns of possible world
damage. The entity-filtering mixin is disabled because the default candidate
crashed on this Arclight fixture. Only disposable world copies were used.

The five-minute ABBA receipt `bench/profile/lithium-compat-actions-ab-49439955480.txt`
shows tick-method p95 A1/A4 20.402/19.170 ms versus B2/B3 15.621/14.394 ms;
means 19.786 vs 15.008 ms (~24.2% lower). It used 30 synthetic moving bots, a
cloned stopped fixture, 10 baseline mod jars, 14 plugin jars and 2G heap; all
four population gates passed. This is an instrumented method, **not whole-tick
MSPT**, and the samples are snapshots, not proof of uninterrupted connection.
It is not a 24-hour, complete owner-modpack or actual Forge-client result.

**Important correction:** the action gate in that receipt called locally
predicted air `confirmed`. Mineflayer 4.20.1 calls `_updateBlockState(..., 0)`
locally upon completion, so these numbers do **not** establish server-side block
breaks. The performance timing still describes the attempted-action workload,
but the receipt does not prove that actions changed the server's world. Do not
use its `ACTION_PROBE VALID` label as evidence of server-confirmed gameplay.
The follow-up `49444280045` correctly required server acknowledgement and
failed that gate; the operator-enabled diagnostic `49446525982` did observe
server air updates in each shard. Later runs use the corrected gate and say
explicitly that one bot per shard is an operator in both arms. A server air
update at the target can also be caused by another player, so it is not proof
of attribution to that bot or of full mod/plugin functionality.

## Corrected five-minute ABBA with server block updates

[Run 49447737880](https://github.com/iZentric/horasio/actions/runs/49447737880),
full receipt `bench/profile/lithium-compat-actions-ab-49447737880.txt`. Same
basic A/B setup, with a corrected action gate: a server packet must report air
at a targeted block. One bot per shard was an operator **in both arms**; the
other 26 were not. Other players may have changed the same block, so the packet
is evidence of a server-side world update at that position, not definitive
attribution. Each shard had at least one qualifying update. Total qualifying
updates by arm were 50, 49, 48 and 54; attempts/failed/pending are in the receipt.

| Arm | tick-method p50 ms | p95 ms | p99 ms |
| --- | ---: | ---: | ---: |
| A1 baseline | 20.286 | 38.211 | 52.027 |
| B2 Lithium | 14.490 | 29.371 | 43.279 |
| B3 Lithium | 14.774 | 29.659 | 41.778 |
| A4 baseline | 21.805 | 38.748 | 50.404 |

Across the two short samples per arm, the mean p95 fell from 38.480 to
29.515 ms (~23.3%). All four population and action gates passed over the
five-minute holds. This supports a workload-specific improvement in the
instrumented tick method, not a server-wide speedup, whole-tick MSPT or 24-hour
result. Jar presence does not establish that all 10 mods or 14 plugins function;
these bots are not real Forge clients. No VPS or production world was touched.
