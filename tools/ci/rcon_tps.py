#!/usr/bin/env python3
"""Sample `forge tps` over RCON during a bot hold (no jars, stdlib only).

Usage: rcon_tps.py PORT PASSWORD DURATION_S INTERVAL_S
Prints one line per sample: t=<s> mean_tick_ms=<x> tps=<y>  (or 'no-match' with the head of the reply).
p99 is NOT available from this command: it reports the mean tick and TPS over Forge's own window.
The password is read from the argument list of the runner only; it is never printed.
"""
import re
import socket
import struct
import sys
import time

COLOR = re.compile(r"§.")
MEAN_TICK = re.compile(r"Mean tick time: ([0-9.]+) ms")
MEAN_TPS = re.compile(r"Mean TPS: ([0-9.]+)")


def send(sock, rid, ptype, body):
    data = struct.pack("<ii", rid, ptype) + body.encode() + b"\x00\x00"
    sock.sendall(struct.pack("<i", len(data)) + data)


def recv(sock):
    def read(n):
        buf = b""
        while len(buf) < n:
            chunk = sock.recv(n - len(buf))
            if not chunk:
                raise EOFError("rcon closed")
            buf += chunk
        return buf
    ln = struct.unpack("<i", read(4))[0]
    body = read(ln)
    rid, ptype = struct.unpack("<ii", body[:8])
    return rid, ptype, body[8:-2].decode("utf-8", "replace")


def command(sock, text, rid):
    send(sock, rid, 2, text)
    while True:  # Minecraft sends an empty response first in some versions
        r, _, body = recv(sock)
        if r == rid and body:
            return body


def main():
    port, password = int(sys.argv[1]), sys.argv[2]
    duration, interval = float(sys.argv[3]), float(sys.argv[4])
    sock = socket.create_connection(("127.0.0.1", port), timeout=20)
    send(sock, 1, 3, password)
    rid, ptype, _ = recv(sock)
    if ptype == 2 and rid == -1:
        print("auth failed")
        return 1
    start = time.time()
    time.sleep(interval)
    n = 0
    while time.time() - start < duration:
        t = time.time() - start
        try:
            reply = COLOR.sub("", command(sock, "forge tps", 10 + n))
        except (EOFError, socket.timeout) as e:
            print(f"t={t:.0f} error {type(e).__name__}")
            break
        m1, m2 = MEAN_TICK.search(reply), MEAN_TPS.search(reply)
        if m1 and m2:
            print(f"t={t:.0f} mean_tick_ms={m1.group(1)} tps={m2.group(1)}", flush=True)
        else:
            print(f"t={t:.0f} no-match head={reply[:120]!r}", flush=True)
        n += 1
        time.sleep(interval)
    return 0


if __name__ == "__main__":
    sys.exit(main())
