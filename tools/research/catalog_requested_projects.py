#!/usr/bin/env python3
"""Hash-inventory GitHub Markdown for additional wiki-linked projects.

Identification is based on links in the cited wiki snapshot, not proof of
upstream identity, features or license. Never execute downloaded source.
"""
import concurrent.futures
import json
from pathlib import Path
import sys
from catalog_markdown import project


def main():
    if len(sys.argv) != 2: raise SystemExit('usage: catalog_requested_projects.py OUTPUT.json')
    source = json.loads(Path('docs/PROJECT-REQUEST-INVENTORY.json').read_text())
    candidates = [(p['name'], p['repo']) for p in source['projects']
                  if p.get('identity', '').startswith('Wiki links this repository')]
    with concurrent.futures.ThreadPoolExecutor(max_workers=5) as pool:
        projects = list(pool.map(project, candidates))
    Path(sys.argv[1]).write_text(json.dumps({'scope': 'Markdown inventory for additional wiki-linked GitHub repositories at observed HEAD; not semantic review or compatibility evidence.', 'projects': projects}, ensure_ascii=False, indent=2) + '\n')
    for p in projects:
        print('%s: %d/%s markdown; complete=%s %s' % (p['name'], len(p['files']), p.get('listed_files', '?'), p['complete'], p.get('error', '')), flush=True)
    return 0 if all(p['complete'] for p in projects) else 1


if __name__ == '__main__': sys.exit(main())
