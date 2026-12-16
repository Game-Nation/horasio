import importlib.util
from pathlib import Path
import unittest

path = Path(__file__).resolve().parents[1] / 'tools/ci/soak_24h.py'
spec = importlib.util.spec_from_file_location('soak_24h', path)
soak = importlib.util.module_from_spec(spec)
spec.loader.exec_module(soak)


def full_day():
    durations = [12.0] * 1200
    return [{'window_start': i * 60, 't': (i + 1) * 60,
             'tick_seq_start': i * 1200, 'tick_durations_ms': durations,
             'server_instance': 'test-instance', 'rss_mb': 1200, 'players': 100}
            for i in range(1440)]


class DayValidation(unittest.TestCase):
    def test_valid_synthetic_day(self):
        result = soak.analyse(full_day())
        self.assertEqual(result['verdict'], 'RECORDED TICK TARGET MET')
        self.assertEqual(result['tick_count'], 1_728_000)
        self.assertEqual(result['average_tps'], 20)
        self.assertEqual(result['tick_ms']['p95'], 12)

    def test_incomplete_day_never_passes(self):
        self.assertEqual(soak.analyse(full_day()[:-1])['verdict'], 'DID NOT MEET REQUIREMENTS')

    def test_missing_ticks_restart_bad_number_and_spike_fail(self):
        for change in ('sequence', 'restart', 'nan', 'spike', 'low_tps', 'players'):
            with self.subTest(change=change):
                samples = full_day()
                samples[100] = dict(samples[100])
                if change == 'sequence': samples[100]['tick_seq_start'] += 1
                if change == 'restart': samples[100]['server_instance'] = 'different'
                if change == 'nan': samples[100]['tick_durations_ms'] = [float('nan')]
                if change == 'spike': samples[100]['tick_durations_ms'] = [500.0] + [12.0] * 1199
                if change == 'low_tps': samples[100]['tick_durations_ms'] = [12.0] * 100
                if change == 'players': samples[100]['players'] = 0
                self.assertEqual(soak.analyse(samples)['verdict'], 'DID NOT MEET REQUIREMENTS')

    def test_legacy_snapshot_does_not_prove_a_day(self):
        self.assertEqual(soak.analyse([{'t': 86400, 'tick_ms': 12, 'players': 100, 'rss_mb': 1000}])['verdict'], 'DID NOT MEET REQUIREMENTS')

if __name__ == '__main__':
    unittest.main()
