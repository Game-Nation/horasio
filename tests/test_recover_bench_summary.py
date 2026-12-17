"""Recovery must never hide an invalid gate behind available tick samples."""
import tempfile
from pathlib import Path
import unittest

from tools.ci.recover_bench_summary import summarize, write_summary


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

    def test_includes_arm_diagnostics_and_writes_recovery_receipt(self):
        with tempfile.TemporaryDirectory(prefix='synthetic-summary-') as tmp:
            root = Path(tmp)
            arm = root / 'run-1-A'
            arm.mkdir()
            (arm / 'analysis.txt').write_text('INVALID: TICK_AGENT marker missing\n')
            (arm / 'flags-check.txt').write_text('VALID FLAG: A default value verified\n')
            (arm / 'jvm-flag.txt').write_text(
                'bool ParallelRefProcEnabled = true {product} {default}\n')
            (arm / 'runner.log').write_text(
                'NETWORK: Minecraft listener verified at 127.0.0.1:25565 only\n')
            (arm / 'gates.txt').write_text('TICK_AGENT_MATCHED=0\n')
            (arm / 'hold.raw.txt').write_text(
                'VERDICT shard-1: HELD all 8 for 120s\n'
                'HOLD_STATUS {"label":"shard-1","at":1000,"alive":8,"target":8}\n'
                'HOLD_STATUS {"label":"shard-1","at":2000,"alive":8,"target":8}\n')
            (arm / 'ticks.csv').write_text(
                'start_epoch_ms,duration_ns\n1000,1000000\n2000,2000000\n')
            (arm / 'receipt.txt').write_text('consum: CPU 1.0 nuclee | RSS 100 MB\n')
            rows = list(summarize(root))
            self.assertEqual(len(rows), 1)
            self.assertIn('VALID FLAG: A default value verified', rows[0])
            self.assertIn('runtime-flag=bool ParallelRefProcEnabled = true', rows[0])
            self.assertIn('verdicts=1/1 held-all', rows[0])
            self.assertIn('shard-1 polls=2 alive=8..8 last=8/8', rows[0])
            self.assertIn('ticks=2 rows span_ms=1000', rows[0])
            self.assertIn('consum: CPU 1.0 nuclee', rows[0])
            output = root / 'bench/profile/recovered.txt'
            write_summary(output, rows)
            self.assertEqual(output.read_text(), rows[0] + '\n')

    def test_recovers_g1_region_size_flag(self):
        with tempfile.TemporaryDirectory(prefix='synthetic-summary-') as tmp:
            arm = Path(tmp) / 'run-2-B'
            arm.mkdir()
            (arm / 'analysis.txt').write_text(
                'SAMPLED FULL POPULATION 30 bots, 100 completed ticks\n')
            (arm / 'flags-check.txt').write_text(
                'VALID FLAG: B explicitly sets G1HeapRegionSize=8M\n')
            (arm / 'jvm-flag.txt').write_text(
                'size_t G1HeapRegionSize = 8388608 {product} {command line}\n')
            (arm / 'runner.log').write_text(
                'NETWORK: Minecraft listener verified as loopback-only\n')
            (arm / 'receipt.txt').write_text(
                'consum: CPU 1.0 nuclee | RSS 100 MB\n')
            (arm / 'gc-summary.json').write_text(
                '{"pauses": 45, "total_ms": 12.5, "max_ms": 1.25}\n')

            row, = summarize(Path(tmp), require_flag=True,
                             kind='g1-region-2g-summary')
            self.assertIn('kind=g1-region-2g-summary', row)
            self.assertIn('runtime-flag=size_t G1HeapRegionSize = 8388608', row)
            self.assertIn('matrix-checks=PASS', row)
            self.assertIn('flag=PASS', row)

    def test_recovers_server_startup_failure_hints(self):
        with tempfile.TemporaryDirectory(prefix='synthetic-summary-') as tmp:
            arm = Path(tmp) / 'run-1-A'
            arm.mkdir()
            (arm / 'runner.log').write_text(
                '  NU A BOOTAT -- nu se măsoară jucători pe el\n'
                '    cauza: java.lang.IllegalStateException: synthetic failure\n')
            (arm / 'stdout.log').write_text(
                'Caused by: java.lang.IllegalStateException: synthetic failure\n')

            row, = summarize(Path(tmp), kind='g1-refproc-2g-summary')
            self.assertIn('runner-hints=NU A BOOTAT', row)
            self.assertIn('cauza: java.lang.IllegalStateException', row)
            self.assertIn('server-startup-hints=Caused by: java.lang.IllegalStateException', row)

    def test_reports_exact_matrix_gate_checks_and_gc_json_types(self):
        with tempfile.TemporaryDirectory(prefix='synthetic-summary-') as tmp:
            arm = Path(tmp) / 'run-1-A'
            arm.mkdir()
            (arm / 'analysis.txt').write_text(
                'SAMPLED FULL POPULATION 30 bots, 100 completed ticks\n')
            (arm / 'runner.log').write_text(
                'NETWORK: Minecraft listener verified as loopback-only\n')
            (arm / 'receipt.txt').write_text('  consum: CPU 1.0 nuclee | RSS 100 MB\n')
            (arm / 'flags-check.txt').write_text('VALID FLAG: default true\n')
            (arm / 'gates.txt').write_text(
                'TICK_AGENT_MATCHED=1\n'
                'TICK_AGENT_CLOSED=1\n'
                'TICK_AGENT_DROPPED=0\n'
                'HELD_ALL_VERDICTS=4/4\n')
            (arm / 'gc-summary.json').write_text(
                '{"pauses": 45, "total_ms": 12.5, "max_ms": 1.25}\n')

            row, = summarize(Path(tmp), require_flag=True, kind='g1-refproc-2g-summary')
            self.assertIn('kind=g1-refproc-2g-summary', row)
            self.assertIn('matrix-checks=PASS', row)
            self.assertIn('analysis=PASS', row)
            self.assertIn('loopback=PASS', row)
            self.assertIn('cpu-rss=PASS', row)
            self.assertIn('flag=PASS', row)
            self.assertIn('gc=PASS (pauses=45 (int), max_ms=1.25 (float))', row)
            self.assertIn('TICK_AGENT_CLOSED=1', row)

            (arm / 'gc-summary.json').write_text(
                '{"pauses": "45", "total_ms": 12.5, "max_ms": "1.25"}\n')
            row, = summarize(Path(tmp), require_flag=True, kind='g1-refproc-2g-summary')
            self.assertIn('matrix-checks=FAIL:gc', row)
            self.assertIn('gc=FAIL (pauses=\'45\' (str), max_ms=\'1.25\' (str))', row)


if __name__ == '__main__':
    unittest.main()
