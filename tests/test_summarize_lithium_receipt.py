import unittest

from tools.ci.summarize_lithium_receipt import summarize


def arm(index, letter, tick, cpu, rss, pauses, total, maximum, confirmed, sha=None):
    action = [{
        'attempts': 10, 'confirmation': 'server-block-air', 'confirmed': confirmed,
        'failed': 1 if confirmed < 10 else 0,
        'label': f'shard-{index}-{shard}', 'no_target': 0,
    } for shard in range(4)]
    lines = [
        f'== run {index} arm {letter} ==',
        f'ACTION_PROBE VALID {action!r}'.replace("'", '"'),
        f'SAMPLED FULL POPULATION 30 bots, {1000 + index} completed ticks, 299.00s between status snapshots; '
        f'tick-method duration ms p50={tick:.3f}, p95={tick + 1:.3f}, p99={tick + 2:.3f}, max=100.000; '
        'tick-method calls/s=20.000; diagnostic instrumentation, not Forge-client compatibility or 24h validation',
        'VALID sampled population, agent and final shard counts',
        f'whole-run GC summary (includes warmup/join, not only the sampled interval):',
        f'{{"pauses": {pauses}, "total_ms": {total}, "max_ms": {maximum}}}',
        f'  consum: CPU {cpu / 100:.1f} nuclee ({cpu}% din 4 nuclee) | RSS {rss} MB | 100 eșantioane în 5.0 min',
        f'  GC: pauses {pauses} total {total} ms',
    ]
    if letter == 'B':
        lines += [
            'Loaded configuration file for Lithium',
            'Force-disabling mixin.collections.entity_filtering',
        ]
        if sha:
            lines.append(f'{sha}  /runner/experimental-lithium.jar')
    return '\n'.join(lines)


class SummarizeLithiumReceiptTest(unittest.TestCase):
    def receipt(self):
        return '\n'.join([
            'Exploratory A/B 123456789 revision abcdef',
            'A: existing server; B: Lithium candidate',
            'valid arms: A=2 B=2',
            arm(1, 'A', 1.0, 11, 2553, 102, 1515.429, 72.607, 9),
            arm(2, 'B', 2.0, 10, 2560, 86, 1375.384, 70.125, 8, 'a' * 64),
            arm(3, 'B', 3.0, 12, 2580, 90, 1400.500, 65.125, 10, 'a' * 64),
            arm(4, 'A', 4.0, 11, 2540, 98, 1490.250, 69.500, 7),
            '== hash of mod/plugin jars in final run ==',
            'f' * 64 + '  example.jar',
        ])

    def test_summarizes_four_arms_without_losing_their_labels(self):
        messages, complete = summarize(self.receipt())
        self.assertTrue(complete)
        self.assertEqual(len(messages), 5)  # header plus four arm summaries
        self.assertIn('valid arms: A=2 B=2; receipt arms 4/4', messages[0])
        self.assertIn('run-1-A validity=VALID', messages[1])
        self.assertIn('p50=1.000', messages[1])
        self.assertIn('CPU 0.1 nuclee (11% din 4 nuclee)', messages[1])
        self.assertIn('max_STW_ms=72.607', messages[1])
        self.assertIn('ACTION_PROBE VALID shards=4 confirmed=36/40 failed=4 no_target=0', messages[1])
        self.assertIn('run-2-B validity=VALID', messages[2])
        self.assertIn('p50=2.000', messages[2])
        self.assertIn('Lithium_loaded=yes', messages[2])
        self.assertIn('entity_filtering_disabled=yes', messages[2])
        self.assertIn('candidate_sha256=' + 'a' * 12, messages[2])
        self.assertIn('run-3-B validity=VALID', messages[3])
        self.assertIn('p50=3.000', messages[3])
        self.assertIn('run-4-A validity=VALID', messages[4])
        self.assertIn('p50=4.000', messages[4])

    def test_missing_arm_is_explicitly_incomplete(self):
        text = self.receipt().replace(arm(3, 'B', 3.0, 12, 2580, 90, 1400.500, 65.125, 10, 'a' * 64), '')
        messages, complete = summarize(text)
        self.assertFalse(complete)
        self.assertTrue(any(line.startswith('RECOVERY INCOMPLETE:') for line in messages))
        self.assertIn('receipt arms 3/4', messages[0])

    def test_invalid_gate_is_not_reported_as_valid(self):
        text = self.receipt().replace(
            'VALID sampled population, agent and final shard counts',
            'INVALID: insufficient sampled interval or final shard counts', 1,
        )
        messages, complete = summarize(text)
        self.assertFalse(complete)
        self.assertIn('run-1-A validity=INVALID', messages[1])
        self.assertIn('RECOVERY INCOMPLETE:', messages[-1])

    def test_arm_order_mismatch_is_not_silently_accepted(self):
        text = self.receipt().replace('== run 2 arm B ==', '== run 2 arm A ==')
        messages, complete = summarize(text)
        self.assertFalse(complete)
        self.assertIn('expected arm order', messages[-1])


if __name__ == '__main__':
    unittest.main()
