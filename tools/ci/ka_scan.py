#!/usr/bin/env python3
"""Count keep_alive frames in a loopback pcap (stdlib only).

Usage: ka_scan.py capture.pcap

1.16/1.16.5 (protocol 754): clientbound keep_alive id = 0x20, serverbound
echo = 0x10 (minecraft-data). Frame on the wire = varint length (9) + varint
id + 8-byte big-endian long keepAliveId. KA_RX lines in bots.log showed the
REAL ids: ~186603..192162 (server-relative ms or ticks - small, NOT epoch),
so the pattern is 09 20 00 00 00 00 00 (long's top 5 bytes zero for any id
under 2^24 = 4.6 h of uptime). The first scan used an epoch-ms pattern
(09 20 00 00 01) and counted 0 even on the healthy control - wrong again.

Prints:
  clientbound keep_alive frames: N
  serverbound keep_alive echoes: M
  sample <hex>   (up to 6 frames)
  last frame at <seconds since capture start>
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
    loose = 0
    recs = 0
    payloads_n = 0
    payload_bytes = 0
    first_payloads = []
    samples = []
    t0 = None
    last_cb_ts = None
    # 7-byte pattern: varint len 9, id, then the long's TOP 5 bytes zero
    # (ids under 2^24 - the KA_RX ids were ~1.9e5). An epoch-ms pattern
    # (00 00 01) counted 0 even on the healthy control.
    pat_cb = b"\x09\x20\x00\x00\x00\x00\x00"
    pat_sb = b"\x09\x10\x00\x00\x00\x00\x00"
    while off + 16 <= len(data):
        ts_sec, ts_usec, incl, _ = struct.unpack(endian + "IIII", data[off:off + 16])
        off += 16
        pkt = data[off:off + incl]
        off += incl
        recs += 1
        if t0 is None:
            t0 = ts_sec + ts_usec / 1e6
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
        if payload:
            payloads_n += 1
            payload_bytes += len(payload)
            if len(first_payloads) < 8:
                first_payloads.append(payload[:16].hex())
        loose += payload.count(b"\x09\x20")
        # a bare keep_alive segment is exactly 10 bytes (09 20 + 8-byte
        # long), so the scan window must stay at -8 (synthetic-pcap test)
        for i in range(max(0, len(payload) - 8)):
            if payload[i:i + 7] == pat_cb:
                cb += 1
                last_cb_ts = ts_sec + ts_usec / 1e6
                if len(samples) < 6:
                    samples.append(payload[i:i + 9].hex())
                break
            if payload[i:i + 7] == pat_sb:
                sb += 1
                break
    print("clientbound keep_alive frames:", cb)
    print("serverbound keep_alive echoes:", sb)
    for s in samples:
        print("sample", s)
    if last_cb_ts is not None and t0 is not None:
        print("last clientbound frame at: %.1fs since capture start" % (last_cb_ts - t0))
    # capture sanity: if records/payloads are 0 the tcpdump never saw
    # traffic and a 0 above means nothing
    print("records:", recs, "tcp payloads:", payloads_n, "payload bytes:", payload_bytes)
    print("loose 09 20 occurrences:", loose)
    for p in first_payloads:
        print("payload head", p)
    return 0


if __name__ == "__main__":
    sys.exit(main())
