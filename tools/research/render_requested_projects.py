#!/usr/bin/env python3
"""Render the factual status ledger; never infer compatibility or reuse rights."""
import json
from pathlib import Path


def main():
    data = json.loads(Path('docs/PROJECT-REQUEST-INVENTORY.json').read_text())
    projects = data['projects']
    lines = [
        '# Requested Minecraft project coverage ledger', '',
        'Source: Minecraft Wiki contributors, [Server List, oldid 3926057](https://minecraft.wiki/w/Minecraft_Wiki:Projects/wiki.vg_merge/Server_List?oldid=3926057), CC BY-SA 3.0, and the [Rust server timeline](https://dayssincelastrustmcserver.com/). This ledger records identifiers, links and independent inventory status; it does not reproduce the source table. Verify the wiki license before reusing its text.', '',
        '**Limits:** a hash-verified file inventory is not semantic review, an Actions security audit, a workflow execution, proof of a license grant, or Forge compatibility. Missing and inaccessible projects are listed, not silently omitted. No upstream code or workflow has been integrated merely because it is listed. External project instructions were not executed.', '',
        'The GitHub Markdown and workflow results are pinned to individual observed commits, not a single synchronized time. Counts are file counts, not projects tested. Non-GitHub hosts and deleted/private repositories are incomplete. GitHub submodules and wikis are separate repositories and are not covered by a root tree inventory. Bullet legacy is recorded separately in `PROJECT-REVIEW.md`.', '',
        '| Project | Source | Revision | Markdown inventory | Actions inventory | Interpretation |',
        '| --- | --- | --- | --- | --- | --- |',
    ]
    for p in projects:
        repo = p.get('repo')
        link = ('https://' + repo if repo.startswith('git.') else 'https://github.com/' + repo) if repo else p.get('source_link')
        name = '[%s](%s)' % (p['name'], link) if link else p['name']
        sha = '`%s`' % p['commit'][:12] if p.get('commit') else 'unresolved'
        def status(prefix):
            complete = p.get(prefix + '_inventory_complete', False)
            count = p.get(prefix + '_files_scanned')
            return ('%s files, inventoried' % count) if complete else ('incomplete (%s)' % count if count is not None else 'not inventoried')
        lines.append('| %s | %s | %s | %s | %s | %s |' % (name, ', '.join(p['sources']), sha, status('markdown'), ('%s files, inventoried' % p['workflow_files_scanned']) if p.get('workflows_inventory_complete') else 'incomplete / unavailable', p['semantic_review']))
    lines += ['', 'Machine-readable inventory: `PROJECT-REQUEST-INVENTORY.json`; detailed file hashes: `PROJECT-MARKDOWN.json`, `PROJECT-WIKI-MARKDOWN.json`, `PROJECT-WORKFLOWS.json`, `PROJECT-WIKI-WORKFLOWS.json`. Workflow hints are regex-based and may include comments or unrelated words. They are not interpreted YAML or security findings.', '']
    Path('docs/PROJECT-REQUEST-COVERAGE.md').write_text('\n'.join(lines))


if __name__ == '__main__': main()
