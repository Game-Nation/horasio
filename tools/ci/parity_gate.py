#!/usr/bin/env python3
"""End-stage Java/Rust parity gate; never downloads a game runtime.

For pull requests, pass --base SHA. For a full nightly, pass --all. Unknown
non-documentation files conservatively select all harnesses. Each comparison
requires the user's local, mapped runtime; lack of it fails rather than passing.
"""
import argparse
import os
from pathlib import Path
import subprocess
import tempfile

from parity_selection import PATTERNS, select_harnesses

ROOT = Path(__file__).resolve().parents[2]
os.chdir(ROOT)
ap = argparse.ArgumentParser(description=__doc__)
mode = ap.add_mutually_exclusive_group(required=True)
mode.add_argument('--base')
mode.add_argument('--all', action='store_true')
a = ap.parse_args()
if a.all:
    selected = set(PATTERNS)
else:
    # Disable rename detection so both a deleted old path and its replacement
    # are considered. Either may affect a harness.
    changed = subprocess.check_output(['git', 'diff', '--no-renames', '--name-only', '-z', a.base + '...HEAD']).decode('utf-8', 'surrogateescape').split('\0')
    selected = select_harnesses(changed)
if not selected:
    print('NO AFFECTED HARNESSES: no comparison was made; not a parity percentage.')
    raise SystemExit(0)
print('Selected harnesses:', ', '.join(sorted(selected)), flush=True)
classpath = os.environ.get('ORACLE_RUNTIME_CLASSPATH', '')
if not classpath:
    raise SystemExit('BLOCKED: ORACLE_RUNTIME_CLASSPATH must name a local, legally supplied mapped 1.16.5 runtime and Netty jars.')
if 'varint' in selected and not all(os.environ.get(k) for k in ('VARINT_WRITE_METHOD', 'VARINT_READ_METHOD')):
    raise SystemExit('BLOCKED: VARINT_WRITE_METHOD and VARINT_READ_METHOD must be verified for the supplied mappings.')
def run(*cmd):
    # The supplied classpath can contain private directory names; do not echo
    # them into public CI logs. The subprocess still receives the real value.
    display = list(cmd)
    for index, arg in enumerate(cmd[:-1]):
        if arg in ('--classpath', '--java-classpath'):
            display[index + 1] = '<local-runtime-classpath>'
    print('+', ' '.join(display), flush=True)
    subprocess.run(cmd, check=True)
# Temporary classes are written outside the checkout; no jar/data is committed.
scratch = tempfile.mkdtemp(prefix='horasio-parity-')
classes = []
for name in sorted(selected):
    if name == 'words':
        run('cargo', 'build', '--manifest-path', 'native/Cargo.toml', '-p', 'oxihybrid-packet-zlib', '--example', 'words_probe')
        classes.append('tools/parity/PacketWordsOracle.java')
    if name == 'varint':
        run('cargo', 'build', '--manifest-path', 'native/Cargo.toml', '-p', 'oxihybrid-net-stage', '--example', 'varint_probe', '--example', 'varint_read_probe')
        classes.extend(('tools/parity/VarIntOracle.java', 'tools/parity/VarIntReadOracle.java'))
    if name == 'rustnet':
        run('cargo', 'build', '--manifest-path', 'native/Cargo.toml', '-p', 'oxihybrid-packet-zlib', '--lib')
if classes:
    run('javac', '-d', scratch, *classes)
cp = scratch + os.pathsep + classpath
if 'words' in selected:
    run('python3', 'tools/parity/packet_words.py', '--java-classpath', cp, '--rust-probe', str(ROOT / 'native/target/debug/examples/words_probe'))
if 'varint' in selected:
    run('python3', 'tools/parity/varint.py', '--java-classpath', cp, '--java-method', os.environ['VARINT_WRITE_METHOD'], '--rust-probe', str(ROOT / 'native/target/debug/examples/varint_probe'))
    run('python3', 'tools/parity/varint_read.py', '--java-classpath', cp, '--java-method', os.environ['VARINT_READ_METHOD'], '--rust-probe', str(ROOT / 'native/target/debug/examples/varint_read_probe'))
if 'forge_modlist' in selected:
    # The supplied runtime must additionally contain Forge's matching SRG jar.
    run('python3', 'tools/parity/forge_modlist.py', '--classpath', classpath)
    run('python3', 'tools/parity/forge_wrapper.py', '--classpath', classpath)
    run('python3', 'tools/parity/forge_reply.py', '--classpath', classpath)
if 'rustnet' in selected:
    # CI is Linux. Honor Cargo's target directory override if explicitly set.
    target = Path(os.environ.get('CARGO_TARGET_DIR', ROOT / 'native/target')).resolve()
    lib = target / 'debug/liboxihybrid_packet_zlib.so'
    if not lib.is_file():
        raise SystemExit('BLOCKED: RustNet JNI library not found at ' + str(lib))
    env = os.environ.copy()
    env['RUSTNET_LIB'] = str(lib)
    print('+ bash experiments/rustnet/test-oracle.sh', flush=True)
    subprocess.run(['bash', 'experiments/rustnet/test-oracle.sh'], check=True, env=env)
print('100% means 100% of what the executed harnesses compared, not full server parity.')
print('Oracle class scratch retained at', scratch)
