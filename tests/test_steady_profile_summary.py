"""Tests for the public, compact JFR summary emitted by the profile workflow."""
import importlib.util
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location(
    "steady_profile_summary", ROOT / "tools/ci/steady_profile_summary.py"
)
summary = importlib.util.module_from_spec(spec)
spec.loader.exec_module(summary)


VALID_REPORT = """
During profile: minimum fresh confirmed bots=30/30; coverage=complete.
Recording: steady.jfr, 4735659 bytes; CPU samples, not MSPT.
--- all threads ---
self %  mark   method
 13.31%  SAMP   com/mojang/datafixers/functions/PointFreeRule$OrElse.rewrite
  6.20%  SAMP   java/util/HashMap.getNode
samples: 2516   methods: 501   above the 2% bar: 6
--- Server thread ---
self %  mark   method
  3.73%  SAMP   it/unimi/dsi/fastutil/longs/Long2ObjectLinkedOpenHashMap.get
  2.98%  SAMP   java/util/HashMap.getNode
samples: 1410   methods: 187   above the 2% bar: 4
"""


class SteadyProfileSummaryTest(unittest.TestCase):
    def test_summarizes_only_confirmed_cpu_sample_shares(self):
        result = summary.summarize(VALID_REPORT)
        self.assertIn("VALID JFR CPU sample shares", result)
        self.assertIn("bots=30/30 confirmed", result)
        self.assertIn("recording=4735659 bytes", result)
        self.assertIn("3.73% it/unimi/dsi/fastutil/longs/Long2ObjectLinkedOpenHashMap.get", result)
        self.assertIn("values are not MSPT/tick time", result)

    def test_incomplete_population_fails_closed_and_omits_hotspots(self):
        report = VALID_REPORT.replace(
            "minimum fresh confirmed bots=30/30; coverage=complete",
            "minimum fresh confirmed bots=27/30; coverage=INCOMPLETE",
        )
        result = summary.summarize(report)
        self.assertIn("INVALID JFR summary: coverage 27/30 (INCOMPLETE)", result)
        self.assertNotIn("Long2ObjectLinkedOpenHashMap", result)

    def test_missing_coverage_or_server_thread_rows_are_invalid(self):
        self.assertTrue(summary.summarize("Recording: steady.jfr, 100 bytes;").startswith("INVALID"))
        report = VALID_REPORT.split("--- Server thread ---")[0]
        self.assertIn("no attributable Server thread", summary.summarize(report))

    def test_profile_workflow_publishes_summary_to_check_run(self):
        workflow = (ROOT / ".github/workflows/steady-profile.yml").read_text()
        self.assertIn("tools/ci/steady_profile_summary.py", workflow)
        self.assertIn("GITHUB_STEP_SUMMARY", workflow)
        self.assertIn("JFR sample summary", workflow)


if __name__ == "__main__":
    unittest.main()
