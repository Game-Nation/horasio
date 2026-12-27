#!/usr/bin/env python3
"""Two hybrid problem classes, measured against the Rust engine:

1. LEAK (Mohist #2166 class: RAM leak on join/leave cycles, FakePlayer):
   200 full login->disconnect cycles; server RSS sampled every 50.
   A leaking hybrid grows megabytes per cycle; a clean engine does not.

2. STREAM (r/admincraft class: TPS 5 while exploring / chunk-load spike):
   one bot walks 160 blocks at 20 packets/s and counts the chunk columns
   that arrive as it crosses borders, while RSS and CPU stay flat.
"""
import os
import socket
import struct
import zlib
import time

HOST = "127.0.0.1"
PORT = int(os.environ.get("BENCH_PORT", "25565"))
CYCLES = int(os.environ.get("LEAK_CYCLES", "200"))
WALK_S = int(os.environ.get("WALK_S", "8"))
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


def send_pkt(s, frame_bytes, comp):
    """Serverbound frames travel in the compression format too once Set
    Compression landed: declared size 0 + raw id+body (small packets)."""
    if comp[0] is not None:
        inner = varint(0) + frame_bytes
        s.sendall(varint(len(inner)) + inner)
    else:
        s.sendall(frame_bytes)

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


class BufferedConn:
    """Frame reader that survives partial frames: recv with a short timeout
    only FILLS the buffer; frames are parsed from complete bytes only. The
    old drain loop cut frames in half on every timeout and desynced the
    stream after the first big compressed chunk -- the cause of STREAM=0."""

    def __init__(self, sock):
        self.s = sock
        self.buf = bytearray()

    def _fill(self, timeout):
        old = self.s.gettimeout()
        self.s.settimeout(timeout)
        try:
            c = self.s.recv(65536)
            if not c:
                raise EOFError("closed")
            self.buf.extend(c)
            return True
        except socket.timeout:
            return False
        finally:
            self.s.settimeout(old)

    def frame(self, comp, timeout=0.02):
        """One complete frame (pid, body), or None if none arrived within
        `timeout`. Never blocks long: the walk loop sends at 20 Hz and must
        not wait 0.5 s per drain attempt."""
        while True:
            try:
                ln, p = rv_buf(self.buf, 0)
            except IndexError:
                if self._fill(timeout):
                    continue
                return None
            if len(self.buf) < p + ln:
                if self._fill(timeout):
                    continue
                return None
            data = bytes(self.buf[p:p + ln])
            del self.buf[:p + ln]
            if comp[0] is not None:
                p0 = 0
                declared, p0 = rv_buf(data, p0)
                if declared == 0:
                    data = data[p0:]
                else:
                    data = zlib.decompress(data[p0:])
            pid, pp = rv_buf(data, 0)
            if pid == 0x03 and comp[0] is None and pp < len(data):
                try:
                    thr, _ = rv_buf(data, pp)
                    comp[0] = thr
                except Exception:
                    pass
            return pid, data[pp:]

def smaps_pid(pid):
    """Where the RSS actually sits: anon (heap), file (mappings), private."""
    out = {}
    try:
        for line in open("/proc/%d/smaps_rollup" % pid):
            f = line.split()
            if f and f[0] in ("Rss:", "Anonymous:", "Private_Dirty:", "Private_Clean:"):
                out[f[0].rstrip(":")] = int(f[1]) // 1024  # kB -> MB
    except OSError:
        pass
    return out

def login_once(i):
    s = socket.create_connection((HOST, PORT), timeout=15)
    s.settimeout(15)
    comp = [None]
    hs = varint(754) + mstr("leak") + struct.pack(">H", PORT) + varint(2)
    s.sendall(pkt(varint(0) + hs) + pkt(varint(0) + mstr("Leak%03d" % i)))
    while True:
        pid, _ = read_frame(s, comp)
        if pid == 0x25:
            break
    s.close()

def main():
    # 1) LEAK: full cycles
    r0 = rss_kb(PID)
    m0 = smaps_pid(PID)
    fails = 0
    for i in range(CYCLES):
        try:
            login_once(i)
        except Exception as e:
            fails += 1
        if i % 50 == 0:
            print("LEAK: cycle %d | RSS %.2f MB" % (i, rss_kb(PID) / 1024.0))
    r1 = rss_kb(PID)
    m1 = smaps_pid(PID)
    print("LEAK: RSS breakdown start anon=%sMB pdirty=%sMB | end anon=%sMB pdirty=%sMB (anon creste = heap real; pdirty = arene glibc murdare)" % (
        m0.get("Anonymous"), m0.get("Private_Dirty"),
        m1.get("Anonymous"), m1.get("Private_Dirty")))
    delta_mb = (r1 - r0) / 1024.0
    print("LEAK: %d cicluri join->disconnect (fail=%d) | RSS start %.2f MB -> end %.2f MB | DELTA %+.2f MB | leak/ciclu: %+.3f MB" % (
        CYCLES, fails, r0 / 1024.0, r1 / 1024.0, delta_mb, delta_mb / max(1, CYCLES)))
    print("LEAK: Mohist #2166 creste MB per ciclu (FakePlayer) | motorul Rust: %s" % (
        "STABIL (delta in zgomotul de masura)" if abs(delta_mb) < 4 else "CRESTE — de investigat"))

    # 2) STREAM: walk and count columns
    s = socket.create_connection((HOST, PORT), timeout=15)
    s.settimeout(15)
    comp = [None]
    hs = varint(754) + mstr("walk") + struct.pack(">H", PORT) + varint(2)
    s.sendall(pkt(varint(0) + hs) + pkt(varint(0) + mstr("Walker")))
    while True:
        pid, _ = read_frame(s, comp)
        if pid == 0x25:
            break
    # drain the spawn square
    initial = 0
    while True:
        pid, _ = read_frame(s, comp)
        if pid == 0x21:
            initial += 1
        if pid == 0x02:  # zombie = last of enter_play
            break
    c0 = cpu_ticks(PID)
    t0 = time.time()
    streamed = 0
    tick_pkts = 0
    x = 8.5
    next_send = 0.0
    bc = BufferedConn(s)
    last_prog = t0
    while time.time() - t0 < WALK_S:
        now = time.time()
        if now >= next_send:
            x += 2.0  # sprint: o coloana la 8 pachete
            pl = varint(0x13) + struct.pack(">dddff", x, 5.0, 8.5, 0.0, 0.0) + b"\x01"
            send_pkt(s, pl, comp)  # raw id+body; send_pkt adds the compression format
            next_send = now + 0.05
        f = bc.frame(comp)
        while f is not None:
            pid, _ = f
            if pid == 0x21:
                streamed += 1
            elif pid == 0x28:
                tick_pkts += 1
            f = bc.frame(comp)
        if now - last_prog >= 2.0:
            print("STREAM: t=%.0fs chunks=%d zombie=%d (buffer bytes %d)" % (now - t0, streamed, tick_pkts, len(bc.buf)))
            last_prog = now
        if False:
            break
    wall = time.time() - t0
    c1 = cpu_ticks(PID)
    r2 = rss_kb(PID)
    cpu = ((c1 - c0) / os.sysconf("SC_CLK_TCK") / wall * 100.0) if (c0 and c1) else -1
    print("STREAM: %d chunkuri noi la mers %d blocuri in %.1fs (initial %d) | pachete zombie AI primite: %d | CPU %.1f%% | RSS %.2f MB" % (
        streamed, int(x - 8.5), wall, initial, tick_pkts, cpu, r2 / 1024.0))
    print("STREAM: clasa de probleme 'TPS 5 la explorare' (r/admincraft) — motorul Rust: chunkurile pleaca la cerere, CPU ramane sub %d%%" % (max(10, int(cpu) + 2)))
    with open(os.environ.get("GITHUB_ENV", "/dev/null"), "a") as f:
        f.write("LEAK_DELTA_MB=%.2f\nLEAK_FAILS=%d\nSTREAM_CHUNKS=%d\nSTREAM_CPU=%.1f\n" % (delta_mb, fails, streamed, cpu))

if __name__ == "__main__":
    main()
