#!/usr/bin/env python3
"""Pack the decisive hold lines into at most 9 GitHub notices (~1400 chars each).

Artifacts and raw job logs are not downloadable from the sandbox, but check-run
annotations are readable through the REST API. GitHub shows about ten annotations
per step, so the decisive lines are packed rather than printed one per line.
Usage: readout_annotations.py FILE [FILE ...]
"""
import re
import sys
from pathlib import Path

KEY = re.compile(r'^(VERDICT|HOLD_STATUS|HOLD_ERR|RUNG|RUNG-STOP|BOT_AFFINITY|  (boți|consum|ceruți|shard|benchmark fixture|INVALID|AVERTISMENT))', re.M)
MAX_NOTICES, CHUNK = 9, 1900


def server_thread_block(text):
    """Return the Server thread stack (top frames) from a jcmd Thread.print dump."""
    out, grab = [], False
    for ln in text:
        if ln.startswith('"Server thread"'):
            grab, n = True, 0
            out.append(ln.strip()[:160])
            continue
        if grab:
            if ln.strip() == '':
                grab = False
                continue
            n += 1
            if n <= 10:
                out.append(ln.strip()[:160])
    return out


def lines_from(path):
    p = Path(path)
    if not p.is_file():
        return [f'MISSING {path}']
    text = p.read_text(encoding='utf-8', errors='replace').splitlines()
    if p.name.startswith('stall-'):
        return [f'[{p.name} SERVER] {x}' for x in server_thread_block(text)] or [f'[{p.name}] no Server thread block']
    picked = [ln for ln in text if KEY.search(ln)]
    tail = text[-8:]
    return [f'[{p.name}] {ln.strip()[:300]}' for ln in picked[-40:]] + [f'[{p.name} tail] {ln.strip()[:200]}' for ln in tail]


def esc(s):
    return s.replace('%', '%25').replace('\r', '%0D').replace('\n', '%0A')


def main(files):
    items = []
    for f in files:
        items += lines_from(f)
    blob = ' || '.join(items)
    chunks = [blob[i:i + CHUNK] for i in range(0, len(blob), CHUNK)] or ['(no lines)']
    for i, c in enumerate(chunks[:MAX_NOTICES], 1):
        print(f'::notice title=readout {i}/{min(len(chunks), MAX_NOTICES)}::{esc(c)}')
    if len(chunks) > MAX_NOTICES:
        print(f'::notice title=readout truncated::{len(chunks) - MAX_NOTICES} chunks omitted')


if __name__ == '__main__':
    main(sys.argv[1:])
