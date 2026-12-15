"""Fail-closed harness selection and RustNet gate execution, without game jars."""
import contextlib
import io
import os
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'tools/ci'))
from parity_selection import PATTERNS, select_harnesses  # noqa: E402


class SelectionTest(unittest.TestCase):
    def test_kernel_and_rustnet_select_their_oracles(self):
        self.assertEqual(select_harnesses(['native/kernels/packet_zlib/src/lib.rs']), {'words', 'rustnet'})
        self.assertEqual(select_harnesses(['experiments/rustnet/src/Foo.java']), {'rustnet'})
        self.assertEqual(select_harnesses(['native/kernels/net_stage/src/codec.rs']), {'varint'})
        self.assertEqual(select_harnesses(['experiments/track-b/overlay/forge_wire.rs']), {'forge_modlist'})

    def test_unknown_changes_are_conservative_and_documentation_is_skipped(self):
        self.assertEqual(select_harnesses(['tools/unknown.py']), set(PATTERNS))
        self.assertEqual(select_harnesses(['docs/README.md', 'README.md']), set())
        self.assertEqual(select_harnesses(['docs/README.md', 'experiments/rustnet/test/Foo.java']), {'rustnet'})


class GateTest(unittest.TestCase):
    def invoke(self, changes, target, env_extra=None, fail_rustnet=False):
        commands = []
        def fake_run(command, **kwargs):
            commands.append((command, kwargs))
            if command[:2] == ['bash', 'experiments/rustnet/test-oracle.sh'] and fail_rustnet:
                raise subprocess.CalledProcessError(1, command)
        env = {'PATH': os.environ.get('PATH', ''), 'CARGO_TARGET_DIR': str(target)}
        if env_extra:
            env.update(env_extra)
        before = os.getcwd()
        try:
            with patch.dict(os.environ, env, clear=True), patch.object(sys, 'argv', ['parity_gate.py', '--base', 'base']), \
                 patch('subprocess.check_output', return_value=changes.encode() + b'\0') as diff, \
                 patch('subprocess.run', side_effect=fake_run), contextlib.redirect_stdout(io.StringIO()):
                try:
                    runpy.run_path(str(ROOT / 'tools/ci/parity_gate.py'), run_name='__main__')
                finally:
                    self.assertIn('--no-renames', diff.call_args.args[0])
        finally:
            os.chdir(before)
        return commands

    def test_missing_runtime_fails_closed(self):
        with tempfile.TemporaryDirectory() as root:
            with self.assertRaisesRegex(SystemExit, 'ORACLE_RUNTIME_CLASSPATH'):
                self.invoke('experiments/rustnet/test/Foo.java', root)

    def test_private_runtime_classpath_is_not_logged(self):
        secret = '/private/example/forge.jar:/private/example/server.jar'
        captured = io.StringIO()
        before = os.getcwd()
        try:
            with patch.dict(os.environ, {'PATH': os.environ.get('PATH', ''),
                                         'ORACLE_RUNTIME_CLASSPATH': secret}, clear=True), \
                 patch.object(sys, 'argv', ['parity_gate.py', '--base', 'base']), \
                 patch('subprocess.check_output', return_value=b'experiments/track-b/overlay/forge_wire.rs\0'), \
                 patch('subprocess.run') as command, contextlib.redirect_stdout(captured):
                runpy.run_path(str(ROOT / 'tools/ci/parity_gate.py'), run_name='__main__')
            self.assertNotIn(secret, captured.getvalue())
            self.assertIn('<local-runtime-classpath>', captured.getvalue())
            self.assertTrue(any(secret in call.args[0] for call in command.call_args_list))
        finally:
            os.chdir(before)

    def test_rustnet_runs_with_built_lib_and_failure_propagates(self):
        with tempfile.TemporaryDirectory() as root:
            library = Path(root) / 'debug/liboxihybrid_packet_zlib.so'
            library.parent.mkdir()
            library.touch()
            env = {'ORACLE_RUNTIME_CLASSPATH': 'private-runtime'}
            commands = self.invoke('experiments/rustnet/test/Foo.java', root, env)
            self.assertEqual(commands[0][0][:2], ('cargo', 'build'))
            oracle = commands[-1]
            self.assertEqual(oracle[0], ['bash', 'experiments/rustnet/test-oracle.sh'])
            self.assertTrue(oracle[1]['check'])
            self.assertEqual(oracle[1]['env']['RUSTNET_LIB'], str(library))
            with self.assertRaises(subprocess.CalledProcessError):
                self.invoke('experiments/rustnet/test/Foo.java', root, env, fail_rustnet=True)
            library.unlink()
            with self.assertRaisesRegex(SystemExit, 'JNI library not found'):
                self.invoke('experiments/rustnet/test/Foo.java', root, env)


if __name__ == '__main__':
    unittest.main()
