#!/usr/bin/env python3
"""Compare VarInt read values, errors and consumption against a real JVM runtime."""
import argparse
import hashlib
import random
import subprocess


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--java-classpath', required=True)
    ap.add_argument('--java-method', required=True, help='verified mapped PacketBuffer read method')
    ap.add_argument('--rust-probe', required=True)
    ap.add_argument('--seed', type=int, default=1165)
    ap.add_argument('--random-cases', type=int, default=10000)
    args = ap.parse_args()
    if not 0 <= args.random_cases <= 100000:
        ap.error('random-cases must be between 0 and 100000')
    rng = random.Random(args.seed)
    cases = [b'', b'\x00', b'\x7f', b'\x80', b'\x80\x00', b'\x80\x01\x2a',
             b'\xff\xff\xff\xff\x0f', b'\xff\xff\xff\xff\x7f',
             b'\x80' * 5, b'\x80' * 5 + b'\x00', b'\x80' * 6 + b'\x00']
    # Exercise the high/overflow bits of the fifth byte and termination at six.
    cases.extend(b'\x80' * 4 + bytes([b]) for b in range(256))
    cases.extend(b'\x80' * 5 + bytes([b]) for b in range(256))
    for _ in range(args.random_cases):
        count = rng.randrange(0, 10)
        cases.append(bytes(rng.randrange(256) for _ in range(count)))
    lines = [data.hex() if data else '-' for data in cases]
    data = '\n'.join(lines) + '\n'

    def run(command):
        result = subprocess.run(command, input=data, text=True, capture_output=True, timeout=120)
        if result.returncode:
            raise RuntimeError(f'{command[0]} exited {result.returncode}: {result.stderr[:2000]}')
        output = result.stdout.splitlines()
        if len(output) != len(cases):
            raise RuntimeError(f'{command[0]} emitted {len(output)} lines, expected {len(cases)}')
        return output

    java = run(['java', '-cp', args.java_classpath, 'VarIntReadOracle', args.java_method])
    rust = run([args.rust_probe])
    for index, (expected, actual) in enumerate(zip(java, rust)):
        if expected != actual:
            raise SystemExit(f'DIFFERENCE case={index} input={lines[index]} java={expected} rust={actual} seed={args.seed}')
    print(f'{len(cases)} read comparisons matched (values/errors/consumed); '
          f'seed={args.seed}, input_sha256={hashlib.sha256(data.encode()).hexdigest()}; '
          'JNI, gameplay and compatibility not covered')


if __name__ == '__main__':
    main()
