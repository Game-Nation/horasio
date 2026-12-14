import importlib.util, json, tempfile, unittest
from pathlib import Path
s=importlib.util.spec_from_file_location('timeline', 'tools/ci/load_timeline.py')
m=importlib.util.module_from_spec(s); s.loader.exec_module(m)

class TestTimeline(unittest.TestCase):
    def test_timeline_fresh_and_stale(self):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d)
            events=[]
            for t in (10000, 15000, 20000, 25000):
                for shard in ('a','b'):
                    if shard == 'b' and t == 25000: continue
                    events.append('BOT_RESOURCE '+json.dumps(dict(label=shard, at=t, alive=3, joined=4, cpu_cores=.5, event_loop_delay_max_ms=20)))
            (p/'bot').write_text('\n'.join(events))
            (p/'server').write_text('0\t150\t1048576\t4\t14000\n0\t180\t2097152\t4\t24000\n')
            out=m.timeline(p/'bot', p/'server', shards=2)
            self.assertIn('5 2/2 8 6 1.00 20.0 1.5 1024',out)
            self.assertIn('15 2/2 8 6 1.00 20.0 1.8 2048',out)
            self.assertIn('2/2',out)
            events.append('BOT_RESOURCE '+json.dumps(dict(label='a', at=40000, alive=3, joined=4, cpu_cores=.5, event_loop_delay_max_ms=20)))
            (p/'bot').write_text('\n'.join(events))
            out=m.timeline(p/'bot', p/'server', shards=2)
            self.assertIn('25 0/2 ? ? ? ?',out)
    def test_missing(self):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d); (p/'bot').write_text(''); (p/'server').write_text('')
            self.assertIn('INVALID',m.timeline(p/'bot',p/'server'))
if __name__ == '__main__': unittest.main()
