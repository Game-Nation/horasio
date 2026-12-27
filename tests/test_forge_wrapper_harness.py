"""The Forge wrapper oracle refuses missing, malformed, or different results."""
import contextlib
import importlib.util
import io
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location('forge_wrapper', ROOT / 'tools/parity/forge_wrapper.py')
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)


class ForgeWrapperHarnessTest(unittest.TestCase):
    def test_mismatches_short_output_and_invalid_category_fail(self):
        count = len(list(mod.cases()))
        output = [b'OK:00'] * count
        with patch.object(sys, 'argv', ['forge_wrapper.py', '--classpath', 'private']), \
             patch.object(mod.subprocess, 'run'), contextlib.redirect_stdout(io.StringIO()):
            with patch.object(mod, 'run', side_effect=[output, output]):
                mod.main()
            with patch.object(mod, 'run', side_effect=[output, output[:-1]]):
                with self.assertRaisesRegex(SystemExit, 'wrong output count'):
                    mod.main()
            different = output.copy(); different[1] = b'OK:01'
            with patch.object(mod, 'run', side_effect=[output, different]):
                with self.assertRaisesRegex(SystemExit, 'DIFFERENCE case=1'):
                    mod.main()
            invalid = [b'ERR'] * count
            with patch.object(mod, 'run', side_effect=[invalid, invalid]):
                with self.assertRaisesRegex(SystemExit, 'DIFFERENCE case=0'):
                    mod.main()


if __name__ == '__main__':
    unittest.main()
