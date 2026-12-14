#!/usr/bin/env python3
"""Report individual execution times only over a continuously sampled full population.

Statuses are snapshots, not proof of uninterrupted connectivity between reports.
This is a diagnostic instrument, not a 24-hour or Forge-client test.
"""
import csv
import json
import math
import sys
from pathlib import Path


def analyze(ticks_path, log_path, target, shard_count, min_seconds=30):
    by_shard = {}
    for line in Path(log_path).read_text(errors='replace').splitlines():
        if not line.startswith('HOLD_STATUS '):
            continue
        try:
            s = json.loads(line[len('HOLD_STATUS '):])
            at, alive, count = int(s['at']), int(s['alive']), int(s['target'])
            if at < 0 or count <= 0 or alive < 0 or alive > count:
                continue
            by_shard.setdefault(s['label'], []).append((at, alive, count))
        except (KeyError, ValueError, TypeError):
            continue
    if len(by_shard) != shard_count:
        return 'INVALID: missing or unexpected shard statuses'
    # A population is valid only BETWEEN two recent full reports from each
    # shard, never extrapolated beyond its final report.
    intervals, expected = [], 0
    for rows in by_shard.values():
        rows.sort()
        counts = {s[2] for s in rows}
        if len(counts) != 1:
            return 'INVALID: shard target changed'
        expected += counts.pop()
        intervals.append([(a[0], b[0]) for a, b in zip(rows, rows[1:])
                          if a[1] == a[2] and b[1] == b[2] and 0 < b[0] - a[0] <= 12000])
    if expected != target:
        return 'INVALID: shard targets do not sum to requested bots'
    intersection = intervals[0]
    for other in intervals[1:]:
        intersection = [(max(a, c), min(b, d)) for a, b in intersection for c, d in other
                        if max(a, c) < min(b, d)]
    intersection.sort()
    merged = []
    for start, end in intersection:
        if merged and start <= merged[-1][1]:
            merged[-1] = (merged[-1][0], max(merged[-1][1], end))
        else:
            merged.append((start, end))
    if not merged:
        return 'INVALID: no interval with all shards reporting full population'
    start, end = max(merged, key=lambda x: x[1] - x[0])
    if end - start < min_seconds * 1000:
        return f'INVALID: longest full-population status interval only {(end-start)/1000:.1f}s'
    times = []
    last = None
    with Path(ticks_path).open() as f:
        for row in csv.DictReader(f):
            t, ns = int(row['start_epoch_ms']), int(row['duration_ns'])
            if ns < 0 or (last is not None and t < last):
                return 'INVALID: malformed or out-of-order tick data'
            last = t
            if start <= t and t + ns / 1_000_000 <= end:
                times.append(ns / 1_000_000)
    if not times:
        return 'INVALID: no completed ticks in full-population interval'
    times.sort()
    pct = lambda p: times[max(0, math.ceil(p * len(times)) - 1)]
    return (f'SAMPLED FULL POPULATION {target} bots, {len(times)} completed ticks, '
            f'{(end-start)/1000:.2f}s between status snapshots; '
            f'tick-method duration ms p50={pct(.5):.3f}, p95={pct(.95):.3f}, p99={pct(.99):.3f}, '
            f'max={times[-1]:.3f}; tick-method calls/s={len(times)/((end-start)/1000):.3f}; '
            'diagnostic instrumentation, not Forge-client compatibility or 24h validation')


if __name__ == '__main__':
    try:
        print(analyze(sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])))
    except (OSError, ValueError, KeyError, IndexError) as e:
        print('INVALID: tick analysis failed:', e)
        sys.exit(1)
