"""Conservative selection of independent parity harnesses for changed files."""

PATTERNS = {
    'words': ('native/kernels/packet_zlib/', 'experiments/rustchunk/',
              'tools/parity/PacketWordsOracle.java', 'tools/parity/packet_words.py'),
    'varint': ('native/kernels/net_stage/', 'tools/parity/VarIntOracle.java',
               'tools/parity/varint.py', 'tools/parity/VarIntReadOracle.java',
               'tools/parity/varint_read.py'),
    'rustnet': ('native/kernels/packet_zlib/', 'experiments/rustnet/'),
    'forge_modlist': ('experiments/track-b/', 'tools/track-b/apply_overlay.py',
                      'tools/parity/ForgeModListOracle.java', 'tools/parity/forge_modlist.py',
                      'tools/parity/ForgeWrapperOracle.java', 'tools/parity/forge_wrapper.py',
                      'tools/parity/ForgeReplyOracle.java', 'tools/parity/forge_reply.py'),
}


def select_harnesses(paths):
    selected = set()
    for path in filter(None, paths):
        matched = False
        for name, prefixes in PATTERNS.items():
            if any(path.startswith(prefix) for prefix in prefixes):
                selected.add(name)
                matched = True
        if not matched and not (path.endswith(('.md', '.markdown')) or path.startswith('docs/')):
            selected.update(PATTERNS)
    return selected
