#!/usr/bin/env python3
"""Fail closed on selected private/binary paths in a GitHub-generated source tarball.

This is a filename/type safeguard, not a copyright or secret-content audit.
Never extract an untrusted tarball to perform this check.
"""
import argparse
from pathlib import PurePosixPath
import tarfile

BLOCKED_SUFFIXES = {'.jar', '.class', '.mca', '.mcr', '.nbt', '.pem', '.key', '.p12', '.pfx', '.zip', '.gz', '.7z', '.rar'}
BLOCKED_PARTS = {'.git', '.ssh', '.local', 'google_drive', 'world', 'world_nether', 'world_the_end'}
# Project-owned synthetic Java test fixture, not a Minecraft save. Exact paths
# only: a new file or actual world data under this tree must still be reviewed.
_FIXTURE = 'tools/ci/tick_agent/test/net/minecraft/world'
SAFE_FIXTURE_PATHS = {_FIXTURE, _FIXTURE + '/chunk', _FIXTURE + '/chunk/storage',
                      _FIXTURE + '/chunk/storage/regionfileversion.java'}


def blocked(member):
    p = PurePosixPath(member.name)
    parts = [part.lower() for part in p.parts]
    if p.is_absolute() or '..' in p.parts or not parts:
        return 'unsafe path'
    # GitHub adds one top-level directory; do not inspect that prefix as data.
    inner = parts[1:]
    if any(part in BLOCKED_PARTS for part in inner) and '/'.join(inner) not in SAFE_FIXTURE_PATHS:
        return 'private or world path'
    if p.suffix.lower() in BLOCKED_SUFFIXES:
        return 'binary or private suffix'
    if inner and (inner[-1] == '.env' or inner[-1].startswith('.env.')):
        return 'environment file'
    if member.issym() or member.islnk():
        target = PurePosixPath(member.linkname)
        if target.is_absolute() or '..' in target.parts:
            return 'unsafe link'
    elif not (member.isfile() or member.isdir()):
        return 'unsupported tar member type'
    return None


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('archive')
    args = parser.parse_args()
    count = 0
    with tarfile.open(args.archive, mode='r:gz') as archive:
        for member in archive:
            count += 1
            reason = blocked(member)
            if reason:
                raise SystemExit('BLOCKED: %s (%s)' % (member.name, reason))
    if not count:
        raise SystemExit('BLOCKED: empty archive')
    print('Archive filename/type check passed for %d entries; not a copyright or secret audit.' % count)


if __name__ == '__main__':
    main()
