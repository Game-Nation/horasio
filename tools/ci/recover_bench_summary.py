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
RUNNER_HINT = re.compile(
    r'(INVALID|BOOT|Done|procesul a murit|NU A BOOTAT|cauza:|tip:|coada:|'
    r'JVM_FLAG|NETWORK:|GC:|FAILED|ERROR|EXCEPTION)', re.IGNORECASE)
SERVER_HINT = re.compile(
    r'(Exception|Error|Caused by|Done \(|failed|fatal|crash|unable|bind|'
    r'address already in use|mixin.*(fail|error)|Failed to)', re.IGNORECASE)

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


def matrix_gate_checks(directory, require_flag=False):
    """Report the same artifact-level checks as the G1 matrix gate."""
    checks = []
    analysis = directory / 'analysis.txt'
    analysis_text = analysis.read_text(errors='replace') if analysis.is_file() else ''
    checks.append((
        'analysis',
        bool(re.search(r'(?m)^SAMPLED FULL POPULATION', analysis_text)),
        'SAMPLED FULL POPULATION line',
    ))

    runner = directory / 'runner.log'
    runner_text = runner.read_text(errors='replace') if runner.is_file() else ''
    checks.append((
        'loopback',
        'NETWORK: Minecraft listener verified as loopback-only' in runner_text,
        'loopback-only listener receipt',
    ))

    receipt = directory / 'receipt.txt'
    receipt_text = receipt.read_text(errors='replace') if receipt.is_file() else ''
    checks.append((
        'cpu-rss',
        bool(re.search(r'(?m)^[ \t]*consum: CPU ', receipt_text)),
        'consum: CPU receipt line',
    ))

    if require_flag:
        flags = directory / 'flags-check.txt'
        flags_text = flags.read_text(errors='replace') if flags.is_file() else ''
        checks.append((
            'flag',
            bool(re.search(r'(?m)^VALID FLAG:', flags_text)),
            'VALID FLAG attribution line',
        ))

    gc_path = directory / 'gc-summary.json'
    gc_detail = 'missing gc-summary.json'
    gc_valid = False
    if gc_path.is_file():
        try:
            gc_data = json.loads(gc_path.read_text(encoding='utf-8'))
            pauses = gc_data.get('pauses')
            max_ms = gc_data.get('max_ms')
            gc_valid = isinstance(pauses, int) and isinstance(max_ms, (int, float))
            gc_detail = (
                f'pauses={pauses!r} ({type(pauses).__name__}), '
                f'max_ms={max_ms!r} ({type(max_ms).__name__})'
            )
        except (ValueError, OSError, AttributeError) as exc:
            gc_detail = f'{exc.__class__.__name__}: invalid gc-summary.json'
    checks.append(('gc', gc_valid, gc_detail))

    rendered = '; '.join(
        f'{name}={"PASS" if ok else "FAIL"} ({detail})'
        for name, ok, detail in checks
    )
    failed = [name for name, ok, _ in checks if not ok]
    status = 'PASS' if not failed else 'FAIL:' + ','.join(failed)
    return status, rendered


def diagnostic_excerpt(path, pattern, limit=8, char_limit=220):
    path = Path(path)
    if not path.is_file():
        return 'missing'
    try:
        matches = []
        for text in path.read_text(errors='replace').splitlines():
            text = text.strip()
            if pattern.search(text):
                matches.append(text[:char_limit])
                if len(matches) >= limit:
                    break
        return ' | '.join(matches) if matches else 'no matching diagnostics'
    except OSError as exc:
        return f'unreadable ({exc.__class__.__name__})'


def summarize(root, require_flag=False, kind=''):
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
        runtime_flag_prefix = (
            'size_t G1HeapRegionSize' if kind.startswith('g1-region-')
            else 'bool ParallelRefProcEnabled'
        )
        runtime_flag = line(d / 'jvm-flag.txt', runtime_flag_prefix)
        if runtime_flag == 'unavailable':
            runtime_flag = line(d / 'jvm-flag.txt', 'INVALID:')
        listener = line(d / 'runner.log', 'NETWORK: Minecraft listener')
        if listener == 'unavailable':
            listener = line(d / 'runner.log', 'INVALID: expected only IPv4 loopback')
        if listener == 'unavailable':
            listener = line(d / 'runner.log', 'INVALID: expected only 127.0.0.1:25565')
        verdicts, statuses = hold_details(d / 'hold.raw.txt')
        ticks = tick_details(d / 'ticks.csv')
        gates_path = d / 'gates.txt'
        if gates_path.is_file():
            gates = ';'.join(
                text.strip() for text in gates_path.read_text(errors='replace').splitlines()
                if text.strip()
            ) or 'empty gates.txt'
        else:
            gates = 'agent-gates=not recorded in source artifact'
        analysis_path = d / 'analysis.txt'
        if analysis_path.is_file():
            markers = [
                text.strip() for text in analysis_path.read_text(errors='replace').splitlines()
                if text.startswith(('SAMPLED FULL POPULATION', 'VALID ', 'INVALID:'))
            ]
            analysis_markers = '; '.join(markers) if markers else 'no recognized analysis markers'
        else:
            analysis_markers = 'analysis.txt missing'
        matrix_status, matrix_checks = matrix_gate_checks(d, require_flag=require_flag)
        runner_hints = diagnostic_excerpt(d / 'runner.log', RUNNER_HINT)
        server_hints = diagnostic_excerpt(d / 'stdout.log', SERVER_HINT, limit=5)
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
        yield (f'kind={kind or "unspecified"} {d.name} | gate={gate} | matrix-checks={matrix_status} '
               f'[{matrix_checks}] | flag={flag} | runtime-flag={runtime_flag} | '
               f'listener={listener} | {gates} | {verdicts} | {statuses} | {ticks} | {marker} | '
               f'{action} | analysis-markers={analysis_markers} | {analysis} | {resource} | {gc} | '
               f'runner-hints={runner_hints} | server-startup-hints={server_hints}')


def main():
    kind = sys.argv[3] if len(sys.argv) > 3 else ''
    require_flag = kind.startswith(('g1-refproc-', 'g1-region-'))
    lines = list(summarize(Path(sys.argv[1]), require_flag=require_flag, kind=kind))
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
