#!/usr/bin/env python3
"""Print a text file as GitHub notice annotations in fixed-size chunks.

Usage: annotate_chunks.py TITLE FILE CHUNK_CHARS MAX_CHUNKS
Each chunk becomes one ::notice with a numbered title. Readable through the
check-runs annotations API, which the sandbox can call (log download cannot).
"""
import sys

title, path, size, cap = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
text = open(path, encoding="utf-8", errors="replace").read()
chunks = [text[i:i + size] for i in range(0, len(text), size)] or [""]
if len(chunks) > cap:
    print(f"::warning title={title}::{len(chunks)} chunks, printing first {cap}")
    chunks = chunks[:cap]
for n, c in enumerate(chunks, 1):
    # escape for the annotation protocol
    body = c.replace("%", "%25").replace("\r", "%0D").replace("\n", "%0A")
    print(f"::notice title={title} {n}/{len(chunks)}::{body}")
