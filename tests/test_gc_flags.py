"""Cheap regression tests for benchmark flag selection and compression safety."""
import json
import subprocess
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def flags(name):
    return subprocess.run(
        ["bash", "-c", 'source tools/ci/jvm_flags.sh; jvm_flags "$1" 2G', "test", name],
        cwd=ROOT, text=True, capture_output=True,
    )


class BenchmarkSafety(unittest.TestCase):
    def test_collectors_are_distinct(self):
        aikar, shenandoah, none = (flags(n) for n in ("aikar", "gcgone", "none"))
        for result in (aikar, shenandoah, none):
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertIn("-Xms2G", result.stdout)
            self.assertIn("-Xmx2G", result.stdout)
        self.assertIn("-XX:+UseG1GC", aikar.stdout)
        self.assertNotIn("UseShenandoahGC", aikar.stdout)
        self.assertIn("-XX:+UseShenandoahGC", shenandoah.stdout)
        self.assertNotIn("UseG1GC", shenandoah.stdout)
        self.assertLess(shenandoah.stdout.index("UnlockExperimentalVMOptions"),
                        shenandoah.stdout.index("ShenandoahUncommitDelay"))
        self.assertNotIn("UseG1GC", none.stdout)
        self.assertNotIn("UseShenandoahGC", none.stdout)

    def test_unknown_flag_set_fails(self):
        self.assertNotEqual(flags("not-a-collector").returncode, 0)

    def test_unproven_packet_mixins_are_disabled(self):
        config = json.loads((ROOT / "mods/oxihybrid-core/src/main/resources/oxihybrid-core.mixins.json").read_text())
        for name in ("NetworkCompressMixin", "PacketDeflateMixin"):
            self.assertNotIn(name, config["mixins"] + config["client"] + config["server"])


if __name__ == "__main__":
    unittest.main()
