#!/usr/bin/env python3
"""Render/check one row per pinned requested-project inventory item (offline)."""
import argparse
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
START = '<!-- BEGIN GENERATED PROJECT LEDGER -->'
END = '<!-- END GENERATED PROJECT LEDGER -->'


def render(inventory, audits, catalogs):
    audit = {p['name']: p for p in audits}
    agents = {}
    for catalog in catalogs:
        for p in catalog:
            agents[p['name']] = [f['path'] for f in p.get('files', [])
                                 if f['path'].split('/')[-1].lower() == 'agents.md']
    if len({p['name'] for p in inventory}) != len(inventory):
        raise ValueError('duplicate project name')
    out = [START, '## Requested project ledger (pinned snapshot)', '',
           'All 77 identifiers from the pinned catalogs are listed below; this is not a complete semantic or license audit. `not audited` means unknown, not permission to copy. Pinned commit dates reflect upstream GitHub API data; execution-host time previously conflicted with the session reporting date. Agent-file presence is from mechanical Markdown inventories; AI policy remains unreviewed unless separately documented. Our policy is never to contact upstream projects.', '',
           'Root-license-family spot checks are heuristic inspections of pinned license text, not per-file clearance. GPL/LGPL/custom/AGPL terms and dependency boundaries require separate review. Detailed hashes and paths: `PROJECT-LICENSE-SPOTCHECK.json`. No modern protocol data is assumed compatible with 1.16.5.', '',
           '| Project | Revision | Pinned commit date UTC | Root license file | Agent files | AI policy | Reuse / status |',
           '| --- | --- | --- | --- | --- | --- | --- |']
    for p in inventory:
        name = p['name']
        repo = p.get('repo')
        link = ('https://' + repo if repo and repo.startswith('git.') else 'https://github.com/' + repo) if repo else p.get('source_link')
        project = f'[{name}]({link})' if link else name
        sha = p.get('commit')
        sha_display = f'`{sha[:12]}`' if sha else 'unresolved'
        a = audit.get(name, {})
        license_files = a.get('root_license_files', [])
        license_text = ', '.join(f"{x['path']}: {x['detected_text']}" for x in license_files) if license_files else 'not audited / unavailable'
        paths = agents.get(name, [])
        agent_text = ', '.join(f'`{path}`' for path in paths) if paths else ('none in inventoried Markdown' if p.get('markdown_inventory_complete') else 'unknown')
        status = 'pinned Feather fetched with experimental overlay; real join/Anvil unverified' if name == 'Feather' else 'no new code copied; file-level review pending'
        values = [project, sha_display, a.get('commit_date_utc', 'not audited'), license_text, agent_text, 'not semantically audited', status]
        out.append('| ' + ' | '.join(str(x).replace('|', '&#124;').replace('\n', ' ') for x in values) + ' |')
    out += ['', END]
    return '\n'.join(out)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    docs = ROOT / 'docs'
    load = lambda p: json.loads((docs / p).read_text())['projects']
    section = render(load('PROJECT-REQUEST-INVENTORY.json'), load('PROJECT-LICENSE-SPOTCHECK.json'),
                     [load('PROJECT-MARKDOWN.json'), load('PROJECT-WIKI-MARKDOWN.json')])
    target = docs / 'PROJECTS.md'
    text = target.read_text()
    if (START in text) != (END in text) or text.count(START) > 1 or text.count(END) > 1:
        raise SystemExit('project ledger markers invalid')
    if START in text:
        before, tail = text.split(START, 1)
        _, after = tail.split(END, 1)
        expected = before + section + after
    else:
        expected = text.rstrip() + '\n\n' + section + '\n'
    if args.check:
        if expected != text:
            raise SystemExit('project ledger stale or missing; run renderer')
        print('Project ledger matches pinned inventory, including all identifiers.')
    else:
        target.write_text(expected)


if __name__ == '__main__':
    main()
