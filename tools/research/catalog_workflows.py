#!/usr/bin/env python3
"""Mechanically inventory workflow files at the existing pinned GitHub revisions.

Remote files are untrusted data, never executed. Hints are regex matches, not a
YAML parser, a security audit, or proof that a workflow ran. Symlinks are hashed
as Git symlink blobs and are not followed. An incomplete tree fails closed.
"""
import concurrent.futures
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import tarfile
import tempfile

MAX_BYTES = 2 * 1024 * 1024
USE = re.compile(r'^\s*-?\s*uses\s*:\s*["\']?([^\s"\'#]+)', re.M)
EVENT = re.compile(r'\b(pull_request_target|workflow_dispatch|workflow_call|schedule|push|pull_request)\b')
SHA = re.compile(r'^[0-9a-fA-F]{40}$')


def is_workflow(path):
    pieces = path.split('/')
    return len(pieces) == 3 and pieces[:2] == ['.github', 'workflows'] and path.lower().endswith(('.yml', '.yaml'))


def inspect(data, symlink=False):
    if symlink:
        return {'kind': 'symlink', 'hints': None}
    text = data.decode('utf-8', errors='replace')
    uses = USE.findall(text)
    def kind(ref):
        if ref.startswith('./'): return 'local'
        if ref.startswith('docker://'): return 'container'
        if '@' not in ref: return 'other_or_dynamic'
        return 'sha_pinned' if SHA.fullmatch(ref.rsplit('@', 1)[1]) else 'mutable_or_dynamic'
    counts = {k: 0 for k in ('local', 'container', 'other_or_dynamic', 'sha_pinned', 'mutable_or_dynamic')}
    for ref in uses: counts[kind(ref)] += 1
    return {'kind': 'file', 'hints': {'event_word_mentions': sorted(set(EVENT.findall(text))),
                                      'uses_line_count': len(uses), 'uses_ref_classes': counts}}


def extract_inventory(tar, wanted):
    files = []
    seen = set()
    for member in tar:
        if '/' not in member.name or not (member.isfile() or member.issym()): continue
        path = member.name.split('/', 1)[1]
        if path not in wanted: continue
        if path in seen: raise ValueError('duplicate archive entry: ' + path)
        seen.add(path)
        if member.size > MAX_BYTES: raise ValueError('workflow exceeds scan limit: ' + path)
        data = member.linkname.encode('utf-8') if member.issym() else tar.extractfile(member).read()
        git_sha = hashlib.sha1(b'blob ' + str(len(data)).encode() + b'\0' + data).hexdigest()
        if git_sha != wanted[path]['sha']: raise ValueError('Git blob mismatch: ' + path)
        files.append({'path': path, 'bytes': len(data), 'sha256': hashlib.sha256(data).hexdigest(),
                      'git_blob_verified': True, **inspect(data, member.issym())})
    return sorted(files, key=lambda v: v['path'])


def scan(p):
    result = {'name': p['name'], 'repo': p['repo'], 'commit': p.get('commit'), 'files': [], 'complete': False}
    if not p['repo'].count('/') == 1 or not p.get('commit'):
        result['error'] = 'Non-GitHub host or missing revision; enumeration not supported.'
        return result
    try:
        cmd = subprocess.run(['gh', 'api', f"repos/{p['repo']}/git/trees/{p['commit']}?recursive=1"],
                             text=True, capture_output=True, timeout=60, check=True)
        tree = json.loads(cmd.stdout)
        result['tree_truncated'] = tree.get('truncated', True)
        wanted = {x['path']: x for x in tree['tree'] if x.get('type') == 'blob' and is_workflow(x['path'])}
        result['listed_files'] = len(wanted)
        with tempfile.TemporaryDirectory(prefix='workflow-catalog-') as tmp:
            archive = Path(tmp) / 'source.tar.gz'
            subprocess.run(['curl', '-fsSL', '--max-time', '150', '--max-filesize', '104857600', '-o', str(archive),
                            f"https://codeload.github.com/{p['repo']}/tar.gz/{p['commit']}"], check=True, timeout=160)
            with tarfile.open(archive, 'r:gz') as tar:
                result['files'] = extract_inventory(tar, wanted)
        result['complete'] = not result['tree_truncated'] and {f['path'] for f in result['files']} == set(wanted)
    except Exception as error:
        result['error'] = str(error)[:300]
    return result


def main():
    if len(sys.argv) not in (2, 3): raise SystemExit('usage: catalog_workflows.py OUTPUT.json [MARKDOWN_CATALOG.json]')
    catalog = json.loads(Path(sys.argv[2] if len(sys.argv) == 3 else 'docs/PROJECT-MARKDOWN.json').read_text())
    with concurrent.futures.ThreadPoolExecutor(max_workers=5) as executor:
        projects = list(executor.map(scan, catalog['projects']))
    result = {'scope': 'Pinned tree Git-blob-verified workflow inventory; regex hints are not parsed events, execution proof, security assessment or semantic review. No upstream workflow was executed.', 'projects': projects}
    Path(sys.argv[1]).write_text(json.dumps(result, ensure_ascii=False, indent=2) + '\n')
    for p in projects:
        print("%s: %d/%s workflows; complete=%s %s" % (p['name'], len(p['files']), p.get('listed_files', '?'), p['complete'], p.get('error', '')), flush=True)
    return 0 if all(p['complete'] for p in projects) else 1


if __name__ == '__main__': sys.exit(main())
