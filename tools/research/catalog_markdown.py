#!/usr/bin/env python3
"""Inventory and mechanically scan markdown from the named upstream projects.

No source files or instructions are executed or copied. A scan is not a
semantic review. Requires gh authentication and public GitHub/codeload access.
"""
import concurrent.futures
import hashlib
import json
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

REPOS = {
    'Calcite': 'tinuxongit/calcite', 'BeichenMC': 'beichenmc/beichenmc',
    'Soulshale': 'hthoene/soulshale', 'gritmc': 'PointOfPressure/gritmc',
    'Horizon': 'horizon-rust/horizon', 'Coral': 'Rinny-Inc/Coral',
    'Infrarust': 'Shadowner/Infrarust', 'Temper': 'temper-mc/temper',
    'Spinel': 'Spinel-MC/Spinel', 'Steel MC': 'Steel-Foundation/SteelMC',
    'PicoLimbo': 'Quozul/PicoLimbo', 'KittyMC': 'Kek5chen/kittymc',
    'PKMC': 'Vulae/pkmc', 'FerrumC': 'ferrumc-rs/ferrumc',
    'Pumpkin': 'Pumpkin-MC/Pumpkin', 'Hyperion': 'hyperion-mc/hyperion',
    'Cactus': 'Cactus-minecraft-server/CactusMC', 'Valence': 'valence-rs/valence',
    'Bamboo': 'macmv/bamboo', 'MCHPRS': 'MCHPR/MCHPRS', 'Feather': 'feather-rs/feather',
}

def gh(path):
    result = subprocess.run(['gh', 'api', path], text=True, capture_output=True, timeout=60)
    if result.returncode:
        raise RuntimeError(result.stderr.strip()[:300])
    return json.loads(result.stdout)

def project(item):
    name, repo = item
    result = {'name': name, 'repo': repo, 'files': [], 'complete': False}
    try:
        sha = gh(f'repos/{repo}/commits/HEAD')['sha']
        tree = gh(f'repos/{repo}/git/trees/{sha}?recursive=1')
        result.update(commit=sha, tree_truncated=tree.get('truncated', True))
        wanted = {x['path']: x for x in tree['tree'] if x.get('type') == 'blob' and x['path'].lower().endswith(('.md', '.markdown'))}
        result['listed_files'] = len(wanted)
        with tempfile.TemporaryDirectory(prefix='md-catalog-') as tmp:
            archive = Path(tmp) / 'source.tar.gz'
            url = f'https://codeload.github.com/{repo}/tar.gz/{sha}'
            subprocess.run(['curl', '-fsSL', '--max-time', '150', '--max-filesize', '104857600', '-o', str(archive), url], check=True, timeout=160)
            with tarfile.open(archive, 'r:gz') as tar:
                for member in tar:
                    if not (member.isfile() or member.issym()) or '/' not in member.name:
                        continue
                    path = member.name.split('/', 1)[1]
                    entry = wanted.get(path)
                    if entry is None:
                        continue
                    if member.size > 4 * 1024 * 1024:
                        result['files'].append({'path': path, 'error': 'markdown exceeds 4 MiB scan limit'})
                        continue
                    data = member.linkname.encode('utf-8') if member.issym() else tar.extractfile(member).read()
                    git_sha = hashlib.sha1(b'blob ' + str(len(data)).encode() + b'\0' + data).hexdigest()
                    text = data.decode('utf-8', errors='replace')
                    result['files'].append({'path': path, 'bytes': len(data),
                                            'sha256': hashlib.sha256(data).hexdigest(),
                                            'git_blob_verified': git_sha == entry['sha'],
                                            'headings': sum(1 for line in text.splitlines() if line.lstrip().startswith('#'))})
        result['files'].sort(key=lambda x: x['path'])
        result['complete'] = (not result['tree_truncated'] and len(result['files']) == len(wanted)
                              and all(f.get('git_blob_verified') for f in result['files']))
    except Exception as e:
        result['error'] = str(e)[:300]
    return result

def main():
    with concurrent.futures.ThreadPoolExecutor(max_workers=6) as pool:
        data = list(pool.map(project, REPOS.items()))
    data.append({'name': 'Oxide', 'repo': 'git.thetxt.io/thetxt/oxide', 'files': [], 'complete': False,
                 'error': 'Non-GitHub host; full markdown enumeration not available via this script.'})
    output = {'scope': 'GitHub HEAD markdown inventory and mechanical byte scan, not full semantic review.', 'projects': data}
    Path(sys.argv[1]).write_text(json.dumps(output, ensure_ascii=False, indent=2) + '\n')
    for p in data:
        print(f"{p['name']}: {len(p['files'])}/{p.get('listed_files', '?')} markdown; complete={p['complete']} {p.get('error', '')}", flush=True)
    return 0 if all(p['complete'] for p in data) else 1

if __name__ == '__main__':
    sys.exit(main())
