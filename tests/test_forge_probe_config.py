"""Synthetic probe-extractor fixtures: not Forge wire-parity evidence."""
import json
from pathlib import Path
import stat
import subprocess
import sys
import tempfile
import unittest

import importlib.util

SCRIPT = Path(__file__).resolve().parents[1] / 'tools/track-b/make_probe_config.py'
spec = importlib.util.spec_from_file_location('make_probe_config', SCRIPT)
probe = importlib.util.module_from_spec(spec)
spec.loader.exec_module(probe)

# Independent fixed encoding: channel, wrapper length 18, packet id 1,
# one mod, one channel/version pair, one registry.
ADVERTISEMENT = (b"\x0dfml:handshake\x12\x01\x01\x03mod\x01\x03foo\x011\x01\x03reg")
EXPECTED = {'mods': ['mod'], 'channels': {'foo': '1'}, 'registries': ['reg'],
            'required_client_mods': [], 'required_client_channels': {}}


class ForgeProbeConfigTest(unittest.TestCase):
    def test_synthetic_advertisement_and_invalid_lengths(self):
        self.assertEqual(probe.server_advertisement(ADVERTISEMENT), EXPECTED)
        with self.assertRaises(ValueError):
            probe.server_advertisement(ADVERTISEMENT[:-1])
        with self.assertRaises(ValueError):
            probe.server_advertisement(ADVERTISEMENT + b'\x00')
        with self.assertRaises(ValueError):
            probe.server_advertisement(b'\x80\x80\x80\x80\x10')

    def test_private_create_and_refuse_existing_and_symlink(self):
        with tempfile.TemporaryDirectory(prefix='synthetic-forge-probe-') as tmp:
            base = Path(tmp)
            source = base / 'synthetic.json'
            source.write_text(json.dumps([{'channel': 'fml:loginwrapper',
                                           'request': list(ADVERTISEMENT)}]))
            dest = base / 'output.json'
            command = [sys.executable, str(SCRIPT), '--transcript', str(source), '--output', str(dest)]
            result = subprocess.run(command, capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(json.loads(dest.read_text()), EXPECTED)
            self.assertEqual(stat.S_IMODE(dest.stat().st_mode), 0o600)
            self.assertNotEqual(subprocess.run(command, capture_output=True).returncode, 0)
            self.assertEqual(json.loads(dest.read_text()), EXPECTED)

            # A dangling final-component link must not create its target.
            target = base / 'must-not-create.json'
            link = base / 'link.json'
            link.symlink_to(target)
            command[-1] = str(link)
            self.assertNotEqual(subprocess.run(command, capture_output=True).returncode, 0)
            self.assertFalse(target.exists())

    def test_refuse_repository_destination(self):
        with tempfile.TemporaryDirectory(prefix='synthetic-forge-probe-') as tmp:
            source = Path(tmp) / 'synthetic.json'
            source.write_text('[]')
            dest = SCRIPT.parent / 'must-not-create-synthetic.json'
            self.assertFalse(dest.exists())
            result = subprocess.run([sys.executable, str(SCRIPT), '--transcript', str(source),
                                     '--output', str(dest)], capture_output=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertFalse(dest.exists())
            # A parent symlink resolving into the repository is also rejected.
            alias = Path(tmp) / 'repo-alias'
            alias.symlink_to(SCRIPT.parent, target_is_directory=True)
            result = subprocess.run([sys.executable, str(SCRIPT), '--transcript', str(source),
                                     '--output', str(alias / dest.name)], capture_output=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertFalse(dest.exists())


if __name__ == '__main__':
    unittest.main()
