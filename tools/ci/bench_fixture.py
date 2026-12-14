#!/usr/bin/env python3
"""Clone and verify a stopped *temporary benchmark* server's world and state.

Only use on isolated throwaway data; never point at a live server. Files are
copied, not hard-linked; session.lock is deliberately excluded. Symlinks fail
closed. The manifest verifies that every arm starts from the same bytes.
"""
import hashlib
import json
import shutil
import sys
from pathlib import Path


def manifest(root):
    result = {}
    for path in sorted(root.rglob('*')):
        if path.is_symlink():
            raise ValueError(f'symlink not permitted: {path}')
        if path.is_file() and path.name not in {'session.lock', 'fixture-manifest.json'}:
            h = hashlib.sha256()
            with path.open('rb') as f:
                for block in iter(lambda: f.read(1024 * 1024), b''):
                    h.update(block)
            result[path.relative_to(root).as_posix()] = h.hexdigest()
    return result


def capture(source, target):
    source, target = Path(source).resolve(), Path(target).resolve()
    if not source.is_dir() or target.exists() or source == target or source in target.parents or target in source.parents:
        raise ValueError('source must exist; target must not exist or overlap it')
    names = [p.name for p in source.iterdir() if p.is_dir() and (p.name.startswith('world') or p.name in {'plugins', 'config'})]
    if 'world' not in names or 'plugins' not in names:
        raise ValueError('expected world and plugins directories')
    manifest(source)  # fail closed on any symlink before copying
    target.mkdir(parents=True)
    try:
        for name in sorted(names):
            shutil.copytree(source / name, target / name, ignore=shutil.ignore_patterns('session.lock'))
        files = manifest(target)
        (target / 'fixture-manifest.json').write_text(json.dumps({'dirs': sorted(names), 'files': files}, sort_keys=True))
        return len(files)
    except BaseException:
        shutil.rmtree(target)
        raise


def restore(source, dest):
    source, dest = Path(source).resolve(), Path(dest).resolve()
    if not source.is_dir() or not dest.is_dir() or source == dest or source in dest.parents or dest in source.parents:
        raise ValueError('source and destination must exist and not overlap')
    info = json.loads((source / 'fixture-manifest.json').read_text())
    names = info['dirs']
    if not isinstance(names, list) or not names or any(Path(x).name != x or not (x.startswith('world') or x in {'plugins','config'}) for x in names):
        raise ValueError('invalid fixture directory names')
    if manifest(source) != info['files']:
        raise ValueError('fixture hash mismatch')
    for name in names:
        target = dest / name
        if target.is_symlink():
            raise ValueError('destination symlink forbidden')
        if target.exists():
            shutil.rmtree(target)
        shutil.copytree(source / name, target)
        if manifest(source / name) != manifest(target):
            raise ValueError('restored directory hash mismatch')
    return len(info['files'])


if __name__ == '__main__':
    try:
        op, src, dst = sys.argv[1:]
        n = {'capture': capture, 'restore': restore}[op](src, dst)
        print(f'BENCH_FIXTURE {op} verified files={n}')
    except (OSError, ValueError, KeyError, TypeError) as e:
        print('BENCH_FIXTURE INVALID:', e, file=sys.stderr)
        sys.exit(1)
