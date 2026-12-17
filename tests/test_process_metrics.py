import csv
import os
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools" / "ci"))
import process_metrics as metrics  # noqa: E402


class ProcessMetricsParserTests(unittest.TestCase):
    def test_proc_stat_handles_spaces_and_parentheses_in_comm(self):
        fields = ["0"] * 20
        fields[0] = "S"
        fields[11] = "123"
        fields[12] = "45"
        fields[19] = "67890"
        sample = "4242 (java worker (test)) " + " ".join(fields)
        self.assertEqual(
            metrics.parse_proc_stat(sample),
            {"cpu_ticks": 168, "starttime_ticks": 67890},
        )

    def test_proc_status_uses_kib_for_rss_and_parses_threads(self):
        parsed = metrics.parse_proc_status(
            "Name:\tjava\nVmRSS:\t2048 kB\nThreads:\t17\nVmSize:\t1 kB\n"
        )
        self.assertEqual(parsed, {"rss_bytes": 2 * 1024 * 1024, "threads": 17})

    def test_net_dev_sums_interface_receive_and_transmit_bytes(self):
        text = (
            "Inter-| Receive | Transmit\n"
            " face |bytes packets errs drop fifo frame compressed multicast|bytes packets errs drop fifo colls carrier compressed\n"
            " lo: 100 1 0 0 0 0 0 0 200 2 0 0 0 0 0 0\n"
            "eth0: 300 3 0 0 0 0 0 0 400 4 0 0 0 0 0 0\n"
        )
        self.assertEqual(metrics.parse_net_dev(text), {"rx_bytes": 400, "tx_bytes": 600})

    def test_jstat_heap_gc_events_and_time_are_converted(self):
        header = "S0C S1C S0U S1U EC EU OC OU MC MU CCSC CCSU YGC YGCT FGC FGCT GCT"
        row = "100 100 1 2 100 4 100 8 10 5 10 4 2 0.120 1 0.030 0.150"
        parsed = metrics.parse_jstat_sample(header, row)
        self.assertIsNotNone(parsed)
        self.assertEqual(parsed["jvm_heap_used_bytes"], 15 * 1024)
        self.assertEqual(parsed["jstat_gc_events_total"], 3)
        self.assertEqual(parsed["jstat_gc_time_ms_total"], 150.0)

    def test_jstat_refuses_malformed_rows(self):
        self.assertIsNone(metrics.parse_jstat_sample("S0U OU GCT", "1 2"))
        self.assertIsNone(metrics.parse_jstat_sample("S0U OU GCT", "bad 2 nope"))

    def test_gc_pause_metrics_use_the_checked_in_log_parser(self):
        with tempfile.TemporaryDirectory() as temp:
            log = Path(temp) / "gc.log"
            log.write_text(
                "[2026-12-04T11:20:31.412+0000][12.345s][info][gc] "
                "GC(0) Pause Young (G1 Evacuation Pause) "
                "512M->180M(1024M) 12.345ms\n",
                encoding="utf-8",
            )
            self.assertEqual(metrics._gc_sample(log), (1, 12.345, "ok"))

    def test_unparsed_gc_pause_is_unknown_not_zero(self):
        with tempfile.TemporaryDirectory() as temp:
            log = Path(temp) / "gc.log"
            log.write_text(
                "[12.345s][info][gc] GC(7) Pause Young 100M->50M 12ms\n",
                encoding="utf-8",
            )
            count, duration, status = metrics._gc_sample(log)
            self.assertIsNone(count)
            self.assertIsNone(duration)
            self.assertTrue(status.startswith("unparsed:"))


@unittest.skipUnless(Path("/proc/self/stat").exists(), "requires Linux /proc")
class ProcessMetricsIntegrationTests(unittest.TestCase):
    def test_live_process_writes_second_scale_csv_and_summary(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            csv_path = root / "process.csv"
            summary_path = root / "summary.txt"
            phase_path = root / "phase.txt"
            phase_path.write_text("idle\n", encoding="utf-8")
            process = subprocess.Popen(
                [sys.executable, "-c", "import time; time.sleep(5)"],
                cwd=ROOT,
            )
            try:
                result = subprocess.run(
                    [
                        sys.executable,
                        str(ROOT / "tools" / "ci" / "process_metrics.py"),
                        "--pid",
                        str(process.pid),
                        "--output",
                        str(csv_path),
                        "--summary",
                        str(summary_path),
                        "--phase-file",
                        str(phase_path),
                        "--interval",
                        "0.1",
                        "--duration",
                        "0.35",
                        "--jstat",
                        "none",
                    ],
                    cwd=ROOT,
                    capture_output=True,
                    text=True,
                    timeout=5,
                )
            finally:
                process.terminate()
                try:
                    process.wait(timeout=2)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait(timeout=2)

            self.assertEqual(result.returncode, 0, result.stderr)
            with csv_path.open(newline="", encoding="utf-8") as stream:
                rows = list(csv.DictReader(stream))
            self.assertGreaterEqual(len(rows), 3)
            self.assertEqual(rows[0]["phase"], "idle")
            self.assertTrue(all(row["network_scope"] == "pid_network_namespace" for row in rows))
            self.assertGreater(int(rows[0]["rss_bytes"]), 0)
            self.assertGreaterEqual(int(rows[0]["threads"]), 1)
            self.assertEqual(rows[0]["jstat_status"], "disabled")
            self.assertTrue(rows[1]["cpu_pct_host"] != "")
            self.assertIn("samples=", summary_path.read_text(encoding="utf-8"))
            self.assertIn("not process-local", summary_path.read_text(encoding="utf-8"))

    def test_missing_network_namespace_file_keeps_process_samples(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            proc_root = root / "proc"
            process_dir = proc_root / "4242"
            process_dir.mkdir(parents=True)
            fields = ["0"] * 20
            fields[0] = "S"
            fields[11] = "12"
            fields[12] = "4"
            fields[19] = "12345"
            (process_dir / "stat").write_text(
                "4242 (java worker) " + " ".join(fields) + "\n", encoding="ascii"
            )
            (process_dir / "status").write_text(
                "Name:\tjava\nVmRSS:\t1024 kB\nThreads:\t7\n", encoding="ascii"
            )
            csv_path = root / "process.csv"
            summary_path = root / "summary.txt"

            result = metrics.main(
                [
                    "--pid", "4242",
                    "--proc-root", str(proc_root),
                    "--output", str(csv_path),
                    "--summary", str(summary_path),
                    "--interval", "0.05",
                    "--duration", "0.16",
                    "--jstat", "none",
                ]
            )

            self.assertEqual(result, 0)
            with csv_path.open(newline="", encoding="utf-8") as stream:
                rows = list(csv.DictReader(stream))
            self.assertGreaterEqual(len(rows), 2)
            self.assertTrue(all(row["network_status"] == "unavailable" for row in rows))
            self.assertTrue(all(row["netns_rx_bytes_total"] == "" for row in rows))
            self.assertIn("last_network_status=unavailable", summary_path.read_text(encoding="utf-8"))

    def test_refuses_to_overwrite_existing_csv(self):
        with tempfile.TemporaryDirectory() as temp:
            output = Path(temp) / "existing.csv"
            output.write_text("leave me\n", encoding="utf-8")
            process = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(5)"])
            try:
                result = subprocess.run(
                    [
                        sys.executable,
                        str(ROOT / "tools" / "ci" / "process_metrics.py"),
                        "--pid",
                        str(process.pid),
                        "--output",
                        str(output),
                        "--jstat",
                        "none",
                    ],
                    cwd=ROOT,
                    capture_output=True,
                    text=True,
                    timeout=5,
                )
            finally:
                process.terminate()
                process.wait(timeout=2)
            self.assertEqual(result.returncode, 2)
            self.assertEqual(output.read_text(encoding="utf-8"), "leave me\n")


if __name__ == "__main__":
    unittest.main()
