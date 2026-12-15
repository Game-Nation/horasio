#!/usr/bin/env python3
"""Compare synthetic C2S mod-list bodies with actual local Forge decoder."""
import argparse
import hashlib
from pathlib import Path
import random
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]


def varint(n):
    result = bytearray()
    while n >= 128:
        result.append((n & 127) | 128)
        n >>= 7
    result.append(n)
    return bytes(result)


def text(s):
    raw = s.encode('utf-8')
    return varint(len(raw)) + raw


def body(mods, channels, registries, suffix=b''):
    def pairs(items):
        return varint(len(items)) + b''.join(text(k) + text(v) for k, v in items)
    return varint(len(mods)) + b''.join(map(text, mods)) + pairs(channels) + pairs(registries) + suffix


def cases():
    yield body([], [], [])
    yield body(['mod'], [('foo', '1')], [(':registry', '1')])
    yield body(['é' * 256, '😀' * 128], [('minecraft:foo', '')], [], b'\xff\x00')
    yield body(['m%d' % i for i in range(128)], [], [])
    rng = random.Random(116513)
    for _ in range(350):
        mods = ['m%d_%d' % (i, rng.randrange(10000)) for i in range(rng.randrange(9))]
        channels = [('ns%d:path_%d' % (i, rng.randrange(10000)), 'v%d' % rng.randrange(99)) for i in range(rng.randrange(7))]
        registries = [('reg%d' % i, 'marker%d' % rng.randrange(99)) for i in range(rng.randrange(7))]
        suffix = bytes(rng.randrange(256) for _ in range(rng.randrange(4)))
        yield body(mods, channels, registries, suffix)


def run(cmd, data):
    process = subprocess.run(cmd, input=data, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=120)
    if process.returncode:
        raise SystemExit('failed %s: %s' % (cmd[0], process.stderr.decode('utf-8', 'replace')[-4000:]))
    return process.stdout.splitlines()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--classpath', required=True)
    args = parser.parse_args()
    corpus = ('\n'.join(value.hex() for value in cases()) + '\n').encode('ascii')
    with tempfile.TemporaryDirectory(prefix='forge-reply-oracle-') as directory:
        path = Path(directory)
        subprocess.run(['javac', '--release', '8', '-d', str(path), str(ROOT / 'tools/parity/ForgeReplyOracle.java')], check=True)
        subprocess.run(['rustc', '--edition=2021', '-A', 'dead_code', str(ROOT / 'experiments/track-b/forge_reply_probe.rs'), '-o', str(path / 'probe')], check=True)
        java = run(['java', '-cp', str(path) + ':' + args.classpath, 'ForgeReplyOracle'], corpus)
        rust = run([str(path / 'probe')], corpus)
        expected = corpus.count(b'\n')
        if len(java) != expected or len(rust) != expected:
            raise SystemExit('wrong output count: java=%d rust=%d expected=%d' % (len(java), len(rust), expected))
        for index, (j, r) in enumerate(zip(java, rust)):
            if not j.startswith(b'OK:') or j != r:
                raise SystemExit('DIFFERENCE case=%d java=%r rust=%r' % (index, j[:200], r[:200]))
        print('Forge C2SModListReply.decode: %d synthetic bodies matched, seed=116513 input_sha256=%s' % (expected, hashlib.sha256(corpus).hexdigest()))
        print('Java decoder accepts additional malformed/duplicate cases; Rust intentionally rejects some. Full protocol is unverified.')


if __name__ == '__main__':
    main()
