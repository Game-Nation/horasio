#!/usr/bin/env python3
"""Compare Java 1.16.5 PacketBuffer VarInt writes to net_stage's Rust writer."""
import argparse
import random
import subprocess

ap = argparse.ArgumentParser(description=__doc__)
ap.add_argument('--java-classpath', required=True)
ap.add_argument('--java-method', required=True, help='exact writeVarInt name in supplied mappings')
ap.add_argument('--rust-probe', required=True)
ap.add_argument('--seed', type=int, default=1165)
a = ap.parse_args()
rng = random.Random(a.seed)
values = [0, 1, 127, 128, 16383, 16384, 2097151, 2097152, 268435455, 268435456, 2147483647, -1, -2147483648]
values += [rng.randint(-2147483648, 2147483647) for _ in range(256)]
data = ''.join(str(v) + '\n' for v in values)
def run(command):
    p = subprocess.run(command, input=data, text=True, capture_output=True, timeout=90)
    if p.returncode: raise RuntimeError(f'{command[0]} exited {p.returncode}: {p.stderr[:2000]}')
    output = p.stdout.splitlines()
    if len(output) != len(values): raise RuntimeError(f'{command[0]} emitted {len(output)} lines, expected {len(values)}')
    return output
java = run(['java', '-cp', a.java_classpath, 'VarIntOracle', a.java_method])
rust = run([a.rust_probe])
for value, expected, actual in zip(values, java, rust):
    if expected != actual: raise SystemExit(f'DIFFERENCE value={value} seed={a.seed}; no parity claim')
print(f'{len(values)} write comparisons matched; read, JNI, gameplay and mod compatibility not covered')
