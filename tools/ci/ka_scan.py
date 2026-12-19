#!/usr/bin/env python3
"""Count keep_alive frames in a loopback pcap (stdlib only).

Usage: ka_scan.py capture.pcap

1.16/1.16.5 (protocol 754): clientbound keep_alive id = 0x20, serverbound
echo = 0x10 (minecraft-data). Frame on the wire = varint length (9) + varint
id + long keepAliveId, and vanilla's keepAliveID is Util.getMillis() (epoch
ms, so the long starts 00 00 01). KA_RX lines in bots.log confirm the id
format on the client. The 5-byte pattern 09 20 00 00 01 cannot occur by
chance in ~30 MB of capture.

Prints:
  clientbound keep_alive frames: N
  serverbound keep_alive echoes: M
  sample <hex>   (up to 6 frames)
"""
import struct
import sys


def main():
    if len(sys.argv) != 2:
        print("usage: ka_scan.py capture.pcap", file=sys.stderr)
        return 2
    try:
        data = open(sys.argv[1], "rb").read()
    except OSError as e:
        print("pcap missing:", e)
        return 0
    if data[:4] == b"\xd4\xc3\xb2\xa1":
        endian, off = "<", 24
    elif data[:4] == b"\xa1\xb2\xc3\xd4":
        endian, off = ">", 24
    else:
        print("unknown pcap magic", data[:4].hex())
        return 0
    cb = sb = 0
    samples = []
    while off + 16 <= len(data):
        _, _, incl, _ = struct.unpack(endian + "IIII", data[off:off + 16])
        off += 16
        pkt = data[off:off + incl]
        off += incl
        if len(pkt) < 34 or pkt[12:14] != b"\x08\x00":
            continue
        ihl = (pkt[14] & 0xF) * 4
        if pkt[23] != 6:  # TCP
            continue
        t = 14 + ihl
        if t + 13 >= len(pkt):
            continue
        doff = (pkt[t + 12] >> 4) * 4
        payload = pkt[t + doff:]
        # the pattern is 5 bytes and a sample reads 9; a bare keep_alive
        # segment is exactly 10 bytes (09 20 + 8-byte long), so a -12 window
        # would skip it entirely (caught by the synthetic-pcap test)
        for i in range(max(0, len(payload) - 8)):
            if payload[i] == 0x09 and payload[i + 1] == 0x20 and payload[i + 2:i + 5] == b"\x00\x00\x01":
                cb += 1
                if len(samples) < 6:
                    samples.append(payload[i:i + 9].hex())
                break
            if payload[i] == 0x09 and payload[i + 1] == 0x10 and payload[i + 2:i + 5] == b"\x00\x00\x01":
                sb += 1
                break
    print("clientbound keep_alive frames:", cb)
    print("serverbound keep_alive echoes:", sb)
    for s in samples:
        print("sample", s)
    return 0


if __name__ == "__main__":
    sys.exit(main())
