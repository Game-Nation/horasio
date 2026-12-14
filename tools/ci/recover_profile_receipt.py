#!/usr/bin/env python3
"""Extract an already-printed Lithium A/B receipt from gh's tab-delimited log.

The source is evidence from the specified run, not a new measurement. Refuse
ambiguous or truncated data; never manufacture metrics missing from the log.
"""
import re
import sys
from pathlib import Path


def extract(run, log):
    if not run.isdecimal():
        raise ValueError('run must be numeric')
    records = []
    for line in log.splitlines():
        fields = line.split('\t', 2)
        if len(fields) != 3 or 'Publish experimental results even on failure' not in fields[1]:
            continue
        records.append(re.sub(r'^\S+\s+', '', fields[2], count=1))
    prefix = f'Exploratory A/B {run} revision '
    starts = [i for i, line in enumerate(records) if line.startswith(prefix)]
    if len(starts) != 1:
        raise ValueError('missing or ambiguous receipt start')
    rows = records[starts[0]:]
    end_marker = '== hash of mod/plugin jars in final run =='
    try:
        end = rows.index(end_marker) + 1
    except ValueError as e:
        raise ValueError('receipt end marker missing') from e
    while end < len(rows) and re.match(r'^[0-9a-f]{64}  ', rows[end]):
        end += 1
    if end == rows.index(end_marker) + 1:
        raise ValueError('receipt has no jar hashes')
    return '\n'.join(rows[:end]) + '\n'


if __name__ == '__main__':
    run, path = sys.argv[1:]
    content = extract(run, Path(path).read_text(errors='replace'))
    out = Path('bench/profile') / f'lithium-ab-{run}.txt'
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(content)
    print(content)
