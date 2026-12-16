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


if __name__ == '__main__':
    unittest.main()
