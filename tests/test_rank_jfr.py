import importlib.util
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location('rank_jfr', Path(__file__).resolve().parents[1] / 'tools/ci/rank_jfr.py')
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)

class RankTest(unittest.TestCase):
    def test_exact_thread_does_not_count_workers(self):
        def event(thread, name):
            return {'values': {'sampledThread': {'javaName': thread}, 'stackTrace': {'frames': [{'method': {'type': {'name': 'Cls'}, 'name': name}}]}}}
        original = mod.print_json
        mod.print_json = lambda _: {'recording': {'events': [event('Server thread', 'server'), event('Worker', 'worker'), event('Worker', 'worker')]}}
        try:
            counts, total = mod.rank('fake', 'Server thread')
            self.assertEqual(total, 1)
            self.assertEqual(counts['Cls.server'], 1)
            self.assertNotIn('Cls.worker', counts)
            self.assertEqual(mod.rank('fake')[1], 3)
        finally:
            mod.print_json = original

if __name__ == '__main__': unittest.main()
