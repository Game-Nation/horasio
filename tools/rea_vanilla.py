#!/usr/bin/env python3
"""Display bytecode from a locally supplied 1.16.5 jar; never downloads files."""
import argparse
import re
import subprocess
from pathlib import Path

ap = argparse.ArgumentParser(description=__doc__)
ap.add_argument('--jar', required=True, help='local server/classpath jar; obtain separately and never commit')
ap.add_argument('class_name', help='exact class name in that jar; use matching mappings')
ap.add_argument('method', nargs='?', help='exact method name; all overloads shown')
a = ap.parse_args()
if not Path(a.jar).is_file(): ap.error('jar does not exist')
if not re.fullmatch(r'[A-Za-z_$][A-Za-z0-9_$.]*', a.class_name): ap.error('invalid class name')
if a.method and not re.fullmatch(r'[A-Za-z_$][A-Za-z0-9_$]*', a.method): ap.error('invalid method name')
p = subprocess.run(['javap', '-classpath', a.jar, '-c', '-p', '-s', a.class_name], text=True, capture_output=True)
if p.returncode:
    print(p.stderr, end=''); raise SystemExit(p.returncode)
if not a.method:
    print(p.stdout, end=''); raise SystemExit(0)
lines = p.stdout.splitlines()
selected = []
active = False
for line in lines:
    if re.match(r'^  \S.*[;(]$', line) and not line.lstrip().startswith(('descriptor:', 'flags:')):
        active = bool(re.search(r'\b' + re.escape(a.method) + r'\s*\(', line))
    if active: selected.append(line)
if not selected:
    print('Method not found; check jar and mappings.'); raise SystemExit(1)
print('\n'.join(selected))
