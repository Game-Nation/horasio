"""Regression tests for the tracked-tree safety path scanner."""
import importlib.util
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location(
    "public_tree", ROOT / "tools/check_public_tree.py"
)
public_tree = importlib.util.module_from_spec(spec)
spec.loader.exec_module(public_tree)


class PublicTreePathTest(unittest.TestCase):
    def test_blocks_common_private_game_paths_and_binary_suffixes(self):
        for path in (
            "mods/private/server.jar",
            "build/classes/net/minecraft/Block.class",
            "world/region/r.0.0.mca",
            "google_drive/pack.mrpack",
            "mojang/generated/Block.java",
            "decompiled/net/minecraft/Block.java",
            "src/net/minecraft/world/Block.java",
            "secrets/server.pem",
            "credentials/.env.local",
            "scratch/../world/level.dat",
        ):
            with self.subTest(path=path):
                self.assertIsNotNone(public_tree.blocked_reason(path))

    def test_allows_exact_project_owned_synthetic_java_fixtures(self):
        for path in public_tree.SAFE_TEST_FIXTURES:
            with self.subTest(path=path):
                self.assertIsNone(public_tree.blocked_reason(path))

    def test_fixture_exception_does_not_allow_siblings_or_binaries(self):
        self.assertIsNotNone(public_tree.blocked_reason(
            "tools/ci/tick_agent/test/net/minecraft/world/Block.java"
        ))
        self.assertIsNotNone(public_tree.blocked_reason(
            "tools/ci/tick_agent/test/net/minecraft/world/chunk/storage/RegionFileVersion.class"
        ))

    def test_daily_release_checks_tracked_paths_before_publication(self):
        workflow = (ROOT / ".github/workflows/daily-release.yml").read_text()
        scanner = workflow.index("python3 tools/check_public_tree.py --all")
        publisher = workflow.index("bash tools/release/publish_daily.sh")
        self.assertLess(scanner, publisher)
        self.assertIn("test_public_tree.py", workflow)


if __name__ == "__main__":
    unittest.main()
