#!/usr/bin/env python3
"""PERSIST (loop107): does a chunk survive kill -9 + restart from the region
file? Join once, hash the (0,0) chunk body, exit; the CI restarts the engine
and joins again -- identical hash means the Anvil round trip is real, with
compression through our packet_zlib kernel on both sides of the file."""
import hashlib
import os
import socket
import sys
import time
import zlib

HOST = "127.0.0.1"
PORT = int(os.environ.get("BENCH_PORT", "25569"))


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


def rv_sock(s):
    v = 0
    sh = 0
    while True:
        b = s.recv(1)
        if not b:
            raise EOFError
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


def recv_exact(s, n):
    data = b""
    while len(data) < n:
        c = s.recv(min(65536, n - len(data)))
        if not c:
            raise EOFError
        data += c
    return data


def read_frame(s, threshold):
    ln = rv_sock(s)
    data = recv_exact(s, ln)
    if threshold is None:
        return data
    p = 0
    _declared, p = rv_buf(data, p)
    if _declared == 0:
        return data[p:]
    try:
        return zlib.decompress(data[p:])
    except zlib.error as e:
        import sys as _sys
        _sys.stderr.write("PERSIST-DIAG decompress failed: %s | declared=%d frame=%s\n" % (e, _declared, data[:24].hex()))
        raise


def main():
    s = socket.create_connection((HOST, PORT), timeout=20)

    def pkt(body):
        # outer length covers the packet id TOO (the off-by-one that made the
        # server read a handshake without its next_state byte).
        return varint(len(body)) + body

    hs = varint(754) + mstr(HOST) + int(PORT).to_bytes(2, "big") + varint(2)
    s.sendall(pkt(varint(0x00) + hs))
    ls = mstr("PersistBot")
    s.sendall(pkt(varint(0x00) + ls))

    import sys as _sys
    _sys.stderr.write("PERSIST-DIAG connected to %s:%d, handshake+login sent\n" % (HOST, PORT))
    threshold = None
    deadline = time.time() + 20
    hash_hex = None
    while time.time() < deadline and hash_hex is None:
        try:
            frame = read_frame(s, threshold)
        except (EOFError, ConnectionResetError, socket.timeout) as e:
            import sys as _sys
            _sys.stderr.write("PERSIST-DIAG read ended: %r | frames seen so far ok\n" % e)
            break
        except Exception as e:
            import sys as _sys
            _sys.stderr.write("PERSIST-DIAG loop error: %r | threshold=%r\n" % (e, threshold))
            break
        p = 0
        pid, p = rv_buf(frame, p)
        import sys as _s
        _s.stderr.write("PERSIST-DIAG frame pid=%r len=%d thr=%r\n" % (pid, len(frame), threshold))
        if threshold is None and pid == 0x03:  # Set Compression (login state)
            threshold, _ = rv_buf(frame, p)
            continue
        if threshold is not None and pid == 0x21:  # map chunk (play state)
            cx = int.from_bytes(frame[p:p + 4], "big", signed=True)
            cz = int.from_bytes(frame[p + 4:p + 8], "big", signed=True)
            if cx == 0 and cz == 0:
                hash_hex = hashlib.sha256(frame[p:]).hexdigest()[:16]
    s.close()
    if hash_hex:
        print(hash_hex)
    else:
        print("NOCHUNK")
        sys.exit(1)


if __name__ == "__main__":
    main()
