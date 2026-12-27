"""Offline regression checks for the owner's hybrid reset."""
from html.parser import HTMLParser
from pathlib import Path
import subprocess
import unittest

ROOT = Path(__file__).resolve().parents[1]


class TableCounter(HTMLParser):
    def __init__(self):
        super().__init__()
        self.tables = 0
        self.text = []

    def handle_starttag(self, tag, attrs):
        if tag == 'table':
            self.tables += 1

    def handle_data(self, data):
        self.text.append(data)


class HybridResetTests(unittest.TestCase):
    def test_tracked_tree_excludes_private_outputs(self):
        output = subprocess.check_output(['git', 'ls-files', '-z', '--', '.live', 'bench/lineup'], cwd=ROOT)
        files = output.decode().split('\0')
        bad = [p for p in files if p.startswith('.live/') or
               (p.startswith('bench/lineup/') and
                (p.endswith('.jar') or p.endswith('.log') or p.endswith('-load.txt') or p.endswith('/server-join-lines.txt')))]
        self.assertEqual([], bad)

    def test_ignored_when_not_tracked(self):
        paths = ['.live/example.log', 'bench/lineup/srv-live/plugins/example.jar',
                 'bench/lineup/example/boot.log', 'bench/lineup/example/a-load.txt',
                 'bench/lineup/example/server-join-lines.txt']
        subprocess.run(['git', 'check-ignore', '-q', '--no-index', paths[0]], cwd=ROOT, check=True)
        for path in paths[1:]:
            subprocess.run(['git', 'check-ignore', '-q', '--no-index', path], cwd=ROOT, check=True)

    def test_status_table_has_expected_columns_and_is_linked(self):
        parser = TableCounter()
        parser.feed((ROOT / 'site/hibrid.html').read_text())
        text = ' '.join(parser.text)
        self.assertEqual(parser.tables, 1)
        for label in ['Stock', 'Optimizat', 'CPU', 'RAM', 'Tick p50', 'Tick p95', 'Pauze GC', 'Rulare']:
            self.assertIn(label, text)
        self.assertIn('/hibrid.html', (ROOT / 'site/index.html').read_text())
        self.assertIn('Proprietarul a confirmat acceptarea EULA', text)
        self.assertIn('diagnostic cu pachet incomplet a pornit izolat', text)
        self.assertIn('nu confirmă funcționarea pachetului complet', text)
        self.assertGreaterEqual(text.count('Nemăsurat'), 10)


if __name__ == '__main__':
    unittest.main()
