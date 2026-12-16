"""Synthetic descriptor tests only; no Minecraft or untrusted plugin execution."""
import contextlib
import importlib.util
import io
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
import zipfile

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location('candidate_audit', ROOT / 'tools/server/audit_candidate_metadata.py')
audit = importlib.util.module_from_spec(spec)
spec.loader.exec_module(audit)


def jar(path, name, data, duplicate=False):
    with zipfile.ZipFile(path, 'w') as z:
        z.writestr(name, data)
        if duplicate:
            with contextlib.redirect_stderr(io.StringIO()):
                z.writestr(name, data)


def mod(identifier, deps=''):
    return ('modLoader="javafml"\nloaderVersion="[36,)"\nlicense="test"\n'
            '[[mods]]\nmodId="%s"\nversion="1"\n' % identifier) + deps


def dep(owner, name, mandatory='true', side='BOTH'):
    return ('[[dependencies.%s]]\nmodId="%s"\nmandatory=%s\nversionRange="[1,)"\nside="%s"\n' %
            (owner, name, mandatory, side))


@unittest.skipIf(audit.yaml is None, 'PyYAML required for candidate audit tests')
class CandidateMetadataTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix='metadata-fixture-')
        self.addCleanup(self.temp.cleanup)
        self.path = Path(self.temp.name)
        (self.path / 'mods').mkdir()
        (self.path / 'plugins').mkdir()
        (self.path / 'candidate.json').write_text(json.dumps({'complete_inputs': True, 'runtime_copied': True, 'engine_reported_forge': '36.2.42'}))

    def mod(self, name, content): jar(self.path / 'mods' / name, 'META-INF/mods.toml', content)
    def plugin(self, name, content): jar(self.path / 'plugins' / name, 'plugin.yml', content)

    def test_required_mod_and_plugin_edges_and_client_exclusion(self):
        self.mod('a.jar', mod('a', dep('a', 'minecraft') + dep('a', 'b') + dep('a', 'clientmod', side='CLIENT') + dep('a', 'optional', mandatory='false')))
        self.mod('b.jar', mod('b'))
        self.plugin('one.jar', 'name: One\nversion: 1\nmain: example.One\ndepend: [Two]\nsoftdepend: [Absent]\n')
        self.plugin('two.jar', 'name: Two\nversion: 1\nmain: example.Two\n')
        result = audit.audit(self.path)
        self.assertEqual(result['metadata_errors'], [])
        self.assertEqual(result['unresolved_mandatory_mod_declarations'], [])
        self.assertEqual(result['unresolved_hard_plugin_declarations'], [])
        (self.path / 'mods' / 'b.jar').unlink()
        (self.path / 'plugins' / 'two.jar').unlink()
        result = audit.audit(self.path)
        self.assertEqual([r['target'] for r in result['unresolved_mandatory_mod_declarations']], ['b'])
        self.assertEqual(result['unresolved_hard_plugin_declarations'], [{'owner': 'One', 'target': 'Two'}])

    def test_duplicates_and_alias_are_not_assumed_satisfied(self):
        self.mod('a.jar', mod('same'))
        self.mod('b.jar', mod('same'))
        self.plugin('one.jar', 'name: One\ndepend: [Alias]\n')
        self.plugin('two.jar', 'name: One\nprovides: [Alias]\n')
        result = audit.audit(self.path)
        self.assertEqual(result['duplicate_mod_ids'], ['same'])
        self.assertEqual(result['duplicate_plugin_names'], ['One'])
        self.assertEqual(result['unresolved_hard_plugin_declarations'][0]['target'], 'Alias')

    def test_invalid_missing_duplicate_and_oversize_descriptors_fail(self):
        self.mod('a.jar', 'not toml [')
        self.plugin('p.jar', 'name: [not, a, name]')
        result = audit.audit(self.path)
        self.assertEqual(len(result['metadata_errors']), 2)
        jar(self.path / 'mods/a.jar', 'META-INF/mods.toml', mod('a'), duplicate=True)
        jar(self.path / 'plugins/p.jar', 'something-else', 'data')
        self.assertEqual(len(audit.audit(self.path)['metadata_errors']), 2)
        self.mod('a.jar', 'a' * (audit.MAX_METADATA + 1))
        self.assertEqual(len(audit.audit(self.path)['metadata_errors']), 2)

    def test_empty_or_unsafe_inputs_fail_closed(self):
        result = audit.audit(self.path)
        self.assertEqual(len(result['metadata_errors']), 2)
        (self.path / 'mods' / 'linked.jar').symlink_to(self.path / 'elsewhere')
        with self.assertRaisesRegex(ValueError, 'unsafe JAR'):
            audit.audit(self.path)

    def test_refuses_untrusted_yaml_tags_without_executing(self):
        self.mod('a.jar', mod('a'))
        self.plugin('p.jar', 'name: !!python/object/apply:os.system ["echo forbidden"]')
        result = audit.audit(self.path)
        self.assertEqual(len(result['metadata_errors']), 1)

    def test_hosted_mode_only_runs_synthetic_tests(self):
        workflow = (ROOT / '.github/workflows/steady-profile.yml').read_text()
        job = workflow.split('  private-metadata-test:\n', 1)[1].split('  profile:\n', 1)[0]
        self.assertIn("inputs.mode == 'private-metadata-test'", job)
        self.assertIn('test_candidate_metadata.py', job)
        self.assertNotIn('mf_hold.sh', job)
        self.assertNotIn('fetch_private_mods.py --verify-only', job)
        profile = workflow.split('  profile:\n', 1)[1].split('    runs-on:', 1)[0]
        self.assertIn("inputs.mode != 'private-metadata-test'", profile)

    def test_wrong_dependency_owner_is_error(self):
        self.mod('a.jar', mod('a', dep('not_a', 'b')))
        self.plugin('p.jar', 'name: Plugin')
        self.assertEqual(len(audit.audit(self.path)['metadata_errors']), 1)

    def test_cli_reports_incomplete_and_target_mismatch_as_not_ready(self):
        self.mod('a.jar', mod('a'))
        self.plugin('p.jar', 'name: Plugin')
        script = str(ROOT / 'tools/server/audit_candidate_metadata.py')
        run = lambda: subprocess.run([sys.executable, script, str(self.path)], text=True, capture_output=True)
        self.assertEqual(run().returncode, 0)
        manifest = self.path / 'candidate.json'
        manifest.write_text(json.dumps({'complete_inputs': False, 'runtime_copied': True, 'engine_reported_forge': '36.2.39'}))
        result = run()
        self.assertEqual(result.returncode, 1)
        self.assertIn('target 36.2.42', result.stdout)
        manifest.unlink()
        self.assertEqual(run().returncode, 2)


if __name__ == '__main__': unittest.main()
