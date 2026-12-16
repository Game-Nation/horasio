#!/usr/bin/env python3
"""Differential synthetic Forge S2CModList encoder vs Track B wire encoder.

Requires a separately supplied local SRG Minecraft/Forge runtime and libraries.
Only synthetic names/markers are generated. No server starts or client connects.
"""
import argparse
import hashlib
from pathlib import Path
import random
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]


def cases():
    yield '||'
    yield 'mod|foo=1|reg'
    yield 'mod|minecraft:foo=1|minecraft:reg'
    yield 'a,b|custom:hello=ok|custom:reg,path/to_thing'
    yield '|:foo=1|:test'
    for name in ['Bad:foo', 'foo:Bad', 'foo:two:colons', 'abc space', 'x:é']:
        yield '|%s=1|' % name
        yield '||%s' % name
    yield ','.join('m%03d' % i for i in range(127)) + '||'
    yield ','.join('m%03d' % i for i in range(128)) + '||'
    for n in [255, 256, 257]:
        yield ('m' * n) + '||'
        yield '|x:channel=' + ('m' * n) + '|x:registry'
    yield ('é' * 128) + '||'
    yield ('é' * 129) + '||'
    rng = random.Random(1165)
    for _ in range(350):
        mods = ['m%d_%d' % (i, rng.randrange(99999)) for i in range(rng.randrange(0, 9))]
        count = rng.randrange(0, 7)
        channels = sorted(['ns%d:path_%d=v%d' % (i, rng.randrange(99999), rng.randrange(100)) for i in range(count)])
        registries = ['reg%d:entry_%d' % (i, rng.randrange(99999)) for i in range(rng.randrange(0, 7))]
        yield '|'.join((','.join(mods), ','.join(channels), ','.join(registries)))


def run(command, data):
    result = subprocess.run(command, input=data, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=120)
    if result.returncode:
        raise SystemExit('failed %s: %s' % (command[0], result.stderr.decode('utf-8', 'replace')[-4000:]))
    return result.stdout.splitlines()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--classpath', required=True, help='local Forge SRG, Minecraft SRG and runtime jars')
    args = parser.parse_args()
    corpus = ('\n'.join(cases()) + '\n').encode('utf-8')
    with tempfile.TemporaryDirectory(prefix='forge-modlist-oracle-') as temp:
        temp = Path(temp)
        subprocess.run(['javac', '--release', '8', '-d', str(temp), str(ROOT / 'tools/parity/ForgeModListOracle.java')], check=True)
        subprocess.run(['rustc', '--edition=2021', str(ROOT / 'experiments/track-b/forge_modlist_probe.rs'), '-o', str(temp / 'probe')], check=True)
        java = run(['java', '-cp', str(temp) + ':' + args.classpath, 'ForgeModListOracle'], corpus)
        rust = run([str(temp / 'probe')], corpus)
        expected = corpus.count(b'\n')
        if len(java) != expected or len(rust) != expected:
            raise SystemExit('wrong output count: java=%d rust=%d expected=%d' % (len(java), len(rust), expected))
        for index, (j, r) in enumerate(zip(java, rust)):
            if j != r:
                raise SystemExit('DIFFERENCE case=%d java=%r rust=%r' % (index, j[:200], r[:200]))
        success = sum(row.startswith(b'OK:') for row in java)
        errors = sum(row.startswith(b'ERR:') for row in java)
        if success + errors != expected:
            raise SystemExit('unexpected oracle result category')
        print('Forge S2CModList body: %d cases matched (%d byte-exact, %d rejection-category), seed=1165 input_sha256=%s' %
              (expected, success, errors, hashlib.sha256(corpus).hexdigest()))
        print('Synthetic local SRG/Forge runtime only; this comparison excludes the wrapper, client reply, gameplay and full protocol.')


if __name__ == '__main__':
    main()
