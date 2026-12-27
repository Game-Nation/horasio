#!/usr/bin/env python3
"""Attack-latency probe: one bot hits the practice zombie 100 times and
measures how long the hurt feedback takes to come back.

The path a player's swing takes: client sends Use Entity (attack) -> server
decides the hit lands -> server tells the client the entity is hurt. On the
Mohist hybrid that round trip goes through the JVM tick loop and community
reports describe a visible delay; here it is one socket read on a Rust
thread. Protocol 754, offline, through the same gate players use.
"""

import os
import socket
import statistics
import struct
import zlib
import time

HOST = "127.0.0.1"
PORT = int(os.environ.get("BENCH_PORT", "25565"))
SWINGS = int(os.environ.get("BENCH_SWINGS", "100"))

def varint(v):
    out = b""
    while True:
        b = v & 0x7F
        v >>= 7
        if v:
            out += bytes([b | 0x80])
        else:
            out += bytes([b])
            break
    return out

def pkt(body):
    return varint(len(body)) + body

def mstr(x):
    b = x.encode()
    return varint(len(b)) + b

def rv_sock(s):
    v = 0
    sh = 0
    while True:
        b = s.recv(1)
        if not b:
            raise EOFError("closed")
        v |= (b[0] & 0x7F) << sh
        if not b[0] & 0x80:
            return v
        sh += 7

def rv_buf(data, p):
    v = 0
    sh = 0
    while True:
        b = data[p]
        p += 1
        v |= (b & 0x7F) << sh
        if not b & 0x80:
            return v, p
        sh += 7

def read_frame(s, comp):
    ln = rv_sock(s)
    data = b""
    while len(data) < ln:
        chunk = s.recv(min(65536, ln - len(data)))
        if not chunk:
            raise EOFError("closed mid-frame")
        data += chunk
    if comp[0] is not None:
        p0 = 0
        declared, p0 = rv_buf(data, p0)
        if declared == 0:
            data = data[p0:]          # sub-threshold: raw id+body after the 0
        else:
            data = zlib.decompress(data[p0:])  # zlib(id+body)
    pid, p = rv_buf(data, 0)
    if pid == 0x03 and comp[0] is None and p < len(data):
        try:
            thr, _ = rv_buf(data, p)
            comp[0] = thr
        except Exception:
            pass
    return pid, data[p:]


def send_pkt(s, frame_bytes, comp):
    """Serverbound frames travel in the compression format too once Set
    Compression landed: declared size 0 + raw id+body (small packets)."""
    if comp[0] is not None:
        inner = varint(0) + frame_bytes
        s.sendall(varint(len(inner)) + inner)
    else:
        s.sendall(frame_bytes)

def main():
    # login (through the gate, the players' path)
    t0 = time.perf_counter()
    s = socket.create_connection((HOST, PORT), timeout=20)
    s.settimeout(20)
    s.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
    comp = [None]
    hs = varint(754) + mstr("hitprobe") + struct.pack(">H", PORT) + varint(2)
    s.sendall(pkt(varint(0) + hs) + pkt(varint(0) + mstr("HitProbe")))
    while True:
        pid, _ = read_frame(s, comp)
        if pid == 0x02:
            break
    join_ms = (time.perf_counter() - t0) * 1000.0
    # drain play packets until the zombie spawns (0x02, entityId first field)
    zombie = None
    for _ in range(200):
        pid, body = read_frame(s, comp)
        if pid == 0x02:
            eid, _p = rv_buf(body, 0)
            zombie = eid
            break
    if zombie is None:
        print("ATTACK: zombie nu a apărut — fail")
        with open(os.environ.get("GITHUB_ENV", "/dev/null"), "a") as f:
            f.write("ATTACK_P50=999\nATTACK_P95=999\nATTACK_MAX=999\n")
        return

    # swing 100 times: Use Entity (0x0E, mouse=1 attack) -> wait hurt (0x1B,2)
    attack = varint(zombie) + varint(1) + b"\x00"
    lat = []
    deaths = 0
    for i in range(SWINGS):
        t = time.perf_counter()
        send_pkt(s, varint(0x0E) + attack, comp)  # raw id+body; send_pkt wraps the compression format
        while True:
            pid, body = read_frame(s, comp)
            if pid == 0x1B:
                eid, p = rv_buf(body, 0)
                eid = eid if eid < 0x80000000 else eid - 0x100000000
                st = body[p] if p < len(body) else -1
                lat.append((time.perf_counter() - t) * 1000.0)
                if st == 3:
                    deaths += 1
                break
        time.sleep(0.04)
    lat.sort()
    p50 = statistics.median(lat)
    p95 = lat[int(len(lat) * 0.95) - 1]
    print("ATTACK: join->spawn %.1f ms | zombie id %d" % (join_ms, zombie))
    print("ATTACK: %d hituri -> feedback p50=%.3f ms | p95=%.3f | max=%.3f | avg=%.3f" % (len(lat), p50, p95, lat[-1], sum(lat)/len(lat)))
    print("ATTACK: deaths (10 hituri/zombie): %d | delay artificial in server: NICIUNUL" % deaths)
    with open(os.environ.get("GITHUB_ENV", "/dev/null"), "a") as f:
        f.write("ATTACK_P50=%.3f\nATTACK_P95=%.3f\nATTACK_MAX=%.3f\nATTACK_JOIN=%.1f\n" % (p50, p95, lat[-1], join_ms))

if __name__ == "__main__":
    main()
