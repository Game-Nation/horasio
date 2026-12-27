#!/usr/bin/env python3
"""Look up an explicitly recorded port; absence is not proof of no port."""
import argparse
import json
from pathlib import Path

parser = argparse.ArgumentParser()
parser.add_argument('action', choices=['where', 'what', 'list'])
parser.add_argument('query', nargs='?', default='')
args = parser.parse_args()
entries = json.loads((Path(__file__).with_name('port_ledger.json')).read_text())['entries']
if args.action == 'list':
    found = entries
elif not args.query:
    parser.error('where and what require a query')
else:
    fields = ('method',) if args.action == 'where' else ('rust_port', 'java_hook', 'oracle', 'rust_probe')
    found = [entry for entry in entries if any(args.query.lower() in entry.get(field, '').lower() for field in fields)]
if not found:
    print('No recorded match. Ledger is incomplete; inspect before concluding no port exists.')
    raise SystemExit(1)
print(json.dumps(found, indent=2, ensure_ascii=False))
