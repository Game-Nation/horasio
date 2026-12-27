"""Safety checks for the independent, hosted-only project study."""
from pathlib import Path
import subprocess
import unittest

ROOT = Path(__file__).resolve().parents[1]


class BoundedStudyTests(unittest.TestCase):
    def test_only_named_projects_and_no_live_server(self):
        script = (ROOT / 'tools/study/run_project.sh').read_text()
        for name in ('feather)', 'ferrumc)', 'pumpkin)'):
            self.assertIn(name, script)
        for required in ('--depth=1', 'rev-parse HEAD', 'timeout', 'cargo build --release',
                         'cargo test --release', 'cargo bench', 'No server launch', 'not uploaded'):
            self.assertIn(required, script)
        self.assertNotIn('eula=true', script.lower())
        self.assertNotIn('java -jar', script.lower())
        bad = subprocess.run(['bash', str(ROOT / 'tools/study/run_project.sh'), 'other'], capture_output=True)
        self.assertEqual(bad.returncode, 2)
        subprocess.run(['bash', '-n', str(ROOT / 'tools/study/run_project.sh')], check=True)

    def test_matrix_is_scoped_and_profile_is_skipped(self):
        workflow = (ROOT / '.github/workflows/steady-profile.yml').read_text()
        job = workflow.split('  bounded-project-study:\n', 1)[1].split('  profile:\n', 1)[0]
        self.assertIn("inputs.mode == 'bounded-project-study'", job)
        self.assertIn('runs-on: ubuntu-latest', job)
        self.assertIn('fail-fast: false', job)
        self.assertEqual(job.count('- project:'), 3)
        for name in ('feather', 'ferrumc', 'pumpkin'):
            self.assertIn('project: ' + name, job)
        self.assertNotIn('self-hosted', job)
        self.assertNotIn('upload-artifact', job)
        self.assertNotIn('secrets.', job)
        profile = workflow.split('  profile:\n', 1)[1].split('    runs-on:', 1)[0]
        self.assertIn("inputs.mode != 'bounded-project-study'", profile)


if __name__ == '__main__': unittest.main()
