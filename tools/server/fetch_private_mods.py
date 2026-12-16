#!/usr/bin/env python3
"""Fetch missing owner-pack inputs privately, verifying exact manifest bytes.

Never overwrites files or commits/distributes JARs. The network source and
expected hashes come from the checked-in manifest; obtaining or using a file
still requires independently reviewing its license and authenticity.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import sys
import tempfile
import urllib.parse
import urllib.request
import zipfile

ROOT = Path(__file__).resolve().parents[2]
MANIFEST = ROOT / 'bench/lineup/modpack/CUANTIC-FULL.json'
HOST = 'cdn.modrinth.com'
MAX_SIZE = 64 * 1024 * 1024
MISSING = (
    'mapperbase-1.16.5-2.4.0.0.jar',
    'supplementaries-1.16.5-0.18.4b.jar',
    'player-animation-lib-forge-0.4.0+1.16.5.jar',
    'ferritecore-2.1.1-forge.jar',
    'emotecraft-for-MC1.16.5-2.2.7-b.build.47-forge.jar',
    'roadstuff-1.16.5-4.3.0.jar',
    'selene-1.16.5-1.9.0.jar',
    'voicechat-forge-1.16.5-2.3.23.jar',
)


def validate_url(url):
    if not isinstance(url, str):
        raise ValueError('invalid source URL')
    parsed = urllib.parse.urlsplit(url)
    if parsed.scheme != 'https' or parsed.netloc != HOST or not parsed.path or parsed.query or parsed.fragment:
        raise ValueError('source URL must be HTTPS on the expected CDN')


class RestrictedRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        validate_url(newurl)
        return super().redirect_request(req, fp, code, msg, headers, newurl)


def selected_entries(manifest, names):
    entries = json.loads(manifest.read_text(encoding='utf-8'))['files']
    by_name = {}
    for entry in entries:
        name = entry['file']
        if name in by_name:
            raise ValueError('duplicate manifest filename')
        by_name[name] = entry
    if not names or len(set(names)) != len(names):
        raise ValueError('select at least one unique filename')
    result = []
    for name in names:
        if name not in MISSING or name not in by_name or Path(name).name != name or '\\' in name:
            raise ValueError('filename is not an allowed missing input')
        entry = by_name[name]
        sha1, size = entry['sha1'], entry['size']
        if (not isinstance(sha1, str) or len(sha1) != 40 or
                any(c not in '0123456789abcdef' for c in sha1) or
                type(size) is not int or not 0 < size <= MAX_SIZE):
            raise ValueError('invalid manifest digest or size')
        validate_url(entry['download'])
        result.append(entry)
    return result


def validate_output(directory):
    if directory.is_symlink() or not directory.is_dir():
        raise ValueError('output must be an existing regular directory')
    directory = directory.resolve()
    # Files within a repository are permitted only under its ignored build tree.
    build = (ROOT / 'build').resolve()
    if directory == ROOT or (ROOT in directory.parents and directory != build and build not in directory.parents):
        raise ValueError('output must be outside the repository or under ignored build/')
    return directory


def fetch(entry, output=None, opener=None):
    name, expected_size, expected_sha1 = entry['file'], entry['size'], entry['sha1']
    validate_url(entry['download'])
    if output is not None:
        output = validate_output(output)
        target = output / name
        if os.path.lexists(target):
            raise FileExistsError('destination exists; refusing to overwrite')
    else:
        target = None
    opener = opener or urllib.request.build_opener(RestrictedRedirect())
    # NamedTemporaryFile resides in the output filesystem so a hard-link can
    # atomically publish a complete file without ever replacing existing data.
    with tempfile.NamedTemporaryFile(prefix='.horasio-fetch-', dir=output) as temp:
        h = hashlib.sha1()
        size = 0
        request = urllib.request.Request(entry['download'], headers={'User-Agent': 'horasio-private-fetch/1'})
        with opener.open(request, timeout=45) as response:
            # Defense in depth if an opener returns a URL without redirect checks.
            validate_url(response.geturl())
            while True:
                chunk = response.read(65536)
                if not chunk:
                    break
                size += len(chunk)
                if size > expected_size or size > MAX_SIZE:
                    raise ValueError('download exceeds manifest size')
                h.update(chunk)
                temp.write(chunk)
        temp.flush()
        if size != expected_size or h.hexdigest() != expected_sha1:
            raise ValueError('download size or SHA-1 does not match manifest')
        if not zipfile.is_zipfile(temp.name):
            raise ValueError('matching download is not a valid JAR/ZIP')
        if target is not None:
            os.fsync(temp.fileno())
            os.link(temp.name, target, follow_symlinks=False)
    return size


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--verify-only', action='store_true', help='verify downloads temporarily; do not retain JARs')
    mode.add_argument('--output', type=Path, help='existing private scratch directory; never overwrite files')
    parser.add_argument('--file', action='append', default=[], help='exact missing filename; repeat, or omit to select all eight')
    args = parser.parse_args()
    try:
        entries = selected_entries(MANIFEST, args.file or MISSING)
        output = validate_output(args.output) if args.output is not None else None
        failed = False
        for entry in entries:
            try:
                size = fetch(entry, output)
                print(f"VERIFIED {entry['file']} ({size} bytes)", flush=True)
            except (OSError, ValueError, zipfile.BadZipFile) as error:
                print(f"FAILED {entry['file']}: {type(error).__name__}", file=sys.stderr, flush=True)
                failed = True
        return 1 if failed else 0
    except (OSError, ValueError, KeyError, TypeError, json.JSONDecodeError) as error:
        print(f'ERROR: {error}', file=sys.stderr)
        return 2


if __name__ == '__main__':
    sys.exit(main())
