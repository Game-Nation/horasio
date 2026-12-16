#!/usr/bin/env python3
"""Reject common private game artifacts in staged additions; not a copyright detector."""
import argparse
import subprocess
from pathlib import PurePosixPath

ap = argparse.ArgumentParser(description=__doc__)
ap.add_argument('--all', action='store_true', help='inspect all tracked paths rather than staged additions')
a = ap.parse_args()
cmd = ['git', 'ls-files', '-z'] if a.all else ['git', 'diff', '--cached', '--name-only', '--diff-filter=ACMR', '-z']
raw = subprocess.check_output(cmd)
blocked = []
for item in raw.split(b'\0'):
    if not item: continue
    path = item.decode('utf-8', 'surrogateescape')
    p = PurePosixPath(path)
    lower = path.lower()
    if (p.suffix.lower() in {'.jar', '.class', '.mca'} or
        any(part.lower() in {'.local', 'google_drive', 'world', 'world_nether', 'world_the_end'} for part in p.parts) or
        lower.startswith(('decompiled/', 'minecraft-sources/', 'mojang/')) or
        '/net/minecraft/' in '/' + lower):
        blocked.append(path)
if blocked:
    print('BLOCKED: possible game binaries, worlds or Mojang sources; review before committing:')
    for path in blocked: print('  ' + path)
    raise SystemExit(1)
print('No blocked paths found. This filename check cannot prove copyright or secret safety.')
