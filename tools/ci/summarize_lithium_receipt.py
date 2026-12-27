#!/usr/bin/env python3
"""Emit compact, correctly associated Lithium ABBA recovery annotations.

The raw receipt remains the artifact. These summaries make one annotation per
arm so check-run evidence limits cannot silently hide later arms. Missing or
invalid arm evidence is reported as incomplete, never inferred.
"""
import json
import re
import sys
from pathlib import Path

ARM_HEADER = re.compile(r'^== run ([1-6]) arm ([AB]) ==$')
VALID_COUNTS = re.compile(r'^valid arms: A=(\d+) B=(\d+)$')
EXPECTED = ['run-1-A', 'run-2-B', 'run-3-B', 'run-4-A']


def _first(lines, prefix):
    return next((line.strip() for line in lines if line.strip().startswith(prefix)), None)


def _gc_json(lines):
    for index, line in enumerate(lines):
        if not line.strip().startswith('whole-run GC summary'):
            continue
        for candidate in lines[index + 1:index + 5]:
            value = candidate.strip()
            if not value:
                continue
            try:
                parsed = json.loads(value)
            except json.JSONDecodeError:
                continue
            if isinstance(parsed, dict) and all(key in parsed for key in ('pauses', 'total_ms', 'max_ms')):
                return parsed
    return None


def _actions(line):
    if not line:
        return None
    payload = line.strip()[len('ACTION_PROBE '):]
    if not payload.startswith('VALID '):
        return {'valid': False}
    try:
        rows = json.loads(payload[len('VALID '):])
    except json.JSONDecodeError:
        return None
    if not isinstance(rows, list) or not rows or not all(isinstance(row, dict) for row in rows):
        return None
    if len(rows) != 4 or len({row.get('label') for row in rows}) != 4:
        return None
    if any(row.get('confirmation') != 'server-block-air' for row in rows):
        return None
    keys = ('attempts', 'confirmed', 'failed', 'no_target')
    if any(not isinstance(row.get(key), int) or row[key] < 0 for row in rows for key in keys):
        return None
    if any(row['confirmed'] + row['failed'] > row['attempts'] for row in rows):
        return None
    return {
        'valid': True,
        'shards': len(rows),
        'attempts': sum(row['attempts'] for row in rows),
        'confirmed': sum(row['confirmed'] for row in rows),
        'failed': sum(row['failed'] for row in rows),
        'no_target': sum(row['no_target'] for row in rows),
    }


def summarize(text):
    """Return (annotation_messages, complete) from one extracted raw receipt."""
    lines = text.splitlines()
    header = next((line.strip() for line in lines if line.startswith('Exploratory A/B ')), None)
    counts = next((VALID_COUNTS.match(line.strip()) for line in lines if VALID_COUNTS.match(line.strip())), None)
    counts_text = (f'valid arms: A={counts.group(1)} B={counts.group(2)}'
                   if counts else 'valid arms: missing')
    errors = []
    if not header:
        errors.append('receipt header missing')
    if not counts:
        errors.append('valid arm counts missing')
    elif (counts.group(1), counts.group(2)) != ('2', '2'):
        errors.append('expected valid arms A=2 B=2')

    sections = []
    current = None
    for line in lines:
        match = ARM_HEADER.match(line.strip())
        if match:
            if current is not None:
                sections.append(current)
            current = {'label': f'run-{match.group(1)}-{match.group(2)}', 'lines': []}
        elif current is not None:
            if line.strip() == '== hash of mod/plugin jars in final run ==':
                sections.append(current)
                current = None
                break
            current['lines'].append(line)
    if current is not None:
        sections.append(current)

    labels = [section['label'] for section in sections]
    if labels != EXPECTED:
        errors.append(f"expected arm order {'/'.join(EXPECTED)}, found {'/'.join(labels) or 'none'}")

    messages = [f"{header or 'Exploratory A/B header missing'}; {counts_text}; receipt arms {len(sections)}/4"]
    for section in sections:
        label = section['label']
        arm_lines = section['lines']
        sample = _first(arm_lines, 'SAMPLED FULL POPULATION ')
        gate_valid = any(line.strip() == 'VALID sampled population, agent and final shard counts'
                         for line in arm_lines)
        gate_invalid = _first(arm_lines, 'INVALID:')
        validity = 'VALID' if gate_valid else ('INVALID' if gate_invalid else 'UNVERIFIED')
        consum = _first(arm_lines, 'consum:')
        gc_line = _first(arm_lines, 'GC: pauses')
        gc_data = _gc_json(arm_lines)
        action_line = _first(arm_lines, 'ACTION_PROBE ')
        action_data = _actions(action_line)
        section_text = '\n'.join(arm_lines)
        lithium_loaded = 'Loaded configuration file for Lithium' in section_text
        filter_disabled = bool(re.search(r'Force-disabling mixin.*collections\.entity_filtering', section_text))
        candidate_hash = next((match.group(1)[:12] for line in arm_lines
                               if (match := re.match(r'^([0-9a-f]{64})\s{2,}', line.strip()))), None)

        missing = []
        if validity != 'VALID':
            errors.append(f'{label} gate is {validity.lower()}')
        if not sample:
            missing.append('tick-method sample')
        if not consum:
            missing.append('CPU/RSS')
        if not gc_line:
            missing.append('receipt GC')
        if not gc_data:
            missing.append('whole-run GC JSON')
        if not action_data or not action_data.get('valid'):
            missing.append('valid action probe')
        if label.endswith('-B') and not lithium_loaded:
            missing.append('Lithium load marker')
        if label.endswith('-B') and not filter_disabled:
            missing.append('entity-filtering disable marker')
        if label.endswith('-B') and not candidate_hash:
            missing.append('candidate SHA-256')
        if label.endswith('-A') and lithium_loaded:
            missing.append('unexpected Lithium load in A')
        if label.endswith('-A') and candidate_hash:
            missing.append('unexpected candidate SHA-256 in A')
        if missing:
            errors.append(f"{label} missing/failed: {', '.join(missing)}")

        action_summary = 'ACTION_PROBE unavailable'
        if action_data:
            if action_data.get('valid'):
                action_summary = (f"ACTION_PROBE VALID shards={action_data['shards']} "
                                  f"confirmed={action_data['confirmed']}/{action_data['attempts']} "
                                  f"failed={action_data['failed']} no_target={action_data['no_target']}")
            else:
                action_summary = 'ACTION_PROBE INVALID'
        whole_gc = 'whole-run GC unavailable'
        if gc_data:
            whole_gc = (f"whole-run GC pauses={gc_data['pauses']} total_ms={gc_data['total_ms']} "
                        f"max_STW_ms={gc_data['max_ms']}")
        candidate = candidate_hash or 'not-seen'
        markers = f"Lithium_loaded={'yes' if lithium_loaded else 'not-seen'}; " \
                  f"entity_filtering_disabled={'yes' if filter_disabled else 'not-seen'}; " \
                  f"candidate_sha256={candidate}"
        messages.append(' | '.join(part for part in (
            f"{label} validity={validity}", sample, consum, gc_line, whole_gc,
            action_summary, markers, f"missing={','.join(missing)}" if missing else None,
        ) if part))

    if errors:
        messages.append('RECOVERY INCOMPLETE: ' + '; '.join(errors))
    return messages, not errors


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    if len(argv) != 1:
        print('usage: summarize_lithium_receipt.py RECEIPT', file=sys.stderr)
        return 2
    try:
        messages, complete = summarize(Path(argv[0]).read_text(errors='replace'))
    except OSError as error:
        print(f'RECOVERY SUMMARY ERROR: {error}')
        return 2
    for message in messages:
        print(message)
    return 0 if complete else 1


if __name__ == '__main__':
    raise SystemExit(main())
