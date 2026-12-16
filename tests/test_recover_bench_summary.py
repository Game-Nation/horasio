"""Recovery must never hide an invalid gate behind available tick samples."""
import tempfile
from pathlib import Path
import unittest

from tools.ci.recover_bench_summary import summarize


class RecoverBenchSummaryTest(unittest.TestCase):
    def test_preserves_invalid_gate_and_marker(self):
        with tempfile.TemporaryDirectory(prefix='synthetic-summary-') as tmp:
            arm = Path(tmp) / 'run-2-B'
            arm.mkdir()
            (arm / 'analysis.txt').write_text('SAMPLED FULL POPULATION 30 bots\nINVALID: missing marker\n')
            (arm / 'tracker-marker.txt').write_text('TRACKER_MARKER ABSENT\n')
            (arm / 'actions.txt').write_text('ACTION_PROBE VALID [{"confirmed": 2}, {"confirmed": 3}]\n')
            row, = summarize(Path(tmp))
            self.assertIn('gate=INVALID: missing marker', row)
            self.assertIn('TRACKER_MARKER ABSENT', row)
            self.assertIn('shards=2 confirmed=5', row)
            self.assertIn('SAMPLED FULL POPULATION', row)

    def test_recovers_gc_maximum_from_log_when_summary_is_absent(self):
        with tempfile.TemporaryDirectory(prefix='synthetic-summary-') as tmp:
            arm = Path(tmp) / 'run-1-A'
            arm.mkdir()
            (arm / 'gc.log').write_text(
                '[2026-12-16T11:20:31.412+0000][1.000s][info][gc] '
                'GC(0) Pause Young (G1 Evacuation Pause) 51M->18M(1024M) 1.500ms\n'
                '[2026-12-16T11:20:39.412+0000][9.000s][info][gc] '
                'GC(1) Pause Full (G1 Compaction Pause) 900M->400M(1024M) 4.000ms\n',
                encoding='utf-8',
            )
            row, = summarize(Path(tmp))
            self.assertIn('pauses=2 total_ms=5.5 max_ms=4.0', row)


if __name__ == '__main__':
    unittest.main()
