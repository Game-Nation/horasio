"""Synthetic agent smoke tests; do not use Minecraft or third-party JARs."""
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]


@unittest.skipUnless(shutil.which('javac') and shutil.which('java') and shutil.which('jar'), 'full JDK required')
class AgentSmokeTest(unittest.TestCase):
    def test_hosted_job_does_not_start_a_server(self):
        workflow = (ROOT / '.github/workflows/steady-profile.yml').read_text()
        job = workflow.split('  eventbus-agent-test:\n', 1)[1].split('  profile:\n', 1)[0]
        self.assertIn("inputs.mode == 'eventbus-agent-test'", job)
        self.assertIn('test_eventbus_agent.py', job)
        self.assertNotIn('mf_hold.sh', job)
        self.assertNotIn('test-oracle.sh', job)  # actual Forge runtime is private, never provisioned here
        profile = workflow.split('  profile:\n', 1)[1].split('    runs-on:', 1)[0]
        self.assertIn("inputs.mode != 'eventbus-agent-test'", profile)

    def test_explicit_target_hash_and_synthetic_restricted_outer(self):
        with tempfile.TemporaryDirectory(prefix='eventbus-agent-smoke-') as tmp:
            root = Path(tmp)
            source = root / 'source'
            classes = root / 'classes'
            (source / 'net/minecraftforge/eventbus/api').mkdir(parents=True)
            (source / 'net/minecraftforge/eventbus').mkdir(exist_ok=True)
            classes.mkdir()
            (source / 'net/minecraftforge/eventbus/api/Event.java').write_text('package net.minecraftforge.eventbus.api; public class Event {}')
            (source / 'net/minecraftforge/eventbus/api/SubscribeEvent.java').write_text('package net.minecraftforge.eventbus.api; public @interface SubscribeEvent {}')
            (source / 'net/minecraftforge/eventbus/ASMEventHandler.java').write_text('''
package net.minecraftforge.eventbus;
import java.lang.reflect.Method;
public class ASMEventHandler {
  private static int ids;
  private String getUniqueName(Method m) {
    return "synthetic_" + ids++ + "_" + m.getDeclaringClass().getSimpleName() + "_" + m.getName() + "_" + m.getParameterTypes()[0].getSimpleName();
  }
}
''')
            source_files = [str(x) for x in source.rglob('*.java')]
            source_files += [str(ROOT / 'experiments/eventbus-agent/test/fixtures/ClientOuter.java'),
                             str(ROOT / 'experiments/eventbus-agent/test/EventBusNameOracle.java')]
            subprocess.run(['javac', '--release', '8', '-d', str(classes), *source_files], check=True, capture_output=True)
            agent = root / 'agent.jar'
            subprocess.run(['bash', str(ROOT / 'experiments/eventbus-agent/build.sh'), str(agent)], check=True, capture_output=True)
            self.assertTrue(Path(str(agent) + '.bootstrap.jar').is_file())
            no_overwrite = subprocess.run(['bash', str(ROOT / 'experiments/eventbus-agent/build.sh'), str(agent)], capture_output=True)
            self.assertNotEqual(no_overwrite.returncode, 0)
            klass = classes / 'net/minecraftforge/eventbus/ASMEventHandler.class'
            digest = hashlib.sha256(klass.read_bytes()).hexdigest()
            base = ['java', '-cp', str(classes), 'EventBusNameOracle', str(classes)]
            self.assertIn('SYNTHETIC_OUTER_BLOCKED_AS_EXPECTED', subprocess.run(base + ['blocked'], check=True, capture_output=True, text=True).stdout)
            flags = ['--add-exports=java.base/jdk.internal.org.objectweb.asm=ALL-UNNAMED', '-Doxi.eventbus.fix=true', '-javaagent:' + str(agent)]
            def run(value, mode):
                return subprocess.run(['java', *flags, '-Doxi.eventbus.classSha256=' + value, '-cp', str(classes), 'EventBusNameOracle', str(classes), mode], check=True, capture_output=True, text=True)
            patched = run(digest, 'pass')
            self.assertIn('SYNTHETIC_NESTED_NAME_OK', patched.stdout)
            self.assertIn('applied to matching target', patched.stderr)
            wrong = run('0' * 64, 'blocked')
            self.assertIn('NOT APPLIED target SHA-256 differs', wrong.stderr)
            plain_base = subprocess.run(base + ['plain'], check=True, capture_output=True, text=True).stdout
            self.assertEqual(plain_base, run(digest, 'plain').stdout)
            disabled = subprocess.run(['java', '-javaagent:' + str(agent), '-cp', str(classes), 'EventBusNameOracle', str(classes), 'blocked'], check=True, capture_output=True, text=True)
            self.assertIn('OXI_EVENTBUS: disabled', disabled.stderr)


if __name__ == '__main__': unittest.main()
