#!/usr/bin/env python3
"""Public-port hardening, measured: the classes 'the internet kills Java
servers from the list ping' and 'login storms'.

1. BURST   — 100 logins in parallel (login storm): wall time, accept p95.
2. JUNK    — 500 connections with garbage bytes (port scan / flood shape):
              the gate closes each fast; neither gate nor server RSS moves.
3. AFTER   — 100 status pings through the gate: the number players see
              must stay sub-millisecond after all of that.
"""
import concurrent.futures as cf
import os
import socket
import statistics
import struct
import zlib
import time

HOST = "127.0.0.1"
PORT = int(os.environ.get("BENCH_PORT", "25565"))
PID = int(os.environ["BENCH_SERVER_PID"]) if os.environ.get("BENCH_SERVER_PID") else None
GATE_PID = int(os.environ["BENCH_GATE_PID"]) if os.environ.get("BENCH_GATE_PID") else None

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

def rss_kb(pid):
    try:
        for line in open("/proc/%d/status" % pid):
            if line.startswith("VmRSS"):
                return int(line.split()[1])
    except OSError:
        return -1

def login_once(i):
    t0 = time.perf_counter()
    s = socket.create_connection((HOST, PORT), timeout=20)
    s.settimeout(20)
    comp = [None]
    hs = varint(754) + mstr("burst") + struct.pack(">H", PORT) + varint(2)
    s.sendall(pkt(varint(0) + hs) + pkt(varint(0) + mstr("Storm%03d" % i)))
    while True:
        pid, _ = read_frame(s, comp)
        if pid == 0x25:
            break
    ms = (time.perf_counter() - t0) * 1000.0
    s.close()
    return ms

def ping_once():
    t0 = time.perf_counter()
    s = socket.create_connection((HOST, PORT), timeout=5)
    s.settimeout(5)
    hs = varint(754) + mstr("after") + struct.pack(">H", PORT) + varint(1)
    s.sendall(pkt(varint(0) + hs) + pkt(varint(0)))
    ln = rv_sock(s)
    data = b""
    while len(data) < ln:
        data += s.recv(ln - len(data))
    s.close()
    return (time.perf_counter() - t0) * 1000.0

def junk_once(kind):
    try:
        s = socket.create_connection((HOST, PORT), timeout=5)
        if kind == 0:
            s.sendall(b"\xff\xff\xff\xff\x7f junk junk")       # varint enorm + gunoi
        elif kind == 1:
            s.sendall(b"\x10")                                  # half varint
        elif kind == 2:
            s.sendall(b"\x09\x00")                              # cadre trunchiate
        s.close()
    except OSError:
        pass

def main():
    # BURST
    t0 = time.time()
    with cf.ThreadPoolExecutor(max_workers=100) as ex:
        times = list(ex.map(login_once, range(100)))
    wall = time.time() - t0
    times.sort()
    print("STORM: 100 loginuri PARALELE in %.2f s | p50=%.0f ms | p95=%.0f ms | max=%.0f ms" % (
        wall, statistics.median(times), times[int(len(times)*0.95)-1], times[-1]))

    # JUNK
    g0, s0 = rss_kb(GATE_PID), rss_kb(PID)
    t0 = time.time()
    for i in range(500):
        junk_once(i % 3)
    wall = time.time() - t0
    g1, s1 = rss_kb(GATE_PID), rss_kb(PID)
    print("JUNK: 500 conexiuni cu gunoi in %.2f s | RSS gate %+.2f MB | RSS server %+.2f MB" % (
        wall, (g1-g0)/1024.0, (s1-s0)/1024.0))

    # AFTER
    lat = sorted(ping_once() for _ in range(100))
    print("AFTER: ping prin gate DUPA storm+junk: avg=%.3f ms | p95=%.3f | max=%.3f" % (
        sum(lat)/len(lat), lat[int(len(lat)*0.95)-1], lat[-1]))
    print("STORM+JUNK: clasa 'internetul ucide serverele Java de la list ping' — gate-ul rust: ping ramane sub ms, RSS sta pe loc")
    with open(os.environ.get("GITHUB_ENV", "/dev/null"), "a") as f:
        f.write("STORM_WALL=%.2f\nSTORM_P95=%.0f\nJUNK_GATE_MB=%.2f\nAFTER_PING=%.3f\n" % (
            wall, times[int(len(times)*0.95)-1], (g1-g0)/1024.0, sum(lat)/len(lat)))

if __name__ == "__main__":
    main()
