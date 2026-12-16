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


if __name__ == '__main__':
    unittest.main()
