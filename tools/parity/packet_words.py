#!/usr/bin/env python3
"""Compare an actual 1.16.5 PacketBuffer JVM oracle with the Rust words probe.

Run only when explicitly requested, with the user's own mapped, unmodified
server classpath and a separately built Rust example. Does not distribute jars.
"""
import argparse
import random
import subprocess

ap = argparse.ArgumentParser(description=__doc__)
ap.add_argument('--java-classpath', required=True, help='oracle class directory plus supplied mapped server and Netty jars')
ap.add_argument('--rust-probe', required=True, help='path to compiled words_probe example')
ap.add_argument('--seed', type=int, default=1165)
a = ap.parse_args()
rng = random.Random(a.seed)
lines = []
for count in (0, 1, 63, 64, 127, 128, 256, 1024, 8192):
    lines.append(' '.join(f'{rng.getrandbits(64):016x}' for _ in range(count)) if count else '-')
data = '\n'.join(lines) + '\n'
def run(cmd):
    p = subprocess.run(cmd, input=data, text=True, capture_output=True, timeout=90)
    if p.returncode:
        raise RuntimeError(f'{cmd[0]} exited {p.returncode}: {p.stderr[:2000]}')
    return p.stdout.splitlines()
java = run(['java', '-cp', a.java_classpath, 'PacketWordsOracle'])
rust = run([a.rust_probe])
if len(java) != len(lines) or len(rust) != len(lines):
    raise SystemExit('INVALID: incomplete oracle/probe output')
for i, (expected, actual) in enumerate(zip(java, rust)):
    if expected != actual:
        raise SystemExit(f'DIFFERENCE case={i} seed={a.seed}; no parity claim')
print(f'{len(lines)} exact packet byte comparisons matched; JNI, gameplay and compatibility not covered')
