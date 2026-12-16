import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

class ResourceStatsTest(unittest.TestCase):
    def test_old_and_timestamped_rows(self):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d)/'data.tsv'
            p.write_text('2000\t100\t1048576\t4\n4000\t200\t2097152\t4\t1700000000000\n')
            r=subprocess.run([sys.executable, 'tools/ci/resource_stats.py', str(p)], capture_output=True, text=True, check=True)
            self.assertIn('CPU 1.5 nuclee',r.stdout)
            self.assertIn('RSS 1536 MB',r.stdout)
if __name__ == '__main__': unittest.main()
