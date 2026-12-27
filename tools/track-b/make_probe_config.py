#!/usr/bin/env python3
"""Extract an FML2 server advertisement from a private login transcript.

The resulting JSON is also private. It contains no client response or player
identity. Input and output must be supplied locally; this tool does not start a
server, connect to a client, publish data or run a compatibility test.
"""
import argparse
import json
import os
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MAX_FILE = 8 * 1024 * 1024
MAX_FIELD = 1024
MAX_ENTRIES = 4096

class Reader:
    def __init__(self, data):
        self.data = data
        self.pos = 0

    def integer(self):
        value = 0
        for offset in range(5):
            if self.pos >= len(self.data): raise ValueError('truncated VarInt')
            b = self.data[self.pos]
            self.pos += 1
            if offset == 4 and b & 0xf0: raise ValueError('invalid VarInt')
            value |= (b & 127) << (offset * 7)
            if not b & 128: return value
        raise ValueError('VarInt too long')

    def text(self):
        n = self.integer()
        if n > MAX_FIELD or n > len(self.data) - self.pos: raise ValueError('invalid text length')
        result = self.data[self.pos:self.pos + n].decode('utf-8')
        self.pos += n
        return result

    def count(self):
        n = self.integer()
        if n > MAX_ENTRIES: raise ValueError('too many entries')
        return n

    def done(self):
        return self.pos == len(self.data)

def server_advertisement(raw):
    r = Reader(raw)
    if r.text() != 'fml:handshake': return None
    inner_len = r.integer()
    if inner_len != len(r.data) - r.pos: raise ValueError('invalid wrapper length')
    if r.integer() != 1: return None
    mods = [r.text() for _ in range(r.count())]
    channels = {}
    for _ in range(r.count()):
        name, marker = r.text(), r.text()
        if name in channels: raise ValueError('duplicate channel')
        channels[name] = marker
    registries = [r.text() for _ in range(r.count())]
    if not r.done(): raise ValueError('trailing mod-list bytes')
    return {'mods': mods, 'channels': channels, 'registries': registries,
            'required_client_mods': [], 'required_client_channels': {}}

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--transcript', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True, help='new private file outside the repository')
    args = parser.parse_args()
    # Resolve the parent to reject links into the repository, but never resolve
    # the final component: O_EXCL/O_NOFOLLOW must see an existing symlink.
    output = args.output.parent.resolve() / args.output.name
    if output == ROOT or ROOT in output.parents:
        parser.error('output must be outside the repository')
    with args.transcript.open('rb') as source: data = source.read(MAX_FILE + 1)
    if len(data) > MAX_FILE: raise SystemExit('transcript too large')
    exchanges = json.loads(data)
    if not isinstance(exchanges, list) or len(exchanges) > MAX_ENTRIES:
        raise SystemExit('invalid transcript')
    matches = []
    for entry in exchanges:
        if not isinstance(entry, dict) or entry.get('channel') != 'fml:loginwrapper': continue
        payload = entry.get('request')
        if not isinstance(payload, list) or len(payload) > 1024 * 1024: raise SystemExit('invalid request')
        try:
            found = server_advertisement(bytes(payload))
        except (ValueError, TypeError, UnicodeDecodeError) as error:
            raise SystemExit('invalid wrapper: ' + str(error)) from error
        if found is not None: matches.append(found)
    if len(matches) != 1:
        raise SystemExit('expected exactly one FML2 server mod-list request')
    flags = os.O_WRONLY | os.O_CREAT | os.O_EXCL
    if hasattr(os, 'O_NOFOLLOW'): flags |= os.O_NOFOLLOW
    fd = os.open(output, flags, 0o600)
    with os.fdopen(fd, 'w', encoding='utf-8') as sink:
        json.dump(matches[0], sink, ensure_ascii=False, indent=2)
        sink.write('\n')
    print('Private probe configuration created; required-client policy intentionally left empty.')
    print('This does not establish mod, registry or Forge compatibility.')

if __name__ == '__main__':
    main()
