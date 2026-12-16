"""The differential runner must fail closed on mismatches and short output."""
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

SCRIPT = Path(__file__).resolve().parents[1] / 'tools/parity/varint_read.py'


class ReadHarnessTest(unittest.TestCase):
    def test_runner_compares_each_result_and_checks_output_count(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            java = root / 'java'
            rust = root / 'probe'
            common = '#!/usr/bin/env python3\nimport sys\nfor line in sys.stdin:\n    print("ok:0:1")\n'
            java.write_text(common)
            rust.write_text(common)
            java.chmod(0o700)
            rust.chmod(0o700)
            env = dict(os.environ, PATH=str(root) + os.pathsep + os.environ['PATH'])
            command = ['python3', str(SCRIPT), '--java-classpath', '.', '--java-method',
                       'read', '--rust-probe', str(rust), '--random-cases', '0']
            ok = subprocess.run(command, env=env, text=True, capture_output=True)
            self.assertEqual(ok.returncode, 0, ok.stderr)
            self.assertIn('523 read comparisons matched', ok.stdout)
            rust.write_text(common.replace('ok:0:1', 'ok:1:1'))
            mismatch = subprocess.run(command, env=env, text=True, capture_output=True)
            self.assertNotEqual(mismatch.returncode, 0)
            self.assertIn('DIFFERENCE case=0', mismatch.stderr)
            rust.write_text('#!/usr/bin/env python3\nprint("ok:0:1")\n')
            short = subprocess.run(command, env=env, text=True, capture_output=True)
            self.assertNotEqual(short.returncode, 0)
            self.assertIn('emitted 1 lines, expected 523', short.stderr)


if __name__ == '__main__':
    unittest.main()
