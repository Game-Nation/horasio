"""Offline synthetic tests; no downloads or game artifacts."""
import hashlib
import importlib.util
import io
import json
import tempfile
import unittest
import zipfile
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[1] / 'tools/server/fetch_private_mods.py'
spec = importlib.util.spec_from_file_location('fetch_private_mods', SCRIPT)
fetcher = importlib.util.module_from_spec(spec)
spec.loader.exec_module(fetcher)


def jar_bytes():
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, 'w') as z:
        z.writestr('META-INF/MANIFEST.MF', 'synthetic fixture')
    return buf.getvalue()


class Response(io.BytesIO):
    def geturl(self):
        return 'https://cdn.modrinth.com/data/test.jar'


class Opener:
    def __init__(self, payload):
        self.payload = payload
        self.calls = 0

    def open(self, request, timeout):
        self.calls += 1
        return Response(self.payload)


class FetchTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(prefix='fetch-private-test-')
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.payload = jar_bytes()
        self.entry = {'file': fetcher.MISSING[0], 'sha1': hashlib.sha1(self.payload).hexdigest(),
                      'size': len(self.payload), 'download': 'https://cdn.modrinth.com/data/test.jar'}
        self.manifest = self.root / 'manifest.json'
        self.manifest.write_text(json.dumps({'files': [self.entry]}))

    def test_selection_and_strict_cdn_urls(self):
        self.assertEqual(fetcher.selected_entries(self.manifest, [self.entry['file']]), [self.entry])
        with self.assertRaises(ValueError):
            fetcher.selected_entries(self.manifest, [self.entry['file'], self.entry['file']])
        with self.assertRaises(ValueError):
            fetcher.selected_entries(self.manifest, ['../bad.jar'])
        for url in ('http://cdn.modrinth.com/a', 'https://cdn.modrinth.com.evil/a',
                    'https://user@cdn.modrinth.com/a', 'https://cdn.modrinth.com:443/a',
                    'https://cdn.modrinth.com/a?unexpected=secret'):
            with self.assertRaises(ValueError):
                fetcher.validate_url(url)
        with self.assertRaises(ValueError):
            fetcher.RestrictedRedirect().redirect_request(None, None, 302, '', {}, 'https://example.com/')

    def test_verify_only_retains_no_output(self):
        self.assertEqual(fetcher.fetch(self.entry, opener=Opener(self.payload)), len(self.payload))
        self.assertEqual(sorted(x.name for x in self.root.iterdir()), ['manifest.json'])

    def test_exact_download_staged_privately_without_overwrite(self):
        target = self.root / self.entry['file']
        self.assertEqual(fetcher.fetch(self.entry, self.root, Opener(self.payload)), len(self.payload))
        self.assertEqual(target.read_bytes(), self.payload)
        self.assertEqual(target.stat().st_mode & 0o777, 0o600)
        opener = Opener(self.payload)
        with self.assertRaises(FileExistsError):
            fetcher.fetch(self.entry, self.root, opener)
        self.assertEqual(opener.calls, 0)
        self.assertEqual(target.read_bytes(), self.payload)
        self.assertFalse(any(p.name.startswith('.horasio-fetch-') for p in self.root.iterdir()))

    def test_racing_destination_is_never_replaced(self):
        target = self.root / self.entry['file']
        original = self.payload

        class RaceOpener(Opener):
            def open(self, request, timeout):
                target.write_bytes(b'existing')
                return Response(original)

        with self.assertRaises(FileExistsError):
            fetcher.fetch(self.entry, self.root, RaceOpener(self.payload))
        self.assertEqual(target.read_bytes(), b'existing')
        self.assertFalse(any(p.name.startswith('.horasio-fetch-') for p in self.root.iterdir()))

    def test_mismatch_and_nonjar_leave_no_output(self):
        for payload in (b'x' * len(self.payload), self.payload + b'x'):
            with self.assertRaises(ValueError):
                fetcher.fetch(self.entry, self.root, Opener(payload))
            self.assertFalse((self.root / self.entry['file']).exists())
            self.assertFalse(any(p.name.startswith('.horasio-fetch-') for p in self.root.iterdir()))
        invalid = b'not a jar'
        entry = dict(self.entry, size=len(invalid), sha1=hashlib.sha1(invalid).hexdigest())
        with self.assertRaises(ValueError):
            fetcher.fetch(entry, self.root, Opener(invalid))

    def test_hosted_audit_does_not_run_server_or_upload_jars(self):
        workflow = (fetcher.ROOT / '.github/workflows/steady-profile.yml').read_text()
        audit = workflow.split('  owner-input-audit:\n', 1)[1].split('  profile:\n', 1)[0]
        self.assertIn("if: inputs.mode == 'owner-input-audit'", audit)
        self.assertIn('--verify-only', audit)
        self.assertNotIn('upload-artifact', audit)
        self.assertNotIn('mf_hold.sh', audit)
        profile = workflow.split('  profile:\n', 1)[1].split('    runs-on:', 1)[0]
        self.assertIn("inputs.mode != 'owner-input-audit'", profile)

    def test_rejects_symlink_existing_target_and_repository_output(self):
        target = self.root / self.entry['file']
        target.symlink_to(self.root / 'missing')
        with self.assertRaises(FileExistsError):
            fetcher.fetch(self.entry, self.root, Opener(self.payload))
        with self.assertRaises(ValueError):
            fetcher.validate_output(fetcher.ROOT / 'tools')


if __name__ == '__main__':
    unittest.main()
