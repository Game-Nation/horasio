"""The checked-in requested-project table must match the pinned catalog."""
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import unittest

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location('project_ledger', ROOT / 'tools/research/render_project_ledger.py')
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)


class ProjectLedgerTests(unittest.TestCase):
    def test_checked_in_table_is_current(self):
        subprocess.run([sys.executable, str(ROOT / 'tools/research/render_project_ledger.py'), '--check'], check=True)

    def test_missing_row_and_duplicate_catalog_entry(self):
        data = json.loads((ROOT / 'docs/PROJECT-REQUEST-INVENTORY.json').read_text())['projects']
        audits = json.loads((ROOT / 'docs/PROJECT-LICENSE-SPOTCHECK.json').read_text())['projects']
        catalogs = [json.loads((ROOT / 'docs' / name).read_text())['projects'] for name in ('PROJECT-MARKDOWN.json', 'PROJECT-WIKI-MARKDOWN.json')]
        full = mod.render(data, audits, catalogs)
        missing = mod.render(data[:-1], audits, catalogs)
        self.assertNotEqual(full, missing)
        with self.assertRaisesRegex(ValueError, 'duplicate project name'):
            mod.render(data + data[:1], audits, catalogs)
        self.assertEqual(sum(1 for line in full.splitlines() if line.startswith('| [') or line.startswith('| <')), len(data))

    def test_audits_match_inventory_commit(self):
        inventory = {p['name']: p for p in json.loads((ROOT / 'docs/PROJECT-REQUEST-INVENTORY.json').read_text())['projects']}
        audits = json.loads((ROOT / 'docs/PROJECT-LICENSE-SPOTCHECK.json').read_text())['projects']
        self.assertEqual(len(audits), len({p['name'] for p in audits}))
        for audit in audits:
            self.assertEqual(audit['commit'], inventory[audit['name']]['commit'])
            self.assertEqual(audit['repo'], inventory[audit['name']]['repo'])
            for license_file in audit.get('root_license_files', []):
                self.assertTrue(license_file['git_blob_verified'])
                self.assertRegex(license_file['git_blob'], r'^[0-9a-f]{40}$')
                self.assertRegex(license_file['sha256'], r'^[0-9a-f]{64}$')


if __name__ == '__main__': unittest.main()
