"""Synthetic private-server assembly tests; not a Minecraft boot test."""
import hashlib
import importlib.util
import json
import os
import subprocess
import tempfile
import unittest
from unittest.mock import patch
import zipfile
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[1] / 'tools/server/assemble_private.py'
spec = importlib.util.spec_from_file_location('assemble_private', SCRIPT)
server = importlib.util.module_from_spec(spec)
spec.loader.exec_module(server)


def make_jar(path, text='sample'):
    with zipfile.ZipFile(path, 'w') as archive:
        archive.writestr('META-INF/MANIFEST.MF', text)
    return hashlib.sha1(path.read_bytes()).hexdigest()


class AssemblePrivateServerTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix='private-server-synthetic-')
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.mods = self.root / 'input-mods'
        self.plugins = self.root / 'input-plugins'
        self.mods.mkdir()
        self.plugins.mkdir()
        self.mod_sha = make_jar(self.mods / 'sample.jar')
        self.plugin_sha = make_jar(self.plugins / 'plugin.jar')
        self.engine = self.root / 'engine.jar'
        make_jar(self.engine, 'ServerLaunchArgs: --fml.forgeVersion 36.2.42\n')
        self.mod_manifest = self.root / 'mods.json'
        self.plugin_manifest = self.root / 'plugins.json'
        self.mod_manifest.write_text(json.dumps({'files': [{'file': 'sample.jar', 'sha1': self.mod_sha}]}))
        self.plugin_manifest.write_text(json.dumps({'jars': [{'name': 'plugin.jar', 'sha1': self.plugin_sha}]}))

    def rows(self):
        return server.inventory(self.mod_manifest, self.plugin_manifest, [self.mods], [self.plugins])

    def test_complete_candidate_and_no_overwrite(self):
        output = self.root / 'candidate'
        version, missing = server.assemble(self.rows(), self.engine, output)
        self.assertEqual((version, missing), ('36.2.42', 0))
        self.assertTrue(json.loads((output / 'candidate.json').read_text())['complete_inputs'])
        self.assertTrue(json.loads((output / 'candidate.json').read_text())['engine_target_matches'])
        self.assertEqual((output / 'mods/sample.jar').read_bytes(), (self.mods / 'sample.jar').read_bytes())
        self.assertEqual((output / 'plugins/plugin.jar').read_bytes(), (self.plugins / 'plugin.jar').read_bytes())
        self.assertEqual((output / 'eula.txt').read_text(), 'eula=false\n')
        self.assertIn('server-ip=127.0.0.1', (output / 'server.properties').read_text())
        self.assertIn('unshare --user --map-root-user --net', (output / 'start.sh').read_text())
        with self.assertRaises(ValueError):
            server.assemble(self.rows(), self.engine, output)
        self.assertTrue((output / 'server.jar').exists())

    def test_wrong_or_unknown_engine_never_reaches_java(self):
        for label, manifest in (
            ('wrong', 'ServerLaunchArgs: --fml.forgeVersion 36.2.39\n'),
            ('unknown', 'Manifest-Version: 1.0\n'),
        ):
            with self.subTest(label=label):
                make_jar(self.engine, manifest)
                output = self.root / ('candidate-' + label)
                version, count = server.assemble(self.rows(), self.engine, output)
                self.assertNotEqual(version, server.TARGET_FORGE)
                self.assertEqual(count, 0)
                manifest_data = json.loads((output / 'candidate.json').read_text())
                self.assertTrue(manifest_data['complete_inputs'])
                self.assertFalse(manifest_data['engine_target_matches'])
                # Synthetic fixture only; guard must refuse even if this file says true.
                (output / 'eula.txt').write_text('eula=true\n')
                result = subprocess.run([str(output / 'start.sh')], capture_output=True, text=True)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn('Forge engine version mismatch', result.stderr)

    def test_cli_reports_wrong_engine_as_not_ready(self):
        arguments = ['assemble_private.py', 'assemble', '--mod-source', str(self.mods),
                     '--plugin-source', str(self.plugins), '--engine', str(self.engine),
                     '--output', str(self.root / 'candidate-cli')]
        with patch('sys.argv', arguments), patch.object(server, 'inventory', return_value=self.rows()), \
                patch.object(server, 'assemble', return_value=('36.2.39', 0)):
            self.assertEqual(server.main(), 1)

    def test_runtime_copy_requires_matching_engine_and_rejects_symlinks(self):
        runtime = self.root / 'runtime'
        runtime.mkdir()
        (runtime / self.engine.name).write_bytes(self.engine.read_bytes())
        (runtime / 'libraries').mkdir()
        (runtime / 'libraries' / 'dependency.jar').write_bytes(b'dependency')
        (runtime / 'foxlaunch-data').mkdir()
        (runtime / 'foxlaunch-data' / 'install.dat').write_bytes(b'fixture')
        out = self.root / 'with-runtime'
        server.assemble(self.rows(), self.engine, out, runtime_dir=runtime)
        self.assertEqual((out / 'libraries/dependency.jar').read_bytes(), b'dependency')
        self.assertTrue(json.loads((out / 'candidate.json').read_text())['runtime_copied'])
        (runtime / 'libraries' / 'link').symlink_to(self.engine)
        with self.assertRaises(ValueError):
            server.assemble(self.rows(), self.engine, self.root / 'reject-link', runtime_dir=runtime)
        self.assertFalse((self.root / 'reject-link').exists())
        (runtime / 'libraries' / 'link').unlink()
        (runtime / self.engine.name).write_bytes(b'different')
        with self.assertRaises(ValueError):
            server.assemble(self.rows(), self.engine, self.root / 'reject-engine', runtime_dir=runtime)
        self.assertFalse((self.root / 'reject-engine').exists())

    def test_luckperms_cache_copies_only_dependencies(self):
        name = 'LuckPerms-Bukkit-5.5.71.jar'
        sha = make_jar(self.plugins / name)
        self.plugin_manifest.write_text(json.dumps({'jars': [
            {'name': 'plugin.jar', 'sha1': self.plugin_sha}, {'name': name, 'sha1': sha}]}))
        source = self.root / 'private-plugin-source'
        (source / 'LuckPerms' / 'libs').mkdir(parents=True)
        (source / name).write_bytes((self.plugins / name).read_bytes())
        dependency = source / 'LuckPerms' / 'libs' / 'sample.jar'
        make_jar(dependency)
        (source / 'LuckPerms' / 'config.yml').write_text('private config')
        (source / 'LuckPerms' / 'luckperms.db').write_text('private database')
        output = self.root / 'with-cache'
        server.assemble(self.rows(), self.engine, output, luckperms_plugins_dir=source)
        self.assertEqual((output / 'plugins/LuckPerms/libs/sample.jar').read_bytes(), dependency.read_bytes())
        self.assertFalse((output / 'plugins/LuckPerms/config.yml').exists())
        self.assertFalse((output / 'plugins/LuckPerms/luckperms.db').exists())
        records = json.loads((output / 'candidate.json').read_text())['luckperms_cache']
        self.assertEqual(records, [{'name': 'sample.jar', 'sha256': server.digest(dependency, 'sha256')}])
        self.assertEqual((output / 'eula.txt').read_text(), 'eula=false\n')

    def test_luckperms_cache_rejects_mismatch_symlink_and_nonjar(self):
        name = 'LuckPerms-Bukkit-5.5.71.jar'
        sha = make_jar(self.plugins / name)
        self.plugin_manifest.write_text(json.dumps({'jars': [{'name': name, 'sha1': sha}]}))
        source = self.root / 'private-plugin-source'
        (source / 'LuckPerms' / 'libs').mkdir(parents=True)
        source_plugin = source / name
        source_plugin.write_bytes(b'mismatch')
        target = self.root / 'refuse-cache'
        with self.assertRaises(ValueError):
            server.assemble(self.rows(), self.engine, target, luckperms_plugins_dir=source)
        self.assertFalse(target.exists())
        source_plugin.write_bytes((self.plugins / name).read_bytes())
        bad = source / 'LuckPerms' / 'libs' / 'bad.jar'
        bad.symlink_to(self.engine)
        with self.assertRaises(ValueError):
            server.assemble(self.rows(), self.engine, target, luckperms_plugins_dir=source)
        self.assertFalse(target.exists())
        bad.unlink()
        bad.write_bytes(b'not a jar')
        with self.assertRaises(ValueError):
            server.assemble(self.rows(), self.engine, target, luckperms_plugins_dir=source)
        self.assertFalse(target.exists())

    def test_start_script_passes_arguments_to_java_under_namespace(self):
        output = self.root / 'candidate'
        server.assemble(self.rows(), self.engine, output)
        binaries = self.root / 'fake-bin'
        binaries.mkdir()
        unshare = binaries / 'unshare'
        unshare.write_text('#!/bin/sh\nshift 3\nexec "$@"\n')
        unshare.chmod(0o700)
        ip = binaries / 'ip'
        ip.write_text('#!/bin/sh\nexit 0\n')
        ip.chmod(0o700)
        fake_java = binaries / 'java-mock'
        fake_java.write_text('#!/bin/sh\nprintf "%s\\n" "$@" > "$ARGV_PATH"\n')
        fake_java.chmod(0o700)
        env = os.environ.copy()
        env.update({'PATH': str(binaries) + os.pathsep + env['PATH'],
                    'JAVA': str(fake_java), 'ARGV_PATH': str(self.root / 'args')})
        result = subprocess.run([str(output / 'start.sh')], env=env, capture_output=True, text=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('Minecraft EULA', result.stderr)
        self.assertFalse((self.root / 'args').exists())
        # Synthetic mock only: this is not an acceptance of the Minecraft EULA.
        (output / 'eula.txt').write_text('eula=true\n')
        result = subprocess.run([str(output / 'start.sh')], env=env, capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual((self.root / 'args').read_text().splitlines(),
                         ['-Xms1G', '-Xmx2G', '-XX:ActiveProcessorCount=2', '-jar', 'server.jar', 'nogui'])
        (self.root / 'args').unlink()
        (output / 'server.jar').write_bytes(b'tampered synthetic engine')
        result = subprocess.run([str(output / 'start.sh')], env=env, capture_output=True, text=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('Engine SHA-256 changed', result.stderr)
        self.assertFalse((self.root / 'args').exists())

    def test_mismatched_inputs_fail_closed_or_are_diagnostic_only(self):
        (self.mods / 'sample.jar').write_bytes(b'wrong')
        rows = self.rows()
        self.assertEqual(rows[0]['status'], 'hash-mismatch-or-invalid')
        output = self.root / 'incomplete'
        with self.assertRaises(ValueError):
            server.assemble(rows, self.engine, output)
        self.assertFalse(output.exists())
        _, missing = server.assemble(rows, self.engine, output, allow_incomplete=True)
        self.assertEqual(missing, 1)
        self.assertFalse((output / 'mods/sample.jar').exists())
        self.assertIn('Incomplete candidate', (output / 'start.sh').read_text())
        self.assertNotEqual(subprocess.run([str(output / 'start.sh')], capture_output=True).returncode, 0)
        self.assertFalse(json.loads((output / 'candidate.json').read_text())['complete_inputs'])

    def test_rejects_unsafe_manifest_filename_and_output_inside_source(self):
        self.mod_manifest.write_text(json.dumps({'files': [{'file': '../bad.jar', 'sha1': self.mod_sha}]}))
        with self.assertRaises(ValueError):
            self.rows()
        self.mod_manifest.write_text(json.dumps({'files': [{'file': 'sample.jar', 'sha1': self.mod_sha}]}))
        with self.assertRaises(ValueError):
            server.assemble(self.rows(), self.engine, self.mods / 'candidate')
        self.assertFalse((self.mods / 'candidate').exists())


if __name__ == '__main__':
    unittest.main()
