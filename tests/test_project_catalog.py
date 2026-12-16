"""Offline safety and fail-closed checks for the upstream workflow inventory."""
import hashlib
import importlib.util
import io
import json
from pathlib import Path
import tarfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location('catalog_workflows', ROOT / 'tools/research/catalog_workflows.py')
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)


def blob(data):
    return hashlib.sha1(b'blob ' + str(len(data)).encode() + b'\0' + data).hexdigest()


def archive(entries):
    out = io.BytesIO()
    with tarfile.open(fileobj=out, mode='w:gz') as tar:
        for path, data, kind in entries:
            info = tarfile.TarInfo('source/' + path)
            if kind == 'symlink':
                info.type = tarfile.SYMTYPE
                info.linkname = data.decode()
                tar.addfile(info)
            else:
                info.size = len(data)
                tar.addfile(info, io.BytesIO(data))
    out.seek(0)
    return out


class WorkflowInventoryTests(unittest.TestCase):
    def test_scope_and_inexact_heuristics_are_clear(self):
        self.assertTrue(mod.is_workflow('.github/workflows/build.yml'))
        for path in ('docs/build.yml', '.github/workflows/sub/build.yml', '.github/actions/run.yml', '.github/workflows/a.md'):
            self.assertFalse(mod.is_workflow(path))
        data = b'push:\n  - uses: actions/checkout@v4\n  - uses: org/a@0123456789012345678901234567890123456789\n  - uses: ./local\n'
        hints = mod.inspect(data)['hints']
        self.assertEqual(hints['event_word_mentions'], ['push'])
        self.assertEqual(hints['uses_ref_classes']['sha_pinned'], 1)
        self.assertEqual(hints['uses_ref_classes']['mutable_or_dynamic'], 1)
        self.assertEqual(hints['uses_ref_classes']['local'], 1)

    def test_blob_integrity_and_symlinks_not_followed(self):
        path = '.github/workflows/build.yml'
        data = b'uses: actions/checkout@v4\n'
        with tarfile.open(fileobj=archive([(path, data, 'file')])) as tar:
            rows = mod.extract_inventory(tar, {path: {'sha': blob(data)}})
        self.assertTrue(rows[0]['git_blob_verified'])
        with tarfile.open(fileobj=archive([(path, data, 'file')])) as tar:
            with self.assertRaisesRegex(ValueError, 'Git blob mismatch'):
                mod.extract_inventory(tar, {path: {'sha': '0' * 40}})
        target = b'../../untrusted.yml'
        with tarfile.open(fileobj=archive([(path, target, 'symlink')])) as tar:
            rows = mod.extract_inventory(tar, {path: {'sha': blob(target)}})
        self.assertEqual(rows[0]['kind'], 'symlink')
        self.assertIsNone(rows[0]['hints'])

    def test_duplicate_archive_path_fails(self):
        path, data = '.github/workflows/test.yml', b'abc'
        with tarfile.open(fileobj=archive([(path, data, 'file'), (path, data, 'file')])) as tar:
            with self.assertRaisesRegex(ValueError, 'duplicate archive entry'):
                mod.extract_inventory(tar, {path: {'sha': blob(data)}})

    def test_truncated_tree_or_missing_archive_entry_is_incomplete(self):
        path, data = '.github/workflows/test.yml', b'abc'
        project = {'name': 'example', 'repo': 'owner/repo', 'commit': 'a' * 40}
        for truncated, entries in ((True, [(path, data, 'file')]), (False, []), (False, [(path, data, 'file')])):
            tree = {'truncated': truncated, 'tree': [{'type': 'blob', 'path': path, 'sha': blob(data)}]}
            def run(command, **kwargs):
                if command[0] == 'gh': return SimpleNamespace(stdout=json.dumps(tree))
                Path(command[command.index('-o') + 1]).write_bytes(archive(entries).getvalue())
                return SimpleNamespace()
            with patch.object(mod.subprocess, 'run', side_effect=run):
                result = mod.scan(project)
            self.assertEqual(result['complete'], not truncated and bool(entries))

    def test_coverage_ledger_matches_pinned_catalogs(self):
        ledger = json.loads((ROOT / 'docs/PROJECT-REQUEST-INVENTORY.json').read_text())['projects']
        self.assertEqual(len(ledger), 77)
        self.assertEqual(len({p['name'] for p in ledger}), 77)
        self.assertEqual(sum('rust-timeline' in p['sources'] for p in ledger), 22)
        self.assertEqual(sum('wiki-list' in p['sources'] for p in ledger), 63)
        for label, filename in (('markdown', 'PROJECT-MARKDOWN.json'), ('markdown', 'PROJECT-WIKI-MARKDOWN.json'),
                                ('workflows', 'PROJECT-WORKFLOWS.json'), ('workflows', 'PROJECT-WIKI-WORKFLOWS.json')):
            rows = {x['name']: x for x in ledger}
            catalog = json.loads((ROOT / 'docs' / filename).read_text())['projects']
            for p in catalog:
                row = rows[p['name']]
                self.assertEqual(row[label + '_inventory_complete'], p['complete'])
                self.assertEqual(row['markdown_files_scanned' if label == 'markdown' else 'workflow_files_scanned'], len(p['files']))
                if p['complete']:
                    self.assertEqual(row['commit'], p['commit'])


if __name__ == '__main__': unittest.main()
