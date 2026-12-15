import json
import tempfile
import unittest
from pathlib import Path
from tools.ci.action_probe_analysis import analyze

class ProbeTest(unittest.TestCase):
    def test_valid_and_missing_and_inconsistent(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / 'out'
            rows = [dict(label=f's{i}', attempts=2, confirmed=1, failed=1, no_target=0, confirmation='server-dig-ack-air') for i in range(4)]
            def write(): p.write_text(''.join('ACTION_PROBE ' + json.dumps(r) + '\n' for r in rows))
            write()
            self.assertEqual(len(analyze(p)), 4)
            rows[2]['confirmed'] = 0
            write()
            with self.assertRaises(ValueError): analyze(p)
            rows[2]['confirmed'] = 3
            write()
            with self.assertRaises(ValueError): analyze(p)
            rows[2]['confirmed'] = 1
            rows[2].pop('confirmation')
            write()
            with self.assertRaises(ValueError): analyze(p)
            rows.pop()
            write()
            with self.assertRaises(ValueError): analyze(p)

if __name__ == '__main__': unittest.main()
