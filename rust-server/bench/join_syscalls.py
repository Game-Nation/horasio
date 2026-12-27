#!/usr/bin/env python3
"""Batched writer, measured on the wire of /proc: how many write syscalls
does one full login->world-ready take? Per-packet flush = ~100 syscalls
(one per frame); the Valence-style coalescing should collapse the spawn
burst into a handful.
"""
import os
import socket
import struct
import zlib
import time

HOST = "127.0.0.1"
PORT = int(os.environ.get("BENCH_PORT", "25565"))
PID = int(os.environ["BENCH_SERVER_PID"]) if os.environ.get("BENCH_SERVER_PID") else None

def varint(v):
    out = b""
    while True:
        b = v & 0x7F; v >>= 7
        if v: out += bytes([b | 0x80])
        else: out += bytes([b]); break
    return out

def pkt(body): return varint(len(body)) + body
def mstr(x):
    b = x.encode(); return varint(len(b)) + b

def rv_sock(s):
    v = 0; sh = 0
    while True:
        b = s.recv(1)
        if not b: raise EOFError
        v |= (b[0] & 0x7F) << sh
        if not b[0] & 0x80: return v
        sh += 7

def rv_buf(data, p):
    v = 0; sh = 0
    while True:
        b = data[p]; p += 1
        v |= (b & 0x7F) << sh
        if not b & 0x80: return v, p
        sh += 7

def read_frame(s, comp):
    ln = rv_sock(s)
    data = b""
    while len(data) < ln:
        c = s.recv(min(65536, ln - len(data)))
        if not c: raise EOFError
        data += c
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

def syscw(pid):
    try:
        for line in open("/proc/%d/io" % pid):
            if line.startswith("syscw"):
                return int(line.split()[1])
    except OSError:
        return -1

def main():
    s = socket.create_connection((HOST, PORT), timeout=20)
    s.settimeout(20)
    comp = [None]
    hs = varint(754) + mstr("sysc") + struct.pack(">H", PORT) + varint(2)
    s.sendall(pkt(varint(0) + hs) + pkt(varint(0) + mstr("SyscProbe")))
    w0 = syscw(PID)
    while True:
        pid, _ = read_frame(s, comp)
        if pid == 0x25:
            break
    w1 = syscw(PID)
    packets = 0
    while True:
        pid, _ = read_frame(s, comp)
        if pid == 0x21:
            packets += 1
        if pid == 0x02:  # zombie = end of spawn burst
            break
    w2 = syscw(PID)
    d_login = w1 - w0
    d_spawn = w2 - w1
    print("SYSCALLS: login->JoinGame: %d write-syscalls | spawn burst (%d chunks + lumini + zombie): %d write-syscalls" % (d_login, packets, d_spawn))
    print("SYSCALLS: per-packet flush ar fi fost ~%d; batching Valence-style: %d -> de %.0fx mai putine syscalls" % (
        packets + 6, d_spawn, float(packets + 6) / max(1, d_spawn)))
    with open(os.environ.get("GITHUB_ENV", "/dev/null"), "a") as f:
        f.write("SYSCW_SPAWN=%d\n" % d_spawn)

if __name__ == "__main__":
    main()
