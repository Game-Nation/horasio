"""Static configuration contract; run only at the owner's final test gate."""
from pathlib import Path
import unittest


class TrackerOnlyProfileTest(unittest.TestCase):
    def test_only_tracker_alloc_rule_is_enabled(self):
        path = Path('experiments/lithium/tracker-only.properties')
        entries = {}
        for raw in path.read_text(encoding='utf-8').splitlines():
            line = raw.strip()
            if not line or line.startswith('#'):
                continue
            key, value = line.split('=', 1)
            self.assertNotIn(key, entries)
            entries[key] = value
        self.assertEqual(entries, {
            'mixin.ai': 'false', 'mixin.alloc': 'true',
            'mixin.alloc.chunk_random': 'false',
            'mixin.alloc.chunk_ticking': 'false',
            'mixin.alloc.composter': 'false',
            'mixin.alloc.entity_tracker': 'true',
            'mixin.alloc.enum_values': 'false',
            'mixin.alloc.explosion_behavior': 'false',
            'mixin.alloc.world_ticking': 'false',
            'mixin.block': 'false', 'mixin.cached_hashcode': 'false',
            'mixin.chunk': 'false', 'mixin.collections': 'false',
            'mixin.entity': 'false', 'mixin.gen': 'false',
            'mixin.math': 'false', 'mixin.shapes': 'false',
            'mixin.tag': 'false', 'mixin.world': 'false',
        })


if __name__ == '__main__':
    unittest.main()
