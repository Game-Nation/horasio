import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


class GcSummaryTests(unittest.TestCase):
    def test_zgc_unified_log_pauses_and_allocations(self):
        sample = (
            "[0.100s][info][gc] GC(0) Garbage Collection (Warmup) 512M(25%)->256M(12%)\n"
            "[0.101s][info][gc] GC(0) Pause Mark Start 1.234ms\n"
            "[0.200s][info][gc] GC(0) Pause Mark End 2.345ms\n"
            "[1.100s][info][gc] GC(1) Garbage Collection (Allocation Rate) 768M(37%)->256M(12%)\n"
            "[1.101s][info][gc] GC(1) Pause Relocate Start 3.456ms\n"
            "[2.100s][info][gc] GC(2) Garbage Collection (Allocation Rate) 512M(25%)->300M(14%)\n"
        )
        with tempfile.TemporaryDirectory() as tmp:
            log = Path(tmp) / "gc.log"
            log.write_text(sample, encoding="utf-8")
            result = subprocess.run(
                [sys.executable, "tools/ci/gc_summary.py", str(log)],
                check=True,
                capture_output=True,
                text=True,
            )
        summary = json.loads(result.stdout)
        self.assertEqual(summary["gc_flavour"], "zgc")
        self.assertEqual(summary["pauses"], 3)
        self.assertEqual(summary["total_pause_ms"], 7.0)
        self.assertEqual(summary["max_pause_ms"], 3.5)
        self.assertEqual(summary["alloc_mb_s"], 384.0)
        self.assertEqual(summary["window_s"], 2.0)


if __name__ == "__main__":
    unittest.main()
