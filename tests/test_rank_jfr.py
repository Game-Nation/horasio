import importlib.util
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location('rank_jfr', Path(__file__).resolve().parents[1] / 'tools/ci/rank_jfr.py')
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)

class RankTest(unittest.TestCase):
    def test_exact_thread_does_not_count_workers(self):
        def event(thread, name):
            return {'values': {'sampledThread': {'javaName': thread}, 'stackTrace': {'frames': [{'method': {'type': {'name': 'Cls'}, 'name': name}}]}}}
        original = mod.print_json
        mod.print_json = lambda _: {'recording': {'events': [event('Server thread', 'server'), event('Worker', 'worker'), event('Worker', 'worker')]}}
        try:
            counts, total = mod.rank('fake', 'Server thread')
            self.assertEqual(total, 1)
            self.assertEqual(counts['Cls.server'], 1)
            self.assertNotIn('Cls.worker', counts)
            self.assertEqual(mod.rank('fake')[1], 3)
        finally:
            mod.print_json = original

    def test_caller_summary_keeps_self_and_caller_frames_associated(self):
        def frame(cls, name):
            return {'method': {'type': {'name': cls}, 'name': name}}

        def event(thread, frames):
            return {'values': {
                'sampledThread': {'javaName': thread},
                'stackTrace': {'frames': frames},
            }}

        events = [
            event('Server thread', [frame('Hot', 'work'), frame('CallerA', 'tick'), frame('Root', 'run')]),
            event('Server thread', [frame('Hot', 'work'), frame('CallerB', 'tick'), frame('Root', 'run')]),
            event('Worker', [frame('Hot', 'work'), frame('WorkerCaller', 'run')]),
            event('Server thread', [frame('Other', 'method'), frame('CallerC', 'tick')]),
        ]
        original = mod.print_json
        mod.print_json = lambda _: {'recording': {'events': events}}
        try:
            lines = mod.caller_summary('fake', thread='Server thread', top=2, depth=2, paths=2)
        finally:
            mod.print_json = original

        self.assertIn('samples=3 top=2', lines[0])
        self.assertIn('66.67% Hot.work self=2/3', lines[1])
        self.assertIn('CallerA.tick <- Root.run', lines[1])
        self.assertIn('CallerB.tick <- Root.run', lines[1])
        self.assertNotIn('WorkerCaller.run', '\n'.join(lines))
        self.assertIn('33.33% Other.method self=1/3', lines[2])

if __name__ == '__main__': unittest.main()
