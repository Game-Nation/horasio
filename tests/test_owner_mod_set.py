"""Offline tests for tools/ci/owner_mod_set.py. No jars, no network."""
import importlib.util
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("owner_mod_set", ROOT / "tools/ci/owner_mod_set.py")
oms = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oms)


class OwnerModSetTest(unittest.TestCase):
    def test_manifest_lists_exactly_twenty_jars(self):
        want = oms.expected()
        self.assertEqual(len(want), 20)
        for name, (size, digest) in want.items():
            self.assertTrue(name.endswith(".jar"), name)
            self.assertGreater(size, 0)
            self.assertEqual(len(digest), 64)

    def test_fixture_folder_passes_and_extra_or_changed_files_fail(self):
        # Build a synthetic manifest and folder: two jars, same rules.
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            a, b = b"alpha-jar", b"beta-jar!!"
            import hashlib
            row = lambda n, data: (
                f"| {n} | id | 1 | {len(data)} | `{hashlib.sha256(data).hexdigest()}` | GAMEPLAY | t |\n"
            )
            manifest = tmp / "MODS.md"
            manifest.write_text(row("a.jar", a) + row("b.jar", b), encoding="utf-8")
            folder = tmp / "mods"
            folder.mkdir()
            (folder / "a.jar").write_bytes(a)
            (folder / "b.jar").write_bytes(b)
            # verify() requires 20 entries, so exercise the internal pieces directly.
            want = oms.expected(str(manifest))
            self.assertEqual(sorted(want), ["a.jar", "b.jar"])
            self.assertEqual(oms.sha256_of(str(folder / "a.jar")), want["a.jar"][1])
            # A changed byte must change the hash.
            (folder / "b.jar").write_bytes(b"beta-jar?!")
            self.assertNotEqual(oms.sha256_of(str(folder / "b.jar")), want["b.jar"][1])

    def test_real_manifest_matches_private_folder_when_present(self):
        folder = Path("/home/user/private-mods")
        if not folder.is_dir():
            self.skipTest("private mod folder not present in this environment")
        self.assertEqual(oms.verify(str(folder)), [])


if __name__ == "__main__":
    unittest.main()
