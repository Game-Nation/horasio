"""Release reports fail closed; all GitHub/network calls are stubbed."""
import importlib.util
import io
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location('daily_notes', ROOT / 'tools/release/daily_notes.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
SHA = 'a' * 40


def archive(path, entries):
    with tarfile.open(path, 'w:gz') as tf:
        for name, content in entries:
            data = content.encode()
            item = tarfile.TarInfo(name)
            item.size = len(data)
            tf.addfile(item, io.BytesIO(data))


class DailyReleaseTest(unittest.TestCase):
    def test_notes_are_commit_pinned_and_validate_inputs(self):
        notes = module.notes('iZentric/horasio', SHA, '2026-12-04')
        self.assertIn('/blob/' + SHA + '/docs/CURRENT-STATUS.md', notes)
        self.assertIn('not a tested', notes)
        for repo, sha, day in [('x/../y', SHA, '2026-12-04'), ('x/y', 'HEAD', '2026-12-04'),
                               ('x/y', SHA, '2026-02-30')]:
            with self.assertRaises(ValueError):
                module.notes(repo, sha, day)

    def test_archive_guard_rejects_private_or_unsafe_paths(self):
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / 'source.tar.gz'
            for name in ['root/plugin.jar', 'root/world/level.dat', 'root/.env', 'root/../escape', 'root/secret.key',
                         'root/tools/ci/tick_agent/test/net/minecraft/world/chunk/storage/level.dat']:
                archive(path, [(name, 'x')])
                result = subprocess.run(['python3', str(ROOT / 'tools/release/check_source_archive.py'), str(path)], capture_output=True)
                self.assertNotEqual(result.returncode, 0, name)
            archive(path, [('root/docs/STATUS.md', 'safe')])
            result = subprocess.run(['python3', str(ROOT / 'tools/release/check_source_archive.py'), str(path)], capture_output=True)
            self.assertEqual(result.returncode, 0, result.stderr)

    def test_publication_orders_guard_then_atomic_tag_then_release(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            bins = root / 'bin'
            bins.mkdir()
            fixtures = root / 'source.tar.gz'
            log = root / 'gh.log'
            def executable(name, content):
                path = bins / name
                path.write_text('#!/bin/sh\nset -eu\n' + content)
                path.chmod(0o700)
            executable('git', '''case "$1" in
  rev-parse) if [ "$2" = '--show-toplevel' ]; then printf '%s\\n' "$REPO_ROOT"; else printf '%s\\n' "$TEST_SHA"; fi;;
  check-ref-format) exit 0;;
  ls-remote) printf '%s\\trefs/heads/test\\n' "$TEST_SHA";;
  *) exit 4;;
esac
''')
            executable('curl', '''while [ "$#" -gt 0 ]; do
  if [ "$1" = '-o' ]; then cp "$FIXTURE" "$2"; exit 0; fi
  shift
done
exit 1
''')
            executable('gh', '''echo "$*" >> "$GH_LOG"
if [ "${FAIL_REF:-0}" = 1 ] && [ "$1" = api ]; then exit 1; fi
''')
            env = dict(os.environ, PATH=str(bins) + os.pathsep + os.environ['PATH'],
                       REPO_ROOT=str(ROOT), TEST_SHA=SHA, FIXTURE=str(fixtures), GH_LOG=str(log),
                       REPORT_BRANCH='test', REPORT_REPO='iZentric/horasio', REPORT_DAY='2026-12-04')
            command = ['bash', str(ROOT / 'tools/release/publish_daily.sh')]
            archive(fixtures, [('root/mod.jar', 'no')])
            bad = subprocess.run(command, env=env, capture_output=True)
            self.assertNotEqual(bad.returncode, 0)
            self.assertFalse(log.exists(), 'must not call GitHub if archive check fails')
            archive(fixtures, [('root/docs/STATUS.md', 'safe')])
            failed = subprocess.run(command, env=dict(env, FAIL_REF='1'), capture_output=True)
            self.assertNotEqual(failed.returncode, 0)
            self.assertEqual(len(log.read_text().splitlines()), 1, 'no release if ref creation fails')
            log.unlink()
            good = subprocess.run(command, env=env, capture_output=True)
            self.assertEqual(good.returncode, 0, good.stderr)
            calls = log.read_text().splitlines()
            self.assertEqual(len(calls), 2)
            self.assertIn('git/refs', calls[0])
            self.assertIn('release create daily-2026-12-04', calls[1])
            self.assertIn('--verify-tag', calls[1])
            self.assertIn('--target ' + SHA, calls[1])


if __name__ == '__main__':
    unittest.main()
