#!/usr/bin/env python3
"""Correlate timestamped diagnostic client and server samples.

Samples are snapshots/interval averages, not a causal attribution or capacity
estimate. Missing/stale shards are never silently counted as zero.
"""
import bisect
import json
import sys
from pathlib import Path


def timeline(bot_file, server_file, shards=4, step_ms=10000):
    groups = {}
    for line in Path(bot_file).read_text(errors='replace').splitlines():
        if not line.startswith('BOT_RESOURCE '):
            continue
        try:
            row = json.loads(line[len('BOT_RESOURCE '):])
            label, at = str(row['label']), int(row['at'])
            if at < 0 or row['alive'] < 0 or row['joined'] < 0:
                continue
            groups.setdefault(label, []).append((at, row))
        except (KeyError, ValueError, TypeError):
            continue
    if not groups:
        return 'INVALID: no bot resource samples'
    for rows in groups.values():
        rows.sort(key=lambda r: r[0])
    server = []
    for line in Path(server_file).read_text(errors='replace').splitlines():
        try:
            parts = line.split('\t')
            if len(parts) >= 5:
                server.append((int(parts[4]), int(parts[1]) / 100, int(parts[2]) / 1024))
        except (ValueError, IndexError):
            continue
    server.sort()
    server_ts = [x[0] for x in server]
    first = min(v[0][0] for v in groups.values())
    last = max(v[-1][0] for v in groups.values())
    lines = ['elapsed_s fresh_shards joined alive bot_cpu_cores loop_max_ms server_cpu_cores server_rss_mb']
    for at in range(first + 5000, last + 1, step_ms):
        current = []
        for rows in groups.values():
            idx = bisect.bisect_right([r[0] for r in rows], at) - 1
            if idx >= 0 and at - rows[idx][0] <= 8000:
                current.append(rows[idx][1])
        srv_idx = bisect.bisect_right(server_ts, at) - 1
        srv = server[srv_idx] if srv_idx >= 0 and at - server[srv_idx][0] <= 5000 else None
        if len(current) == shards:
            try:
                joined = str(sum(int(r['joined']) for r in current))
                alive = str(sum(int(r['alive']) for r in current))
                cpu = f"{sum(float(r['cpu_cores']) for r in current):.2f}"
                delay = f"{max(float(r['event_loop_delay_max_ms']) for r in current):.1f}"
            except (KeyError, ValueError, TypeError):
                joined = alive = cpu = delay = '?'
        else:
            joined = alive = cpu = delay = '?'
        lines.append(f'{(at-first)/1000:.0f} {len(current)}/{shards} {joined} {alive} {cpu} {delay} '
                     f'{srv[1] if srv else "?"} {round(srv[2]) if srv else "?"}')
    return '\n'.join(lines) + '\nCPU values are interval averages; event-loop maximum is not proof of causation. ? = missing or stale.'


if __name__ == '__main__':
    try:
        print(timeline(sys.argv[1], sys.argv[2], int(sys.argv[3]) if len(sys.argv) > 3 else 4))
    except (OSError, IndexError, ValueError) as e:
        print('INVALID: cannot build timeline:', e)
        sys.exit(1)
