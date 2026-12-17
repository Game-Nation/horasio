"""Prevent CI receipts from mutating branches and guard the shared runner.

PyYAML is used to inspect job-level permissions and shell scripts; this is a
static check, not a substitute for GitHub Actions execution or VPS isolation.
"""
from pathlib import Path
import re
import unittest

import yaml

ROOT = Path(__file__).resolve().parents[1]
WORKFLOWS = ROOT / '.github' / 'workflows'
WRITE = re.compile(r'\bgit\s+(?:(?:-c\s+\S+)\s+)*(?:push|commit)\b|tools/ci/commit\.sh')


class WorkflowSafetyTest(unittest.TestCase):
    def test_publication_and_vps_guards(self):
        for path in WORKFLOWS.glob('*.yml'):
            doc = yaml.safe_load(path.read_text())
            for name, job in doc.get('jobs', {}).items():
                if not isinstance(job, dict):
                    continue
                runner = job.get('runs-on')
                disabled = str(job.get('if', '')).strip() == '${{ false }}'
                if runner == 'self-hosted':
                    self.assertTrue(disabled, (path.name, name))
                self.assertFalse(isinstance(runner, str) and 'inputs.runner' in runner,
                                 (path.name, name))
                scripts = '\n'.join(s.get('run', '') for s in job.get('steps', [])
                                    if isinstance(s, dict))
                # Comments may describe old commands without executing them.
                scripts = '\n'.join(line for line in scripts.splitlines()
                                    if not line.lstrip().startswith('#'))
                if WRITE.search(scripts):
                    self.assertTrue(disabled, (path.name, name, 'enabled git write'))
                    permissions = job.get('permissions', doc.get('permissions', {}))
                    self.assertEqual(permissions.get('contents'), 'read', (path.name, name))

    def test_receipts_have_artifacts(self):
        expected = {'steady-profile.yml': ('steady-profile', 'recovered-profile-'),
                    'hold.yml': ('mf-hold',), 'kernel-bench.yml': ('kernel-bench-',),
                    'inventory.yml': ('rust-inventory-',), 'soak-smoke.yml': ('soak-smoke-',)}
        for name, artifacts in expected.items():
            text = (WORKFLOWS / name).read_text()
            self.assertIn('actions/upload-artifact@v4', text)
            for artifact in artifacts:
                self.assertIn(artifact, text, (name, artifact))

    def test_g1_refproc_ab_is_single_flag_and_loopback_only(self):
        path = WORKFLOWS / 'steady-profile.yml'
        text = path.read_text()
        workflow = yaml.safe_load(text)
        job = workflow['jobs']['g1-matrix']
        step = next(item for item in job['steps']
                    if item.get('name') == 'Same fixture and load, matched G1 configuration ABBA')
        run = step['run']
        self.assertIn('g1-refproc-ab', text)
        self.assertIn('g1-refproc-ab', job['if'])
        self.assertIn("inputs.mode != 'g1-refproc-ab'", workflow['jobs']['profile']['if'])
        self.assertIn('Matrix validity gate failed', run)
        self.assertIn('gates.txt', text)
        upload = next(item for item in job['steps']
                      if item.get('uses') == 'actions/upload-artifact@v4')
        self.assertIn('build/${{ inputs.mode }}/run-*/stdout.log', upload['with']['path'])
        self.assertEqual(step['env']['HOLD_LOOPBACK_ONLY'], '1')
        self.assertEqual(step['env']['HOLD_JVM_FLAGS_SNAPSHOT'], '1')
        self.assertIn('RUNNER_ENVIRONMENT', run)
        self.assertIn('verify_bench_preflight', run)
        self.assertIn('JVM_FLAGS_SET=plain', run)
        self.assertIn('JAVA_EXTRA="$agent -XX:-ParallelRefProcEnabled"', run)
        self.assertIn("'{command line}'", run)
        self.assertIn("'{default}'", run)
        self.assertIn('jvm-flag.txt', run)
        self.assertIn('VALID FLAG:', run)
        hold = (ROOT / 'tools/ci/mf_hold.sh').read_text()
        self.assertIn("printf 'server-ip=127.0.0.1\\n'", hold)
        self.assertIn("ss -H -ltn 'sport = :25565'", hold)
        self.assertIn('[::ffff:127.0.0.1]:25565', hold)
        self.assertIn('NETWORK: Minecraft listener verified as loopback-only', hold)
        self.assertIn('jcmd "$pid" VM.flags -all', hold)
        self.assertIn('ParallelRefProcEnabled', hold)

    def test_g1_region_ab_is_one_flag_and_effective_value_is_gated(self):
        path = WORKFLOWS / 'steady-profile.yml'
        text = path.read_text()
        workflow = yaml.safe_load(text)
        job = workflow['jobs']['g1-matrix']
        step = next(item for item in job['steps']
                    if item.get('name') == 'Same fixture and load, matched G1 configuration ABBA')
        run = step['run']
        self.assertIn('g1-region-ab', text)
        self.assertIn('g1-region-ab', job['if'])
        self.assertIn("inputs.g1_heap == 'both' && '[\"2G\",\"3G\"]'", text)
        self.assertIn('options: [both, 2G, 3G]', text)
        self.assertIn("inputs.mode != 'g1-region-ab'", workflow['jobs']['profile']['if'])
        self.assertIn('JAVA_EXTRA="$agent -XX:G1HeapRegionSize=8M"', run)
        self.assertIn('G1HeapRegionSize=8M', run)
        self.assertIn('8388608[[:space:]]+\\{product\\}', run)
        self.assertIn('command[[:space:]]line', run)
        self.assertIn('ergonomic', run)
        self.assertIn('Matrix validity gate failed', run)
        upload = next(item for item in job['steps']
                      if item.get('uses') == 'actions/upload-artifact@v4')
        self.assertIn('g1-region', upload['with']['name'])
        self.assertIn('build/${{ inputs.mode }}/run-*/jvm-flag.txt', upload['with']['path'])
        hold = (ROOT / 'tools/ci/mf_hold.sh').read_text()
        self.assertIn('size_t[[:space:]]+G1HeapRegionSize', hold)

    def test_lithium_recovery_publishes_arm_diagnostics(self):
        path = WORKFLOWS / 'steady-profile.yml'
        text = path.read_text()
        workflow = yaml.safe_load(text)
        job = workflow['jobs']['recover']
        step = next(item for item in job['steps']
                    if item.get('name') == 'Recover published receipt from an earlier run log')
        run = step['run']
        self.assertIn('recover_profile_receipt.py', run)
        self.assertIn('summarize_lithium_receipt.py', run)
        self.assertIn('Recovered Lithium receipt', run)
        self.assertIn('summary_status', run)
        self.assertIn('GITHUB_STEP_SUMMARY', run)

    def test_profile_load_server_is_loopback_only(self):
        path = WORKFLOWS / 'steady-profile.yml'
        workflow = yaml.safe_load(path.read_text())
        step = next(item for item in workflow['jobs']['profile']['steps']
                    if item.get('name') == 'Run isolated temporary server and record profile')
        self.assertEqual(step['env']['HOLD_LOOPBACK_ONLY'], '1')
        self.assertIn('count=100; duration=240', step['run'])
        for marker in ('RUNNER_ENVIRONMENT', 'GITHUB_ACTIONS', 'id -u',
                       'realpath -e', 'stat -c', 'nproc', 'MemTotal:',
                       'memory.max', 'cpu.max', "ss -H -ltn 'sport = :25565'",
                       'profile-preflight.log'):
            self.assertIn(marker, step['run'])
        publisher = next(item for item in workflow['jobs']['profile']['steps']
                         if item.get('name') == 'Publish short evidence, including failures')
        self.assertIn('hosted-runner preflight', publisher['run'])
        hold = (ROOT / 'tools/ci/mf_hold.sh').read_text()
        self.assertIn("printf 'server-ip=127.0.0.1\\n'", hold)
        self.assertIn("ss -H -ltn 'sport = :25565'", hold)
        self.assertIn('NETWORK: Minecraft listener verified as loopback-only', hold)

    def test_jfr_recovery_publishes_server_thread_callers(self):
        path = WORKFLOWS / 'steady-profile.yml'
        workflow = yaml.safe_load(path.read_text())
        job = workflow['jobs']['recover']
        setup = next(item for item in job['steps']
                     if item.get('uses') == 'actions/setup-java@v4')
        self.assertEqual(setup['if'], "inputs.recover_kind == 'jfr-profile'")
        self.assertEqual(setup['with']['java-version'], '21')
        step = next(item for item in job['steps']
                    if item.get('name') == 'Recover published receipt from an earlier run log')
        run = step['run']
        self.assertIn('jfr-profile', run)
        self.assertIn("--thread 'Server thread'", run)
        self.assertIn('--callers', run)
        self.assertIn("grep -c '^JFR_CALLER '", run)
        self.assertIn('Recovered JFR caller summary', run)


if __name__ == '__main__':
    unittest.main()
