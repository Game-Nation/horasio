import importlib.util
import tempfile
import unittest
from pathlib import Path
spec = importlib.util.spec_from_file_location('fixture', 'tools/ci/bench_fixture.py')
f = importlib.util.module_from_spec(spec); spec.loader.exec_module(f)

class FixtureTest(unittest.TestCase):
    def test_snapshot_restore_and_tamper(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d); src = root/'src'; dest = root/'dest'; fixture = root/'fixture'
            for p in (src/'world', src/'plugins', src/'config', dest/'world', dest/'plugins'): p.mkdir(parents=True)
            (src/'world'/'level.dat').write_bytes(b'abc'); (src/'world'/'session.lock').write_bytes(b'lock')
            (src/'plugins'/'plugin.jar').write_bytes(b'jar'); (src/'config'/'mod.cfg').write_bytes(b'cfg')
            self.assertEqual(f.capture(src, fixture), 3)
            (src/'world'/'level.dat').write_bytes(b'changed')
            self.assertEqual(f.restore(fixture, dest), 3)
            self.assertEqual((dest/'world'/'level.dat').read_bytes(), b'abc')
            self.assertFalse((dest/'world'/'session.lock').exists())
            (fixture/'world'/'level.dat').write_bytes(b'tampered')
            with self.assertRaises(ValueError): f.restore(fixture, dest)

    def test_forbids_symlinks(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d); src=root/'src'; (src/'world').mkdir(parents=True); (src/'plugins').mkdir()
            (src/'world'/'bad').symlink_to(root/'outside')
            with self.assertRaises(ValueError): f.capture(src, root/'fixture')

if __name__ == '__main__': unittest.main()
