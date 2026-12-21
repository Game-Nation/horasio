#!/usr/bin/env python3
"""One-shot RCON command (stdlib only) - the rcon_tps.py client, single command.

Usage: rcon_cmd.py PORT PASSWORD COMMAND
Prints the reply (color codes stripped) and exits 0; non-zero on failure.
The password is read from the argument list of the runner only; it is never
printed. Used for the connectivity packetsSummary delta probe: call it right
before and right after a bot hold and diff - the keep_alive count delta says
whether the SERVER sent keep_alives during the hold (connectivity kill split,
turn 19).
"""
import re
import socket
import struct
import sys

COLOR = re.compile(r"§.")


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
    """Send a command and drain the response packets for this request id.

    Long replies (connectivity packetsSummary lists packet types across
    several RCON responses) arrive as multiple non-empty packets. Vanilla
    does NOT reliably send a terminal empty packet - waiting for one made
    run 50445942461 time out on both probes - so: 20 s for the first
    packet, then a short 3 s window between continuations; a pause means
    the reply is done. Returning at the first packet (rcon_tps.py) truncated
    the summary at 'next --->' and hid keep_alive.
    """
    send(sock, rid, 2, text)
    parts = []
    first = True
    while True:
        try:
            r, _, body = recv(sock)
        except socket.timeout:
            break
        if r != rid:
            continue
        if not body:
            break
        parts.append(body)
        if first:
            sock.settimeout(3.0)
            first = False
    return "".join(parts)


def main():
    if len(sys.argv) != 4:
        print("usage: rcon_cmd.py PORT PASSWORD COMMAND", file=sys.stderr)
        return 2
    port, password, cmd = int(sys.argv[1]), sys.argv[2], sys.argv[3]
    sock = socket.create_connection(("127.0.0.1", port), timeout=20)
    send(sock, 1, 3, password)
    rid, ptype, _ = recv(sock)
    if ptype == 2 and rid == -1:
        print("auth failed", file=sys.stderr)
        return 1
    reply = command(sock, cmd, 10)
    print(COLOR.sub("", reply))
    return 0


if __name__ == "__main__":
    sys.exit(main())
