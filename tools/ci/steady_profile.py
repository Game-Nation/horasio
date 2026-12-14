#!/usr/bin/env python3
"""Start JFR only while every requested synthetic bot is confirmed present.

Hosted, temporary benchmark server only. A green JVM profile is not a 24h soak,
proof of Forge-client compatibility, or proof that a function is worth porting.
"""
import json
import subprocess
import sys
import time
from pathlib import Path

pid, directory, target, shards = int(sys.argv[1]), Path(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4])
log = directory / 'hold.raw.txt'
out = directory / 'steady-profile.txt'
recording = (directory / 'steady.jfr').resolve()
report = ['  == JFR: profiling only when every requested bot is in the hold window ==']


def statuses():
    latest = {}
    try:
        with log.open(errors='replace') as f:
            for line in f:
                if line.startswith('HOLD_STATUS '):
                    try:
                        status = json.loads(line[len('HOLD_STATUS '):])
                        latest[status['label']] = status
                    except (ValueError, KeyError, TypeError):
                        pass
    except FileNotFoundError:
        pass
    now = time.time() * 1000
    fresh = [s for s in latest.values() if 0 <= now - s['at'] <= 15000]
    return len(fresh), sum(s['alive'] for s in fresh)


def write():
    out.write_text('\n'.join(report) + '\n', encoding='utf8')

try:
    deadline = time.monotonic() + 210
    while time.monotonic() < deadline:
        n, alive = statuses()
        if n == shards and alive == target:
            break
        time.sleep(2)
    else:
        report.append(f'  INVALID: full population never confirmed. Last fresh shards={n}/{shards}, connected={alive}/{target}. No profile.')
        sys.exit(0)

    started = time.monotonic()
    cmd = ['jcmd', str(pid), 'JFR.start', 'name=steady', 'settings=profile',
           'duration=60s', 'filename=' + str(recording)]
    result = subprocess.run(cmd, capture_output=True, text=True, timeout=30)
    report.append('  jcmd: ' + (result.stdout + result.stderr).strip().replace('\n', ' | ')[:1000])
    if result.returncode:
        report.append('  INVALID: JFR did not start.')
        sys.exit(0)
    lowest, valid = target, True
    while time.monotonic() - started < 65:
        time.sleep(2)
        n, alive = statuses()
        lowest = min(lowest, alive)
        if n != shards or alive != target:
            valid = False
    report.append(f'  During profile: minimum fresh confirmed bots={lowest}/{target}; coverage={"complete" if valid else "INCOMPLETE"}.')
    if not recording.is_file():
        report.append('  INVALID: no completed JFR file.')
        sys.exit(0)
    report.append(f'  Recording: {recording.name}, {recording.stat().st_size} bytes; CPU samples, not MSPT.')
    report.append('  All sampled threads, then exact Server thread; percentages are sample shares, not tick-time percent.')
    for thread in (None, 'Server thread'):
        args = [sys.executable, 'tools/ci/rank_jfr.py', str(recording), '--top', '20']
        if thread:
            args.extend(['--thread', thread])
        ranked = subprocess.run(args, capture_output=True, text=True, timeout=120)
        report.append('  --- ' + (thread or 'all threads') + ' ---')
        report.append((ranked.stdout + ranked.stderr).strip()[:10000])
        if ranked.returncode:
            report.append(f'  Ranker failed ({ranked.returncode}); no conclusion.')
finally:
    write()
