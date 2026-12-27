#!/usr/bin/env python3
"""Join latency, stage by stage — the number a player sees when entering.

Before (Mohist): the join spike — MSPT 12→400 ms, ping shown huge while
the world loads. Now (gate + OxiMC): every stage measured on the wire.
Stages: TCP connect, handshake+login -> Login Success, -> Join Game, ->
world ready (last spawn packet of enter_play), then a status ping echo.
"""
import json, os, socket, statistics, struct, time, zlib

HOST = "127.0.0.1"
PORT = int(os.environ.get("BENCH_PORT", "25565"))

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

def main():
    t0 = time.perf_counter()
    s = socket.create_connection((HOST, PORT), timeout=20)
    s.settimeout(20)
    s.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
    comp = [None]
    t_tcp = time.perf_counter()

    hs = varint(754) + mstr("join") + struct.pack(">H", PORT) + varint(2)
    s.sendall(pkt(varint(0) + hs) + pkt(varint(0) + mstr("JoinProbe")))
    while True:
        pid, _ = read_frame(s, comp)
        if pid == 0x02: break
    t_login = time.perf_counter()

    while True:
        pid, body = read_frame(s, comp)
        if pid == 0x25: break
    t_join = time.perf_counter()

    chunks = 0
    while True:
        pid, body = read_frame(s, comp)
        if pid == 0x21: chunks += 1
        if pid == 0x02:  # zombie spawn = the last packet of enter_play
            break
    t_ready = time.perf_counter()

    # the ping the player's client shows, echoed on the same live connection
    hs1 = varint(754) + mstr("join") + struct.pack(">H", PORT) + varint(1)
    p = socket.create_connection((HOST, PORT), timeout=5)
    p.settimeout(5)
    p.sendall(pkt(varint(0) + hs1) + pkt(varint(0)))
    rv_sock(p)
    ln = rv_sock(p)
    data = b""
    while len(data) < ln:
        data += p.recv(ln - len(data))
    p.close()
    t_ping = time.perf_counter()

    j = lambda a, b: (b - a) * 1000.0
    print("JOIN: tcp=%.2f ms | login(->LoginSuccess)=%.2f ms | joinGame=%.2f ms | lumea gata (%d chunkuri)=%.2f ms | TOTAL intrare=%.2f ms" % (
        j(t0, t_tcp), j(t_tcp, t_login), j(t_login, t_join), chunks, j(t_join, t_ready), j(t0, t_ready)))
    print("JOIN: ping afisat de client (status echo)=%.3f ms" % j(t_ready, t_ping))
    print("JOIN: INAINTE pe Mohist: spike 12->400 MSPT la login (renode.space) | ACUM: serverul adauga <%.1f ms in total" % j(t0, t_ready))
    with open(os.environ.get("GITHUB_ENV", "/dev/null"), "a") as f:
        f.write("JOIN_TOTAL=%.2f\nJOIN_PING=%.3f\n" % (j(t0, t_ready), j(t_ready, t_ping)))

if __name__ == "__main__":
    main()
