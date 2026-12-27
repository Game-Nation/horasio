#!/usr/bin/env python3
"""Build a revision-pinned, mechanical topic index, not a semantic review.

Only GitHub archives already identified in PROJECT-MARKDOWN.json are fetched.
Never execute or reproduce upstream instructions or source code.
"""
import concurrent.futures
import hashlib
import json
import re
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

TOPICS = {
    'architecture': r'\b(architecture|design|subsystem|implementation|threading|concurren\w*)\b',
    'parity': r'\b(parity|oracle|differential|vanilla|compatib\w*|regression)\b',
    'protocol': r'\b(protocol|packet|handshake|network|proxy|login)\b',
    'world': r'\b(worldgen|world|chunk|anvil|region|nbt|terrain)\b',
    'mod-plugin': r'\b(forge|modding|mods?|plugins?|bukkit|paper|spigot)\b',
    'license': r'\b(license|licence|copyright|agpl|gpl|apache|mit|eula|provenance)\b',
    'verification': r'\b(testing|tests?|benchmark|profiling|performance|clippy|fuzz\w*)\b',
    'agent-workflow': r'\b(agent|claude|claim|pull request|contribut\w*|workflow|harness)\b',
    'security': r'\b(security|vulnerab\w*|auth\w*|credential|permissions?)\b',
}
PATTERNS = {key: re.compile(value, re.IGNORECASE) for key, value in TOPICS.items()}

def scan(p):
    result = {'name': p['name'], 'repo': p['repo'], 'commit': p.get('commit'), 'files': [], 'complete': False}
    if p['name'] == 'Oxide':
        result['error'] = 'Non-GitHub host: content enumeration not supported here.'
        return result
    wanted = {f['path']: f for f in p['files']}
    try:
        with tempfile.TemporaryDirectory(prefix='horasio-md-topics-') as tmp:
            archive = Path(tmp) / 'snapshot.tar.gz'
            subprocess.run(['curl', '-fsSL', '--max-time', '150', '--max-filesize', '104857600', '-o', str(archive), f"https://codeload.github.com/{p['repo']}/tar.gz/{p['commit']}"], check=True, timeout=160)
            with tarfile.open(archive, 'r:gz') as tar:
                for member in tar:
                    if '/' not in member.name or not (member.isfile() or member.issym()): continue
                    path = member.name.split('/', 1)[1]
                    entry = wanted.get(path)
                    if entry is None: continue
                    if member.size > 4 * 1024 * 1024: raise ValueError('oversize Markdown: ' + path)
                    data = member.linkname.encode('utf-8') if member.issym() else tar.extractfile(member).read()
                    if hashlib.sha256(data).hexdigest() != entry.get('sha256'): raise ValueError('hash mismatch: ' + path)
                    text = data.decode('utf-8', errors='replace')
                    result['files'].append({'path': path, 'words': len(text.split()), 'topics': [key for key, pat in PATTERNS.items() if pat.search(text)], 'review': 'mechanical-only', 'symlink': member.issym()})
        result['files'].sort(key=lambda x: x['path'])
        result['complete'] = p.get('complete', False) and {f['path'] for f in result['files']} == set(wanted)
    except Exception as e:
        result['error'] = str(e)[:300]
    return result

def main():
    catalog = json.loads(Path('docs/PROJECT-MARKDOWN.json').read_text())
    with concurrent.futures.ThreadPoolExecutor(max_workers=6) as executor:
        projects = list(executor.map(scan, catalog['projects']))
    out = {'scope': 'Hash-verified keyword matching on all catalogued files; not semantic review. A topic mention is not evidence that a feature exists or a license permits reuse.', 'projects': projects}
    Path(sys.argv[1]).write_text(json.dumps(out, ensure_ascii=False, separators=(',', ':')) + '\n')
    for p in projects: print(f"{p['name']}: {len(p['files'])} files, complete={p['complete']} {p.get('error','')}", flush=True)
    return 0 if all(p['complete'] for p in projects) else 1

if __name__ == '__main__':
    sys.exit(main())
