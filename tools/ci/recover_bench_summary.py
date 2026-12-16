#!/usr/bin/env python3
"""Summarize existing CI artifacts without pretending missing arms are valid."""
import json
import os
import re
import sys
from pathlib import Path

try:
    from .gc_parse import parse as parse_gc_log
except ImportError:  # Direct script execution in the recovery workflow.
    from gc_parse import parse as parse_gc_log

ARM = re.compile(r'^run-[1-4]-[AB]$')

def line(path, prefix):
    if path.is_file():
        for text in path.read_text(errors='replace').splitlines():
            if text.strip().startswith(prefix):
                return text.strip()
    return 'unavailable'

def summarize(root):
    dirs = sorted(p for p in root.rglob('*') if p.is_dir() and ARM.fullmatch(p.name))
    if not dirs:
        raise ValueError('no run arms in downloaded artifact')
    for d in dirs:
        analysis = line(d / 'analysis.txt', 'SAMPLED FULL')
        if analysis == 'unavailable':
            analysis = line(d / 'analysis.txt', 'INVALID')
        invalid = line(d / 'analysis.txt', 'INVALID')
        valid = line(d / 'analysis.txt', 'VALID sampled')
        gate = invalid if invalid != 'unavailable' else valid
        marker = line(d / 'tracker-marker.txt', 'TRACKER_MARKER')
        action = line(d / 'actions.txt', 'ACTION_PROBE')
        if action.startswith('ACTION_PROBE VALID '):
            try:
                entries = json.loads(action[len('ACTION_PROBE VALID '):])
                action = f"ACTION_PROBE VALID shards={len(entries)} confirmed={sum(row['confirmed'] for row in entries)}"
            except (ValueError, KeyError, TypeError):
                action = 'ACTION_PROBE INVALID: unreadable summary'
        resource = line(d / 'receipt.txt', 'consum:')
        gc = 'unavailable'
        summary_file = d / 'gc-summary.json'
        if summary_file.is_file():
            try:
                data = json.loads(summary_file.read_text())
                gc = f"pauses={data.get('pauses', '?')} total_ms={data.get('total_ms', '?')} max_ms={data.get('max_ms', '?')}"
            except (ValueError, OSError):
                pass
        if gc == 'unavailable' and (d / 'gc.log').is_file():
            try:
                data = parse_gc_log(d / 'gc.log')
                if data is not None:
                    gc = f"pauses={data.get('pauses', '?')} total_ms={data.get('total_ms', '?')} max_ms={data.get('max_ms', '?')}"
            except (ValueError, OSError):
                pass
        if gc == 'unavailable':
            gc = line(d / 'receipt.txt', 'GC:')
        yield f'{d.name} | gate={gate} | {marker} | {action} | {analysis} | {resource} | {gc}'

def main():
    lines = list(summarize(Path(sys.argv[1])))
    for text in lines:
        # Escape user-supplied artifact data in workflow commands.
        escaped = text.replace('%', '%25').replace('\r', '%0D').replace('\n', '%0A')
        print(f'::notice title=Recovered benchmark::{escaped}')
    if os.getenv('GITHUB_STEP_SUMMARY'):
        with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as out:
            out.write('\n'.join(lines) + '\n')
    if len(lines) != 4:
        raise SystemExit('incomplete: expected four arms')

if __name__ == '__main__':
    main()
