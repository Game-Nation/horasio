#!/usr/bin/env python3
"""Gate a disposable-world gameplay action probe; never infer mod coverage."""
import json
import sys
from pathlib import Path


def analyze(path, shards=4, min_confirmed=1):
    rows = []
    for line in Path(path).read_text(errors='replace').splitlines():
        if line.startswith('ACTION_PROBE '):
            rows.append(json.loads(line[len('ACTION_PROBE '):]))
    if len(rows) != shards or len({r['label'] for r in rows}) != shards:
        raise ValueError('missing or duplicate shard action report')
    for row in rows:
        if row.get('confirmation') != 'server-dig-ack-air':
            raise ValueError('server acknowledgement mode is required')
        for key in ('attempts', 'confirmed', 'failed', 'no_target'):
            if not isinstance(row[key], int) or row[key] < 0:
                raise ValueError('invalid action count')
        if row['confirmed'] + row['failed'] > row['attempts']:
            raise ValueError('inconsistent action counts')
        if row['confirmed'] < min_confirmed:
            raise ValueError(f"shard {row['label']} has insufficient confirmed digs")
    return rows


if __name__ == '__main__':
    try:
        result = analyze(sys.argv[1])
        print('ACTION_PROBE VALID ' + json.dumps(result, sort_keys=True))
    except (OSError, ValueError, KeyError, TypeError, IndexError) as error:
        print('ACTION_PROBE INVALID:', error)
        sys.exit(1)
