import importlib.util
import json
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location('tick_analyze', 'tools/ci/tick_agent/analyze.py')
a = importlib.util.module_from_spec(spec)
spec.loader.exec_module(a)


class TickAnalysis(unittest.TestCase):
    def test_full_and_incomplete(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d)
            (p/'ticks').write_text('start_epoch_ms,duration_ns\n' + ''.join(f'{i},1000000\n' for i in range(0, 40000, 50)))
            def status(shard, t, alive):
                return 'HOLD_STATUS ' + json.dumps({'label': shard, 'at': t, 'alive': alive, 'target': 2}) + '\n'
            lines = [status(shard, t, 2) for shard in ['a','b'] for t in range(0, 40001, 5000)]
            (p/'log').write_text(''.join(lines))
            result = a.analyze(p/'ticks', p/'log', 4, 2)
            self.assertIn('tick-method duration ms p50=1.000', result)
            self.assertIn('tick-method calls/s=20.000', result)
            (p/'log').write_text(''.join(lines[:9]))
            self.assertIn('INVALID', a.analyze(p/'ticks', p/'log', 4, 2))
            lines[4] = status('a', 20000, 1)
            (p/'log').write_text(''.join(lines))
            self.assertIn('INVALID', a.analyze(p/'ticks', p/'log', 4, 2))

if __name__ == '__main__': unittest.main()
