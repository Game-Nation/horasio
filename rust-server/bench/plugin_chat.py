#!/usr/bin/env python3
"""PLUGIN API (loop119): a real client joins through the gate, runs /ping and
/help against the motor's plugin host, and measures the command round trip.
Pong text proves dispatch; the latency proves the reply leaves in the same
socket write discipline as every other play packet."""
import json
import os
import socket
import sys
import time
import zlib

HOST = "127.0.0.1"
PORT = int(os.environ.get("BENCH_PORT", "25565"))
USER = "PluginBot"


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


def mstr(x):
    b = x.encode()
    return varint(len(b)) + b


def rv_buf(data, p):
    v = 0
    sh = 0
    while True:
        b = data[p]
        p += 1
        v |= (b & 0x7F) << sh
        if not b & 0x80:
            break
        sh += 7
    return v, p


def recv_exact(s, n):
    data = b""
    while len(data) < n:
        c = s.recv(min(65536, n - len(data)))
        if not c:
            raise EOFError
        data += c
    return data


def read_frame(s, threshold):
    ln, _ = None, None
    v = 0
    sh = 0
    while True:
        b = recv_exact(s, 1)
        v |= (b[0] & 0x7F) << sh
        if not b[0] & 0x80:
            break
        sh += 7
    data = recv_exact(s, v)
    if threshold is None:
        return data
    p = 0
    _decl, p = rv_buf(data, p)
    if _decl == 0:
        return data[p:]
    return zlib.decompress(data[p:])


def pkt(body):
    # outer length includes the packet id (the loop107 off-by-one lesson)
    return varint(len(body)) + body


def chat_text(frame):
    """clientbound 0x0E: JSON string component + position varint."""
    p = 0
    ln, p = rv_buf(frame, p)
    try:
        obj = json.loads(frame[p:p + ln].decode("utf-8", "replace"))
        return obj.get("text", "") if isinstance(obj, dict) else ""
    except (json.JSONDecodeError, UnicodeDecodeError):
        return ""


def main():
    t0 = time.time()
    s = socket.create_connection((HOST, PORT), timeout=20)
    comp = [None]

    hs = varint(754) + mstr(HOST) + int(PORT).to_bytes(2, "big") + varint(2)
    s.sendall(pkt(varint(0x00) + hs))
    s.sendall(pkt(varint(0x00) + mstr(USER)))

    sys.stderr.write("PLUGIN-DIAG connected to %s:%d as %s\n" % (HOST, PORT, USER))

    # skip to play state: Set Compression (0x03 login) -> Login Success (0x02)
    deadline = time.time() + 20
    while time.time() < deadline:
        frame = read_frame(s, comp[0])
        p = 0
        pid, p = rv_buf(frame, p)
        if comp[0] is None and pid == 0x03:
            comp[0], _ = rv_buf(frame, p)
            continue
        if pid == 0x02:
            break

    sys.stderr.write("PLUGIN-DIAG login success, in play state (thr=%r)\n" % comp[0])

    def send_play(body):
        # framing = send_pkt din celelalte bench-uri: outer length ACOPERA
        # (declared + data); fara el serverul citeste lungime 0 si arunca frame-ul.
        if comp[0] is None:
            s.sendall(varint(len(body)) + body)
        else:
            if len(body) < comp[0]:
                payload = varint(0) + body
            else:
                payload = varint(len(body)) + zlib.compress(body)
            s.sendall(varint(len(payload)) + payload)

    # run commands, each through a fresh frame scan for 0x0E
    results = {}
    lat = None
    # /spawn: raspunsul = pachetul 0x35 Position (teleport absolut)
    send_play(varint(0x03) + mstr("/spawn"))
    spawn_ok = False
    deadline = time.time() + 5
    while time.time() < deadline and not spawn_ok:
        s.settimeout(0.5)
        try:
            frame = read_frame(s, comp[0])
        except socket.timeout:
            continue
        except (EOFError, ConnectionResetError):
            break
        p = 0
        pid, p = rv_buf(frame, p)
        if pid == 0x35:
            spawn_ok = True
    sys.stderr.write("PLUGIN-DIAG /spawn -> 0x35 position %s\n" % ("PRIMIT" if spawn_ok else "LIPSĂ"))
    results["/spawn"] = "teleport 0x35 PRIMIT" if spawn_ok else "LIPSĂ"

    for cmd, want in (("/ping", "pong"), ("/plugins", "oxi-core"), ("/definitely_not", None)):
        t1 = time.time()
        send_play(varint(0x03) + mstr(cmd))
        got = None
        deadline = time.time() + 5
        while time.time() < deadline and got is None:
            s.settimeout(0.5)
            try:
                frame = read_frame(s, comp[0])
            except socket.timeout:
                continue
            except (EOFError, ConnectionResetError):
                break
            p = 0
            pid, p = rv_buf(frame, p)
            if pid == 0x0E:
                text = chat_text(frame[p:])
                if want is None or want in text:
                    got = text
        if want is not None:
            results[cmd] = got or "NO REPLY"
            if cmd == "/ping" and got:
                lat = (time.time() - t1) * 1000.0
        else:
            results[cmd] = ("ignorat OK" if got is None else "RASPUNS NEASTEPTAT: %r" % got)
        sys.stderr.write("PLUGIN-DIAG %s -> %r\n" % (cmd, results[cmd]))

    s.close()
    wall = time.time() - t0
    def _verdict(k, v):
        if k == "/ping":
            return "pong" in v
        if k == "/plugins":
            return "oxi-core" in v
        if k == "/spawn":
            return "PRIMIT" in v
        return v == "ignorat OK"

    ok = all(_verdict(k, v) for k, v in results.items())
    print("PLUGIN: /ping->%r | /plugins->%r | /definitely_not->%s | /ping latency=%.3f ms | join->responses %.1f s | verdict=%s"
          % (results["/ping"], results["/plugins"], results["/definitely_not"],
             lat if lat is not None else -1, wall, "OK" if ok else "FAIL"))
    with open(os.environ.get("GITHUB_ENV", "/dev/null"), "a") as f:
        f.write("PLUGIN_OK=%d\nPLUGIN_LATENCY=%.3f\n" % (1 if ok else 0, lat if lat else -1))
    if not ok:
        sys.exit(1)


if __name__ == "__main__":
    main()
