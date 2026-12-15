#!/usr/bin/env python3
"""Compare Forge's actual login wrapper with Track B's shared Rust encoder.

Only synthetic payloads are used. The discriminator is not interpreted here;
this does not exercise the handshake or establish Forge compatibility.
"""
import argparse
import hashlib
from pathlib import Path
import random
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]


def cases():
    rng = random.Random(116512)
    sizes = [0, 1, 2, 126, 127, 128, 129, 255, 256, 16382, 16383, 16384, 16385, 65535, 65536, 262144]
    sizes.extend(rng.randrange(0, 2049) for _ in range(250))
    for n in sizes:
        payload = bytes(rng.randrange(256) for _ in range(n))
        yield '%d:%s' % (rng.randrange(17), payload.hex())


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
    with tempfile.TemporaryDirectory(prefix='forge-wrapper-oracle-') as directory:
        path = Path(directory)
        subprocess.run(['javac', '--release', '8', '-d', str(path), str(ROOT / 'tools/parity/ForgeWrapperOracle.java')], check=True)
        subprocess.run(['rustc', '--edition=2021', '-A', 'dead_code', str(ROOT / 'experiments/track-b/forge_wrapper_probe.rs'), '-o', str(path / 'probe')], check=True)
        java = run(['java', '-cp', str(path) + ':' + args.classpath, 'ForgeWrapperOracle'], corpus)
        rust = run([str(path / 'probe')], corpus)
        expected = corpus.count(b'\n')
        if len(java) != expected or len(rust) != expected:
            raise SystemExit('wrong output count: java=%d rust=%d expected=%d' % (len(java), len(rust), expected))
        for index, (j, r) in enumerate(zip(java, rust)):
            if j != r or not j.startswith(b'OK:'):
                raise SystemExit('DIFFERENCE case=%d java=%r rust=%r' % (index, j[:120], r[:120]))
        print('Forge FMLLoginWrapper.wrapPacket: %d exact frames, seed=116512 input_sha256=%s' %
              (expected, hashlib.sha256(corpus).hexdigest()))
        print('Java input consumption checked; Rust borrows input. Discriminator, handshake, target 36.2.42 and gameplay are unverified.')


if __name__ == '__main__':
    main()
