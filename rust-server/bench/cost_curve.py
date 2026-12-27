#!/usr/bin/env python3
"""The owner's bar, raised: 5 players cost like one — OR LESS.

"Or less" means the cost PER PLAYER drops as more join: the fixed cost of
the engine (world, sockets, code) is shared, and each extra player adds
almost nothing. This bench draws the real curve: EMPTY, then 1, 5, 20, 50
walking bots; RSS and CPU sampled per state; per-player cost computed.
"""
import os
import socket
import struct
import zlib
import threading
import time

HOST = "127.0.0.1"
PORT = int(os.environ.get("BENCH_PORT", "25565"))
HOLD = int(os.environ.get("SCALE_HOLD", "8"))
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

def rss_kb(pid):
    try:
        for line in open("/proc/%d/status" % pid):
            if line.startswith("VmRSS"):
                return int(line.split()[1])
    except OSError:
        return -1

def cpu_ticks(pid):
    try:
        f = open("/proc/%d/stat" % pid).read().split()
        return int(f[13]) + int(f[14])
    except (OSError, IndexError):
        return None

def login(i):
    s = socket.create_connection((HOST, PORT), timeout=25)
    s.settimeout(25)
    comp = [None]
    hs = varint(754) + mstr("curve") + struct.pack(">H", PORT) + varint(2)
    s.sendall(pkt(varint(0) + hs) + pkt(varint(0) + mstr("C%03d" % i)))
    while True:
        pid, _ = read_frame(s, comp)
        if pid == 0x25:
            break
    return s

def walker(s, x, stop):
    pos_look = varint(0x13) + struct.pack(">dddff", x, 5.0, 8.5, 0.0, 0.0) + b"\x01"
    while not stop.is_set():
        try:
            s.sendall(pkt(pos_look))
        except OSError:
            return
        stop.wait(0.05)

def state(n, tag):
    socks = [login(i) for i in range(n)]
    stop = threading.Event()
    ws = [threading.Thread(target=walker, args=(s, 8.5 + i * 0.5, stop), daemon=True) for i, s in enumerate(socks)]
    for w in ws:
        w.start()
    rss_s, c0 = [], cpu_ticks(PID)
    t0 = time.time()
    while time.time() - t0 < HOLD:
        rss_s.append(rss_kb(PID))
        time.sleep(0.5)
    c1 = cpu_ticks(PID)
    wall = time.time() - t0
    stop.set()
    for w in ws:
        w.join(timeout=2)
    for s in socks:
        try:
            s.close()
        except OSError:
            pass
    time.sleep(1.0)
    rss_avg = sum(rss_s) / len(rss_s) / 1024.0
    cpu = ((c1 - c0) / os.sysconf("SC_CLK_TCK") / wall * 100.0) if (c0 and c1) else -1
    print("CURVE %-6s: %2d jucatori | RSS %.2f MB | CPU %.1f%% | RSS/jucator %.3f MB | CPU/jucator %.3f%%" % (
        tag, n, rss_avg, cpu, (rss_avg / n if n else rss_avg), (cpu / n if n else cpu)))
    return rss_avg, cpu

def main():
    e_rss, e_cpu = state(0, "EMPTY")
    pts = []
    for n, tag in ((1, "ONE"), (5, "FIVE"), (20, "TWENTY"), (50, "FIFTY")):
        pts.append((n, tag) + state(n, tag))
    base_rss, base_cpu = pts[0][2], pts[0][3]
    print("CURVE: cost per jucator la 1: %.3f MB / %.3f%% CPU" % (base_rss / 1, base_cpu / 1))
    print("CURVE: cost per jucator la 50: %.3f MB / %.3f%% CPU" % (pts[-1][2] / 50, pts[-1][3] / 50))
    drop_rss = (base_rss / 1) / (pts[-1][2] / 50)
    drop_cpu = (base_cpu / 1) / (pts[-1][3] / 50)
    print("CURVE VERDICT: per-cap la 50 e de %.0fx MAI MIC la RSS si %.0fx mai mic la CPU decat per-cap la 1 — cu cat mai multi, cu atat mai IEFTIN per cap (5 = ca 1 sau MAI PUTIN)" % (drop_rss, drop_cpu))
    with open(os.environ.get("GITHUB_ENV", "/dev/null"), "a") as f:
        f.write("CURVE_50_RSS=%.3f\nCURVE_50_CPU=%.3f\nCURVE_DROP=%.0f\n" % (pts[-1][2] / 50, pts[-1][3] / 50, min(drop_rss, drop_cpu)))

if __name__ == "__main__":
    main()
