#!/usr/bin/env python3
"""Summarize existing CI artifacts without pretending missing arms are valid."""
import csv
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

def hold_details(path):
    verdicts = []
    by_shard = {}
    if path.is_file():
        for text in path.read_text(errors='replace').splitlines():
            if text.startswith('VERDICT '):
                verdicts.append(text.strip())
            if not text.startswith('HOLD_STATUS '):
                continue
            try:
                row = json.loads(text[len('HOLD_STATUS '):])
                by_shard.setdefault(str(row['label']), []).append(
                    (int(row['at']), int(row['alive']), int(row['target'])))
            except (KeyError, ValueError, TypeError):
                continue
    held = sum('HELD all ' in text for text in verdicts)
    verdict_summary = f'verdicts={held}/{len(verdicts)} held-all'
    if verdicts:
        verdict_summary += ': ' + '; '.join(text[:120] for text in verdicts[:4])
    statuses = []
    for label, rows in sorted(by_shard.items()):
        rows.sort()
        alive = [row[1] for row in rows]
        at, last_alive, target = rows[-1]
        statuses.append(
            f'{label} polls={len(rows)} alive={min(alive)}..{max(alive)} '
            f'last={last_alive}/{target} at={at}')
    status_summary = 'statuses=' + ('; '.join(statuses) if statuses else 'unavailable')
    return verdict_summary, status_summary


def tick_details(path):
    if not path.is_file():
        return 'ticks=unavailable'
    try:
        with path.open(newline='', encoding='utf-8', errors='replace') as stream:
            rows = list(csv.DictReader(stream))
        if not rows:
            return 'ticks=0 data rows'
        times = [int(row['start_epoch_ms']) for row in rows]
        return f'ticks={len(rows)} rows span_ms={max(times) - min(times)}'
    except (OSError, ValueError, KeyError):
        return 'ticks=unreadable'


def write_summary(path, lines):
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text('\n'.join(lines) + '\n', encoding='utf-8')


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
        flag = line(d / 'flags-check.txt', 'VALID FLAG')
        if flag == 'unavailable':
            flag = line(d / 'flags-check.txt', 'INVALID FLAG')
        runtime_flag = line(d / 'jvm-flag.txt', 'bool ParallelRefProcEnabled')
        if runtime_flag == 'unavailable':
            runtime_flag = line(d / 'jvm-flag.txt', 'INVALID:')
        listener = line(d / 'runner.log', 'NETWORK: Minecraft listener')
        if listener == 'unavailable':
            listener = line(d / 'runner.log', 'INVALID: expected only IPv4 loopback')
        if listener == 'unavailable':
            listener = line(d / 'runner.log', 'INVALID: expected only 127.0.0.1:25565')
        verdicts, statuses = hold_details(d / 'hold.raw.txt')
        ticks = tick_details(d / 'ticks.csv')
        gates = line(d / 'gates.txt', 'TICK_AGENT_MATCHED=')
        if gates == 'unavailable':
            gates = 'agent-gates=not recorded in source artifact'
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
        yield (f'{d.name} | gate={gate} | flag={flag} | runtime-flag={runtime_flag} | '
               f'listener={listener} | {gates} | {verdicts} | {statuses} | {ticks} | {marker} | '
               f'{action} | {analysis} | {resource} | {gc}')


def main():
    lines = list(summarize(Path(sys.argv[1])))
    if len(sys.argv) > 2:
        write_summary(sys.argv[2], lines)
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
