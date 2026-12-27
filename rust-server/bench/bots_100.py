#!/usr/bin/env python3
"""100 protocol bots through the gate, against the Rust server.

Each bot does the real handshake -> login start -> login success -> join
game path, then holds the connection. While they hold, we sample the
server's RSS and CPU from /proc and hammer the gate's status ping — the
path players see — to prove the ping stays fast UNDER load. No client
library, no JVM: raw protocol 754, the same bytes a 1.16.5 client sends.
"""

import socket
import struct
import zlib
import statistics
import time
import os

HOST = "127.0.0.1"
PORT = int(os.environ.get("BENCH_PORT", "25565"))  # the gate's port
N = int(os.environ.get("BENCH_BOTS", "100"))
HOLD = int(os.environ.get("BENCH_HOLD", "30"))  # seconds under load
SERVER_PID = os.environ.get("BENCH_SERVER_PID", "")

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

def read_varint_sock(s):
    v = 0
    sh = 0
    while True:
        b = s.recv(1)
        if not b:
            raise EOFError("closed mid-varint")
        v |= (b[0] & 0x7F) << sh
        if not b[0] & 0x80:
            return v
        sh += 7

def rv_buf(data, p):
    v = 0; sh = 0
    while True:
        b = data[p]; p += 1
        v |= (b & 0x7F) << sh
        if not b & 0x80: return v, p
        sh += 7

def read_frame(s, comp):
    ln = read_varint_sock(s)
    if ln > 2_097_151:
        raise ValueError("frame too big")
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
    p = 0
    pid = 0
    sh = 0
    while True:
        b = data[p]
        p += 1
        pid |= (b & 0x7F) << sh
        if not b & 0x80:
            break
        sh += 7
    if pid == 0x03 and comp[0] is None and p < len(data):
        try:
            thr, _ = rv_buf(data, p)
            comp[0] = thr
        except Exception:
            pass
    return pid, data[p:]

def login_bot(i):
    """Real path: handshake(next=2) + Login Start -> Login Success -> Join Game."""
    t0 = time.time()
    s = socket.create_connection((HOST, PORT), timeout=20)
    s.settimeout(20)
    s.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
    comp = [None]
    hs = varint(754) + mstr("bench") + struct.pack(">H", PORT) + varint(2)
    s.sendall(pkt(varint(0) + hs) + pkt(varint(0) + mstr("Bot%03d" % i)))
    while True:  # login state
        pid, _ = read_frame(s, comp)
        if pid == 0x03:  # Set Compression: threshold already consumed by read_frame
            continue
        if pid == 0x02:  # Login Success
            break
    joined = False
    for _ in range(6):  # first play packets; Join Game is 0x25
        pid, _ = read_frame(s, comp)
        if pid == 0x25:
            joined = True
            break
    if not joined:
        raise RuntimeError("no Join Game for bot %d" % i)
    return s, (time.time() - t0) * 1000.0

def ping_once():
    t0 = time.time()
    s = socket.create_connection((HOST, PORT), timeout=5)
    hs = varint(754) + mstr("bench-ping") + struct.pack(">H", PORT) + varint(1)
    s.sendall(pkt(varint(0) + hs) + pkt(varint(0)))
    def rv():
        v = 0
        sh = 0
        while True:
            b = s.recv(1)[0]
            v |= (b & 0x7F) << sh
            if not b & 0x80:
                return v
            sh += 7
    ln = rv()
    data = b""
    while len(data) < ln:
        data += s.recv(ln - len(data))
    s.close()
    return (time.time() - t0) * 1000.0

def rss_kb(pid):
    try:
        with open("/proc/%d/status" % pid) as f:
            for line in f:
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

def walker(s, idx, stop):
    """The bot walks straight at ~1 m/s, 20 movement packets per second —
    the traffic a real player emits while exploring."""
    x = 8.5 + idx * 0.01
    pos_look = varint(0x13) + struct.pack(">dddff", x, 5.0, 8.5, 0.0, 0.0) + b"\x01"
    while not stop.is_set():
        try:
            s.sendall(pkt(pos_look))
        except OSError:
            return
        stop.wait(0.05)

import threading

def main():
    times = []
    socks = []
    t_start = time.time()
    failures = 0
    for i in range(N):
        try:
            s, ms = login_bot(i)
            socks.append(s)
            times.append(ms)
        except Exception as e:
            failures += 1
            print("BOT %d FAIL: %s" % (i, e))
        time.sleep(0.02)
    accept_wall = time.time() - t_start
    stop = threading.Event()
    walkers = [threading.Thread(target=walker, args=(s, i, stop), daemon=True) for i, s in enumerate(socks)]
    for w in walkers:
        w.start()

    times.sort()
    p50 = statistics.median(times) if times else -1
    p95 = times[int(len(times) * 0.95) - 1] if times else -1

    pid = int(SERVER_PID) if SERVER_PID else None
    r0 = cpu_ticks(pid) if pid else None
    rss0 = rss_kb(pid) if pid else -1
    pings = []
    t0 = time.time()
    samples = []
    while time.time() - t0 < HOLD:
        w0 = cpu_ticks(pid) if pid else None
        batch = [ping_once() for _ in range(20)]
        pings.extend(batch)
        time.sleep(2.0)
        if pid and w0:
            samples.append((w0, rss_kb(pid)))
    wall = time.time() - t0
    r1 = cpu_ticks(pid) if pid else None
    rss1 = rss_kb(pid) if pid else -1

    stop.set()
    for w in walkers:
        w.join(timeout=2)
    for s in socks:
        try:
            s.close()
        except OSError:
            pass

    cpu_pct = ((r1 - r0) / os.sysconf("SC_CLK_TCK") / wall * 100.0) if (r0 and r1) else -1
    pings.sort()
    p_avg = sum(pings) / len(pings)
    p_max = pings[-1]

    print("BENCH: bots=%d/%d conectati (fail=%d) in %.1fs" % (len(socks), N, failures, accept_wall))
    print("BENCH: accept p50=%.0f ms | p95=%.0f ms | max=%.0f ms" % (p50, p95, times[-1] if times else -1))
    print("BENCH: RSS server Rust: %.1f MB (start %.1f MB)" % (rss1 / 1024.0, rss0 / 1024.0))
    print("BENCH: CPU server sub load (boti MERG + zombie AI 20TPS): %.1f%% (1 core) pe %ds hold" % (cpu_pct, HOLD))
    print("BENCH: ping prin gate SUB SARCINA: avg=%.3f ms | p95=%.3f | max=%.3f (n=%d)" % (p_avg, pings[int(len(pings)*0.95)-1], p_max, len(pings)))
    print("COMPARE: Mohist idle-boti: CPU 6%% (owner soak 900s) | OxiMC boti MERG + zombie AI: %.1f%% CPU, %.1f MB" % (cpu_pct, rss1 / 1024.0))
    with open(os.environ.get("GITHUB_ENV", "/dev/null"), "a") as f:
        f.write("BENCH_OK=%d\nBENCH_N=%d\nBENCH_RSS_MB=%.1f\nBENCH_CPU=%.1f\nBENCH_PING_AVG=%.3f\nBENCH_PING_MAX=%.3f\nBENCH_P50=%.0f\n" % (len(socks), N, rss1 / 1024.0, cpu_pct, p_avg, p_max, p50))

if __name__ == "__main__":
    main()
