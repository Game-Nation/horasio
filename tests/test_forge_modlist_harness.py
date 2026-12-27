"""The Forge differential runner must not turn missing/different output green."""
import contextlib
import importlib.util
import io
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location('forge_modlist', ROOT / 'tools/parity/forge_modlist.py')
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)


class ForgeHarnessTest(unittest.TestCase):
    def test_output_count_and_exact_mismatches_fail_closed(self):
        count = len(list(mod.cases()))
        output = [b'OK:00'] * count
        with patch.object(sys, 'argv', ['forge_modlist.py', '--classpath', 'private']), \
             patch.object(mod.subprocess, 'run'), contextlib.redirect_stdout(io.StringIO()):
            with patch.object(mod, 'run', side_effect=[output, output]):
                mod.main()
            with patch.object(mod, 'run', side_effect=[output, output[:-1]]):
                with self.assertRaisesRegex(SystemExit, 'wrong output count'):
                    mod.main()
            different = output.copy()
            different[0] = b'OK:01'
            with patch.object(mod, 'run', side_effect=[output, different]):
                with self.assertRaisesRegex(SystemExit, 'DIFFERENCE case=0'):
                    mod.main()


if __name__ == '__main__':
    unittest.main()
